use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Executor, Postgres};
use std::collections::BTreeMap;
use utoipa::ToSchema;

use crate::domain::types::SlaHoursConfig;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AppSettings {
    pub app_name: String,
    pub school_name: String,
    pub sla_hours: SlaHoursConfig,
    pub upload_max_photos: usize,
    pub upload_max_file_mb: usize,
    pub resolution_confirm_hours: i64,
    pub edit_window_hours: i64,
    pub notifications_enabled: bool,
    pub lockout_max_attempts: i32,
    pub lockout_duration_minutes: i64,
    pub backup_retention_days: i64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            app_name: "SCH Care".to_string(),
            school_name: "Sekolah".to_string(),
            sla_hours: SlaHoursConfig::default(),
            upload_max_photos: 5,
            upload_max_file_mb: 5,
            resolution_confirm_hours: 72,
            edit_window_hours: 24,
            notifications_enabled: true,
            lockout_max_attempts: 5,
            lockout_duration_minutes: 15,
            backup_retention_days: 30,
        }
    }
}

pub async fn load_settings<'e, E>(executor: E) -> Result<AppSettings, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<(String, Value)> =
        sqlx::query_as("SELECT setting_key, value_json FROM system_settings")
            .fetch_all(executor)
            .await?;

    let map: BTreeMap<String, Value> = rows.into_iter().collect();
    let mut cfg = AppSettings::default();

    if let Some(v) = map.get("app_name").and_then(|v| v.as_str()) {
        cfg.app_name = v.to_string();
    }
    if let Some(v) = map.get("school_name").and_then(|v| v.as_str()) {
        cfg.school_name = v.to_string();
    }
    if let Some(v) = map.get("sla_hours") {
        if let Ok(sla) = serde_json::from_value::<SlaHoursConfig>(v.clone()) {
            cfg.sla_hours = sla;
        }
    }
    if let Some(v) = map.get("upload_max_photos").and_then(|v| v.as_u64()) {
        cfg.upload_max_photos = (v as usize).clamp(1, 10);
    }
    if let Some(v) = map.get("upload_max_file_mb").and_then(|v| v.as_u64()) {
        cfg.upload_max_file_mb = (v as usize).clamp(1, 20);
    }
    if let Some(v) = map.get("resolution_confirm_hours").and_then(|v| v.as_i64()) {
        cfg.resolution_confirm_hours = v.clamp(12, 336);
    }
    if let Some(v) = map.get("edit_window_hours").and_then(|v| v.as_i64()) {
        cfg.edit_window_hours = v.clamp(1, 168);
    }
    if let Some(v) = map.get("notifications_enabled").and_then(|v| v.as_bool()) {
        cfg.notifications_enabled = v;
    }
    if let Some(v) = map.get("lockout_max_attempts").and_then(|v| v.as_i64()) {
        cfg.lockout_max_attempts = (v as i32).clamp(3, 20);
    }
    if let Some(v) = map.get("lockout_duration_minutes").and_then(|v| v.as_i64()) {
        cfg.lockout_duration_minutes = v.clamp(1, 1440);
    }
    if let Some(v) = map.get("backup_retention_days").and_then(|v| v.as_i64()) {
        cfg.backup_retention_days = v.clamp(7, 365);
    }

    Ok(cfg)
}
