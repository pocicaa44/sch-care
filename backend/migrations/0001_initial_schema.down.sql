DROP TABLE IF EXISTS backup_records;
DROP TABLE IF EXISTS system_settings;
DROP TABLE IF EXISTS faq_guides;
DROP TABLE IF EXISTS notifications;

DROP TRIGGER IF EXISTS trg_report_status_history_immutable ON report_status_history;
DROP TRIGGER IF EXISTS trg_report_change_history_immutable ON report_change_history;
DROP TRIGGER IF EXISTS trg_audit_logs_immutable ON audit_logs;
DROP FUNCTION IF EXISTS forbid_mutation();

DROP TABLE IF EXISTS audit_logs;
DROP TABLE IF EXISTS report_change_history;
DROP TABLE IF EXISTS report_objections;
DROP TABLE IF EXISTS report_resolution_attachments;
DROP TABLE IF EXISTS report_resolutions;
DROP TABLE IF EXISTS report_status_history;
DROP TABLE IF EXISTS report_message_attachments;
DROP TABLE IF EXISTS report_messages;
DROP TABLE IF EXISTS report_attachments;
DROP TABLE IF EXISTS reports;
DROP TABLE IF EXISTS locations;
DROP TABLE IF EXISTS categories;
DROP TABLE IF EXISTS sessions;
DROP TABLE IF EXISTS users;
