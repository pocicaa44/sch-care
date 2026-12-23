use axum::{
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, QueryBuilder};
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    domain::{
        sla::{calculate_due_at, evaluate_sla, SlaSummary},
        types::{resolve_visibility, ObjectionType, Priority, ReportStatus, Visibility},
        validation::{validate_report_fields, validate_text, MESSAGE_MAX, REASON_MAX},
        workflow::{
            can_send_message, can_student_confirm_resolution, can_student_edit,
            can_student_object_rejection, can_student_soft_delete, can_view_attachment,
            can_view_report, status_after_objection,
        },
    },
    error::{ApiError, ApiResult},
    http::auth::MessageResponse,
    middleware::auth::{client_ip, AuthUser},
    repo::{
        audit::{
            log_audit, log_change, log_status_history, notifications_enabled, notify_all_staff,
            notify_user, AuditEntry,
        },
        settings::load_settings,
    },
    state::AppState,
    storage::images::{process_and_store_image, safe_resolve},
};

#[derive(Debug, Deserialize)]
pub struct ReportListFilter {
    pub q: Option<String>,
    pub status: Option<String>,
    pub category_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    pub priority: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub overdue: Option<bool>,
    pub sort: Option<String>, // "newest" | "oldest" | "priority_sla" | "sla_asc"
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PublicReportItem {
    pub id: Uuid,
    pub title: String,
    pub description_preview: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub location_id: Uuid,
    pub location_name: String,
    pub status: String,
    pub priority: String,
    pub visibility: String,
    pub sla_due_at: DateTime<Utc>,
    pub sla: SlaSummary,
    pub thumb_attachment_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedPublicReports {
    pub items: Vec<PublicReportItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct AttachmentDto {
    pub id: Uuid,
    pub kind: String,
    pub mime_type: String,
    pub width: i32,
    pub height: i32,
    pub stored_size: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageDto {
    pub id: Uuid,
    pub sender_role: String,
    pub sender_label: String,
    pub body: String,
    pub is_info_request: bool,
    pub created_at: DateTime<Utc>,
    pub attachments: Vec<AttachmentDto>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct StatusHistoryDto {
    pub id: Uuid,
    pub previous_status: Option<String>,
    pub new_status: String,
    pub actor_role: String,
    pub public_note: Option<String>,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResolutionDto {
    pub id: Uuid,
    pub note: Option<String>,
    pub no_photo_reason: Option<String>,
    pub confirmation_status: String,
    pub confirmation_deadline: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub attachments: Vec<AttachmentDto>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct ObjectionDto {
    pub id: Uuid,
    pub objection_type: String,
    pub reason: String,
    pub status: String,
    pub resolution_note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct ChangeHistoryDto {
    pub id: Uuid,
    pub field_name: String,
    pub before_value: Option<serde_json::Value>,
    pub after_value: Option<serde_json::Value>,
    pub actor_role: String,
    pub change_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReportPermissions {
    pub can_edit: bool,
    pub can_delete: bool,
    pub can_reply: bool,
    pub can_confirm_resolution: bool,
    pub can_object_resolution: bool,
    pub can_object_rejection: bool,
    pub can_manage: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReportDetailResponse {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub category_is_sensitive: bool,
    pub location_id: Uuid,
    pub location_name: String,
    pub visibility: String,
    pub status: String,
    pub priority: String,
    pub sla_due_at: DateTime<Utc>,
    pub sla: SlaSummary,
    pub is_duplicate: bool,
    pub primary_report_id: Option<Uuid>,
    pub is_deleted_by_student: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub status_changed_at: DateTime<Utc>,
    // Sensitive/private fields omitted (None) when viewed by non-owner student on public feed:
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reporter_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reporter_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reporter_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
    pub is_owner: bool,
    pub attachments: Vec<AttachmentDto>,
    pub status_history: Vec<StatusHistoryDto>,
    pub messages: Vec<MessageDto>,
    pub resolutions: Vec<ResolutionDto>,
    pub objections: Vec<ObjectionDto>,
    pub change_history: Vec<ChangeHistoryDto>,
    pub permissions: ReportPermissions,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreatedReportResponse {
    pub id: Uuid,
    pub message: String,
    pub visibility: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateObjectionRequest {
    pub objection_type: String,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct AttachmentVariantQuery {
    pub variant: Option<String>,
}

#[derive(Debug, FromRow)]
struct PublicListRow {
    id: Uuid,
    title: String,
    description: String,
    category_id: Uuid,
    category_name: String,
    location_id: Uuid,
    location_name: String,
    status: String,
    priority: String,
    visibility: String,
    sla_due_at: DateTime<Utc>,
    status_changed_at: DateTime<Utc>,
    thumb_attachment_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct DetailRow {
    id: Uuid,
    reporter_id: Uuid,
    reporter_name: String,
    reporter_username: String,
    category_id: Uuid,
    category_name: String,
    category_is_sensitive: bool,
    location_id: Uuid,
    location_name: String,
    title: String,
    description: String,
    visibility: String,
    status: String,
    priority: String,
    sla_due_at: DateTime<Utc>,
    status_changed_at: DateTime<Utc>,
    rejection_reason: Option<String>,
    primary_report_id: Option<Uuid>,
    is_read_by_admin: bool,
    deleted_by_student_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct MessageRow {
    id: Uuid,
    sender_role: String,
    sender_name: String,
    body: String,
    is_info_request: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct StatusRow {
    id: Uuid,
    previous_status: Option<String>,
    new_status: String,
    actor_role: String,
    public_note: Option<String>,
    internal_reason: Option<String>,
    is_public: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct ResolutionRow {
    id: Uuid,
    note: Option<String>,
    no_photo_reason: Option<String>,
    confirmation_status: String,
    confirmation_deadline: DateTime<Utc>,
    confirmed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/feed",
    responses((status = 200, description = "Feed laporan publik (anonim)", body = PaginatedPublicReports)),
    tag = "Reports"
)]
pub async fn public_feed(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(q): Query<ReportListFilter>,
) -> ApiResult<Json<PaginatedPublicReports>> {
    list_reports_scoped(&state, None, &q).await
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/mine",
    responses((status = 200, description = "Daftar laporan milik pengguna", body = PaginatedPublicReports)),
    tag = "Reports"
)]
pub async fn my_reports(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ReportListFilter>,
) -> ApiResult<Json<PaginatedPublicReports>> {
    list_reports_scoped(&state, Some(user.id), &q).await
}

async fn list_reports_scoped(
    state: &AppState,
    owner_filter: Option<Uuid>,
    q: &ReportListFilter,
) -> ApiResult<Json<PaginatedPublicReports>> {
    let settings = load_settings(&state.pool).await?;
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(12).clamp(1, 50);
    let offset = (page - 1) * per_page;

    let mut count_qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        r#"
        SELECT COUNT(*)::bigint
        FROM reports r
        JOIN categories c ON c.id = r.category_id
        WHERE r.deleted_by_student_at IS NULL
        "#,
    );
    apply_student_scope(&mut count_qb, owner_filter, q);
    let total: i64 = count_qb.build_query_scalar().fetch_one(&state.pool).await?;

    let mut qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        r#"
        SELECT r.id, r.title, r.description, r.category_id, c.name AS category_name,
               r.location_id, l.name AS location_name, r.status, r.priority, r.visibility,
               r.sla_due_at, r.status_changed_at,
               (SELECT a.id FROM report_attachments a WHERE a.report_id = r.id AND a.kind = 'report' ORDER BY a.created_at ASC LIMIT 1) AS thumb_attachment_id,
               r.created_at, r.updated_at
        FROM reports r
        JOIN categories c ON c.id = r.category_id
        JOIN locations l ON l.id = r.location_id
        WHERE r.deleted_by_student_at IS NULL
        "#,
    );
    apply_student_scope(&mut qb, owner_filter, q);

    match q.sort.as_deref() {
        Some("oldest") => {
            qb.push(" ORDER BY r.created_at ASC");
        }
        Some("priority_sla") => {
            qb.push(
                " ORDER BY CASE r.priority WHEN 'darurat' THEN 0 WHEN 'tinggi' THEN 1 WHEN 'sedang' THEN 2 ELSE 3 END, r.sla_due_at ASC",
            );
        }
        Some("sla_asc") => {
            qb.push(" ORDER BY r.sla_due_at ASC");
        }
        _ => {
            qb.push(" ORDER BY r.created_at DESC");
        }
    }
    qb.push(" LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind(offset);

    let rows: Vec<PublicListRow> = qb.build_query_as().fetch_all(&state.pool).await?;
    let now = Utc::now();
    let items = rows
        .into_iter()
        .map(|r| {
            let st = ReportStatus::from_str(&r.status).unwrap_or(ReportStatus::Menunggu);
            let pr = Priority::from_str(&r.priority).unwrap_or(Priority::Sedang);
            PublicReportItem {
                id: r.id,
                title: r.title,
                description_preview: r.description.chars().take(160).collect(),
                category_id: r.category_id,
                category_name: r.category_name,
                location_id: r.location_id,
                location_name: r.location_name,
                status: r.status,
                priority: r.priority,
                visibility: r.visibility,
                sla_due_at: r.sla_due_at,
                sla: evaluate_sla(
                    st,
                    pr,
                    r.created_at,
                    r.sla_due_at,
                    r.status_changed_at,
                    now,
                    &settings.sla_hours,
                ),
                thumb_attachment_id: r.thumb_attachment_id,
                created_at: r.created_at,
                updated_at: r.updated_at,
            }
        })
        .collect();

    Ok(Json(PaginatedPublicReports {
        items,
        total,
        page,
        per_page,
        total_pages: ((total + per_page - 1) / per_page).max(1),
    }))
}

fn apply_student_scope<'a>(
    qb: &mut QueryBuilder<'a, sqlx::Postgres>,
    owner_filter: Option<Uuid>,
    q: &'a ReportListFilter,
) {
    if let Some(uid) = owner_filter {
        qb.push(" AND r.reporter_id = ").push_bind(uid);
    } else {
        // Strict public feed guard: never expose private or sensitive reports (PRD 11, 14).
        qb.push(" AND r.visibility = 'public' AND c.is_sensitive = FALSE");
    }

    if let Some(search) = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{}%", search.to_lowercase());
        qb.push(" AND (LOWER(r.title) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(r.description) LIKE ")
            .push_bind(like)
            .push(")");
    }
    if let Some(status) = q.status.as_deref().filter(|s| !s.is_empty()) {
        if ReportStatus::from_str(status).is_ok() {
            qb.push(" AND r.status = ").push_bind(status);
        }
    }
    if let Some(cid) = q.category_id {
        qb.push(" AND r.category_id = ").push_bind(cid);
    }
    if let Some(lid) = q.location_id {
        qb.push(" AND r.location_id = ").push_bind(lid);
    }
    if let Some(prio) = q.priority.as_deref().filter(|s| !s.is_empty()) {
        if Priority::from_str(prio).is_ok() {
            qb.push(" AND r.priority = ").push_bind(prio);
        }
    }
    if let Some(df) = q.date_from.as_deref().filter(|s| !s.is_empty()) {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(df, "%Y-%m-%d") {
            qb.push(" AND r.created_at >= ")
                .push_bind(d.and_hms_opt(0, 0, 0).unwrap().and_utc());
        }
    }
    if let Some(dt_str) = q.date_to.as_deref().filter(|s| !s.is_empty()) {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(dt_str, "%Y-%m-%d") {
            qb.push(" AND r.created_at <= ")
                .push_bind(d.and_hms_opt(23, 59, 59).unwrap().and_utc());
        }
    }
    if q.overdue == Some(true) {
        qb.push(" AND r.status NOT IN ('selesai', 'ditolak') AND r.sla_due_at < NOW()");
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/reports",
    responses((status = 201, description = "Laporan berhasil dibuat", body = CreatedReportResponse)),
    tag = "Reports"
)]
pub async fn create_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<CreatedReportResponse>)> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let settings = load_settings(&state.pool).await?;

    let mut title = String::new();
    let mut description = String::new();
    let mut category_id_raw = String::new();
    let mut location_id_raw = String::new();
    let mut visibility_raw = "public".to_string();
    let mut files: Vec<Vec<u8>> = Vec::new();

    while let Some(field) = multipart.next_field().await.map_err(|_| {
        ApiError::bad_request(
            "INVALID_MULTIPART",
            "Format pengiriman formulir tidak valid.",
        )
    })? {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "title" => title = field.text().await.unwrap_or_default(),
            "description" => description = field.text().await.unwrap_or_default(),
            "category_id" => category_id_raw = field.text().await.unwrap_or_default(),
            "location_id" => location_id_raw = field.text().await.unwrap_or_default(),
            "visibility" => visibility_raw = field.text().await.unwrap_or_default(),
            "photos" | "images" => {
                if files.len() >= settings.upload_max_photos {
                    return Err(ApiError::unprocessable(
                        "TOO_MANY_FILES",
                        format!("Maksimal {} foto per laporan.", settings.upload_max_photos),
                    ));
                }
                let data = field.bytes().await.map_err(|_| {
                    ApiError::bad_request("READ_FILE_FAILED", "Gagal membaca file lampiran.")
                })?;
                if !data.is_empty() {
                    files.push(data.to_vec());
                }
            }
            _ => {}
        }
    }

    let (title, description) = validate_report_fields(&title, &description)?;
    let category_id = Uuid::parse_str(category_id_raw.trim()).map_err(|_| {
        ApiError::unprocessable("INVALID_CATEGORY", "Pilih kategori laporan yang valid.")
    })?;
    let location_id = Uuid::parse_str(location_id_raw.trim()).map_err(|_| {
        ApiError::unprocessable("INVALID_LOCATION", "Pilih lokasi laporan yang valid.")
    })?;
    let req_vis = Visibility::from_str(visibility_raw.trim()).map_err(|_| {
        ApiError::unprocessable(
            "INVALID_VISIBILITY",
            "Pilih visibilitas Publik atau Private.",
        )
    })?;

    let cat: Option<(bool, bool)> =
        sqlx::query_as("SELECT is_active, is_sensitive FROM categories WHERE id = $1")
            .bind(category_id)
            .fetch_optional(&state.pool)
            .await?;
    let Some((cat_active, cat_sensitive)) = cat else {
        return Err(ApiError::unprocessable(
            "INVALID_CATEGORY",
            "Kategori tidak ditemukan.",
        ));
    };
    if !cat_active {
        return Err(ApiError::unprocessable(
            "CATEGORY_INACTIVE",
            "Kategori ini sedang tidak aktif.",
        ));
    }

    let loc_active: Option<bool> =
        sqlx::query_scalar("SELECT is_active FROM locations WHERE id = $1")
            .bind(location_id)
            .fetch_optional(&state.pool)
            .await?;
    if loc_active != Some(true) {
        return Err(ApiError::unprocessable(
            "INVALID_LOCATION",
            "Lokasi tidak ditemukan atau tidak aktif.",
        ));
    }

    let effective_vis = resolve_visibility(req_vis, cat_sensitive);

    let mut stored = Vec::with_capacity(files.len());
    for raw in files {
        match process_and_store_image(
            raw,
            settings.upload_max_file_mb,
            &state.config.storage_dir,
            &state.image_semaphore,
        )
        .await
        {
            Ok(img) => stored.push(img),
            Err(err) => {
                cleanup_stored(&state.config.storage_dir, &stored).await;
                return Err(err);
            }
        }
    }

    let now = Utc::now();
    let sla_due_at = calculate_due_at(now, Priority::Sedang, &settings.sla_hours);

    let mut tx = state.pool.begin().await?;
    let report_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO reports
            (reporter_id, category_id, location_id, title, description, visibility, status, priority, sla_due_at, status_changed_at)
        VALUES ($1, $2, $3, $4, $5, $6, 'menunggu', 'sedang', $7, $8)
        RETURNING id
        "#,
    )
    .bind(user.id)
    .bind(category_id)
    .bind(location_id)
    .bind(&title)
    .bind(&description)
    .bind(effective_vis.as_str())
    .bind(sla_due_at)
    .bind(now)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        let dir = state.config.storage_dir.clone();
        let copy = stored.clone();
        tokio::spawn(async move { cleanup_stored(&dir, &copy).await });
        ApiError::from(e)
    })?;

    for img in &stored {
        sqlx::query(
            r#"
            INSERT INTO report_attachments
                (report_id, uploaded_by, kind, storage_key, thumb_key, mime_type, original_size, stored_size, width, height)
            VALUES ($1, $2, 'report', $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(report_id)
        .bind(user.id)
        .bind(&img.storage_key)
        .bind(&img.thumb_key)
        .bind(&img.mime_type)
        .bind(img.original_size)
        .bind(img.stored_size)
        .bind(img.width)
        .bind(img.height)
        .execute(&mut *tx)
        .await?;
    }

    log_status_history(
        &mut *tx,
        report_id,
        None,
        "menunggu",
        Some(user.id),
        user.role.as_str(),
        Some("Laporan baru dikirim."),
        None,
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        report_id,
        "report",
        None,
        Some(json!({"title": title, "visibility": effective_vis.as_str(), "priority": "sedang"})),
        Some(user.id),
        user.role.as_str(),
        "created",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.created",
            target_type: "report",
            target_id: Some(&report_id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"sensitive": cat_sensitive, "visibility": effective_vis.as_str(), "photos": stored.len()}),
        },
    )
    .await?;

    if settings.notifications_enabled {
        notify_user(
            &mut *tx,
            user.id,
            "report_created",
            "Laporan Berhasil Dikirim",
            "Laporan Anda sudah tercatat dengan status Menunggu dan akan ditinjau admin.",
            Some(&format!("/app/laporan/{report_id}")),
            Some(report_id),
        )
        .await?;
        let staff_body = if effective_vis == Visibility::Private {
            "Ada laporan Private baru yang masuk dan memerlukan peninjauan."
        } else {
            "Ada laporan baru yang masuk dan memerlukan peninjauan."
        };
        notify_all_staff(
            &mut *tx,
            "report_new_staff",
            "Laporan Baru Masuk",
            staff_body,
            &format!("/app/laporan/{report_id}"),
            report_id,
        )
        .await?;
    }

    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(CreatedReportResponse {
            id: report_id,
            message: if cat_sensitive && req_vis == Visibility::Public {
                "Laporan berhasil dikirim dan otomatis diatur ke Private karena termasuk kategori sensitif.".to_string()
            } else {
                "Laporan berhasil dikirim.".to_string()
            },
            visibility: effective_vis.as_str().to_string(),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/{id}",
    params(("id" = Uuid, Path, description = "ID laporan")),
    responses(
        (status = 200, description = "Detail laporan sesuai hak akses", body = ReportDetailResponse),
        (status = 404, description = "Tidak ditemukan atau tidak diizinkan")
    ),
    tag = "Reports"
)]
pub async fn get_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ReportDetailResponse>> {
    let settings = load_settings(&state.pool).await?;
    let row: Option<DetailRow> = sqlx::query_as(
        r#"
        SELECT r.id, r.reporter_id, u.name AS reporter_name, u.username AS reporter_username,
               r.category_id, c.name AS category_name, c.is_sensitive AS category_is_sensitive,
               r.location_id, l.name AS location_name,
               r.title, r.description, r.visibility, r.status, r.priority,
               r.sla_due_at, r.status_changed_at, r.rejection_reason,
               r.primary_report_id, r.is_read_by_admin, r.deleted_by_student_at,
               r.created_at, r.updated_at
        FROM reports r
        JOIN users u ON u.id = r.reporter_id
        JOIN categories c ON c.id = r.category_id
        JOIN locations l ON l.id = r.location_id
        WHERE r.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(r) = row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };

    let is_deleted = r.deleted_by_student_at.is_some();
    if !can_view_report(
        user.id,
        user.role,
        r.reporter_id,
        &r.visibility,
        r.category_is_sensitive,
        is_deleted,
    ) {
        // Return 404 so private/sensitive report IDs cannot be enumerated (PRD 11, 26).
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    }

    let is_owner = user.id == r.reporter_id;
    let is_staff = user.role.is_staff();
    let can_see_private = is_owner || is_staff;
    let ip = client_ip(&headers, state.config.trust_proxy);

    if is_staff {
        if !r.is_read_by_admin {
            let _ = sqlx::query("UPDATE reports SET is_read_by_admin = TRUE WHERE id = $1")
                .bind(id)
                .execute(&state.pool)
                .await;
        }
        if r.category_is_sensitive {
            let _ = log_audit(
                &state.pool,
                AuditEntry {
                    actor_id: Some(user.id),
                    actor_username: Some(&user.username),
                    actor_role: Some(user.role.as_str()),
                    action: "report.sensitive_viewed",
                    target_type: "report",
                    target_id: Some(&id.to_string()),
                    result: "success",
                    ip_address: Some(&ip),
                    metadata: json!({}),
                },
            )
            .await;
        }
    }

    let all_attachments: Vec<AttachmentDto> = sqlx::query_as(
        r#"
        SELECT id, kind, mime_type, width, height, stored_size, created_at
        FROM report_attachments
        WHERE report_id = $1 AND ($2 = TRUE OR kind = 'report')
        ORDER BY created_at ASC
        "#,
    )
    .bind(id)
    .bind(can_see_private)
    .fetch_all(&state.pool)
    .await?;

    let public_attachments = all_attachments
        .iter()
        .filter(|a| a.kind == "report")
        .map(|a| AttachmentDto {
            id: a.id,
            kind: a.kind.clone(),
            mime_type: a.mime_type.clone(),
            width: a.width,
            height: a.height,
            stored_size: a.stored_size,
            created_at: a.created_at,
        })
        .collect();

    let status_rows: Vec<StatusRow> = sqlx::query_as(
        r#"
        SELECT id, previous_status, new_status, actor_role, public_note, internal_reason, is_public, created_at
        FROM report_status_history
        WHERE report_id = $1 AND ($2 = TRUE OR is_public = TRUE)
        ORDER BY created_at ASC
        "#,
    )
    .bind(id)
    .bind(can_see_private)
    .fetch_all(&state.pool)
    .await?;

    let status_history = status_rows
        .into_iter()
        .map(|s| StatusHistoryDto {
            id: s.id,
            previous_status: s.previous_status,
            new_status: s.new_status,
            actor_role: s.actor_role,
            public_note: s.public_note,
            reason: if can_see_private && (is_staff || s.is_public) {
                s.internal_reason
            } else {
                None
            },
            created_at: s.created_at,
        })
        .collect();

    let mut messages = Vec::new();
    let mut resolutions = Vec::new();
    let mut objections: Vec<ObjectionDto> = Vec::new();
    let mut change_history = Vec::new();
    let mut staff_msg_count = 0i64;
    let mut has_open_objection = false;
    let mut has_open_rejection_objection = false;
    let mut can_confirm_res = false;
    let mut can_obj_res = false;

    let now = Utc::now();
    let status_enum = ReportStatus::from_str(&r.status).unwrap_or(ReportStatus::Menunggu);
    let prio_enum = Priority::from_str(&r.priority).unwrap_or(Priority::Sedang);

    if can_see_private {
        let msg_rows: Vec<MessageRow> = sqlx::query_as(
            r#"
            SELECT m.id, m.sender_role, u.name AS sender_name, m.body, m.is_info_request, m.created_at
            FROM report_messages m
            JOIN users u ON u.id = m.sender_id
            WHERE m.report_id = $1
            ORDER BY m.created_at ASC
            "#,
        )
        .bind(id)
        .fetch_all(&state.pool)
        .await?;

        let msg_att_links: Vec<(Uuid, Uuid)> = sqlx::query_as(
            r#"
            SELECT rma.message_id, rma.attachment_id
            FROM report_message_attachments rma
            JOIN report_messages rm ON rm.id = rma.message_id
            WHERE rm.report_id = $1
            "#,
        )
        .bind(id)
        .fetch_all(&state.pool)
        .await?;

        for m in msg_rows {
            if m.sender_role == "admin" || m.sender_role == "superadmin" {
                staff_msg_count += 1;
            }
            let atts = msg_att_links
                .iter()
                .filter(|(mid, _)| *mid == m.id)
                .filter_map(|(_, aid)| {
                    all_attachments
                        .iter()
                        .find(|a| a.id == *aid)
                        .map(|a| AttachmentDto {
                            id: a.id,
                            kind: a.kind.clone(),
                            mime_type: a.mime_type.clone(),
                            width: a.width,
                            height: a.height,
                            stored_size: a.stored_size,
                            created_at: a.created_at,
                        })
                })
                .collect();
            let sender_label = if m.sender_role == "student" {
                format!("{} (Pelapor)", m.sender_name)
            } else {
                format!("{} (Admin)", m.sender_name)
            };
            messages.push(MessageDto {
                id: m.id,
                sender_role: m.sender_role,
                sender_label,
                body: m.body,
                is_info_request: m.is_info_request,
                created_at: m.created_at,
                attachments: atts,
            });
        }

        let res_rows: Vec<ResolutionRow> = sqlx::query_as(
            r#"
            SELECT id, note, no_photo_reason, confirmation_status, confirmation_deadline, confirmed_at, created_at
            FROM report_resolutions
            WHERE report_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(id)
        .fetch_all(&state.pool)
        .await?;

        let res_att_links: Vec<(Uuid, Uuid)> = sqlx::query_as(
            r#"
            SELECT rra.resolution_id, rra.attachment_id
            FROM report_resolution_attachments rra
            JOIN report_resolutions rr ON rr.id = rra.resolution_id
            WHERE rr.report_id = $1
            "#,
        )
        .bind(id)
        .fetch_all(&state.pool)
        .await?;

        if let Some(latest) = res_rows.first() {
            if is_owner
                && can_student_confirm_resolution(
                    status_enum,
                    &latest.confirmation_status,
                    latest.confirmation_deadline,
                    now,
                )
            {
                can_confirm_res = true;
                can_obj_res = true;
            }
        }

        for rr in res_rows {
            let atts = res_att_links
                .iter()
                .filter(|(rid, _)| *rid == rr.id)
                .filter_map(|(_, aid)| {
                    all_attachments
                        .iter()
                        .find(|a| a.id == *aid)
                        .map(|a| AttachmentDto {
                            id: a.id,
                            kind: a.kind.clone(),
                            mime_type: a.mime_type.clone(),
                            width: a.width,
                            height: a.height,
                            stored_size: a.stored_size,
                            created_at: a.created_at,
                        })
                })
                .collect();
            resolutions.push(ResolutionDto {
                id: rr.id,
                note: rr.note,
                no_photo_reason: rr.no_photo_reason,
                confirmation_status: rr.confirmation_status,
                confirmation_deadline: rr.confirmation_deadline,
                confirmed_at: rr.confirmed_at,
                created_at: rr.created_at,
                attachments: atts,
            });
        }

        objections = sqlx::query_as(
            r#"
            SELECT id, objection_type, reason, status, resolution_note, created_at
            FROM report_objections
            WHERE report_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(id)
        .fetch_all(&state.pool)
        .await?;

        has_open_objection = objections.iter().any(|o| o.status == "open");
        has_open_rejection_objection = objections
            .iter()
            .any(|o| o.status == "open" && o.objection_type == "rejection");

        change_history = sqlx::query_as(
            r#"
            SELECT id, field_name, before_value, after_value, actor_role, change_type, created_at
            FROM report_change_history
            WHERE report_id = $1 AND ($2 = TRUE OR is_visible_to_student = TRUE)
            ORDER BY created_at DESC
            "#,
        )
        .bind(id)
        .bind(is_staff)
        .fetch_all(&state.pool)
        .await?;
    }

    let permissions = ReportPermissions {
        can_edit: is_owner
            && can_student_edit(
                status_enum,
                r.created_at,
                now,
                settings.edit_window_hours,
                is_deleted,
                has_open_objection,
            ),
        can_delete: is_owner && can_student_soft_delete(status_enum, is_deleted),
        can_reply: can_see_private && can_send_message(user.role, staff_msg_count, is_deleted),
        can_confirm_resolution: can_confirm_res,
        can_object_resolution: can_obj_res,
        can_object_rejection: is_owner
            && can_student_object_rejection(status_enum, is_deleted, has_open_rejection_objection),
        can_manage: is_staff,
    };

    Ok(Json(ReportDetailResponse {
        id: r.id,
        title: r.title,
        description: r.description,
        category_id: r.category_id,
        category_name: r.category_name,
        category_is_sensitive: r.category_is_sensitive,
        location_id: r.location_id,
        location_name: r.location_name,
        visibility: r.visibility,
        status: r.status,
        priority: r.priority,
        sla_due_at: r.sla_due_at,
        sla: evaluate_sla(
            status_enum,
            prio_enum,
            r.created_at,
            r.sla_due_at,
            r.status_changed_at,
            now,
            &settings.sla_hours,
        ),
        is_duplicate: r.primary_report_id.is_some(),
        primary_report_id: r.primary_report_id,
        is_deleted_by_student: is_deleted,
        created_at: r.created_at,
        updated_at: r.updated_at,
        status_changed_at: r.status_changed_at,
        reporter_id: if can_see_private {
            Some(r.reporter_id)
        } else {
            None
        },
        reporter_name: if can_see_private {
            Some(r.reporter_name)
        } else {
            None
        },
        reporter_username: if can_see_private {
            Some(r.reporter_username)
        } else {
            None
        },
        rejection_reason: if can_see_private {
            r.rejection_reason
        } else {
            None
        },
        is_owner,
        attachments: public_attachments,
        status_history,
        messages,
        resolutions,
        objections,
        change_history,
        permissions,
    }))
}

#[utoipa::path(
    put,
    path = "/api/v1/reports/{id}",
    params(("id" = Uuid, Path, description = "ID laporan")),
    responses((status = 200, description = "Laporan diperbarui", body = MessageResponse)),
    tag = "Reports"
)]
pub async fn update_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> ApiResult<Json<MessageResponse>> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let settings = load_settings(&state.pool).await?;

    let mut title = String::new();
    let mut description = String::new();
    let mut category_id_raw = String::new();
    let mut location_id_raw = String::new();
    let mut visibility_raw = "public".to_string();
    let mut delete_ids: Vec<Uuid> = Vec::new();
    let mut new_files: Vec<Vec<u8>> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::bad_request("INVALID_MULTIPART", "Format formulir tidak valid."))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "title" => title = field.text().await.unwrap_or_default(),
            "description" => description = field.text().await.unwrap_or_default(),
            "category_id" => category_id_raw = field.text().await.unwrap_or_default(),
            "location_id" => location_id_raw = field.text().await.unwrap_or_default(),
            "visibility" => visibility_raw = field.text().await.unwrap_or_default(),
            "delete_attachment_ids" => {
                let text = field.text().await.unwrap_or_default();
                for part in text.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    if let Ok(uid) = Uuid::parse_str(part) {
                        delete_ids.push(uid);
                    }
                }
            }
            "photos" | "images" => {
                let data = field.bytes().await.map_err(|_| {
                    ApiError::bad_request("READ_FILE_FAILED", "Gagal membaca file.")
                })?;
                if !data.is_empty() {
                    new_files.push(data.to_vec());
                }
            }
            _ => {}
        }
    }

    let (title, description) = validate_report_fields(&title, &description)?;
    let category_id = Uuid::parse_str(category_id_raw.trim())
        .map_err(|_| ApiError::unprocessable("INVALID_CATEGORY", "Kategori tidak valid."))?;
    let location_id = Uuid::parse_str(location_id_raw.trim())
        .map_err(|_| ApiError::unprocessable("INVALID_LOCATION", "Lokasi tidak valid."))?;
    let req_vis = Visibility::from_str(visibility_raw.trim())
        .map_err(|_| ApiError::unprocessable("INVALID_VISIBILITY", "Visibilitas tidak valid."))?;

    #[derive(FromRow)]
    struct EditCheckRow {
        reporter_id: Uuid,
        status: String,
        created_at: DateTime<Utc>,
        deleted_by_student_at: Option<DateTime<Utc>>,
    }
    let existing_check: Option<EditCheckRow> = sqlx::query_as(
        "SELECT reporter_id, status, created_at, deleted_by_student_at FROM reports WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;
    let Some(check) = existing_check else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    let (reporter_id, status_str, created_at, deleted_at) = (
        check.reporter_id,
        check.status,
        check.created_at,
        check.deleted_by_student_at,
    );
    if reporter_id != user.id {
        return Err(ApiError::forbidden(
            "FORBIDDEN",
            "Anda hanya dapat mengedit laporan milik Anda sendiri.",
        ));
    }
    let open_obj: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM report_objections WHERE report_id = $1 AND status = 'open'",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;
    let st = ReportStatus::from_str(&status_str).unwrap_or(ReportStatus::Menunggu);
    if !can_student_edit(
        st,
        created_at,
        Utc::now(),
        settings.edit_window_hours,
        deleted_at.is_some(),
        open_obj > 0,
    ) {
        return Err(ApiError::forbidden(
            "EDIT_NOT_ALLOWED",
            "Laporan hanya dapat diedit dalam 24 jam sejak dibuat dan selama status masih Menunggu.",
        ));
    }

    let cat: Option<(bool, bool)> =
        sqlx::query_as("SELECT is_active, is_sensitive FROM categories WHERE id = $1")
            .bind(category_id)
            .fetch_optional(&state.pool)
            .await?;
    let Some((cat_active, cat_sensitive)) = cat else {
        return Err(ApiError::unprocessable(
            "INVALID_CATEGORY",
            "Kategori tidak ditemukan.",
        ));
    };
    if !cat_active {
        return Err(ApiError::unprocessable(
            "CATEGORY_INACTIVE",
            "Kategori sedang tidak aktif.",
        ));
    }
    let loc_active: Option<bool> =
        sqlx::query_scalar("SELECT is_active FROM locations WHERE id = $1")
            .bind(location_id)
            .fetch_optional(&state.pool)
            .await?;
    if loc_active != Some(true) {
        return Err(ApiError::unprocessable(
            "INVALID_LOCATION",
            "Lokasi tidak aktif.",
        ));
    }

    let current_att_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM report_attachments WHERE report_id = $1 AND kind = 'report'",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let valid_deletes: Vec<Uuid> = delete_ids
        .into_iter()
        .filter(|did| current_att_ids.contains(did))
        .collect();
    let remaining_count = current_att_ids.len().saturating_sub(valid_deletes.len());
    if remaining_count + new_files.len() > settings.upload_max_photos {
        return Err(ApiError::unprocessable(
            "TOO_MANY_FILES",
            format!("Maksimal {} foto per laporan.", settings.upload_max_photos),
        ));
    }

    let mut stored = Vec::with_capacity(new_files.len());
    for raw in new_files {
        match process_and_store_image(
            raw,
            settings.upload_max_file_mb,
            &state.config.storage_dir,
            &state.image_semaphore,
        )
        .await
        {
            Ok(img) => stored.push(img),
            Err(err) => {
                cleanup_stored(&state.config.storage_dir, &stored).await;
                return Err(err);
            }
        }
    }

    let effective_vis = resolve_visibility(req_vis, cat_sensitive);
    let mut tx = state.pool.begin().await?;
    #[derive(FromRow)]
    struct PrevReportRow {
        title: String,
        description: String,
        category_id: Uuid,
        location_id: Uuid,
        visibility: String,
        status: String,
        created_at: DateTime<Utc>,
        deleted_by_student_at: Option<DateTime<Utc>>,
    }
    let prev_row: PrevReportRow = sqlx::query_as(
        "SELECT title, description, category_id, location_id, visibility, status, created_at, deleted_by_student_at FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let prev = (
        prev_row.title,
        prev_row.description,
        prev_row.category_id,
        prev_row.location_id,
        prev_row.visibility,
        prev_row.status,
        prev_row.created_at,
        prev_row.deleted_by_student_at,
    );

    let prev_st = ReportStatus::from_str(&prev.5).unwrap_or(ReportStatus::Menunggu);
    if !can_student_edit(
        prev_st,
        prev.6,
        Utc::now(),
        settings.edit_window_hours,
        prev.7.is_some(),
        open_obj > 0,
    ) {
        cleanup_stored(&state.config.storage_dir, &stored).await;
        return Err(ApiError::forbidden(
            "EDIT_NOT_ALLOWED",
            "Batas waktu atau status tidak lagi mengizinkan pengeditan.",
        ));
    }

    sqlx::query(
        r#"
        UPDATE reports
        SET title = $1, description = $2, category_id = $3, location_id = $4, visibility = $5, updated_at = NOW()
        WHERE id = $6
        "#,
    )
    .bind(&title)
    .bind(&description)
    .bind(category_id)
    .bind(location_id)
    .bind(effective_vis.as_str())
    .bind(id)
    .execute(&mut *tx)
    .await?;

    // Record per-field change history (PRD 6.4, 18.2).
    if prev.0 != title {
        log_change(
            &mut *tx,
            id,
            "title",
            Some(json!(prev.0)),
            Some(json!(title)),
            Some(user.id),
            user.role.as_str(),
            "edit",
            true,
        )
        .await?;
    }
    if prev.1 != description {
        log_change(
            &mut *tx,
            id,
            "description",
            Some(json!(prev.1)),
            Some(json!(description)),
            Some(user.id),
            user.role.as_str(),
            "edit",
            true,
        )
        .await?;
    }
    if prev.2 != category_id {
        log_change(
            &mut *tx,
            id,
            "category_id",
            Some(json!(prev.2)),
            Some(json!(category_id)),
            Some(user.id),
            user.role.as_str(),
            "edit",
            true,
        )
        .await?;
    }
    if prev.3 != location_id {
        log_change(
            &mut *tx,
            id,
            "location_id",
            Some(json!(prev.3)),
            Some(json!(location_id)),
            Some(user.id),
            user.role.as_str(),
            "edit",
            true,
        )
        .await?;
    }
    if prev.4 != effective_vis.as_str() {
        log_change(
            &mut *tx,
            id,
            "visibility",
            Some(json!(prev.4)),
            Some(json!(effective_vis.as_str())),
            Some(user.id),
            user.role.as_str(),
            "edit",
            true,
        )
        .await?;
    }

    let mut files_to_remove: Vec<(String, String)> = Vec::new();
    for did in &valid_deletes {
        if let Some(keys) = sqlx::query_as::<_, (String, String)>(
            "DELETE FROM report_attachments WHERE id = $1 AND report_id = $2 AND kind = 'report' RETURNING storage_key, thumb_key",
        )
        .bind(did)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        {
            files_to_remove.push(keys);
        }
    }

    for img in &stored {
        sqlx::query(
            r#"
            INSERT INTO report_attachments
                (report_id, uploaded_by, kind, storage_key, thumb_key, mime_type, original_size, stored_size, width, height)
            VALUES ($1, $2, 'report', $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(id)
        .bind(user.id)
        .bind(&img.storage_key)
        .bind(&img.thumb_key)
        .bind(&img.mime_type)
        .bind(img.original_size)
        .bind(img.stored_size)
        .bind(img.width)
        .bind(img.height)
        .execute(&mut *tx)
        .await?;
    }

    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.edited",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"deleted_photos": valid_deletes.len(), "added_photos": stored.len()}),
        },
    )
    .await?;

    tx.commit().await?;

    for (sk, tk) in files_to_remove {
        let _ = tokio::fs::remove_file(state.config.storage_dir.join(sk)).await;
        let _ = tokio::fs::remove_file(state.config.storage_dir.join(tk)).await;
    }

    Ok(Json(MessageResponse {
        message: "Laporan berhasil diperbarui.".to_string(),
    }))
}

#[utoipa::path(
    delete,
    path = "/api/v1/reports/{id}",
    params(("id" = Uuid, Path, description = "ID laporan")),
    responses((status = 200, description = "Laporan dihapus (soft delete)", body = MessageResponse)),
    tag = "Reports"
)]
pub async fn soft_delete_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let mut tx = state.pool.begin().await?;
    let row: Option<(Uuid, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT reporter_id, status, deleted_by_student_at FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((reporter_id, status_str, deleted_at)) = row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    if reporter_id != user.id {
        return Err(ApiError::forbidden(
            "FORBIDDEN",
            "Hanya pelapor yang dapat menghapus laporannya sendiri.",
        ));
    }
    let st = ReportStatus::from_str(&status_str).unwrap_or(ReportStatus::Menunggu);
    if !can_student_soft_delete(st, deleted_at.is_some()) {
        return Err(ApiError::unprocessable(
            "DELETE_NOT_ALLOWED",
            "Laporan hanya dapat dihapus setelah berstatus Selesai atau Ditolak.",
        ));
    }

    let now = Utc::now();
    sqlx::query("UPDATE reports SET deleted_by_student_at = $1, updated_at = $1 WHERE id = $2")
        .bind(now)
        .bind(id)
        .execute(&mut *tx)
        .await?;

    log_change(
        &mut *tx,
        id,
        "deleted_by_student_at",
        None,
        Some(json!(now.to_rfc3339())),
        Some(user.id),
        user.role.as_str(),
        "soft_delete",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.soft_deleted",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"status": status_str}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Laporan dihapus dari daftar Anda. Riwayat tetap tersimpan di sistem sekolah."
            .to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports/{id}/messages",
    params(("id" = Uuid, Path, description = "ID laporan")),
    responses((status = 201, description = "Pesan terkirim", body = MessageResponse)),
    tag = "Reports"
)]
pub async fn send_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<MessageResponse>)> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let settings = load_settings(&state.pool).await?;

    let mut body = String::new();
    let mut is_info_request = false;
    let mut files: Vec<Vec<u8>> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::bad_request("INVALID_MULTIPART", "Format pesan tidak valid."))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "body" | "content" => body = field.text().await.unwrap_or_default(),
            "is_info_request" => {
                let v = field.text().await.unwrap_or_default();
                is_info_request = matches!(v.as_str(), "1" | "true" | "on");
            }
            "attachments" | "photos" => {
                if files.len() >= settings.upload_max_photos {
                    return Err(ApiError::unprocessable(
                        "TOO_MANY_FILES",
                        format!(
                            "Maksimal {} lampiran per pesan.",
                            settings.upload_max_photos
                        ),
                    ));
                }
                let data = field.bytes().await.map_err(|_| {
                    ApiError::bad_request("READ_FILE_FAILED", "Gagal membaca lampiran.")
                })?;
                if !data.is_empty() {
                    files.push(data.to_vec());
                }
            }
            _ => {}
        }
    }

    let body = validate_text("Pesan", &body, 2, MESSAGE_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_MESSAGE", e))?;

    #[derive(FromRow)]
    struct MsgReportRow {
        reporter_id: Uuid,
        status: String,
        deleted_by_student_at: Option<DateTime<Utc>>,
        first_handled_at: Option<DateTime<Utc>>,
    }
    let report_row: Option<MsgReportRow> =
        sqlx::query_as("SELECT reporter_id, status, deleted_by_student_at, first_handled_at FROM reports WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let Some(report_data) = report_row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    let (reporter_id, status_str, deleted_at, first_handled) = (
        report_data.reporter_id,
        report_data.status,
        report_data.deleted_by_student_at,
        report_data.first_handled_at,
    );

    if !user.role.is_staff() && user.id != reporter_id {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    }

    let staff_msg_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM report_messages WHERE report_id = $1 AND sender_role IN ('admin', 'superadmin')",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    if !can_send_message(user.role, staff_msg_count, deleted_at.is_some()) {
        return Err(ApiError::forbidden(
            "REPLY_NOT_ALLOWED",
            "Siswa hanya dapat membalas setelah admin memberikan tanggapan terlebih dahulu.",
        ));
    }

    let mut stored = Vec::with_capacity(files.len());
    for raw in files {
        match process_and_store_image(
            raw,
            settings.upload_max_file_mb,
            &state.config.storage_dir,
            &state.image_semaphore,
        )
        .await
        {
            Ok(img) => stored.push(img),
            Err(err) => {
                cleanup_stored(&state.config.storage_dir, &stored).await;
                return Err(err);
            }
        }
    }

    let mut tx = state.pool.begin().await?;
    let msg_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO report_messages (report_id, sender_id, sender_role, body, is_info_request)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.role.as_str())
    .bind(&body)
    .bind(user.role.is_staff() && is_info_request)
    .fetch_one(&mut *tx)
    .await?;

    for img in &stored {
        let att_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO report_attachments
                (report_id, uploaded_by, kind, storage_key, thumb_key, mime_type, original_size, stored_size, width, height)
            VALUES ($1, $2, 'response', $3, $4, $5, $6, $7, $8, $9)
            RETURNING id
            "#,
        )
        .bind(id)
        .bind(user.id)
        .bind(&img.storage_key)
        .bind(&img.thumb_key)
        .bind(&img.mime_type)
        .bind(img.original_size)
        .bind(img.stored_size)
        .bind(img.width)
        .bind(img.height)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO report_message_attachments (message_id, attachment_id) VALUES ($1, $2)",
        )
        .bind(msg_id)
        .bind(att_id)
        .execute(&mut *tx)
        .await?;
    }

    // Preserves legacy workflow: first admin response moves Menunggu -> Diproses automatically.
    let now = Utc::now();
    if user.role.is_staff() && status_str == "menunggu" {
        sqlx::query(
            "UPDATE reports SET status = 'diproses', status_changed_at = $1, first_handled_at = $2, is_read_by_admin = TRUE, updated_at = $1 WHERE id = $3",
        )
        .bind(now)
        .bind(first_handled.unwrap_or(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;

        log_status_history(
            &mut *tx,
            id,
            Some("menunggu"),
            "diproses",
            Some(user.id),
            user.role.as_str(),
            Some("Laporan mulai diproses setelah admin mengirim tanggapan."),
            None,
            true,
        )
        .await?;
        log_change(
            &mut *tx,
            id,
            "status",
            Some(json!("menunggu")),
            Some(json!("diproses")),
            Some(user.id),
            user.role.as_str(),
            "status_change",
            true,
        )
        .await?;
    }

    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.message_sent",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"is_info_request": is_info_request, "attachments": stored.len()}),
        },
    )
    .await?;

    if settings.notifications_enabled {
        if user.role.is_staff() {
            let (ev, title) = if is_info_request {
                ("info_requested", "Admin Meminta Informasi Tambahan")
            } else {
                ("admin_response", "Tanggapan Baru dari Admin")
            };
            notify_user(
                &mut *tx,
                reporter_id,
                ev,
                title,
                "Ada pesan baru pada laporan Anda. Buka detail laporan untuk membalas.",
                Some(&format!("/app/laporan/{id}")),
                Some(id),
            )
            .await?;
        } else {
            notify_all_staff(
                &mut *tx,
                "student_reply",
                "Balasan Baru dari Pelapor",
                "Siswa pelapor membalas tanggapan pada laporan.",
                &format!("/app/laporan/{id}"),
                id,
            )
            .await?;
        }
    }

    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            message: "Pesan berhasil dikirim.".to_string(),
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports/{id}/confirm",
    params(("id" = Uuid, Path, description = "ID laporan")),
    responses((status = 200, description = "Penyelesaian dikonfirmasi", body = MessageResponse)),
    tag = "Reports"
)]
pub async fn confirm_resolution(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageResponse>> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let mut tx = state.pool.begin().await?;
    let report: Option<(Uuid, String)> =
        sqlx::query_as("SELECT reporter_id, status FROM reports WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((reporter_id, status_str)) = report else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    if reporter_id != user.id {
        return Err(ApiError::forbidden(
            "FORBIDDEN",
            "Hanya pelapor yang dapat mengonfirmasi penyelesaian.",
        ));
    }
    let st = ReportStatus::from_str(&status_str).unwrap_or(ReportStatus::Menunggu);
    let latest: Option<(Uuid, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, confirmation_status, confirmation_deadline FROM report_resolutions WHERE report_id = $1 ORDER BY created_at DESC LIMIT 1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((res_id, conf_status, deadline)) = latest else {
        return Err(ApiError::unprocessable(
            "NO_RESOLUTION",
            "Belum ada data penyelesaian untuk dikonfirmasi.",
        ));
    };
    let now = Utc::now();
    if !can_student_confirm_resolution(st, &conf_status, deadline, now) {
        return Err(ApiError::unprocessable(
            "CONFIRM_NOT_ALLOWED",
            "Penyelesaian tidak dapat dikonfirmasi pada status saat ini.",
        ));
    }

    sqlx::query(
        "UPDATE report_resolutions SET confirmation_status = 'confirmed_manual', confirmed_at = $1 WHERE id = $2",
    )
    .bind(now)
    .bind(res_id)
    .execute(&mut *tx)
    .await?;

    log_status_history(
        &mut *tx,
        id,
        Some("selesai"),
        "selesai",
        Some(user.id),
        user.role.as_str(),
        Some("Pelapor mengonfirmasi masalah telah selesai."),
        None,
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "resolution_confirmation",
        Some(json!("pending")),
        Some(json!("confirmed_manual")),
        Some(user.id),
        user.role.as_str(),
        "confirm_resolution",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "resolution.confirmed_manual",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"resolution_id": res_id}),
        },
    )
    .await?;
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Terima kasih. Penyelesaian laporan telah dikonfirmasi.".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports/{id}/objections",
    params(("id" = Uuid, Path, description = "ID laporan")),
    request_body = CreateObjectionRequest,
    responses((status = 201, description = "Keberatan diajukan", body = MessageResponse)),
    tag = "Reports"
)]
pub async fn create_objection(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<CreateObjectionRequest>,
) -> ApiResult<(StatusCode, Json<MessageResponse>)> {
    let ip = client_ip(&headers, state.config.trust_proxy);
    let kind = match payload.objection_type.trim() {
        "resolution" => ObjectionType::Resolution,
        "rejection" => ObjectionType::Rejection,
        _ => {
            return Err(ApiError::unprocessable(
                "INVALID_OBJECTION_TYPE",
                "Jenis keberatan tidak valid.",
            ));
        }
    };
    let reason = validate_text("Alasan keberatan", &payload.reason, 5, REASON_MAX)
        .map_err(|e| ApiError::unprocessable("REASON_REQUIRED", e))?;
    let notif_on = notifications_enabled(&state.pool).await;

    let mut tx = state.pool.begin().await?;
    let report: Option<(Uuid, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT reporter_id, status, deleted_by_student_at FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((reporter_id, status_str, deleted_at)) = report else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    if reporter_id != user.id {
        return Err(ApiError::forbidden(
            "FORBIDDEN",
            "Hanya pelapor yang dapat mengajukan keberatan.",
        ));
    }
    let st = ReportStatus::from_str(&status_str).unwrap_or(ReportStatus::Menunggu);
    let now = Utc::now();

    match kind {
        ObjectionType::Resolution => {
            let latest: Option<(Uuid, String, DateTime<Utc>)> = sqlx::query_as(
                "SELECT id, confirmation_status, confirmation_deadline FROM report_resolutions WHERE report_id = $1 ORDER BY created_at DESC LIMIT 1 FOR UPDATE",
            )
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
            let Some((res_id, conf_status, deadline)) = latest else {
                return Err(ApiError::unprocessable(
                    "NO_RESOLUTION",
                    "Belum ada penyelesaian untuk diajukan keberatan.",
                ));
            };
            if !can_student_confirm_resolution(st, &conf_status, deadline, now) {
                return Err(ApiError::unprocessable(
                    "OBJECTION_WINDOW_CLOSED",
                    "Masa keberatan penyelesaian sudah berakhir atau tidak berlaku.",
                ));
            }
            sqlx::query(
                "UPDATE report_resolutions SET confirmation_status = 'objected' WHERE id = $1",
            )
            .bind(res_id)
            .execute(&mut *tx)
            .await?;
        }
        ObjectionType::Rejection => {
            let open_rej: i64 = sqlx::query_scalar(
                "SELECT COUNT(*)::bigint FROM report_objections WHERE report_id = $1 AND objection_type = 'rejection' AND status = 'open'",
            )
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
            if !can_student_object_rejection(st, deleted_at.is_some(), open_rej > 0) {
                return Err(ApiError::unprocessable(
                    "OBJECTION_NOT_ALLOWED",
                    "Keberatan penolakan hanya dapat diajukan saat status Ditolak.",
                ));
            }
        }
    }

    let next_status = status_after_objection(kind);
    sqlx::query(
        "INSERT INTO report_objections (report_id, objection_type, reason, actor_id, status) VALUES ($1, $2, $3, $4, 'open')",
    )
    .bind(id)
    .bind(kind.as_str())
    .bind(&reason)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE reports SET status = $1, status_changed_at = $2, is_read_by_admin = FALSE, updated_at = $2 WHERE id = $3")
        .bind(next_status.as_str())
        .bind(now)
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let note = match kind {
        ObjectionType::Resolution => {
            "Pelapor mengajukan keberatan atas penyelesaian. Status kembali ke Diproses."
        }
        ObjectionType::Rejection => {
            "Pelapor mengajukan keberatan atas penolakan. Status kembali ke Ditinjau."
        }
    };
    log_status_history(
        &mut *tx,
        id,
        Some(st.as_str()),
        next_status.as_str(),
        Some(user.id),
        user.role.as_str(),
        Some(note),
        Some(&reason),
        false,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "status",
        Some(json!(st.as_str())),
        Some(json!(next_status.as_str())),
        Some(user.id),
        user.role.as_str(),
        "objection",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.objection_submitted",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"type": kind.as_str(), "next_status": next_status.as_str()}),
        },
    )
    .await?;
    if notif_on {
        notify_all_staff(
            &mut *tx,
            if kind == ObjectionType::Resolution {
                "objection_resolution"
            } else {
                "objection_rejection"
            },
            "Keberatan Laporan Diajukan",
            "Pelapor mengajukan keberatan dan laporan dikembalikan untuk penanganan admin.",
            &format!("/app/laporan/{id}"),
            id,
        )
        .await?;
    }
    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            message: format!(
                "Keberatan berhasil diajukan. Status laporan kembali ke {}.",
                next_status.label_id()
            ),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/attachments/{id}",
    params(
        ("id" = Uuid, Path, description = "ID lampiran"),
        ("variant" = Option<String>, Query, description = "full atau thumb")
    ),
    responses(
        (status = 200, description = "File gambar WebP"),
        (status = 404, description = "Tidak ditemukan atau tidak diizinkan")
    ),
    tag = "Attachments"
)]
pub async fn get_attachment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Query(q): Query<AttachmentVariantQuery>,
) -> ApiResult<Response> {
    #[derive(FromRow)]
    struct AttRow {
        kind: String,
        storage_key: String,
        thumb_key: String,
        mime_type: String,
        reporter_id: Uuid,
        visibility: String,
        category_is_sensitive: bool,
        deleted_by_student_at: Option<DateTime<Utc>>,
    }

    let row: Option<AttRow> = sqlx::query_as(
        r#"
        SELECT a.kind, a.storage_key, a.thumb_key, a.mime_type,
               r.reporter_id, r.visibility, c.is_sensitive AS category_is_sensitive,
               r.deleted_by_student_at
        FROM report_attachments a
        JOIN reports r ON r.id = a.report_id
        JOIN categories c ON c.id = r.category_id
        WHERE a.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(r) = row else {
        return Err(ApiError::not_found("Lampiran tidak ditemukan."));
    };

    if !can_view_attachment(
        user.id,
        user.role,
        r.reporter_id,
        &r.visibility,
        r.category_is_sensitive,
        r.deleted_by_student_at.is_some(),
        &r.kind,
    ) {
        return Err(ApiError::not_found("Lampiran tidak ditemukan."));
    }

    let key = match q.variant.as_deref() {
        Some("thumb") => &r.thumb_key,
        _ => &r.storage_key,
    };
    let path = safe_resolve(&state.config.storage_dir, key)?;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found("File lampiran tidak tersedia di penyimpanan."))?;

    let cache_ctrl = if r.visibility == "private" || r.category_is_sensitive || r.kind != "report" {
        "private, max-age=600"
    } else {
        "private, max-age=3600"
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, r.mime_type)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, cache_ctrl)
        .header(header::CONTENT_DISPOSITION, "inline")
        .body(Body::from(bytes))
        .map_err(ApiError::internal)
}

async fn cleanup_stored(dir: &std::path::Path, stored: &[crate::storage::images::StoredImage]) {
    for img in stored {
        let _ = tokio::fs::remove_file(dir.join(&img.storage_key)).await;
        let _ = tokio::fs::remove_file(dir.join(&img.thumb_key)).await;
    }
}
