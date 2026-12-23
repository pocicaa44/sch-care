use serde_json::Value;
use sqlx::{Executor, PgPool, Postgres};
use uuid::Uuid;

pub struct AuditEntry<'a> {
    pub actor_id: Option<Uuid>,
    pub actor_username: Option<&'a str>,
    pub actor_role: Option<&'a str>,
    pub action: &'a str,
    pub target_type: &'a str,
    pub target_id: Option<&'a str>,
    pub result: &'a str,
    pub ip_address: Option<&'a str>,
    pub metadata: Value,
}

pub async fn log_audit<'e, E>(executor: E, entry: AuditEntry<'_>) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO audit_logs
            (actor_id, actor_username, actor_role, action, target_type, target_id, result, ip_address, metadata)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(entry.actor_id)
    .bind(entry.actor_username)
    .bind(entry.actor_role)
    .bind(entry.action)
    .bind(entry.target_type)
    .bind(entry.target_id)
    .bind(entry.result)
    .bind(entry.ip_address)
    .bind(entry.metadata)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn log_change<'e, E>(
    executor: E,
    report_id: Uuid,
    field_name: &str,
    before_value: Option<Value>,
    after_value: Option<Value>,
    actor_id: Option<Uuid>,
    actor_role: &str,
    change_type: &str,
    is_visible_to_student: bool,
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO report_change_history
            (report_id, field_name, before_value, after_value, actor_id, actor_role, change_type, is_visible_to_student)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(report_id)
    .bind(field_name)
    .bind(before_value)
    .bind(after_value)
    .bind(actor_id)
    .bind(actor_role)
    .bind(change_type)
    .bind(is_visible_to_student)
    .execute(executor)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn log_status_history<'e, E>(
    executor: E,
    report_id: Uuid,
    previous_status: Option<&str>,
    new_status: &str,
    actor_id: Option<Uuid>,
    actor_role: &str,
    public_note: Option<&str>,
    internal_reason: Option<&str>,
    is_public: bool,
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO report_status_history
            (report_id, previous_status, new_status, actor_id, actor_role, public_note, internal_reason, is_public)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(report_id)
    .bind(previous_status)
    .bind(new_status)
    .bind(actor_id)
    .bind(actor_role)
    .bind(public_note)
    .bind(internal_reason)
    .bind(is_public)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn notify_user<'e, E>(
    executor: E,
    recipient_id: Uuid,
    event_type: &str,
    title: &str,
    body: &str,
    link_url: Option<&str>,
    report_id: Option<Uuid>,
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO notifications (recipient_id, event_type, title, body, link_url, report_id)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(recipient_id)
    .bind(event_type)
    .bind(title)
    .bind(body)
    .bind(link_url)
    .bind(report_id)
    .execute(executor)
    .await?;
    Ok(())
}

/// Sends a privacy-safe notification to all active admins & superadmins without
/// exposing private/sensitive report titles inside notification bodies (PRD 17).
pub async fn notify_all_staff<'e, E>(
    executor: E,
    event_type: &str,
    title: &str,
    body: &str,
    link_url: &str,
    report_id: Uuid,
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO notifications (recipient_id, event_type, title, body, link_url, report_id)
        SELECT id, $1, $2, $3, $4, $5
        FROM users
        WHERE role IN ('admin', 'superadmin') AND is_active = TRUE
        "#,
    )
    .bind(event_type)
    .bind(title)
    .bind(body)
    .bind(link_url)
    .bind(report_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn notifications_enabled(pool: &PgPool) -> bool {
    sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT value_json FROM system_settings WHERE setting_key = 'notifications_enabled'",
    )
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .and_then(|v| v.as_bool())
    .unwrap_or(true)
}
