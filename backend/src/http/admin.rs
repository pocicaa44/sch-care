use axum::{
    extract::{Multipart, Path, Query, State},
    http::HeaderMap,
    Json,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, QueryBuilder};
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    domain::{
        sla::{calculate_due_at, evaluate_sla, SlaSummary},
        types::{Priority, ReportStatus},
        validation::{validate_optional_text, validate_text, REASON_MAX},
        workflow::can_staff_transition,
    },
    error::{ApiError, ApiResult},
    http::auth::MessageResponse,
    middleware::auth::{client_ip, require_staff, AuthUser},
    repo::{
        audit::{
            log_audit, log_change, log_status_history, notifications_enabled, notify_user,
            AuditEntry,
        },
        settings::load_settings,
        stats::{get_admin_stats, AdminStatsResponse},
    },
    state::AppState,
    storage::images::process_and_store_image,
};

#[derive(Debug, Deserialize)]
pub struct AdminReportFilter {
    pub q: Option<String>,
    pub status: Option<String>,
    pub category_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    pub priority: Option<String>,
    pub visibility: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub overdue: Option<bool>,
    pub duplicate: Option<String>, // "only" | "exclude" | "all"
    pub sort: Option<String>,      // "priority_sla" | "newest" | "oldest" | "sla_asc"
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminReportListItem {
    pub id: Uuid,
    pub title: String,
    pub description_preview: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub category_is_sensitive: bool,
    pub location_id: Uuid,
    pub location_name: String,
    pub reporter_id: Uuid,
    pub reporter_name: String,
    pub reporter_username: String,
    pub reporter_is_active: bool,
    pub visibility: String,
    pub status: String,
    pub priority: String,
    pub sla_due_at: DateTime<Utc>,
    pub sla: SlaSummary,
    pub is_read_by_admin: bool,
    pub is_duplicate: bool,
    pub primary_report_id: Option<Uuid>,
    pub is_deleted_by_student: bool,
    pub thumb_attachment_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedAdminReports {
    pub items: Vec<AdminReportListItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, FromRow)]
struct AdminReportRow {
    id: Uuid,
    title: String,
    description: String,
    category_id: Uuid,
    category_name: String,
    category_is_sensitive: bool,
    location_id: Uuid,
    location_name: String,
    reporter_id: Uuid,
    reporter_name: String,
    reporter_username: String,
    reporter_is_active: bool,
    visibility: String,
    status: String,
    priority: String,
    sla_due_at: DateTime<Utc>,
    status_changed_at: DateTime<Utc>,
    is_read_by_admin: bool,
    primary_report_id: Option<Uuid>,
    deleted_by_student_at: Option<DateTime<Utc>>,
    thumb_attachment_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateStatusRequest {
    pub status: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdatePriorityRequest {
    pub priority: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RejectReportRequest {
    pub reason: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MarkDuplicateRequest {
    pub primary_report_id: Uuid,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StatsQuery {
    pub period: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/reports",
    responses((status = 200, description = "Daftar seluruh laporan untuk admin", body = PaginatedAdminReports)),
    tag = "Admin"
)]
pub async fn list_admin_reports(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<AdminReportFilter>,
) -> ApiResult<Json<PaginatedAdminReports>> {
    require_staff(&user)?;
    let settings = load_settings(&state.pool).await?;
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(15).clamp(1, 50);
    let offset = (page - 1) * per_page;

    let mut count_qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        r#"
        SELECT COUNT(*)::bigint
        FROM reports r
        JOIN users u ON u.id = r.reporter_id
        JOIN categories c ON c.id = r.category_id
        JOIN locations l ON l.id = r.location_id
        WHERE 1=1
        "#,
    );
    apply_admin_filters(&mut count_qb, &q);
    let total: i64 = count_qb.build_query_scalar().fetch_one(&state.pool).await?;

    let mut qb: QueryBuilder<'_, sqlx::Postgres> = QueryBuilder::new(
        r#"
        SELECT r.id, r.title, r.description, r.category_id, c.name AS category_name,
               c.is_sensitive AS category_is_sensitive,
               r.location_id, l.name AS location_name,
               r.reporter_id, u.name AS reporter_name, u.username AS reporter_username,
               u.is_active AS reporter_is_active,
               r.visibility, r.status, r.priority, r.sla_due_at, r.status_changed_at,
               r.is_read_by_admin, r.primary_report_id, r.deleted_by_student_at,
               (SELECT a.id FROM report_attachments a WHERE a.report_id = r.id AND a.kind = 'report' ORDER BY a.created_at ASC LIMIT 1) AS thumb_attachment_id,
               r.created_at, r.updated_at
        FROM reports r
        JOIN users u ON u.id = r.reporter_id
        JOIN categories c ON c.id = r.category_id
        JOIN locations l ON l.id = r.location_id
        WHERE 1=1
        "#,
    );
    apply_admin_filters(&mut qb, &q);

    match q.sort.as_deref() {
        Some("oldest") => {
            qb.push(" ORDER BY r.created_at ASC");
        }
        Some("newest") => {
            qb.push(" ORDER BY r.created_at DESC");
        }
        Some("sla_asc") => {
            qb.push(" ORDER BY CASE WHEN r.status IN ('selesai','ditolak') THEN 1 ELSE 0 END, r.sla_due_at ASC");
        }
        _ => {
            // Default: emergency & open SLA urgency first (PRD 12.1).
            qb.push(
                " ORDER BY CASE WHEN r.status IN ('selesai','ditolak') THEN 1 ELSE 0 END, \
                 CASE r.priority WHEN 'darurat' THEN 0 WHEN 'tinggi' THEN 1 WHEN 'sedang' THEN 2 ELSE 3 END, \
                 r.sla_due_at ASC, r.created_at DESC",
            );
        }
    }
    qb.push(" LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind(offset);

    let rows: Vec<AdminReportRow> = qb.build_query_as().fetch_all(&state.pool).await?;
    let now = Utc::now();
    let items = rows
        .into_iter()
        .map(|r| {
            let st = ReportStatus::from_str(&r.status).unwrap_or(ReportStatus::Menunggu);
            let pr = Priority::from_str(&r.priority).unwrap_or(Priority::Sedang);
            let sla = evaluate_sla(
                st,
                pr,
                r.created_at,
                r.sla_due_at,
                r.status_changed_at,
                now,
                &settings.sla_hours,
            );
            let preview = r.description.chars().take(140).collect::<String>();
            AdminReportListItem {
                id: r.id,
                title: r.title,
                description_preview: preview,
                category_id: r.category_id,
                category_name: r.category_name,
                category_is_sensitive: r.category_is_sensitive,
                location_id: r.location_id,
                location_name: r.location_name,
                reporter_id: r.reporter_id,
                reporter_name: r.reporter_name,
                reporter_username: r.reporter_username,
                reporter_is_active: r.reporter_is_active,
                visibility: r.visibility,
                status: r.status,
                priority: r.priority,
                sla_due_at: r.sla_due_at,
                sla,
                is_read_by_admin: r.is_read_by_admin,
                is_duplicate: r.primary_report_id.is_some(),
                primary_report_id: r.primary_report_id,
                is_deleted_by_student: r.deleted_by_student_at.is_some(),
                thumb_attachment_id: r.thumb_attachment_id,
                created_at: r.created_at,
                updated_at: r.updated_at,
            }
        })
        .collect();

    let total_pages = ((total + per_page - 1) / per_page).max(1);
    Ok(Json(PaginatedAdminReports {
        items,
        total,
        page,
        per_page,
        total_pages,
    }))
}

fn apply_admin_filters<'a>(qb: &mut QueryBuilder<'a, sqlx::Postgres>, q: &'a AdminReportFilter) {
    if let Some(search) = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{}%", search.to_lowercase());
        qb.push(" AND (LOWER(r.title) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(r.description) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(u.name) LIKE ")
            .push_bind(like.clone())
            .push(" OR LOWER(u.username) LIKE ")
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
    if let Some(vis) = q
        .visibility
        .as_deref()
        .filter(|s| matches!(*s, "public" | "private"))
    {
        qb.push(" AND r.visibility = ").push_bind(vis);
    }
    if let Some(df) = q.date_from.as_deref().filter(|s| !s.is_empty()) {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(df, "%Y-%m-%d") {
            let dt = d.and_hms_opt(0, 0, 0).unwrap().and_utc();
            qb.push(" AND r.created_at >= ").push_bind(dt);
        }
    }
    if let Some(dt_str) = q.date_to.as_deref().filter(|s| !s.is_empty()) {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(dt_str, "%Y-%m-%d") {
            let dt = d.and_hms_opt(23, 59, 59).unwrap().and_utc();
            qb.push(" AND r.created_at <= ").push_bind(dt);
        }
    }
    if q.overdue == Some(true) {
        qb.push(" AND r.status NOT IN ('selesai', 'ditolak') AND r.sla_due_at < NOW()");
    }
    match q.duplicate.as_deref() {
        Some("only") => {
            qb.push(" AND r.primary_report_id IS NOT NULL");
        }
        Some("exclude") => {
            qb.push(" AND r.primary_report_id IS NULL");
        }
        _ => {}
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/reports/{id}/status",
    params(("id" = Uuid, Path, description = "ID laporan")),
    request_body = UpdateStatusRequest,
    responses((status = 200, description = "Status diperbarui", body = MessageResponse)),
    tag = "Admin"
)]
pub async fn update_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateStatusRequest>,
) -> ApiResult<Json<MessageResponse>> {
    require_staff(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let target = ReportStatus::from_str(payload.status.trim())
        .map_err(|_| ApiError::unprocessable("INVALID_STATUS", "Status laporan tidak valid."))?;

    if matches!(target, ReportStatus::Selesai | ReportStatus::Ditolak) {
        return Err(ApiError::unprocessable(
            "USE_DEDICATED_ENDPOINT",
            "Gunakan tindakan Selesaikan (dengan bukti/alasan) atau Tolak (dengan alasan wajib).",
        ));
    }

    let note = validate_optional_text("Catatan", payload.note.as_deref(), REASON_MAX)
        .map_err(|e| ApiError::unprocessable("INVALID_NOTE", e))?;

    let notif_on = notifications_enabled(&state.pool).await;
    let mut tx = state.pool.begin().await?;
    let row: Option<(String, Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT status, reporter_id, first_handled_at FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((prev_str, reporter_id, first_handled)) = row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    let prev = ReportStatus::from_str(&prev_str).unwrap_or(ReportStatus::Menunggu);
    if prev == target {
        return Ok(Json(MessageResponse {
            message: format!("Status laporan sudah {}.", target.label_id()),
        }));
    }
    if !can_staff_transition(prev, target) {
        return Err(ApiError::unprocessable(
            "INVALID_TRANSITION",
            format!(
                "Transisi status dari {} ke {} tidak diizinkan.",
                prev.label_id(),
                target.label_id()
            ),
        ));
    }

    let now = Utc::now();
    let handled_at = first_handled.unwrap_or(now);
    sqlx::query(
        "UPDATE reports SET status = $1, status_changed_at = $2, first_handled_at = $3, is_read_by_admin = TRUE, updated_at = $2 WHERE id = $4",
    )
    .bind(target.as_str())
    .bind(now)
    .bind(handled_at)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    log_status_history(
        &mut *tx,
        id,
        Some(prev.as_str()),
        target.as_str(),
        Some(user.id),
        user.role.as_str(),
        note.as_deref(),
        None,
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "status",
        Some(json!(prev.as_str())),
        Some(json!(target.as_str())),
        Some(user.id),
        user.role.as_str(),
        "status_change",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.status_updated",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"from": prev.as_str(), "to": target.as_str()}),
        },
    )
    .await?;
    if notif_on {
        notify_user(
            &mut *tx,
            reporter_id,
            "status_changed",
            "Status Laporan Diperbarui",
            &format!("Status laporan Anda berubah menjadi {}.", target.label_id()),
            Some(&format!("/app/laporan/{id}")),
            Some(id),
        )
        .await?;
    }
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: format!("Status laporan diperbarui menjadi {}.", target.label_id()),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/reports/{id}/priority",
    params(("id" = Uuid, Path, description = "ID laporan")),
    request_body = UpdatePriorityRequest,
    responses((status = 200, description = "Prioritas diperbarui", body = MessageResponse)),
    tag = "Admin"
)]
pub async fn update_priority(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePriorityRequest>,
) -> ApiResult<Json<MessageResponse>> {
    require_staff(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let new_prio = Priority::from_str(payload.priority.trim())
        .map_err(|_| ApiError::unprocessable("INVALID_PRIORITY", "Prioritas tidak valid."))?;

    let settings = load_settings(&state.pool).await?;
    let mut tx = state.pool.begin().await?;
    let row: Option<(String, DateTime<Utc>, Uuid)> = sqlx::query_as(
        "SELECT priority, created_at, reporter_id FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((prev_str, created_at, reporter_id)) = row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    let prev = Priority::from_str(&prev_str).unwrap_or(Priority::Sedang);
    if prev == new_prio {
        return Ok(Json(MessageResponse {
            message: format!("Prioritas laporan sudah {}.", new_prio.label_id()),
        }));
    }

    let new_due = calculate_due_at(created_at, new_prio, &settings.sla_hours);
    sqlx::query(
        "UPDATE reports SET priority = $1, sla_due_at = $2, updated_at = NOW() WHERE id = $3",
    )
    .bind(new_prio.as_str())
    .bind(new_due)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    log_change(
        &mut *tx,
        id,
        "priority",
        Some(json!(prev.as_str())),
        Some(json!(new_prio.as_str())),
        Some(user.id),
        user.role.as_str(),
        "priority_change",
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "sla_due_at",
        None,
        Some(json!(new_due.to_rfc3339())),
        Some(user.id),
        user.role.as_str(),
        "sla_recalculated",
        false,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.priority_updated",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"from": prev.as_str(), "to": new_prio.as_str(), "note": payload.note}),
        },
    )
    .await?;
    if settings.notifications_enabled {
        notify_user(
            &mut *tx,
            reporter_id,
            "priority_changed",
            "Prioritas Laporan Diperbarui",
            &format!(
                "Prioritas laporan Anda diubah menjadi {}.",
                new_prio.label_id()
            ),
            Some(&format!("/app/laporan/{id}")),
            Some(id),
        )
        .await?;
    }
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: format!("Prioritas diperbarui menjadi {}.", new_prio.label_id()),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/reports/{id}/reject",
    params(("id" = Uuid, Path, description = "ID laporan")),
    request_body = RejectReportRequest,
    responses((status = 200, description = "Laporan ditolak", body = MessageResponse)),
    tag = "Admin"
)]
pub async fn reject_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<RejectReportRequest>,
) -> ApiResult<Json<MessageResponse>> {
    require_staff(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let reason = validate_text("Alasan penolakan", &payload.reason, 5, REASON_MAX)
        .map_err(|e| ApiError::unprocessable("REASON_REQUIRED", e))?;
    let notif_on = notifications_enabled(&state.pool).await;

    let mut tx = state.pool.begin().await?;
    let row: Option<(String, Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT status, reporter_id, first_handled_at FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((prev_str, reporter_id, first_handled)) = row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    let prev = ReportStatus::from_str(&prev_str).unwrap_or(ReportStatus::Menunggu);
    if !can_staff_transition(prev, ReportStatus::Ditolak) {
        return Err(ApiError::unprocessable(
            "INVALID_TRANSITION",
            format!(
                "Laporan berstatus {} tidak dapat ditolak langsung.",
                prev.label_id()
            ),
        ));
    }

    let now = Utc::now();
    sqlx::query(
        r#"
        UPDATE reports
        SET status = 'ditolak', rejection_reason = $1, status_changed_at = $2,
            first_handled_at = $3, is_read_by_admin = TRUE, updated_at = $2
        WHERE id = $4
        "#,
    )
    .bind(&reason)
    .bind(now)
    .bind(first_handled.unwrap_or(now))
    .bind(id)
    .execute(&mut *tx)
    .await?;

    // Mark any open rejection objections as reviewed.
    sqlx::query(
        "UPDATE report_objections SET status = 'reviewed', reviewed_by = $1, reviewed_at = $2 WHERE report_id = $3 AND objection_type = 'rejection' AND status = 'open'",
    )
    .bind(user.id)
    .bind(now)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    log_status_history(
        &mut *tx,
        id,
        Some(prev.as_str()),
        "ditolak",
        Some(user.id),
        user.role.as_str(),
        Some("Laporan ditolak oleh admin."),
        Some(&reason),
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "status",
        Some(json!(prev.as_str())),
        Some(json!("ditolak")),
        Some(user.id),
        user.role.as_str(),
        "reject",
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "rejection_reason",
        None,
        Some(json!(reason)),
        Some(user.id),
        user.role.as_str(),
        "reject",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.rejected",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"from": prev.as_str()}),
        },
    )
    .await?;
    if notif_on {
        notify_user(
            &mut *tx,
            reporter_id,
            "report_rejected",
            "Laporan Ditolak",
            "Laporan Anda ditolak oleh admin. Buka detail laporan untuk melihat alasan dan opsi keberatan.",
            Some(&format!("/app/laporan/{id}")),
            Some(id),
        )
        .await?;
    }
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Laporan berhasil ditolak dengan alasan tercatat.".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/reports/{id}/resolve",
    params(("id" = Uuid, Path, description = "ID laporan")),
    responses((status = 200, description = "Laporan diselesaikan", body = MessageResponse)),
    tag = "Admin"
)]
pub async fn resolve_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> ApiResult<Json<MessageResponse>> {
    require_staff(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    let settings = load_settings(&state.pool).await?;

    let mut note: Option<String> = None;
    let mut no_photo_reason: Option<String> = None;
    let mut files: Vec<Vec<u8>> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::bad_request("INVALID_MULTIPART", "Format upload tidak valid."))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "note" => {
                let text = field.text().await.unwrap_or_default();
                note = validate_optional_text("Catatan penyelesaian", Some(&text), REASON_MAX)
                    .map_err(|e| ApiError::unprocessable("INVALID_NOTE", e))?;
            }
            "no_photo_reason" => {
                let text = field.text().await.unwrap_or_default();
                no_photo_reason =
                    validate_optional_text("Alasan tanpa foto bukti", Some(&text), REASON_MAX)
                        .map_err(|e| ApiError::unprocessable("INVALID_REASON", e))?;
            }
            "photos" | "attachments" => {
                if files.len() >= settings.upload_max_photos {
                    return Err(ApiError::unprocessable(
                        "TOO_MANY_FILES",
                        format!(
                            "Maksimal {} foto bukti penyelesaian.",
                            settings.upload_max_photos
                        ),
                    ));
                }
                let data = field.bytes().await.map_err(|_| {
                    ApiError::bad_request("READ_FILE_FAILED", "Gagal membaca file.")
                })?;
                if !data.is_empty() {
                    files.push(data.to_vec());
                }
            }
            _ => {}
        }
    }

    if files.is_empty() && no_photo_reason.is_none() {
        return Err(ApiError::unprocessable(
            "EVIDENCE_REQUIRED",
            "Penyelesaian wajib menyertakan foto bukti atau alasan jika foto tidak memungkinkan.",
        ));
    }

    // Validate & store images before taking DB row lock so heavy work never holds transactions.
    let mut stored_images = Vec::with_capacity(files.len());
    for raw in files {
        match process_and_store_image(
            raw,
            settings.upload_max_file_mb,
            &state.config.storage_dir,
            &state.image_semaphore,
        )
        .await
        {
            Ok(img) => stored_images.push(img),
            Err(err) => {
                for saved in &stored_images {
                    let _ =
                        tokio::fs::remove_file(state.config.storage_dir.join(&saved.storage_key))
                            .await;
                    let _ = tokio::fs::remove_file(state.config.storage_dir.join(&saved.thumb_key))
                        .await;
                }
                return Err(err);
            }
        }
    }

    let mut tx = state.pool.begin().await?;
    let row: Option<(String, Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT status, reporter_id, first_handled_at FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((prev_str, reporter_id, first_handled)) = row else {
        for saved in &stored_images {
            let _ = tokio::fs::remove_file(state.config.storage_dir.join(&saved.storage_key)).await;
            let _ = tokio::fs::remove_file(state.config.storage_dir.join(&saved.thumb_key)).await;
        }
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };
    let prev = ReportStatus::from_str(&prev_str).unwrap_or(ReportStatus::Menunggu);
    if !can_staff_transition(prev, ReportStatus::Selesai) {
        for saved in &stored_images {
            let _ = tokio::fs::remove_file(state.config.storage_dir.join(&saved.storage_key)).await;
            let _ = tokio::fs::remove_file(state.config.storage_dir.join(&saved.thumb_key)).await;
        }
        return Err(ApiError::unprocessable(
            "INVALID_TRANSITION",
            format!(
                "Laporan berstatus {} harus ditinjau atau diproses terlebih dahulu sebelum diselesaikan.",
                prev.label_id()
            ),
        ));
    }

    let now = Utc::now();
    let deadline = now + Duration::hours(settings.resolution_confirm_hours);
    sqlx::query(
        r#"
        UPDATE reports
        SET status = 'selesai', status_changed_at = $1, first_handled_at = $2,
            is_read_by_admin = TRUE, updated_at = $1
        WHERE id = $3
        "#,
    )
    .bind(now)
    .bind(first_handled.unwrap_or(now))
    .bind(id)
    .execute(&mut *tx)
    .await?;

    let resolution_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO report_resolutions
            (report_id, submitted_by, note, no_photo_reason, confirmation_status, confirmation_deadline)
        VALUES ($1, $2, $3, $4, 'pending', $5)
        RETURNING id
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(note.as_deref())
    .bind(no_photo_reason.as_deref())
    .bind(deadline)
    .fetch_one(&mut *tx)
    .await?;

    for img in &stored_images {
        let att_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO report_attachments
                (report_id, uploaded_by, kind, storage_key, thumb_key, mime_type, original_size, stored_size, width, height)
            VALUES ($1, $2, 'resolution', $3, $4, $5, $6, $7, $8, $9)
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
            "INSERT INTO report_resolution_attachments (resolution_id, attachment_id) VALUES ($1, $2)",
        )
        .bind(resolution_id)
        .bind(att_id)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query(
        "UPDATE report_objections SET status = 'reviewed', reviewed_by = $1, reviewed_at = $2 WHERE report_id = $3 AND objection_type = 'resolution' AND status = 'open'",
    )
    .bind(user.id)
    .bind(now)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    log_status_history(
        &mut *tx,
        id,
        Some(prev.as_str()),
        "selesai",
        Some(user.id),
        user.role.as_str(),
        Some("Laporan dinyatakan selesai oleh admin. Masa konfirmasi/keberatan berjalan."),
        no_photo_reason.as_deref(),
        true,
    )
    .await?;
    log_change(
        &mut *tx,
        id,
        "status",
        Some(json!(prev.as_str())),
        Some(json!("selesai")),
        Some(user.id),
        user.role.as_str(),
        "resolve",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.resolved",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({
                "resolution_id": resolution_id,
                "photo_count": stored_images.len(),
                "has_no_photo_reason": no_photo_reason.is_some()
            }),
        },
    )
    .await?;
    if settings.notifications_enabled {
        notify_user(
            &mut *tx,
            reporter_id,
            "report_resolved",
            "Laporan Dinyatakan Selesai",
            &format!(
                "Laporan Anda telah diselesaikan. Anda memiliki {} jam untuk mengonfirmasi atau mengajukan keberatan.",
                settings.resolution_confirm_hours
            ),
            Some(&format!("/app/laporan/{id}")),
            Some(id),
        )
        .await?;
    }
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Laporan berhasil ditandai selesai.".to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/reports/{id}/duplicate",
    params(("id" = Uuid, Path, description = "ID laporan")),
    request_body = MarkDuplicateRequest,
    responses((status = 200, description = "Laporan ditandai duplikat", body = MessageResponse)),
    tag = "Admin"
)]
pub async fn mark_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<MarkDuplicateRequest>,
) -> ApiResult<Json<MessageResponse>> {
    require_staff(&user)?;
    let ip = client_ip(&headers, state.config.trust_proxy);
    if payload.primary_report_id == id {
        return Err(ApiError::unprocessable(
            "SELF_DUPLICATE",
            "Laporan tidak dapat menjadi duplikat dari dirinya sendiri.",
        ));
    }
    let notif_on = notifications_enabled(&state.pool).await;

    let mut tx = state.pool.begin().await?;
    let primary_exists: Option<Uuid> = sqlx::query_scalar("SELECT id FROM reports WHERE id = $1")
        .bind(payload.primary_report_id)
        .fetch_optional(&mut *tx)
        .await?;
    if primary_exists.is_none() {
        return Err(ApiError::not_found("Laporan utama tidak ditemukan."));
    }

    let row: Option<(Option<Uuid>, Uuid)> = sqlx::query_as(
        "SELECT primary_report_id, reporter_id FROM reports WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((prev_primary, reporter_id)) = row else {
        return Err(ApiError::not_found("Laporan tidak ditemukan."));
    };

    sqlx::query(
        "UPDATE reports SET primary_report_id = $1, marked_duplicate_by = $2, marked_duplicate_at = NOW(), updated_at = NOW() WHERE id = $3",
    )
    .bind(payload.primary_report_id)
    .bind(user.id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    log_change(
        &mut *tx,
        id,
        "primary_report_id",
        prev_primary.map(|v| json!(v)),
        Some(json!(payload.primary_report_id)),
        Some(user.id),
        user.role.as_str(),
        "mark_duplicate",
        true,
    )
    .await?;
    log_audit(
        &mut *tx,
        AuditEntry {
            actor_id: Some(user.id),
            actor_username: Some(&user.username),
            actor_role: Some(user.role.as_str()),
            action: "report.marked_duplicate",
            target_type: "report",
            target_id: Some(&id.to_string()),
            result: "success",
            ip_address: Some(&ip),
            metadata: json!({"primary_report_id": payload.primary_report_id, "note": payload.note}),
        },
    )
    .await?;
    if notif_on {
        notify_user(
            &mut *tx,
            reporter_id,
            "report_duplicate",
            "Laporan Ditandai Duplikat",
            "Laporan Anda ditandai sebagai duplikat dari laporan utama yang sudah tercatat. Laporan Anda tetap tersimpan.",
            Some(&format!("/app/laporan/{id}")),
            Some(id),
        )
        .await?;
    }
    tx.commit().await?;

    Ok(Json(MessageResponse {
        message: "Laporan ditandai sebagai duplikat.".to_string(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/stats",
    responses((status = 200, description = "Statistik dashboard admin", body = AdminStatsResponse)),
    tag = "Admin"
)]
pub async fn admin_stats(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<StatsQuery>,
) -> ApiResult<Json<AdminStatsResponse>> {
    require_staff(&user)?;
    let period = q.period.as_deref().unwrap_or("monthly");
    let stats = get_admin_stats(&state.pool, period).await?;
    Ok(Json(stats))
}
