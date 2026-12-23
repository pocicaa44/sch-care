use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiError, ApiResult},
    http::auth::MessageResponse,
    middleware::auth::AuthUser,
    repo::settings::load_settings,
    state::AppState,
};

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BrandingResponse {
    pub app_name: String,
    pub school_name: String,
    pub upload_max_photos: usize,
    pub upload_max_file_mb: usize,
    pub edit_window_hours: i64,
    pub resolution_confirm_hours: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct CategoryItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_sensitive: bool,
    pub is_active: bool,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct LocationItem {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CatalogResponse {
    pub categories: Vec<CategoryItem>,
    pub locations: Vec<LocationItem>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct NotificationItem {
    pub id: Uuid,
    pub event_type: String,
    pub title: String,
    pub body: String,
    pub link_url: Option<String>,
    pub report_id: Option<Uuid>,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationListResponse {
    pub items: Vec<NotificationItem>,
    pub unread_count: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct FaqGuideItem {
    pub id: Uuid,
    pub kind: String,
    pub audience: String,
    pub title: String,
    pub content: String,
    pub sort_order: i32,
    pub is_published: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct NotificationQuery {
    pub limit: Option<i64>,
    pub unread_only: Option<bool>,
}

#[utoipa::path(
    get,
    path = "/api/v1/health",
    responses((status = 200, description = "Service sehat", body = HealthResponse)),
    tag = "System"
)]
pub async fn health(State(state): State<AppState>) -> ApiResult<Json<HealthResponse>> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| ApiError::internal(anyhow::anyhow!("database ping failed")))?;
    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        database: "ok".to_string(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/branding",
    responses((status = 200, description = "Informasi aplikasi publik", body = BrandingResponse)),
    tag = "System"
)]
pub async fn branding(State(state): State<AppState>) -> ApiResult<Json<BrandingResponse>> {
    let cfg = load_settings(&state.pool).await?;
    Ok(Json(BrandingResponse {
        app_name: cfg.app_name,
        school_name: cfg.school_name,
        upload_max_photos: cfg.upload_max_photos,
        upload_max_file_mb: cfg.upload_max_file_mb,
        edit_window_hours: cfg.edit_window_hours,
        resolution_confirm_hours: cfg.resolution_confirm_hours,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/catalog",
    responses((status = 200, description = "Kategori dan lokasi aktif", body = CatalogResponse)),
    tag = "Catalog"
)]
pub async fn catalog(
    State(state): State<AppState>,
    _user: AuthUser,
) -> ApiResult<Json<CatalogResponse>> {
    let categories: Vec<CategoryItem> = sqlx::query_as(
        "SELECT id, name, description, is_sensitive, is_active FROM categories WHERE is_active = TRUE ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    let locations: Vec<LocationItem> = sqlx::query_as(
        "SELECT id, name, description, is_active FROM locations WHERE is_active = TRUE ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(CatalogResponse {
        categories,
        locations,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/notifications",
    responses((status = 200, description = "Daftar notifikasi internal", body = NotificationListResponse)),
    tag = "Notifications"
)]
pub async fn list_notifications(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<NotificationQuery>,
) -> ApiResult<Json<NotificationListResponse>> {
    let limit = q.limit.unwrap_or(30).clamp(1, 100);
    let unread_only = q.unread_only.unwrap_or(false);

    let items: Vec<NotificationItem> = sqlx::query_as(
        r#"
        SELECT id, event_type, title, body, link_url, report_id, is_read, created_at
        FROM notifications
        WHERE recipient_id = $1 AND ($2 = FALSE OR is_read = FALSE)
        ORDER BY created_at DESC
        LIMIT $3
        "#,
    )
    .bind(user.id)
    .bind(unread_only)
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;

    let unread_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM notifications WHERE recipient_id = $1 AND is_read = FALSE",
    )
    .bind(user.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(NotificationListResponse {
        items,
        unread_count,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/notifications/{id}/read",
    params(("id" = Uuid, Path, description = "ID notifikasi")),
    responses((status = 200, description = "Notifikasi ditandai dibaca", body = MessageResponse)),
    tag = "Notifications"
)]
pub async fn mark_notification_read(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    let rows = sqlx::query(
        "UPDATE notifications SET is_read = TRUE, read_at = NOW() WHERE id = $1 AND recipient_id = $2",
    )
    .bind(id)
    .bind(user.id)
    .execute(&state.pool)
    .await?
    .rows_affected();
    if rows == 0 {
        return Err(ApiError::not_found("Notifikasi tidak ditemukan."));
    }
    Ok(Json(MessageResponse {
        message: "Notifikasi ditandai sudah dibaca.".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/notifications/read-all",
    responses((status = 200, description = "Semua notifikasi ditandai dibaca", body = MessageResponse)),
    tag = "Notifications"
)]
pub async fn mark_all_notifications_read(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<MessageResponse>> {
    sqlx::query(
        "UPDATE notifications SET is_read = TRUE, read_at = NOW() WHERE recipient_id = $1 AND is_read = FALSE",
    )
    .bind(user.id)
    .execute(&state.pool)
    .await?;
    Ok(Json(MessageResponse {
        message: "Semua notifikasi ditandai sudah dibaca.".to_string(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/faqs",
    responses((status = 200, description = "FAQ dan panduan sesuai role", body = Vec<FaqGuideItem>)),
    tag = "FAQ"
)]
pub async fn list_faqs(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<FaqGuideItem>>> {
    let allowed_audience = if user.role.is_staff() {
        vec!["all", "admin", "student"]
    } else {
        vec!["all", "student"]
    };
    let items: Vec<FaqGuideItem> = sqlx::query_as(
        r#"
        SELECT id, kind, audience, title, content, sort_order, is_published, updated_at
        FROM faq_guides
        WHERE is_published = TRUE AND audience = ANY($1)
        ORDER BY sort_order ASC, title ASC
        "#,
    )
    .bind(&allowed_audience)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}
