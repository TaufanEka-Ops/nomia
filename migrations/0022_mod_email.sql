-- Countimo Clean-Room Migration 0022: Module Email (17 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Auto Email Report (Laporan Email Otomatis)
CREATE TABLE IF NOT EXISTS "doc_auto_email_report" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "report" VARCHAR(140),
    "user" VARCHAR(140),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "report_type" VARCHAR(255),
    "reference_report" VARCHAR(255),
    "send_if_data" BOOLEAN NOT NULL DEFAULT FALSE,
    "data_modified_till" BIGINT NOT NULL DEFAULT 0,
    "no_of_rows" BIGINT NOT NULL DEFAULT 0,
    "filters" TEXT,
    "filter_meta" TEXT,
    "from_date_field" VARCHAR(140),
    "to_date_field" VARCHAR(140),
    "dynamic_date_period" VARCHAR(140) CHECK ("dynamic_date_period" IS NULL OR "dynamic_date_period" = '' OR "dynamic_date_period" IN ('Daily', 'Weekly', 'Monthly', 'Quarterly', 'Half Yearly', 'Yearly')),
    "use_first_day_of_period" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_to" TEXT,
    "day_of_week" VARCHAR(140) CHECK ("day_of_week" IS NULL OR "day_of_week" = '' OR "day_of_week" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')),
    "sender" VARCHAR(140),
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('Daily', 'Weekdays', 'Weekly', 'Monthly')),
    "format" VARCHAR(140) CHECK ("format" IS NULL OR "format" = '' OR "format" IN ('HTML', 'XLSX', 'CSV', 'PDF')),
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_auto_email_report_report" ON "doc_auto_email_report" ("report");
CREATE INDEX IF NOT EXISTS "idx_auto_email_report_user" ON "doc_auto_email_report" ("user");
CREATE INDEX IF NOT EXISTS "idx_auto_email_report_sender" ON "doc_auto_email_report" ("sender");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('auto_email_report', 'Auto Email Report', 'document', 'doc_auto_email_report', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Document Follow (Dokumen Follow)
CREATE TABLE IF NOT EXISTS "doc_document_follow" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "ref_doctype" VARCHAR(140),
    "ref_docname" VARCHAR(140),
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_document_follow_ref_doctype" ON "doc_document_follow" ("ref_doctype");
CREATE INDEX IF NOT EXISTS "idx_document_follow_user" ON "doc_document_follow" ("user");
CREATE INDEX IF NOT EXISTS "idx_document_follow_ref_doctype_ref_docname" ON "doc_document_follow" ("ref_doctype", "ref_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('document_follow', 'Document Follow', 'document', 'doc_document_follow', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Account (Akun Email)
CREATE TABLE IF NOT EXISTS "doc_email_account" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "email_id" VARCHAR(255),
    "email_account_name" VARCHAR(255),
    "enable_incoming" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_outgoing" BOOLEAN NOT NULL DEFAULT FALSE,
    "service" VARCHAR(140) CHECK ("service" IS NULL OR "service" = '' OR "service" IN ('Frappe Mail', 'GMail', 'Sendgrid', 'SparkPost', 'Yahoo Mail', 'Outlook.com', 'Yandex.Mail')),
    "domain" VARCHAR(140),
    "frappe_mail_site" VARCHAR(255),
    "auth_method" VARCHAR(140) CHECK ("auth_method" IS NULL OR "auth_method" = '' OR "auth_method" IN ('Basic', 'OAuth')),
    "backend_app_flow" BOOLEAN NOT NULL DEFAULT FALSE,
    "password" BYTEA,
    "awaiting_password" BOOLEAN NOT NULL DEFAULT FALSE,
    "ascii_encode_password" BOOLEAN NOT NULL DEFAULT FALSE,
    "api_key" VARCHAR(255),
    "api_secret" BYTEA,
    "connected_app" VARCHAR(140),
    "connected_user" VARCHAR(140),
    "login_id_is_different" BOOLEAN NOT NULL DEFAULT FALSE,
    "login_id" VARCHAR(255),
    "default_incoming" BOOLEAN NOT NULL DEFAULT FALSE,
    "attachment_limit" BIGINT NOT NULL DEFAULT 0,
    "last_received_at" TIMESTAMPTZ,
    "use_imap" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_ssl" BOOLEAN NOT NULL DEFAULT FALSE,
    "validate_ssl_certificate" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_starttls" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_server" VARCHAR(255),
    "incoming_port" VARCHAR(255),
    "email_sync_option" VARCHAR(140) CHECK ("email_sync_option" IS NULL OR "email_sync_option" = '' OR "email_sync_option" IN ('ALL', 'UNSEEN')),
    "initial_sync_count" VARCHAR(140) CHECK ("initial_sync_count" IS NULL OR "initial_sync_count" = '' OR "initial_sync_count" IN ('100', '250', '500')),
    "append_emails_to_sent_folder" BOOLEAN NOT NULL DEFAULT FALSE,
    "sent_folder_name" VARCHAR(255),
    "append_to" VARCHAR(140),
    "create_contact" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_automatic_linking" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_if_unreplied" BOOLEAN NOT NULL DEFAULT FALSE,
    "unreplied_for_mins" BIGINT NOT NULL DEFAULT 0,
    "send_notification_to" TEXT,
    "default_outgoing" BOOLEAN NOT NULL DEFAULT FALSE,
    "always_use_account_email_id_as_sender" BOOLEAN NOT NULL DEFAULT FALSE,
    "always_use_account_name_as_sender_name" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_unsubscribe_message" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_email_status" BOOLEAN NOT NULL DEFAULT FALSE,
    "add_x_original_from" BOOLEAN NOT NULL DEFAULT FALSE,
    "add_reply_to_header" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_tls" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_ssl_for_outgoing" BOOLEAN NOT NULL DEFAULT FALSE,
    "smtp_server" VARCHAR(255),
    "smtp_port" VARCHAR(255),
    "no_smtp_authentication" BOOLEAN NOT NULL DEFAULT FALSE,
    "dsn_notify_type" VARCHAR(140) CHECK ("dsn_notify_type" IS NULL OR "dsn_notify_type" = '' OR "dsn_notify_type" IN ('SUCCESS', 'FAILURE', 'DELAY', 'SUCCESS,FAILURE', 'SUCCESS,FAILURE,DELAY', 'NEVER')),
    "always_bcc" VARCHAR(255),
    "add_signature" BOOLEAN NOT NULL DEFAULT FALSE,
    "signature" TEXT,
    "enable_auto_reply" BOOLEAN NOT NULL DEFAULT FALSE,
    "auto_reply_message" TEXT,
    "footer" TEXT,
    "brand_logo" TEXT,
    "uidvalidity" VARCHAR(255),
    "uidnext" BIGINT NOT NULL DEFAULT 0,
    "no_failed" BIGINT NOT NULL DEFAULT 0,
    "company" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_email_account_email_account_name" ON "doc_email_account" ("email_account_name") WHERE "email_account_name" IS NOT NULL AND "email_account_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_email_account_domain" ON "doc_email_account" ("domain");
CREATE INDEX IF NOT EXISTS "idx_email_account_connected_app" ON "doc_email_account" ("connected_app");
CREATE INDEX IF NOT EXISTS "idx_email_account_connected_user" ON "doc_email_account" ("connected_user");
CREATE INDEX IF NOT EXISTS "idx_email_account_append_to" ON "doc_email_account" ("append_to");
CREATE INDEX IF NOT EXISTS "idx_email_account_company" ON "doc_email_account" ("company");
ALTER TABLE "doc_email_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_email_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_email_account";
CREATE POLICY "company_isolation" ON "doc_email_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_account', 'Email Account', 'document', 'doc_email_account', 88)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Domain (Email Domain)
CREATE TABLE IF NOT EXISTS "doc_email_domain" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "domain_name" VARCHAR(255),
    "email_server" VARCHAR(255),
    "use_imap" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_ssl" BOOLEAN NOT NULL DEFAULT FALSE,
    "validate_ssl_certificate" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_starttls" BOOLEAN NOT NULL DEFAULT FALSE,
    "incoming_port" VARCHAR(255),
    "attachment_limit" BIGINT NOT NULL DEFAULT 0,
    "smtp_server" VARCHAR(255),
    "use_tls" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_ssl_for_outgoing" BOOLEAN NOT NULL DEFAULT FALSE,
    "validate_ssl_certificate_for_outgoing" BOOLEAN NOT NULL DEFAULT FALSE,
    "smtp_port" VARCHAR(255),
    "append_emails_to_sent_folder" BOOLEAN NOT NULL DEFAULT FALSE,
    "sent_folder_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_email_domain_domain_name" ON "doc_email_domain" ("domain_name") WHERE "domain_name" IS NOT NULL AND "domain_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_domain', 'Email Domain', 'document', 'doc_email_domain', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Flag Queue (Email Flag Antrean)
CREATE TABLE IF NOT EXISTS "doc_email_flag_queue" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_completed" BOOLEAN NOT NULL DEFAULT FALSE,
    "communication" VARCHAR(255),
    "action" VARCHAR(140) CHECK ("action" IS NULL OR "action" = '' OR "action" IN ('Read', 'Unread')),
    "email_account" VARCHAR(255),
    "uid" VARCHAR(255)
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_flag_queue', 'Email Flag Queue', 'document', 'doc_email_flag_queue', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Group (Email Grup)
CREATE TABLE IF NOT EXISTS "doc_email_group" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "total_subscribers" BIGINT NOT NULL DEFAULT 0,
    "confirmation_email_template" VARCHAR(140),
    "welcome_email_template" VARCHAR(140),
    "welcome_url" VARCHAR(255),
    "add_query_parameters" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_email_group_title" ON "doc_email_group" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_email_group_confirmation_email_template" ON "doc_email_group" ("confirmation_email_template");
CREATE INDEX IF NOT EXISTS "idx_email_group_welcome_email_template" ON "doc_email_group" ("welcome_email_template");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_group', 'Email Group', 'document', 'doc_email_group', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Group Member (Email Grup Anggota)
CREATE TABLE IF NOT EXISTS "doc_email_group_member" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "email_group" VARCHAR(140),
    "email" VARCHAR(255),
    "unsubscribed" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_email_group_member_email_group" ON "doc_email_group_member" ("email_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_group_member', 'Email Group Member', 'document', 'doc_email_group_member', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Queue (Email Antrean)
CREATE TABLE IF NOT EXISTS "doc_email_queue" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "sender" VARCHAR(255),
    "show_as_cc" TEXT,
    "message" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Not Sent', 'Sending', 'Sent', 'Partially Sent', 'Error')),
    "error" TEXT,
    "message_id" TEXT,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(255),
    "communication" VARCHAR(140),
    "send_after" TIMESTAMPTZ,
    "priority" BIGINT NOT NULL DEFAULT 0,
    "add_unsubscribe_link" BOOLEAN NOT NULL DEFAULT FALSE,
    "unsubscribe_params" TEXT,
    "unsubscribe_method" VARCHAR(255),
    "email_read_tracker_url" TEXT,
    "expose_recipients" VARCHAR(255),
    "attachments" TEXT,
    "retry" BIGINT NOT NULL DEFAULT 0,
    "email_account" VARCHAR(140),
    "raw_html" BOOLEAN NOT NULL DEFAULT FALSE,
    "redact_message_after_send" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_email_queue_reference_doctype" ON "doc_email_queue" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_email_queue_communication" ON "doc_email_queue" ("communication");
CREATE INDEX IF NOT EXISTS "idx_email_queue_email_account" ON "doc_email_queue" ("email_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_queue', 'Email Queue', 'document', 'doc_email_queue', 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Queue Recipient (Email Antrean Recipient)
CREATE TABLE IF NOT EXISTS "doc_email_queue_recipient" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "recipient" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Not Sent', 'Sent')),
    "error" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_email_queue_recipient_parent_lookup" ON "doc_email_queue_recipient" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_queue_recipient', 'Email Queue Recipient', 'child_table', 'doc_email_queue_recipient', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Rule (Email Aturan)
CREATE TABLE IF NOT EXISTS "doc_email_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "email_id" VARCHAR(255),
    "is_spam" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_email_rule_email_id" ON "doc_email_rule" ("email_id") WHERE "email_id" IS NOT NULL AND "email_id" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_rule', 'Email Rule', 'document', 'doc_email_rule', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Template (Email Templat)
CREATE TABLE IF NOT EXISTS "doc_email_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "subject" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "use_html" BOOLEAN NOT NULL DEFAULT FALSE,
    "response_html" TEXT,
    "response" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_email_template_reference_doctype" ON "doc_email_template" ("reference_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_template', 'Email Template', 'document', 'doc_email_template', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Unsubscribe (Email Unsubscribe)
CREATE TABLE IF NOT EXISTS "doc_email_unsubscribe" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "email" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "global_unsubscribe" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_email_unsubscribe_reference_doctype" ON "doc_email_unsubscribe" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_email_unsubscribe_reference_doctype_reference_name" ON "doc_email_unsubscribe" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_unsubscribe', 'Email Unsubscribe', 'document', 'doc_email_unsubscribe', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: IMAP Folder (IMAP Folder)
CREATE TABLE IF NOT EXISTS "doc_imap_folder" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "folder_name" VARCHAR(255),
    "append_to" VARCHAR(140),
    "uidvalidity" VARCHAR(255),
    "uidnext" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_imap_folder_parent_lookup" ON "doc_imap_folder" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_imap_folder_append_to" ON "doc_imap_folder" ("append_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('imap_folder', 'IMAP Folder', 'child_table', 'doc_imap_folder', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification (Notifikasi)
CREATE TABLE IF NOT EXISTS "doc_notification" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "channel" VARCHAR(140) CHECK ("channel" IS NULL OR "channel" = '' OR "channel" IN ('Email', 'Slack', 'System Notification', 'SMS')),
    "slack_webhook_url" VARCHAR(140),
    "subject" VARCHAR(255),
    "event" VARCHAR(140) CHECK ("event" IS NULL OR "event" = '' OR "event" IN ('New', 'Save', 'Submit', 'Cancel', 'Days After', 'Days Before', 'Minutes After', 'Minutes Before', 'Value Change', 'Method', 'Custom')),
    "document_type" VARCHAR(140),
    "method" VARCHAR(255),
    "date_changed" VARCHAR(140),
    "datetime_changed" VARCHAR(140),
    "days_in_advance" BIGINT NOT NULL DEFAULT 0,
    "minutes_offset" BIGINT NOT NULL DEFAULT 0,
    "datetime_last_run" TIMESTAMPTZ,
    "value_changed" VARCHAR(140),
    "sender" VARCHAR(140),
    "send_system_notification" BOOLEAN NOT NULL DEFAULT FALSE,
    "notification_type" VARCHAR(140),
    "sender_email" VARCHAR(255),
    "condition_type" VARCHAR(140) CHECK ("condition_type" IS NULL OR "condition_type" = '' OR "condition_type" IN ('Python', 'Filters')),
    "condition" TEXT,
    "filters" TEXT,
    "set_property_after_alert" VARCHAR(140),
    "property_value" VARCHAR(255),
    "send_to_all_assignees" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_template" VARCHAR(140),
    "message_type" VARCHAR(140) CHECK ("message_type" IS NULL OR "message_type" = '' OR "message_type" IN ('Markdown', 'HTML', 'Plain Text')),
    "message" TEXT,
    "attach_print" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_format" VARCHAR(140),
    "attach_files" VARCHAR(140) CHECK ("attach_files" IS NULL OR "attach_files" = '' OR "attach_files" IN ('From Field', 'All')),
    "from_attach_field" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_notification_module" ON "doc_notification" ("module");
CREATE INDEX IF NOT EXISTS "idx_notification_slack_webhook_url" ON "doc_notification" ("slack_webhook_url");
CREATE INDEX IF NOT EXISTS "idx_notification_document_type" ON "doc_notification" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_notification_sender" ON "doc_notification" ("sender");
CREATE INDEX IF NOT EXISTS "idx_notification_notification_type" ON "doc_notification" ("notification_type");
CREATE INDEX IF NOT EXISTS "idx_notification_email_template" ON "doc_notification" ("email_template");
CREATE INDEX IF NOT EXISTS "idx_notification_print_format" ON "doc_notification" ("print_format");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification', 'Notification', 'document', 'doc_notification', 47)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification Recipient (Notifikasi Recipient)
CREATE TABLE IF NOT EXISTS "doc_notification_recipient" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "receiver_by_document_field" VARCHAR(140),
    "receiver_by_role" VARCHAR(140),
    "cc" TEXT,
    "bcc" TEXT,
    "condition" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_notification_recipient_parent_lookup" ON "doc_notification_recipient" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_notification_recipient_receiver_by_role" ON "doc_notification_recipient" ("receiver_by_role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification_recipient', 'Notification Recipient', 'child_table', 'doc_notification_recipient', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Reply To Address (Balas ke Alamat)
CREATE TABLE IF NOT EXISTS "doc_reply_to_address" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "_name" VARCHAR(255),
    "email" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_reply_to_address_parent_lookup" ON "doc_reply_to_address" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('reply_to_address', 'Reply To Address', 'child_table', 'doc_reply_to_address', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Unhandled Email (Unhandled Email)
CREATE TABLE IF NOT EXISTS "doc_unhandled_email" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "email_account" VARCHAR(140),
    "uid" VARCHAR(255),
    "reason" TEXT,
    "message_id" TEXT,
    "raw" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_unhandled_email_email_account" ON "doc_unhandled_email" ("email_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('unhandled_email', 'Unhandled Email', 'document', 'doc_unhandled_email', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_auto_email_report", "doc_document_follow", "doc_email_account", "doc_email_domain", "doc_email_flag_queue", "doc_email_group", "doc_email_group_member", "doc_email_queue", "doc_email_queue_recipient", "doc_email_rule", "doc_email_template", "doc_email_unsubscribe", "doc_imap_folder", "doc_notification", "doc_notification_recipient", "doc_reply_to_address", "doc_unhandled_email" TO "countimo_app";
    END IF;
END $$;
