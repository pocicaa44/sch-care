use chrono::{DateTime, Duration, Utc};

use super::types::{ObjectionType, ReportStatus, Role};

/// Explicit staff-driven status transitions per PRD 7.2, 7.3, 7.5.
/// Resolution (`selesai`) and rejection (`ditolak`) go through dedicated endpoints
/// requiring evidence/no-photo reason or rejection reason respectively.
pub fn can_staff_transition(from: ReportStatus, to: ReportStatus) -> bool {
    use ReportStatus::*;
    matches!(
        (from, to),
        (Menunggu, Ditinjau)
            | (Menunggu, Diproses)
            | (Menunggu, Ditolak)
            | (Ditinjau, Diproses)
            | (Ditinjau, Selesai)
            | (Ditinjau, Ditolak)
            | (Diproses, Selesai)
            | (Diproses, Ditolak)
    )
}

/// Student edit rule (PRD 6.4):
/// allowed only within edit_window_hours (default 24h), while status is Menunggu,
/// not soft-deleted, and not in an active objection review.
pub fn can_student_edit(
    status: ReportStatus,
    created_at: DateTime<Utc>,
    now: DateTime<Utc>,
    edit_window_hours: i64,
    is_deleted_by_student: bool,
    has_open_objection: bool,
) -> bool {
    if is_deleted_by_student || has_open_objection || status != ReportStatus::Menunggu {
        return false;
    }
    now < created_at + Duration::hours(edit_window_hours)
}

/// Student soft-delete rule (PRD 6.5):
/// allowed only when status is Selesai or Ditolak and not already soft-deleted.
pub fn can_student_soft_delete(status: ReportStatus, is_deleted_by_student: bool) -> bool {
    !is_deleted_by_student && status.is_closed()
}

/// Student resolution confirmation or objection (PRD 7.4):
/// valid while status is Selesai, confirmation_status is pending, and within 3x24h window.
pub fn can_student_confirm_resolution(
    status: ReportStatus,
    confirmation_status: &str,
    confirmation_deadline: DateTime<Utc>,
    now: DateTime<Utc>,
) -> bool {
    status == ReportStatus::Selesai
        && confirmation_status == "pending"
        && now <= confirmation_deadline
}

/// Target status after student files an objection (PRD 7.2-7.4).
pub fn status_after_objection(kind: ObjectionType) -> ReportStatus {
    match kind {
        ObjectionType::Resolution => ReportStatus::Diproses,
        ObjectionType::Rejection => ReportStatus::Ditinjau,
    }
}

pub fn can_student_object_rejection(
    status: ReportStatus,
    is_deleted_by_student: bool,
    has_open_rejection_objection: bool,
) -> bool {
    !is_deleted_by_student && status == ReportStatus::Ditolak && !has_open_rejection_objection
}

/// Two-way limited communication (PRD 8):
/// admin/superadmin may start a thread; student may only reply once staff has sent a message.
pub fn can_send_message(role: Role, staff_message_count: i64, is_deleted_by_student: bool) -> bool {
    if role.is_staff() {
        return true;
    }
    !is_deleted_by_student && staff_message_count > 0
}

/// Visibility & attachment access control (PRD 6.2, 6.3, 11, 14).
pub fn can_view_report(
    viewer_id: uuid::Uuid,
    viewer_role: Role,
    reporter_id: uuid::Uuid,
    visibility: &str,
    category_is_sensitive: bool,
    is_deleted_by_student: bool,
) -> bool {
    if viewer_role.is_staff() {
        return true;
    }
    if viewer_id == reporter_id {
        return !is_deleted_by_student;
    }
    !is_deleted_by_student && visibility == "public" && !category_is_sensitive
}

pub fn can_view_attachment(
    viewer_id: uuid::Uuid,
    viewer_role: Role,
    reporter_id: uuid::Uuid,
    visibility: &str,
    category_is_sensitive: bool,
    is_deleted_by_student: bool,
    kind: &str,
) -> bool {
    if viewer_role.is_staff() {
        return true;
    }
    if viewer_id == reporter_id {
        return !is_deleted_by_student;
    }
    // Public feed exposes only initial report photos on non-sensitive public reports.
    kind == "report" && !is_deleted_by_student && visibility == "public" && !category_is_sensitive
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn staff_transitions_follow_prd() {
        use ReportStatus::*;
        assert!(can_staff_transition(Menunggu, Ditinjau));
        assert!(can_staff_transition(Menunggu, Diproses));
        assert!(can_staff_transition(Menunggu, Ditolak));
        assert!(!can_staff_transition(Menunggu, Selesai));
        assert!(can_staff_transition(Ditinjau, Selesai));
        assert!(can_staff_transition(Diproses, Selesai));
        assert!(can_staff_transition(Diproses, Ditolak));
        assert!(!can_staff_transition(Selesai, Ditolak));
        assert!(!can_staff_transition(Ditolak, Selesai));
        assert!(!can_staff_transition(Selesai, Diproses));
    }

    #[test]
    fn student_edit_window_and_status() {
        let now = Utc::now();
        assert!(can_student_edit(
            ReportStatus::Menunggu,
            now - Duration::hours(23),
            now,
            24,
            false,
            false
        ));
        assert!(!can_student_edit(
            ReportStatus::Menunggu,
            now - Duration::hours(24),
            now,
            24,
            false,
            false
        ));
        assert!(!can_student_edit(
            ReportStatus::Ditinjau,
            now - Duration::hours(1),
            now,
            24,
            false,
            false
        ));
        assert!(!can_student_edit(
            ReportStatus::Menunggu,
            now - Duration::hours(1),
            now,
            24,
            false,
            true
        ));
    }

    #[test]
    fn student_delete_only_when_closed() {
        assert!(!can_student_soft_delete(ReportStatus::Menunggu, false));
        assert!(!can_student_soft_delete(ReportStatus::Ditinjau, false));
        assert!(!can_student_soft_delete(ReportStatus::Diproses, false));
        assert!(can_student_soft_delete(ReportStatus::Selesai, false));
        assert!(can_student_soft_delete(ReportStatus::Ditolak, false));
        assert!(!can_student_soft_delete(ReportStatus::Selesai, true));
    }

    #[test]
    fn student_message_requires_prior_staff_message() {
        assert!(!can_send_message(Role::Student, 0, false));
        assert!(can_send_message(Role::Student, 1, false));
        assert!(!can_send_message(Role::Student, 1, true));
        assert!(can_send_message(Role::Admin, 0, false));
        assert!(can_send_message(Role::Superadmin, 0, true));
    }

    #[test]
    fn sensitive_and_internal_attachments_are_private() {
        let owner = Uuid::new_v4();
        let other = Uuid::new_v4();
        assert!(can_view_attachment(
            other,
            Role::Student,
            owner,
            "public",
            false,
            false,
            "report"
        ));
        assert!(!can_view_attachment(
            other,
            Role::Student,
            owner,
            "public",
            false,
            false,
            "resolution"
        ));
        assert!(!can_view_attachment(
            other,
            Role::Student,
            owner,
            "public",
            false,
            false,
            "response"
        ));
        assert!(!can_view_attachment(
            other,
            Role::Student,
            owner,
            "public",
            true,
            false,
            "report"
        ));
        assert!(!can_view_attachment(
            other,
            Role::Student,
            owner,
            "private",
            false,
            false,
            "report"
        ));
        assert!(can_view_attachment(
            owner,
            Role::Student,
            owner,
            "private",
            true,
            false,
            "resolution"
        ));
        assert!(can_view_attachment(
            Uuid::new_v4(),
            Role::Admin,
            owner,
            "private",
            true,
            true,
            "response"
        ));
    }
}
