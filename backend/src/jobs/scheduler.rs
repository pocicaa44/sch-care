use chrono::Utc;
use serde_json::json;
use sqlx::FromRow;
use std::time::Duration;
use uuid::Uuid;

use crate::state::AppState;

const ADVISORY_LOCK_KEY: i64 = 7_342_026_122_301;

#[derive(Debug, FromRow)]
struct ExpiredResolutionRow {
    resolution_id: Uuid,
    report_id: Uuid,
    reporter_id: Uuid,
    report_title: String,
}

/// Spawns the lightweight background task for:
///
/// 1) Auto-confirming `Selesai` resolutions past their 3x24h confirmation deadline (PRD 7.4).
/// 2) Cleaning up expired sessions.
///
/// Guarded with PostgreSQL advisory locks so overlapping runs never double-execute.
pub fn spawn_scheduler(state: AppState, mut shutdown: tokio::sync::watch::Receiver<bool>) {
    let interval_mins = state.config.auto_confirm_interval_minutes;
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(interval_mins * 60));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    if let Err(err) = run_maintenance_cycle(&state).await {
                        tracing::error!(error = %err, "scheduled maintenance cycle failed");
                    }
                }
                res = shutdown.changed() => {
                    if res.is_err() || *shutdown.borrow() {
                        tracing::info!("scheduler shutting down gracefully");
                        break;
                    }
                }
            }
        }
    });
}

pub async fn run_maintenance_cycle(state: &AppState) -> Result<(), sqlx::Error> {
    let mut tx = state.pool.begin().await?;
    let locked: (bool,) = sqlx::query_as("SELECT pg_try_advisory_xact_lock($1)")
        .bind(ADVISORY_LOCK_KEY)
        .fetch_one(&mut *tx)
        .await?;
    if !locked.0 {
        tx.rollback().await?;
        return Ok(());
    }

    // Remove expired sessions first to keep the table lean on low-resource storage.
    let purged = sqlx::query("DELETE FROM sessions WHERE expires_at <= NOW()")
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if purged > 0 {
        tracing::info!(purged, "expired sessions removed");
    }

    let due: Vec<ExpiredResolutionRow> = sqlx::query_as(
        r#"
        SELECT rr.id AS resolution_id, rr.report_id, r.reporter_id, r.title AS report_title
        FROM report_resolutions rr
        JOIN reports r ON r.id = rr.report_id
        WHERE rr.confirmation_status = 'pending'
          AND rr.confirmation_deadline <= NOW()
          AND r.status = 'selesai'
        FOR UPDATE OF rr SKIP LOCKED
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    let now = Utc::now();
    for item in &due {
        sqlx::query(
            "UPDATE report_resolutions SET confirmation_status = 'confirmed_auto', confirmed_at = $1 WHERE id = $2",
        )
        .bind(now)
        .bind(item.resolution_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO report_status_history
                (report_id, previous_status, new_status, actor_id, actor_role, public_note, is_public)
            VALUES ($1, 'selesai', 'selesai', NULL, 'system', 'Penyelesaian dikonfirmasi otomatis setelah batas waktu keberatan berakhir.', TRUE)
            "#,
        )
        .bind(item.report_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO report_change_history
                (report_id, field_name, before_value, after_value, actor_id, actor_role, change_type, is_visible_to_student)
            VALUES ($1, 'resolution_confirmation', $2, $3, NULL, 'system', 'auto_confirm_resolution', TRUE)
            "#,
        )
        .bind(item.report_id)
        .bind(json!("pending"))
        .bind(json!("confirmed_auto"))
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO audit_logs
                (actor_id, actor_username, actor_role, action, target_type, target_id, result, metadata)
            VALUES (NULL, 'system', 'system', 'resolution.auto_confirmed', 'report', $1, 'success', $2)
            "#,
        )
        .bind(item.report_id.to_string())
        .bind(json!({"resolution_id": item.resolution_id}))
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO notifications
                (recipient_id, event_type, title, body, link_url, report_id)
            VALUES ($1, 'resolution_auto_confirmed', 'Penyelesaian Dikonfirmasi Otomatis', $2, $3, $4)
            "#,
        )
        .bind(item.reporter_id)
        .bind(format!(
            "Laporan \"{}\" telah dikonfirmasi selesai secara otomatis karena melewati batas waktu keberatan.",
            item.report_title
        ))
        .bind(format!("/app/laporan/{}", item.report_id))
        .bind(item.report_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    if !due.is_empty() {
        tracing::info!(
            count = due.len(),
            "auto-confirmed expired report resolutions"
        );
    }
    Ok(())
}
