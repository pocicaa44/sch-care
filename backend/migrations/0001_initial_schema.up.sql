-- SCH Care initial PostgreSQL schema (PRD v1.0)
-- Requires PostgreSQL 15+ (Debian 13 ships PostgreSQL 17).

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- ---------------------------------------------------------------------------
-- Users & Sessions
-- ---------------------------------------------------------------------------
CREATE TABLE users (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username                VARCHAR(64) NOT NULL,
    name                    VARCHAR(120) NOT NULL,
    password_hash           TEXT NOT NULL,
    role                    VARCHAR(16) NOT NULL CHECK (role IN ('student', 'admin', 'superadmin')),
    is_active               BOOLEAN NOT NULL DEFAULT TRUE,
    must_change_password    BOOLEAN NOT NULL DEFAULT TRUE,
    failed_login_attempts   INTEGER NOT NULL DEFAULT 0 CHECK (failed_login_attempts >= 0),
    locked_until            TIMESTAMPTZ,
    last_login_at           TIMESTAMPTZ,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT users_username_format CHECK (username ~ '^[a-z0-9._-]{3,64}$')
);

-- Inactive usernames must remain permanently reserved (PRD 5.5).
CREATE UNIQUE INDEX idx_users_username_lower ON users (LOWER(username));
CREATE INDEX idx_users_role_active ON users (role, is_active);

CREATE TABLE sessions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    token_hash      CHAR(64) NOT NULL UNIQUE,
    csrf_token      CHAR(64) NOT NULL,
    user_id         UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    ip_address      VARCHAR(64),
    user_agent      VARCHAR(255),
    expires_at      TIMESTAMPTZ NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sessions_user_id ON sessions (user_id);
CREATE INDEX idx_sessions_expires_at ON sessions (expires_at);

-- ---------------------------------------------------------------------------
-- Catalog: Categories & Locations
-- ---------------------------------------------------------------------------
CREATE TABLE categories (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name            VARCHAR(100) NOT NULL,
    description     TEXT,
    is_sensitive    BOOLEAN NOT NULL DEFAULT FALSE,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX idx_categories_name_lower ON categories (LOWER(name));
CREATE INDEX idx_categories_active ON categories (is_active, is_sensitive);

CREATE TABLE locations (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name            VARCHAR(120) NOT NULL,
    description     TEXT,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX idx_locations_name_lower ON locations (LOWER(name));
CREATE INDEX idx_locations_active ON locations (is_active);

-- ---------------------------------------------------------------------------
-- Reports & Workflow
-- ---------------------------------------------------------------------------
CREATE TABLE reports (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reporter_id             UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    category_id             UUID NOT NULL REFERENCES categories(id) ON DELETE RESTRICT,
    location_id             UUID NOT NULL REFERENCES locations(id) ON DELETE RESTRICT,
    title                   VARCHAR(160) NOT NULL,
    description             TEXT NOT NULL,
    visibility              VARCHAR(16) NOT NULL CHECK (visibility IN ('public', 'private')),
    status                  VARCHAR(16) NOT NULL DEFAULT 'menunggu'
                                CHECK (status IN ('menunggu', 'ditinjau', 'diproses', 'selesai', 'ditolak')),
    priority                VARCHAR(16) NOT NULL DEFAULT 'sedang'
                                CHECK (priority IN ('rendah', 'sedang', 'tinggi', 'darurat')),
    sla_due_at              TIMESTAMPTZ NOT NULL,
    is_read_by_admin        BOOLEAN NOT NULL DEFAULT FALSE,
    first_handled_at        TIMESTAMPTZ,
    status_changed_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    rejection_reason        TEXT,
    primary_report_id       UUID REFERENCES reports(id) ON DELETE RESTRICT,
    marked_duplicate_by     UUID REFERENCES users(id) ON DELETE RESTRICT,
    marked_duplicate_at     TIMESTAMPTZ,
    deleted_by_student_at   TIMESTAMPTZ,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT reports_no_self_duplicate CHECK (primary_report_id IS NULL OR primary_report_id <> id),
    CONSTRAINT reports_rejection_reason_required CHECK (
        status <> 'ditolak' OR (rejection_reason IS NOT NULL AND LENGTH(TRIM(rejection_reason)) > 0)
    )
);

CREATE INDEX idx_reports_public_feed ON reports (created_at DESC)
    WHERE visibility = 'public' AND deleted_by_student_at IS NULL;
CREATE INDEX idx_reports_reporter ON reports (reporter_id, created_at DESC);
CREATE INDEX idx_reports_status_priority_sla ON reports (status, priority, sla_due_at);
CREATE INDEX idx_reports_category ON reports (category_id);
CREATE INDEX idx_reports_location ON reports (location_id);
CREATE INDEX idx_reports_created_at ON reports (created_at DESC);
CREATE INDEX idx_reports_primary ON reports (primary_report_id) WHERE primary_report_id IS NOT NULL;
CREATE INDEX idx_reports_unread ON reports (is_read_by_admin) WHERE is_read_by_admin = FALSE;

-- Full-text-friendly trigram-free search works cleanly on small/medium school datasets
-- using LOWER() / ILIKE; GIN tsvector index keeps searches fast without extensions.
CREATE INDEX idx_reports_search ON reports USING GIN (
    to_tsvector('simple', COALESCE(title, '') || ' ' || COALESCE(description, ''))
);

CREATE TABLE report_attachments (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id       UUID NOT NULL REFERENCES reports(id) ON DELETE RESTRICT,
    uploaded_by     UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    kind            VARCHAR(16) NOT NULL CHECK (kind IN ('report', 'resolution', 'response')),
    storage_key     VARCHAR(255) NOT NULL UNIQUE,
    thumb_key       VARCHAR(255) NOT NULL UNIQUE,
    mime_type       VARCHAR(64) NOT NULL DEFAULT 'image/webp',
    original_size   INTEGER NOT NULL CHECK (original_size > 0),
    stored_size     INTEGER NOT NULL CHECK (stored_size > 0),
    width           INTEGER NOT NULL CHECK (width > 0),
    height          INTEGER NOT NULL CHECK (height > 0),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_report_attachments_report ON report_attachments (report_id, kind);

CREATE TABLE report_messages (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id       UUID NOT NULL REFERENCES reports(id) ON DELETE RESTRICT,
    sender_id       UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    sender_role     VARCHAR(16) NOT NULL CHECK (sender_role IN ('student', 'admin', 'superadmin')),
    body            TEXT NOT NULL,
    is_info_request BOOLEAN NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_report_messages_report ON report_messages (report_id, created_at ASC);

CREATE TABLE report_message_attachments (
    message_id      UUID NOT NULL REFERENCES report_messages(id) ON DELETE CASCADE,
    attachment_id   UUID NOT NULL REFERENCES report_attachments(id) ON DELETE CASCADE,
    PRIMARY KEY (message_id, attachment_id)
);

CREATE TABLE report_status_history (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id       UUID NOT NULL REFERENCES reports(id) ON DELETE RESTRICT,
    previous_status VARCHAR(16),
    new_status      VARCHAR(16) NOT NULL CHECK (new_status IN ('menunggu', 'ditinjau', 'diproses', 'selesai', 'ditolak')),
    actor_id        UUID REFERENCES users(id) ON DELETE RESTRICT,
    actor_role      VARCHAR(16) NOT NULL CHECK (actor_role IN ('student', 'admin', 'superadmin', 'system')),
    public_note     TEXT,
    internal_reason TEXT,
    is_public       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_report_status_history_report ON report_status_history (report_id, created_at ASC);

CREATE TABLE report_resolutions (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id               UUID NOT NULL REFERENCES reports(id) ON DELETE RESTRICT,
    submitted_by            UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    note                    TEXT,
    no_photo_reason         TEXT,
    confirmation_status     VARCHAR(24) NOT NULL DEFAULT 'pending'
                                CHECK (confirmation_status IN ('pending', 'confirmed_manual', 'confirmed_auto', 'objected')),
    confirmation_deadline   TIMESTAMPTZ NOT NULL,
    confirmed_at            TIMESTAMPTZ,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_report_resolutions_report ON report_resolutions (report_id, created_at DESC);
CREATE INDEX idx_report_resolutions_pending_deadline ON report_resolutions (confirmation_deadline)
    WHERE confirmation_status = 'pending';

CREATE TABLE report_resolution_attachments (
    resolution_id   UUID NOT NULL REFERENCES report_resolutions(id) ON DELETE CASCADE,
    attachment_id   UUID NOT NULL REFERENCES report_attachments(id) ON DELETE CASCADE,
    PRIMARY KEY (resolution_id, attachment_id)
);

CREATE TABLE report_objections (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id       UUID NOT NULL REFERENCES reports(id) ON DELETE RESTRICT,
    objection_type  VARCHAR(16) NOT NULL CHECK (objection_type IN ('resolution', 'rejection')),
    reason          TEXT NOT NULL,
    actor_id        UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    status          VARCHAR(16) NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'reviewed')),
    resolution_note TEXT,
    reviewed_by     UUID REFERENCES users(id) ON DELETE RESTRICT,
    reviewed_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_report_objections_report ON report_objections (report_id, created_at DESC);

-- ---------------------------------------------------------------------------
-- Immutable Change History & Audit Log
-- ---------------------------------------------------------------------------
CREATE TABLE report_change_history (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id       UUID NOT NULL REFERENCES reports(id) ON DELETE RESTRICT,
    field_name      VARCHAR(64) NOT NULL,
    before_value    JSONB,
    after_value     JSONB,
    actor_id        UUID REFERENCES users(id) ON DELETE RESTRICT,
    actor_role      VARCHAR(16) NOT NULL CHECK (actor_role IN ('student', 'admin', 'superadmin', 'system')),
    change_type     VARCHAR(48) NOT NULL,
    is_visible_to_student BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_report_change_history_report ON report_change_history (report_id, created_at DESC);
CREATE INDEX idx_report_change_history_created ON report_change_history (created_at DESC);

CREATE TABLE audit_logs (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_id        UUID REFERENCES users(id) ON DELETE RESTRICT,
    actor_username  VARCHAR(64),
    actor_role      VARCHAR(16),
    action          VARCHAR(64) NOT NULL,
    target_type     VARCHAR(48) NOT NULL,
    target_id       VARCHAR(128),
    result          VARCHAR(16) NOT NULL CHECK (result IN ('success', 'failure', 'denied')),
    ip_address      VARCHAR(64),
    metadata        JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_logs_created ON audit_logs (created_at DESC);
CREATE INDEX idx_audit_logs_action ON audit_logs (action, created_at DESC);
CREATE INDEX idx_audit_logs_actor ON audit_logs (actor_id, created_at DESC);
CREATE INDEX idx_audit_logs_target ON audit_logs (target_type, target_id);

-- Enforce immutability at database level (PRD 18.1, 18.2).
CREATE OR REPLACE FUNCTION forbid_mutation() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'Table % is append-only and cannot be modified or deleted.', TG_TABLE_NAME;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_audit_logs_immutable
    BEFORE UPDATE OR DELETE ON audit_logs
    FOR EACH ROW EXECUTE FUNCTION forbid_mutation();

CREATE TRIGGER trg_report_change_history_immutable
    BEFORE UPDATE OR DELETE ON report_change_history
    FOR EACH ROW EXECUTE FUNCTION forbid_mutation();

CREATE TRIGGER trg_report_status_history_immutable
    BEFORE UPDATE OR DELETE ON report_status_history
    FOR EACH ROW EXECUTE FUNCTION forbid_mutation();

-- ---------------------------------------------------------------------------
-- Notifications, FAQ/Guides, Settings, Backups
-- ---------------------------------------------------------------------------
CREATE TABLE notifications (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recipient_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    event_type      VARCHAR(48) NOT NULL,
    title           VARCHAR(160) NOT NULL,
    body            TEXT NOT NULL,
    link_url        VARCHAR(255),
    report_id       UUID REFERENCES reports(id) ON DELETE RESTRICT,
    is_read         BOOLEAN NOT NULL DEFAULT FALSE,
    read_at         TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notifications_recipient ON notifications (recipient_id, is_read, created_at DESC);

CREATE TABLE faq_guides (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kind            VARCHAR(16) NOT NULL CHECK (kind IN ('faq', 'guide')),
    audience        VARCHAR(16) NOT NULL CHECK (audience IN ('student', 'admin', 'all')),
    title           VARCHAR(180) NOT NULL,
    content         TEXT NOT NULL,
    sort_order      INTEGER NOT NULL DEFAULT 0,
    is_published    BOOLEAN NOT NULL DEFAULT TRUE,
    created_by      UUID REFERENCES users(id) ON DELETE RESTRICT,
    updated_by      UUID REFERENCES users(id) ON DELETE RESTRICT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_faq_guides_audience ON faq_guides (audience, is_published, sort_order ASC);

CREATE TABLE system_settings (
    setting_key     VARCHAR(64) PRIMARY KEY,
    value_json      JSONB NOT NULL,
    updated_by      UUID REFERENCES users(id) ON DELETE RESTRICT,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE backup_records (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    backup_type     VARCHAR(24) NOT NULL CHECK (backup_type IN ('full', 'database', 'attachments')),
    started_at      TIMESTAMPTZ NOT NULL,
    finished_at     TIMESTAMPTZ,
    result          VARCHAR(16) NOT NULL CHECK (result IN ('running', 'success', 'failed')),
    integrity_status VARCHAR(16) NOT NULL DEFAULT 'pending'
                        CHECK (integrity_status IN ('pending', 'verified', 'failed')),
    storage_ref     VARCHAR(255),
    size_bytes      BIGINT,
    checksum_sha256 CHAR(64),
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_backup_records_created ON backup_records (created_at DESC);
