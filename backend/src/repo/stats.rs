use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct BucketCount {
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct WatchlistReportItem {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub sla_due_at: DateTime<Utc>,
    pub category_name: String,
    pub location_name: String,
    pub created_at: DateTime<Utc>,
    pub is_duplicate: bool,
    pub is_read_by_admin: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminStatsResponse {
    pub definition_note: String,
    pub total_reports: i64,
    pub primary_reports: i64,
    pub duplicate_reports: i64,
    pub soft_deleted_reports: i64,
    pub waiting: i64,
    pub reviewed: i64,
    pub in_progress: i64,
    pub resolved: i64,
    pub rejected: i64,
    pub emergency_open: i64,
    pub overdue_open: i64,
    pub near_due_open: i64,
    pub completion_rate_pct: f64,
    pub sla_compliance_pct: f64,
    pub avg_response_hours: Option<f64>,
    pub avg_resolution_hours: Option<f64>,
    pub trend_period: String,
    pub trend: Vec<BucketCount>,
    pub by_location: Vec<BucketCount>,
    pub by_category: Vec<BucketCount>,
    pub by_priority: Vec<BucketCount>,
    pub recent_reports: Vec<WatchlistReportItem>,
    pub urgent_and_overdue: Vec<WatchlistReportItem>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct RoleCountRow {
    pub role: String,
    pub is_active: bool,
    pub count: i64,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct LatestBackupSummary {
    pub id: Uuid,
    pub backup_type: String,
    pub result: String,
    pub integrity_status: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema, FromRow)]
pub struct RecentAuditSummary {
    pub id: Uuid,
    pub actor_username: Option<String>,
    pub action: String,
    pub target_type: String,
    pub result: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SuperadminOverviewResponse {
    pub operational: AdminStatsResponse,
    pub users_by_role: Vec<RoleCountRow>,
    pub latest_backup: Option<LatestBackupSummary>,
    pub recent_audits: Vec<RecentAuditSummary>,
}

#[derive(Debug, FromRow)]
struct TotalsRow {
    total_reports: i64,
    primary_reports: i64,
    duplicate_reports: i64,
    soft_deleted_reports: i64,
    waiting: i64,
    reviewed: i64,
    in_progress: i64,
    resolved: i64,
    rejected: i64,
    emergency_open: i64,
    overdue_open: i64,
    near_due_open: i64,
    sla_met_resolved: i64,
    avg_response_hours: Option<f64>,
    avg_resolution_hours: Option<f64>,
}

pub async fn get_admin_stats(
    pool: &PgPool,
    period: &str,
) -> Result<AdminStatsResponse, sqlx::Error> {
    let totals: TotalsRow = sqlx::query_as(
        r#"
        SELECT
            COUNT(*)::bigint AS total_reports,
            COUNT(*) FILTER (WHERE primary_report_id IS NULL)::bigint AS primary_reports,
            COUNT(*) FILTER (WHERE primary_report_id IS NOT NULL)::bigint AS duplicate_reports,
            COUNT(*) FILTER (WHERE deleted_by_student_at IS NOT NULL)::bigint AS soft_deleted_reports,
            COUNT(*) FILTER (WHERE status = 'menunggu')::bigint AS waiting,
            COUNT(*) FILTER (WHERE status = 'ditinjau')::bigint AS reviewed,
            COUNT(*) FILTER (WHERE status = 'diproses')::bigint AS in_progress,
            COUNT(*) FILTER (WHERE status = 'selesai')::bigint AS resolved,
            COUNT(*) FILTER (WHERE status = 'ditolak')::bigint AS rejected,
            COUNT(*) FILTER (WHERE priority = 'darurat' AND status NOT IN ('selesai', 'ditolak'))::bigint AS emergency_open,
            COUNT(*) FILTER (WHERE status NOT IN ('selesai', 'ditolak') AND sla_due_at < NOW())::bigint AS overdue_open,
            COUNT(*) FILTER (
                WHERE status NOT IN ('selesai', 'ditolak')
                  AND sla_due_at >= NOW()
                  AND sla_due_at <= NOW() + INTERVAL '24 hours'
            )::bigint AS near_due_open,
            COUNT(*) FILTER (WHERE status = 'selesai' AND status_changed_at <= sla_due_at)::bigint AS sla_met_resolved,
            AVG(EXTRACT(EPOCH FROM (first_handled_at - created_at)) / 3600.0)
                FILTER (WHERE first_handled_at IS NOT NULL)::float8 AS avg_response_hours,
            AVG(EXTRACT(EPOCH FROM (status_changed_at - created_at)) / 3600.0)
                FILTER (WHERE status = 'selesai')::float8 AS avg_resolution_hours
        FROM reports
        "#,
    )
    .fetch_one(pool)
    .await?;

    let completion_rate_pct = if totals.primary_reports > 0 {
        ((totals.resolved as f64 / totals.primary_reports as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let sla_compliance_pct = if totals.resolved > 0 {
        ((totals.sla_met_resolved as f64 / totals.resolved as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let (norm_period, trend_sql) = match period {
        "daily" => (
            "daily",
            r#"
            SELECT TO_CHAR(d.bucket AT TIME ZONE 'Asia/Jakarta', 'DD Mon') AS label,
                   COALESCE(COUNT(r.id), 0)::bigint AS count
            FROM generate_series(
                DATE_TRUNC('day', NOW() AT TIME ZONE 'Asia/Jakarta') - INTERVAL '13 days',
                DATE_TRUNC('day', NOW() AT TIME ZONE 'Asia/Jakarta'),
                INTERVAL '1 day'
            ) AS d(bucket)
            LEFT JOIN reports r
                ON DATE_TRUNC('day', r.created_at AT TIME ZONE 'Asia/Jakarta') = d.bucket
            GROUP BY d.bucket
            ORDER BY d.bucket ASC
            "#,
        ),
        "weekly" => (
            "weekly",
            r#"
            SELECT TO_CHAR(d.bucket AT TIME ZONE 'Asia/Jakarta', '"M"IW DD/MM') AS label,
                   COALESCE(COUNT(r.id), 0)::bigint AS count
            FROM generate_series(
                DATE_TRUNC('week', NOW() AT TIME ZONE 'Asia/Jakarta') - INTERVAL '7 weeks',
                DATE_TRUNC('week', NOW() AT TIME ZONE 'Asia/Jakarta'),
                INTERVAL '1 week'
            ) AS d(bucket)
            LEFT JOIN reports r
                ON DATE_TRUNC('week', r.created_at AT TIME ZONE 'Asia/Jakarta') = d.bucket
            GROUP BY d.bucket
            ORDER BY d.bucket ASC
            "#,
        ),
        _ => (
            "monthly",
            r#"
            SELECT TO_CHAR(d.bucket AT TIME ZONE 'Asia/Jakarta', 'Mon YYYY') AS label,
                   COALESCE(COUNT(r.id), 0)::bigint AS count
            FROM generate_series(
                DATE_TRUNC('month', NOW() AT TIME ZONE 'Asia/Jakarta') - INTERVAL '5 months',
                DATE_TRUNC('month', NOW() AT TIME ZONE 'Asia/Jakarta'),
                INTERVAL '1 month'
            ) AS d(bucket)
            LEFT JOIN reports r
                ON DATE_TRUNC('month', r.created_at AT TIME ZONE 'Asia/Jakarta') = d.bucket
            GROUP BY d.bucket
            ORDER BY d.bucket ASC
            "#,
        ),
    };

    let trend: Vec<BucketCount> = sqlx::query_as(trend_sql).fetch_all(pool).await?;

    let by_location: Vec<BucketCount> = sqlx::query_as(
        r#"
        SELECT l.name AS label, COUNT(r.id)::bigint AS count
        FROM locations l
        LEFT JOIN reports r ON r.location_id = l.id
        GROUP BY l.id, l.name
        HAVING COUNT(r.id) > 0
        ORDER BY count DESC, l.name ASC
        LIMIT 10
        "#,
    )
    .fetch_all(pool)
    .await?;

    let by_category: Vec<BucketCount> = sqlx::query_as(
        r#"
        SELECT c.name AS label, COUNT(r.id)::bigint AS count
        FROM categories c
        LEFT JOIN reports r ON r.category_id = c.id
        GROUP BY c.id, c.name
        HAVING COUNT(r.id) > 0
        ORDER BY count DESC, c.name ASC
        LIMIT 10
        "#,
    )
    .fetch_all(pool)
    .await?;

    let by_priority: Vec<BucketCount> = sqlx::query_as(
        r#"
        SELECT priority AS label, COUNT(*)::bigint AS count
        FROM reports
        GROUP BY priority
        ORDER BY CASE priority
            WHEN 'darurat' THEN 1
            WHEN 'tinggi' THEN 2
            WHEN 'sedang' THEN 3
            ELSE 4
        END
        "#,
    )
    .fetch_all(pool)
    .await?;

    let recent_reports: Vec<WatchlistReportItem> = sqlx::query_as(
        r#"
        SELECT r.id, r.title, r.status, r.priority, r.sla_due_at,
               c.name AS category_name, l.name AS location_name, r.created_at,
               (r.primary_report_id IS NOT NULL) AS is_duplicate,
               r.is_read_by_admin
        FROM reports r
        JOIN categories c ON c.id = r.category_id
        JOIN locations l ON l.id = r.location_id
        ORDER BY r.created_at DESC
        LIMIT 8
        "#,
    )
    .fetch_all(pool)
    .await?;

    let urgent_and_overdue: Vec<WatchlistReportItem> = sqlx::query_as(
        r#"
        SELECT r.id, r.title, r.status, r.priority, r.sla_due_at,
               c.name AS category_name, l.name AS location_name, r.created_at,
               (r.primary_report_id IS NOT NULL) AS is_duplicate,
               r.is_read_by_admin
        FROM reports r
        JOIN categories c ON c.id = r.category_id
        JOIN locations l ON l.id = r.location_id
        WHERE r.status NOT IN ('selesai', 'ditolak')
          AND (r.priority = 'darurat' OR r.sla_due_at <= NOW() + INTERVAL '24 hours')
        ORDER BY
            CASE WHEN r.sla_due_at < NOW() THEN 0 ELSE 1 END,
            CASE r.priority WHEN 'darurat' THEN 0 WHEN 'tinggi' THEN 1 WHEN 'sedang' THEN 2 ELSE 3 END,
            r.sla_due_at ASC
        LIMIT 10
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(AdminStatsResponse {
        definition_note: "Total mencakup seluruh laporan termasuk duplikat dan soft-deleted; persentase penyelesaian dihitung dari laporan utama (non-duplikat).".to_string(),
        total_reports: totals.total_reports,
        primary_reports: totals.primary_reports,
        duplicate_reports: totals.duplicate_reports,
        soft_deleted_reports: totals.soft_deleted_reports,
        waiting: totals.waiting,
        reviewed: totals.reviewed,
        in_progress: totals.in_progress,
        resolved: totals.resolved,
        rejected: totals.rejected,
        emergency_open: totals.emergency_open,
        overdue_open: totals.overdue_open,
        near_due_open: totals.near_due_open,
        completion_rate_pct,
        sla_compliance_pct,
        avg_response_hours: totals.avg_response_hours.map(|v| (v * 10.0).round() / 10.0),
        avg_resolution_hours: totals.avg_resolution_hours.map(|v| (v * 10.0).round() / 10.0),
        trend_period: norm_period.to_string(),
        trend,
        by_location,
        by_category,
        by_priority,
        recent_reports,
        urgent_and_overdue,
    })
}

pub async fn get_superadmin_overview(
    pool: &PgPool,
    period: &str,
) -> Result<SuperadminOverviewResponse, sqlx::Error> {
    let operational = get_admin_stats(pool, period).await?;
    let users_by_role: Vec<RoleCountRow> = sqlx::query_as(
        "SELECT role, is_active, COUNT(*)::bigint AS count FROM users GROUP BY role, is_active ORDER BY role, is_active DESC",
    )
    .fetch_all(pool)
    .await?;

    let latest_backup: Option<LatestBackupSummary> = sqlx::query_as(
        "SELECT id, backup_type, result, integrity_status, started_at, finished_at, size_bytes FROM backup_records ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;

    let recent_audits: Vec<RecentAuditSummary> = sqlx::query_as(
        "SELECT id, actor_username, action, target_type, result, created_at FROM audit_logs ORDER BY created_at DESC LIMIT 10",
    )
    .fetch_all(pool)
    .await?;

    Ok(SuperadminOverviewResponse {
        operational,
        users_by_role,
        latest_backup,
        recent_audits,
    })
}
