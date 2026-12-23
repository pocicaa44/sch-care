use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use super::types::{Priority, ReportStatus, SlaHoursConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SlaState {
    OnTrack,
    NearDue,
    Overdue,
    Met,
    Breached,
    Stopped,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SlaSummary {
    pub state: SlaState,
    pub is_overdue: bool,
    pub is_near_due: bool,
    pub remaining_seconds: i64,
}

/// Computes the 24/7 calendar-hour SLA deadline anchored at report creation (PRD 12.2).
pub fn calculate_due_at(
    created_at: DateTime<Utc>,
    priority: Priority,
    cfg: &SlaHoursConfig,
) -> DateTime<Utc> {
    created_at + Duration::hours(cfg.hours_for(priority).max(1))
}

/// Summarizes SLA status. Near-due threshold is 25% of target duration (min 2h, max 24h).
pub fn evaluate_sla(
    status: ReportStatus,
    priority: Priority,
    created_at: DateTime<Utc>,
    sla_due_at: DateTime<Utc>,
    status_changed_at: DateTime<Utc>,
    now: DateTime<Utc>,
    cfg: &SlaHoursConfig,
) -> SlaSummary {
    let target_secs = cfg.hours_for(priority).max(1) * 3600;
    let near_threshold = (target_secs / 4).clamp(7200, 86_400);

    if status == ReportStatus::Selesai {
        let on_time = status_changed_at <= sla_due_at;
        let _ = created_at;
        return SlaSummary {
            state: if on_time {
                SlaState::Met
            } else {
                SlaState::Breached
            },
            is_overdue: !on_time,
            is_near_due: false,
            remaining_seconds: (sla_due_at - status_changed_at).num_seconds(),
        };
    }

    if status == ReportStatus::Ditolak {
        return SlaSummary {
            state: SlaState::Stopped,
            is_overdue: false,
            is_near_due: false,
            remaining_seconds: 0,
        };
    }

    let remaining = (sla_due_at - now).num_seconds();
    if remaining < 0 {
        SlaSummary {
            state: SlaState::Overdue,
            is_overdue: true,
            is_near_due: false,
            remaining_seconds: remaining,
        }
    } else if remaining <= near_threshold {
        SlaSummary {
            state: SlaState::NearDue,
            is_overdue: false,
            is_near_due: true,
            remaining_seconds: remaining,
        }
    } else {
        SlaSummary {
            state: SlaState::OnTrack,
            is_overdue: false,
            is_near_due: false,
            remaining_seconds: remaining,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sla_due_and_states() {
        let cfg = SlaHoursConfig::default();
        let created = Utc::now() - Duration::hours(25);
        let due = calculate_due_at(created, Priority::Darurat, &cfg);
        let s = evaluate_sla(
            ReportStatus::Diproses,
            Priority::Darurat,
            created,
            due,
            created,
            Utc::now(),
            &cfg,
        );
        assert_eq!(s.state, SlaState::Overdue);
        assert!(s.is_overdue);

        let created2 = Utc::now() - Duration::hours(20);
        let due2 = calculate_due_at(created2, Priority::Darurat, &cfg);
        let s2 = evaluate_sla(
            ReportStatus::Menunggu,
            Priority::Darurat,
            created2,
            due2,
            created2,
            Utc::now(),
            &cfg,
        );
        assert_eq!(s2.state, SlaState::NearDue);
        assert!(s2.is_near_due);

        let s3 = evaluate_sla(
            ReportStatus::Selesai,
            Priority::Darurat,
            created2,
            due2,
            created2 + Duration::hours(12),
            Utc::now(),
            &cfg,
        );
        assert_eq!(s3.state, SlaState::Met);
        assert!(!s3.is_overdue);
    }
}
