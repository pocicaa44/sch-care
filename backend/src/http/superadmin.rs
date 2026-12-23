use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{FromRow, QueryBuilder};
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    domain::{
        types::Role,
        validation::{
            normalize_username, validate_optional_text, validate_password, validate_text,
            CATALOG_NAME_MAX, FAQ_CONTENT_MAX, FAQ_TITLE_MAX, NAME_MAX,
        },
    },
    error::{ApiError, ApiResult},
    http::{
        auth::MessageResponse,
        common::{CategoryItem, FaqGuideItem, LocationItem},
    },
    middleware::auth::{client_ip, require_superadmin, AuthUser},
    repo::{
        audit::{log_audit, AuditEntry},
        settings::{load_settings, AppSettings},
        stats::{get_superadmin_overview, SuperadminOverviewResponse},
    },
    security::password::hash_password,
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub q: Option<String>,
    pub action: Option<String>,
    pub result: Option<String>,
    pub report_id: Option<Uuid>,
    pub period: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct AdminUserItem {
    pub id: Uuid,
    pub username: String,
    pub name: String,
    pub role: String,
    pub is_active: bool,
    pub must_change_password: bool,
    pub failed_login_attempts: i32,
    pub locked_until: Option<DateTime<Utc>>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateUserRequest {
    pub username: String,
    pub name: String,
    pub initial_password: String,
    pub role: String, // "student" | "admin"
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserRequest {
    pub name: String,
    pub role: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ResetPasswordRequest {
    pub new_password: String,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct CategoryAdminItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_sensitive: bool,
    pub is_active: bool,
    pub report_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryPayload {
    pub name: String,
    pub description: Option<String>,
    pub is_sensitive: bool,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct LocationAdminItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub report_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LocationPayload {
    pub name: String,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FaqPayload {
    pub kind: String,     // "faq" | "guide"
    pub audience: String, // "student" | "admin" | "all"
    pub title: String,
    pub content: String,
    pub sort_order: Option<i32>,
    pub is_published: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct AuditLogItem {
    pub id: Uuid,
    pub actor_id: Option<Uuid>,
    pub actor_username: Option<String>,
    pub actor_role: Option<String>,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub result: String,
    pub ip_address: Option<String>,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedAuditLogs {
    pub items: Vec<AuditLogItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct FullChangeHistoryItem {
    pub id: Uuid,
    pub report_id: Uuid,
    pub report_title: String,
    pub field_name: String,
    pub before_value: Option<Value>,
    pub after_value: Option<Value>,
    pub actor_username: Option<String>,
    pub actor_role: String,
    pub change_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedChangeHistory {
    pub items: Vec<FullChangeHistoryItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct BackupRecordItem {
    pub id: Uuid,
    pub backup_type: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub result: String,
    pub integrity_status: String,
    pub storage_ref: Option<String>,
    pub size_bytes: Option<i64>,
    pub checksum_sha256: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------
#[utoipa::path(
    get,
    path = "/api/v1/superadmin/overview",
    responses((status = 200, description = "Ringkasan superadmin", body = SuperadminOverviewResponse)),
    tag = "Superadmin"
)]
pub async fn overview(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<PageQuery>,
) -> ApiResult<Json<SuperadminOverviewResponse>> {
    require_superadmin(&user)?;
    let res =
        get_superadmin_overview(&state.pool, q.period.as_deref().unwrap_or("monthly")).await?;
    Ok(Json(res))
}

// ---------------------------------------------------------------------------
// Users
// ---------------------------------------------------------------------------
#[utoipa::path(
    get,
    path = "/api/v1/superadmin/users",
    responses((status = 200, description = "Daftar akun pengguna", body = Vec<AdminUserItem>)),
    tag = "Superadmin"
)]
pub async fn list_users(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<PageQuery>,
) -> ApiResult<Json<Vec<AdminUserItem>>> {
    require_superadmin(&user)?;
    let mut qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        r#"
        SELECT id, username, name, role, is_active, must_change_password,
               failed_login_attempts, locked_until, last_login_at, created_at
        FROM users
        WHERE 1=1
        "#,
    );
    if let Some(s) = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{}%", s.to_lowercase());
        qb.push(" AND (LOWER(username) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(name) LIKE ")
            .push_bind(like)
            .push(")");
    }
    qb.push(" ORDER BY CASE role WHEN 'superadmin' THEN 0 WHEN 'admin' THEN 1 ELSE 2 END, created_at DESC LIMIT 500");
    let items: Vec<AdminUserItem> = qb.build_query_as().fetch_all(&state.pool).await?;
    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/superadmin/users",
    request_body = CreateUserRequest,
    responses((status = 201, description = "Akun dibuat", body = AdminUserItem)),
    tag = "Superadmin"
)]
pub async fn create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(payload): Json<CreateUserRequest>,
) -> ApiResult<(axum::http::StatusCode, Json<AdminUserItem>)> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let username = normalize_username(&payload.username)
        .map_err(|e| ApiError::unprocessable("INVALID_USERNAME", e))?;
    let name = validate_text("Nama lengkap", &payload.name, 2, NAME_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NAME", e))?;
    validate_password(&payload.initial_password)
        .map_err(|e| ApiError::unprocessable("INVALID_PASSWORD", e))?;
    let role = Role::from_str(payload.role.trim()).map_err(|_| {
        ApiError::unprocessable("INVALID_ROLE", "Role hanya boleh student atau admin.")
    })?;
    if role == Role::Superadmin {
        return Err(ApiError::unprocessable(
            "SUPERADMIN_PROVISION_ONLY",
            "Akun superadmin hanya dibuat melalui provisioning CLI server.",
        ));
    }

    let hash = hash_password(payload.initial_password).await?;
    let mut tx = state.pool.begin().await?;
    let created: AdminUserItem = sqlx::query_as(
        r#"
        INSERT INTO users (username, name, password_hash, role, is_active, must_change_password)
        VALUES ($1, $2, $3, $4, TRUE, TRUE)
        RETURNING id, username, name, role, is_active, must_change_password,
                  failed_login_attempts, locked_until, last_login_at, created_at
        "#,
    )
    .bind(&username)
    .bind(&name)
    .bind(&hash)
    .bind(role.as_str())
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref d) if d.code().as_deref() == Some("23505") => ApiError::conflict(
            "USERNAME_TAKEN",
            "Username sudah digunakan (termasuk akun nonaktif).",
        ),
        other => ApiError::from(other),
    })?;

    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "user.created",
            target_type: "user",
            target_id: Some(&created.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"username": created.username, "role": created.role}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok((axum::http::StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/superadmin/users/{id}",
    params(("id" = Uuid, Path, description = "ID user")),
    request_body = UpdateUserRequest,
    responses((status = 200, description = "Akun diperbarui", body = MessageResponse)),
    tag = "Superadmin"
)]
pub async fn update_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserRequest>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let name = validate_text("Nama lengkap", &payload.name, 2, NAME_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NAME", e))?;
    let role = Role::from_str(payload.role.trim())
        .map_err(|_| ApiError::unprocessable("INVALID_ROLE", "Role tidak valid."))?;

    let target_role: Option<String> = sqlx::query_scalar("SELECT role FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(existing_role) = target_role else {
        return Err(ApiError::not_found("Akun tidak ditemukan."));
    };
    if existing_role == "superadmin" && role != Role::Superadmin {
        return Err(ApiError::unprocessable(
            "CANNOT_DEMOTE_SUPERADMIN",
            "Role superadmin tidak dapat diturunkan dari dashboard.",
        ));
    }
    if existing_role != "superadmin" && role == Role::Superadmin {
        return Err(ApiError::unprocessable(
            "SUPERADMIN_PROVISION_ONLY",
            "Role superadmin tidak dapat diberikan melalui dashboard.",
        ));
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query("UPDATE users SET name = $1, role = $2, updated_at = NOW() WHERE id = $3")
        .bind(&name)
        .bind(role.as_str())
        .bind(id)
        .execute(&mut *tx)
        .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "user.updated",
            target_type: "user",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"name": name, "role": role.as_str()}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Data akun berhasil diperbarui.".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/superadmin/users/{id}/reset-password",
    params(("id" = Uuid, Path, description = "ID user")),
    request_body = ResetPasswordRequest,
    responses((status = 200, description = "Password direset", body = MessageResponse)),
    tag = "Superadmin"
)]
pub async fn reset_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<ResetPasswordRequest>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    validate_password(&payload.new_password)
        .map_err(|e| ApiError::unprocessable("INVALID_PASSWORD", e))?;

    let target_username: Option<String> =
        sqlx::query_scalar("SELECT username FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let Some(target_username) = target_username else {
        return Err(ApiError::not_found("Akun tidak ditemukan."));
    };

    let hash = hash_password(payload.new_password).await?;
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"
        UPDATE users
        SET password_hash = $1, must_change_password = TRUE,
            failed_login_attempts = 0, locked_until = NULL, updated_at = NOW()
        WHERE id = $2
        "#,
    )
    .bind(&hash)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    // Revoke all existing sessions for that account.
    sqlx::query("DELETE FROM sessions WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "user.password_reset",
            target_type: "user",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"target_username": target_username}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Password berhasil direset. Pengguna wajib menggantinya saat login berikutnya."
            .to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/superadmin/users/{id}/toggle-active",
    params(("id" = Uuid, Path, description = "ID user")),
    responses((status = 200, description = "Status aktif akun diubah", body = MessageResponse)),
    tag = "Superadmin"
)]
pub async fn toggle_user_active(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    if id == user.id {
        return Err(ApiError::unprocessable(
            "CANNOT_DEACTIVATE_SELF",
            "Anda tidak dapat menonaktifkan akun Anda sendiri.",
        ));
    }

    let mut tx = state.pool.begin().await?;
    let row: Option<(String, bool)> =
        sqlx::query_as("SELECT username, is_active FROM users WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((target_username, is_active)) = row else {
        return Err(ApiError::not_found("Akun tidak ditemukan."));
    };

    let next_state = !is_active;
    sqlx::query("UPDATE users SET is_active = $1, updated_at = NOW() WHERE id = $2")
        .bind(next_state)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if !next_state {
        sqlx::query("DELETE FROM sessions WHERE user_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: if next_state {
                "user.activated"
            } else {
                "user.deactivated"
            },
            target_type: "user",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"target_username": target_username}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: if next_state {
            "Akun berhasil diaktifkan kembali.".to_string()
        } else {
            "Akun dinonaktifkan dan seluruh sesinya diakhiri.".to_string()
        },
    }))
}

// ---------------------------------------------------------------------------
// Categories
// ---------------------------------------------------------------------------
#[utoipa::path(get, path = "/api/v1/superadmin/categories", responses((status = 200, body = Vec<CategoryAdminItem>)), tag = "Superadmin")]
pub async fn list_categories(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<CategoryAdminItem>>> {
    require_superadmin(&user)?;
    let items: Vec<CategoryAdminItem> = sqlx::query_as(
        r#"
        SELECT c.id, c.name, c.description, c.is_sensitive, c.is_active, COUNT(r.id)::bigint AS report_count
        FROM categories c
        LEFT JOIN reports r ON r.category_id = c.id
        GROUP BY c.id
        ORDER BY c.name ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(post, path = "/api/v1/superadmin/categories", request_body = CategoryPayload, responses((status = 201, body = CategoryItem)), tag = "Superadmin")]
pub async fn create_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(p): Json<CategoryPayload>,
) -> ApiResult<(axum::http::StatusCode, Json<CategoryItem>)> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let name = validate_text("Nama kategori", &p.name, 2, CATALOG_NAME_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NAME", e))?;
    let desc = validate_optional_text("Deskripsi", p.description.as_deref(), 500)
        .map_err(|e| ApiError::unprocessable("INVALID_DESCRIPTION", e))?;
    let mut tx = state.pool.begin().await?;
    let item: CategoryItem = sqlx::query_as(
        "INSERT INTO categories (name, description, is_sensitive, is_active) VALUES ($1, $2, $3, $4) RETURNING id, name, description, is_sensitive, is_active",
    )
    .bind(&name)
    .bind(desc.as_deref())
    .bind(p.is_sensitive)
    .bind(p.is_active.unwrap_or(true))
    .fetch_one(&mut *tx)
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "category.created",
            target_type: "category",
            target_id: Some(&item.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"name": name, "is_sensitive": p.is_sensitive}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((axum::http::StatusCode::CREATED, Json(item)))
}

#[utoipa::path(patch, path = "/api/v1/superadmin/categories/{id}", request_body = CategoryPayload, responses((status = 200, body = MessageResponse)), tag = "Superadmin")]
pub async fn update_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(p): Json<CategoryPayload>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let name = validate_text("Nama kategori", &p.name, 2, CATALOG_NAME_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NAME", e))?;
    let desc = validate_optional_text("Deskripsi", p.description.as_deref(), 500)
        .map_err(|e| ApiError::unprocessable("INVALID_DESCRIPTION", e))?;
    let mut tx = state.pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE categories SET name = $1, description = $2, is_sensitive = $3, is_active = COALESCE($4, is_active), updated_at = NOW() WHERE id = $5",
    )
    .bind(&name)
    .bind(desc.as_deref())
    .bind(p.is_sensitive)
    .bind(p.is_active)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found("Kategori tidak ditemukan."));
    }
    // If category becomes sensitive, force existing public reports in it to private immediately.
    if p.is_sensitive {
        sqlx::query("UPDATE reports SET visibility = 'private', updated_at = NOW() WHERE category_id = $1 AND visibility = 'public'")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "category.updated",
            target_type: "category",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"name": name, "is_sensitive": p.is_sensitive, "is_active": p.is_active}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(MessageResponse {
        message: "Kategori diperbarui.".to_string(),
    }))
}

#[utoipa::path(delete, path = "/api/v1/superadmin/categories/{id}", responses((status = 200, body = MessageResponse)), tag = "Superadmin")]
pub async fn delete_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::bigint FROM reports WHERE category_id = $1")
            .bind(id)
            .fetch_one(&state.pool)
            .await?;
    if count > 0 {
        return Err(ApiError::conflict(
            "CATEGORY_IN_USE",
            "Kategori sudah digunakan oleh laporan sehingga tidak dapat dihapus. Nonaktifkan kategori sebagai gantinya.",
        ));
    }
    let mut tx = state.pool.begin().await?;
    let affected = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found("Kategori tidak ditemukan."));
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "category.deleted",
            target_type: "category",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(MessageResponse {
        message: "Kategori berhasil dihapus.".to_string(),
    }))
}

// ---------------------------------------------------------------------------
// Locations
// ---------------------------------------------------------------------------
#[utoipa::path(get, path = "/api/v1/superadmin/locations", responses((status = 200, body = Vec<LocationAdminItem>)), tag = "Superadmin")]
pub async fn list_locations(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<LocationAdminItem>>> {
    require_superadmin(&user)?;
    let items: Vec<LocationAdminItem> = sqlx::query_as(
        r#"
        SELECT l.id, l.name, l.description, l.is_active, COUNT(r.id)::bigint AS report_count
        FROM locations l
        LEFT JOIN reports r ON r.location_id = l.id
        GROUP BY l.id
        ORDER BY l.name ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(post, path = "/api/v1/superadmin/locations", request_body = LocationPayload, responses((status = 201, body = LocationItem)), tag = "Superadmin")]
pub async fn create_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(p): Json<LocationPayload>,
) -> ApiResult<(axum::http::StatusCode, Json<LocationItem>)> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let name = validate_text("Nama lokasi", &p.name, 2, CATALOG_NAME_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NAME", e))?;
    let desc = validate_optional_text("Deskripsi", p.description.as_deref(), 500)
        .map_err(|e| ApiError::unprocessable("INVALID_DESCRIPTION", e))?;
    let mut tx = state.pool.begin().await?;
    let item: LocationItem = sqlx::query_as(
        "INSERT INTO locations (name, description, is_active) VALUES ($1, $2, $3) RETURNING id, name, description, is_active",
    )
    .bind(&name)
    .bind(desc.as_deref())
    .bind(p.is_active.unwrap_or(true))
    .fetch_one(&mut *tx)
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "location.created",
            target_type: "location",
            target_id: Some(&item.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"name": name}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((axum::http::StatusCode::CREATED, Json(item)))
}

#[utoipa::path(patch, path = "/api/v1/superadmin/locations/{id}", request_body = LocationPayload, responses((status = 200, body = MessageResponse)), tag = "Superadmin")]
pub async fn update_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(p): Json<LocationPayload>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let name = validate_text("Nama lokasi", &p.name, 2, CATALOG_NAME_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NAME", e))?;
    let desc = validate_optional_text("Deskripsi", p.description.as_deref(), 500)
        .map_err(|e| ApiError::unprocessable("INVALID_DESCRIPTION", e))?;
    let mut tx = state.pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE locations SET name = $1, description = $2, is_active = COALESCE($3, is_active), updated_at = NOW() WHERE id = $4",
    )
    .bind(&name)
    .bind(desc.as_deref())
    .bind(p.is_active)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found("Lokasi tidak ditemukan."));
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "location.updated",
            target_type: "location",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"name": name, "is_active": p.is_active}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(MessageResponse {
        message: "Lokasi diperbarui.".to_string(),
    }))
}

#[utoipa::path(delete, path = "/api/v1/superadmin/locations/{id}", responses((status = 200, body = MessageResponse)), tag = "Superadmin")]
pub async fn delete_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::bigint FROM reports WHERE location_id = $1")
            .bind(id)
            .fetch_one(&state.pool)
            .await?;
    if count > 0 {
        return Err(ApiError::conflict(
            "LOCATION_IN_USE",
            "Lokasi sudah digunakan oleh laporan sehingga tidak dapat dihapus. Nonaktifkan lokasi sebagai gantinya.",
        ));
    }
    let mut tx = state.pool.begin().await?;
    let affected = sqlx::query("DELETE FROM locations WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found("Lokasi tidak ditemukan."));
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "location.deleted",
            target_type: "location",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(MessageResponse {
        message: "Lokasi berhasil dihapus.".to_string(),
    }))
}

// ---------------------------------------------------------------------------
// System Settings
// ---------------------------------------------------------------------------
#[utoipa::path(get, path = "/api/v1/superadmin/settings", responses((status = 200, body = AppSettings)), tag = "Superadmin")]
pub async fn get_settings(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<AppSettings>> {
    require_superadmin(&user)?;
    Ok(Json(load_settings(&state.pool).await?))
}

#[utoipa::path(put, path = "/api/v1/superadmin/settings", request_body = AppSettings, responses((status = 200, body = AppSettings)), tag = "Superadmin")]
pub async fn update_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(p): Json<AppSettings>,
) -> ApiResult<Json<AppSettings>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let app_name = validate_text("Nama aplikasi", &p.app_name, 2, 80)
        .map_err(|e| ApiError::unprocessable("INVALID_APP_NAME", e))?;
    let school_name = validate_text("Nama sekolah", &p.school_name, 2, 120)
        .map_err(|e| ApiError::unprocessable("INVALID_SCHOOL_NAME", e))?;

    let sanitized = AppSettings {
        app_name,
        school_name,
        sla_hours: crate::domain::types::SlaHoursConfig {
            darurat: p.sla_hours.darurat.clamp(1, 720),
            tinggi: p.sla_hours.tinggi.clamp(1, 720),
            sedang: p.sla_hours.sedang.clamp(1, 1440),
            rendah: p.sla_hours.rendah.clamp(1, 2160),
        },
        upload_max_photos: p.upload_max_photos.clamp(1, 10),
        upload_max_file_mb: p.upload_max_file_mb.clamp(1, 20),
        resolution_confirm_hours: p.resolution_confirm_hours.clamp(12, 336),
        edit_window_hours: p.edit_window_hours.clamp(1, 168),
        notifications_enabled: p.notifications_enabled,
        lockout_max_attempts: p.lockout_max_attempts.clamp(3, 20),
        lockout_duration_minutes: p.lockout_duration_minutes.clamp(1, 1440),
        backup_retention_days: p.backup_retention_days.clamp(7, 365),
    };

    let entries: Vec<(&str, Value)> = vec![
        ("app_name", json!(sanitized.app_name)),
        ("school_name", json!(sanitized.school_name)),
        ("sla_hours", json!(sanitized.sla_hours)),
        ("upload_max_photos", json!(sanitized.upload_max_photos)),
        ("upload_max_file_mb", json!(sanitized.upload_max_file_mb)),
        (
            "resolution_confirm_hours",
            json!(sanitized.resolution_confirm_hours),
        ),
        ("edit_window_hours", json!(sanitized.edit_window_hours)),
        (
            "notifications_enabled",
            json!(sanitized.notifications_enabled),
        ),
        (
            "lockout_max_attempts",
            json!(sanitized.lockout_max_attempts),
        ),
        (
            "lockout_duration_minutes",
            json!(sanitized.lockout_duration_minutes),
        ),
        (
            "backup_retention_days",
            json!(sanitized.backup_retention_days),
        ),
    ];

    let mut tx = state.pool.begin().await?;
    for (k, v) in entries {
        sqlx::query(
            r#"
            INSERT INTO system_settings (setting_key, value_json, updated_by, updated_at)
            VALUES ($1, $2, $3, NOW())
            ON CONFLICT (setting_key)
            DO UPDATE SET value_json = EXCLUDED.value_json, updated_by = EXCLUDED.updated_by, updated_at = NOW()
            "#,
        )
        .bind(k)
        .bind(v)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "settings.updated",
            target_type: "system_settings",
            target_id: None,
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({
                "sla_hours": sanitized.sla_hours,
                "upload_max_photos": sanitized.upload_max_photos,
                "upload_max_file_mb": sanitized.upload_max_file_mb,
                "lockout_max_attempts": sanitized.lockout_max_attempts,
                "backup_retention_days": sanitized.backup_retention_days
            }),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(sanitized))
}

// ---------------------------------------------------------------------------
// FAQ & Guides CMS
// ---------------------------------------------------------------------------
#[utoipa::path(get, path = "/api/v1/superadmin/faqs", responses((status = 200, body = Vec<FaqGuideItem>)), tag = "Superadmin")]
pub async fn list_all_faqs(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<FaqGuideItem>>> {
    require_superadmin(&user)?;
    let items: Vec<FaqGuideItem> = sqlx::query_as(
        "SELECT id, kind, audience, title, content, sort_order, is_published, updated_at FROM faq_guides ORDER BY audience ASC, sort_order ASC, title ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(post, path = "/api/v1/superadmin/faqs", request_body = FaqPayload, responses((status = 201, body = FaqGuideItem)), tag = "Superadmin")]
pub async fn create_faq(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(p): Json<FaqPayload>,
) -> ApiResult<(axum::http::StatusCode, Json<FaqGuideItem>)> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let kind = if matches!(p.kind.as_str(), "faq" | "guide") {
        p.kind.as_str()
    } else {
        return Err(ApiError::unprocessable(
            "INVALID_KIND",
            "Jenis harus faq atau guide.",
        ));
    };
    let audience = if matches!(p.audience.as_str(), "student" | "admin" | "all") {
        p.audience.as_str()
    } else {
        return Err(ApiError::unprocessable(
            "INVALID_AUDIENCE",
            "Target audiens tidak valid.",
        ));
    };
    let title = validate_text("Judul", &p.title, 4, FAQ_TITLE_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_TITLE", e))?;
    let content = validate_text("Isi konten", &p.content, 10, FAQ_CONTENT_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_CONTENT", e))?;

    let mut tx = state.pool.begin().await?;
    let item: FaqGuideItem = sqlx::query_as(
        r#"
        INSERT INTO faq_guides (kind, audience, title, content, sort_order, is_published, created_by, updated_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $7)
        RETURNING id, kind, audience, title, content, sort_order, is_published, updated_at
        "#,
    )
    .bind(kind)
    .bind(audience)
    .bind(&title)
    .bind(&content)
    .bind(p.sort_order.unwrap_or(0))
    .bind(p.is_published.unwrap_or(true))
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "faq.created",
            target_type: "faq_guide",
            target_id: Some(&item.id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"kind": kind, "audience": audience}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((axum::http::StatusCode::CREATED, Json(item)))
}

#[utoipa::path(patch, path = "/api/v1/superadmin/faqs/{id}", request_body = FaqPayload, responses((status = 200, body = MessageResponse)), tag = "Superadmin")]
pub async fn update_faq(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(p): Json<FaqPayload>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let kind = if matches!(p.kind.as_str(), "faq" | "guide") {
        p.kind.as_str()
    } else {
        return Err(ApiError::unprocessable(
            "INVALID_KIND",
            "Jenis harus faq atau guide.",
        ));
    };
    let audience = if matches!(p.audience.as_str(), "student" | "admin" | "all") {
        p.audience.as_str()
    } else {
        return Err(ApiError::unprocessable(
            "INVALID_AUDIENCE",
            "Target audiens tidak valid.",
        ));
    };
    let title = validate_text("Judul", &p.title, 4, FAQ_TITLE_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_TITLE", e))?;
    let content = validate_text("Isi konten", &p.content, 10, FAQ_CONTENT_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_CONTENT", e))?;

    let mut tx = state.pool.begin().await?;
    let affected = sqlx::query(
        r#"
        UPDATE faq_guides
        SET kind = $1, audience = $2, title = $3, content = $4,
            sort_order = COALESCE($5, sort_order), is_published = COALESCE($6, is_published),
            updated_by = $7, updated_at = NOW()
        WHERE id = $8
        "#,
    )
    .bind(kind)
    .bind(audience)
    .bind(&title)
    .bind(&content)
    .bind(p.sort_order)
    .bind(p.is_published)
    .bind(user.id)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found("Konten FAQ/panduan tidak ditemukan."));
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "faq.updated",
            target_type: "faq_guide",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"kind": kind, "audience": audience, "is_published": p.is_published}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(MessageResponse {
        message: "Konten diperbarui.".to_string(),
    }))
}

#[utoipa::path(delete, path = "/api/v1/superadmin/faqs/{id}", responses((status = 200, body = MessageResponse)), tag = "Superadmin")]
pub async fn delete_faq(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    require_superadmin(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let mut tx = state.pool.begin().await?;
    let affected = sqlx::query("DELETE FROM faq_guides WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ApiError::not_found("Konten tidak ditemukan."));
    }
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "faq.deleted",
            target_type: "faq_guide",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({}),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(MessageResponse {
        message: "Konten dihapus.".to_string(),
    }))
}

// ---------------------------------------------------------------------------
// Audit Log, Change History, Backups (read-only!)
// ---------------------------------------------------------------------------
#[utoipa::path(get, path = "/api/v1/superadmin/audit-logs", responses((status = 200, body = PaginatedAuditLogs)), tag = "Superadmin")]
pub async fn list_audit_logs(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<PageQuery>,
) -> ApiResult<Json<PaginatedAuditLogs>> {
    require_superadmin(&user)?;
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(25).clamp(1, 100);
    let offset = (page - 1) * per_page;

    let mut count_qb: QueryBuilder<'_, sqlx::Postgres> =
        QueryBuilder::new("SELECT COUNT(*)::bigint FROM audit_logs WHERE 1=1");
    apply_audit_filters(&mut count_qb, &q);
    let total: i64 = count_qb.build_query_scalar().fetch_one(&state.pool).await?;

    let mut qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        "SELECT id, actor_id, actor_username, actor_role, action, target_type, target_id, result, ip_address, metadata, created_at FROM audit_logs WHERE 1=1",
    );
    apply_audit_filters(&mut qb, &q);
    qb.push(" ORDER BY created_at DESC LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind(offset);

    let items: Vec<AuditLogItem> = qb.build_query_as().fetch_all(&state.pool).await?;
    Ok(Json(PaginatedAuditLogs {
        items,
        total,
        page,
        per_page,
        total_pages: ((total + per_page - 1) / per_page).max(1),
    }))
}

fn apply_audit_filters<'a>(qb: &mut QueryBuilder<'a, sqlx::Postgres>, q: &'a PageQuery) {
    if let Some(a) = q.action.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{}%", a.to_lowercase());
        qb.push(" AND LOWER(action) LIKE ").push_bind(like);
    }
    if let Some(r) = q
        .result
        .as_deref()
        .filter(|s| matches!(*s, "success" | "failure" | "denied"))
    {
        qb.push(" AND result = ").push_bind(r);
    }
    if let Some(s) = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{}%", s.to_lowercase());
        qb.push(" AND (LOWER(COALESCE(actor_username,'')) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(action) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(COALESCE(target_id,'')) LIKE ")
            .push_bind(like)
            .push(")");
    }
}

#[utoipa::path(get, path = "/api/v1/superadmin/change-history", responses((status = 200, body = PaginatedChangeHistory)), tag = "Superadmin")]
pub async fn list_change_history(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<PageQuery>,
) -> ApiResult<Json<PaginatedChangeHistory>> {
    require_superadmin(&user)?;
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(25).clamp(1, 100);
    let offset = (page - 1) * per_page;

    let mut count_qb: QueryBuilder<'_, sqlx::Postgres> =
        QueryBuilder::new("SELECT COUNT(*)::bigint FROM report_change_history h WHERE 1=1");
    if let Some(rid) = q.report_id {
        count_qb.push(" AND h.report_id = ").push_bind(rid);
    }
    let total: i64 = count_qb.build_query_scalar().fetch_one(&state.pool).await?;

    let mut qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        r#"
        SELECT h.id, h.report_id, r.title AS report_title, h.field_name,
               h.before_value, h.after_value, u.username AS actor_username,
               h.actor_role, h.change_type, h.created_at
        FROM report_change_history h
        JOIN reports r ON r.id = h.report_id
        LEFT JOIN users u ON u.id = h.actor_id
        WHERE 1=1
        "#,
    );
    if let Some(rid) = q.report_id {
        qb.push(" AND h.report_id = ").push_bind(rid);
    }
    qb.push(" ORDER BY h.created_at DESC LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind(offset);

    let items: Vec<FullChangeHistoryItem> = qb.build_query_as().fetch_all(&state.pool).await?;
    Ok(Json(PaginatedChangeHistory {
        items,
        total,
        page,
        per_page,
        total_pages: ((total + per_page - 1) / per_page).max(1),
    }))
}

#[utoipa::path(get, path = "/api/v1/superadmin/backups", responses((status = 200, body = Vec<BackupRecordItem>)), tag = "Superadmin")]
pub async fn list_backups(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<BackupRecordItem>>> {
    require_superadmin(&user)?;
    let items: Vec<BackupRecordItem> = sqlx::query_as(
        r#"
        SELECT id, backup_type, started_at, finished_at, result, integrity_status,
               storage_ref, size_bytes, checksum_sha256, notes, created_at
        FROM backup_records
        ORDER BY created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}
