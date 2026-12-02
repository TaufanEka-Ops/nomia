-- Countimo Clean-Room Migration 0017: Module Core (90 physical, 13 single, 3 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Access Log (Log Akses)
CREATE TABLE IF NOT EXISTS "doc_access_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "export_from" VARCHAR(255),
    "user" VARCHAR(140),
    "reference_document" VARCHAR(255),
    "timestamp" TIMESTAMPTZ,
    "file_type" VARCHAR(255),
    "method" VARCHAR(255),
    "report_name" VARCHAR(255),
    "filters" TEXT,
    "page" TEXT,
    "columns" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_access_log_user" ON "doc_access_log" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('access_log', 'Access Log', 'document', 'doc_access_log', 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Activity Log (Log Aktivitas)
CREATE TABLE IF NOT EXISTS "doc_activity_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "subject" TEXT,
    "content" TEXT,
    "communication_date" TIMESTAMPTZ,
    "ip_address" VARCHAR(255),
    "operation" VARCHAR(140) CHECK ("operation" IS NULL OR "operation" = '' OR "operation" IN ('Login', 'Logout', 'Impersonate')),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Success', 'Failed', 'Linked', 'Closed')),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "reference_owner" VARCHAR(255),
    "timeline_doctype" VARCHAR(140),
    "timeline_name" VARCHAR(140),
    "link_doctype" VARCHAR(140),
    "link_name" VARCHAR(140),
    "user" VARCHAR(140),
    "full_name" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_activity_log_reference_doctype" ON "doc_activity_log" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_activity_log_timeline_doctype" ON "doc_activity_log" ("timeline_doctype");
CREATE INDEX IF NOT EXISTS "idx_activity_log_link_doctype" ON "doc_activity_log" ("link_doctype");
CREATE INDEX IF NOT EXISTS "idx_activity_log_user" ON "doc_activity_log" ("user");
CREATE INDEX IF NOT EXISTS "idx_activity_log_reference_doctype_reference_name" ON "doc_activity_log" ("reference_doctype", "reference_name");
CREATE INDEX IF NOT EXISTS "idx_activity_log_timeline_doctype_timeline_name" ON "doc_activity_log" ("timeline_doctype", "timeline_name");
CREATE INDEX IF NOT EXISTS "idx_activity_log_link_doctype_link_name" ON "doc_activity_log" ("link_doctype", "link_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('activity_log', 'Activity Log', 'document', 'doc_activity_log', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Amended Document Naming Settings (Amended Dokumen Penomoran Pengaturan)
CREATE TABLE IF NOT EXISTS "doc_amended_document_naming_settings" (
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
    "document_type" VARCHAR(140),
    "action" VARCHAR(140) CHECK ("action" IS NULL OR "action" = '' OR "action" IN ('Amend Counter', 'Default Naming'))
);
CREATE INDEX IF NOT EXISTS "idx_amended_document_naming_settings_parent_lookup" ON "doc_amended_document_naming_settings" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_amended_document_naming_settings_document_type" ON "doc_amended_document_naming_settings" ("document_type");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_amended_document_naming_settings_document_type" ON "doc_amended_document_naming_settings" ("document_type") WHERE "document_type" IS NOT NULL AND "document_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('amended_document_naming_settings', 'Amended Document Naming Settings', 'child_table', 'doc_amended_document_naming_settings', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: API Request Log (API Permintaan Log)
CREATE TABLE IF NOT EXISTS "doc_api_request_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "path" VARCHAR(255),
    "method" VARCHAR(255),
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_api_request_log_user" ON "doc_api_request_log" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('api_request_log', 'API Request Log', 'document', 'doc_api_request_log', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Attachment Queue (Lampiran Antrean)
CREATE TABLE IF NOT EXISTS "doc_attachment_queue" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "source_file" TEXT,
    "document_type" VARCHAR(140),
    "created_document" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_attachment_queue_document_type" ON "doc_attachment_queue" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_attachment_queue_document_type_created_document" ON "doc_attachment_queue" ("document_type", "created_document");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('attachment_queue', 'Attachment Queue', 'document', 'doc_attachment_queue', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Audit Trail (audit_trail) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('audit_trail', 'Audit Trail', 'single', NULL, 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Block Module (Blokir Modul)
CREATE TABLE IF NOT EXISTS "doc_block_module" (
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
    "module" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_block_module_parent_lookup" ON "doc_block_module" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('block_module', 'Block Module', 'child_table', 'doc_block_module', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Comment (Komentar)
CREATE TABLE IF NOT EXISTS "doc_comment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "comment_type" VARCHAR(140) CHECK ("comment_type" IS NULL OR "comment_type" = '' OR "comment_type" IN ('Comment', 'Like', 'Info', 'Label', 'Workflow', 'Created', 'Submitted', 'Cancelled', 'Updated', 'Deleted', 'Assigned', 'Assignment Completed', 'Attachment', 'Attachment Removed', 'Shared', 'Unshared', 'Bot', 'Relinked', 'Edit')),
    "comment_email" VARCHAR(255),
    "subject" TEXT,
    "comment_by" VARCHAR(255),
    "published" BOOLEAN NOT NULL DEFAULT FALSE,
    "seen" BOOLEAN NOT NULL DEFAULT FALSE,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "reference_owner" VARCHAR(255),
    "content" TEXT,
    "ip_address" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_comment_reference_doctype" ON "doc_comment" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_comment_reference_doctype_reference_name" ON "doc_comment" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('comment', 'Comment', 'document', 'doc_comment', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Communication (Riwayat Komunikasi)
CREATE TABLE IF NOT EXISTS "doc_communication" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "subject" TEXT,
    "communication_medium" VARCHAR(140) CHECK ("communication_medium" IS NULL OR "communication_medium" = '' OR "communication_medium" IN ('Email', 'Chat', 'Phone', 'SMS', 'Event', 'Meeting', 'Visit', 'Other')),
    "sender" VARCHAR(255),
    "recipients" TEXT,
    "cc" TEXT,
    "bcc" TEXT,
    "phone_no" VARCHAR(255),
    "delivery_status" VARCHAR(140) CHECK ("delivery_status" IS NULL OR "delivery_status" = '' OR "delivery_status" IN ('Sent', 'Bounced', 'Opened', 'Marked As Spam', 'Rejected', 'Delayed', 'Soft-Bounced', 'Clicked', 'Recipient Unsubscribed', 'Error', 'Expired', 'Sending', 'Read', 'Scheduled')),
    "content" TEXT,
    "text_content" TEXT,
    "communication_type" VARCHAR(140) CHECK ("communication_type" IS NULL OR "communication_type" = '' OR "communication_type" IN ('Communication', 'Automated Message')),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Replied', 'Closed', 'Linked')),
    "sent_or_received" VARCHAR(140) CHECK ("sent_or_received" IS NULL OR "sent_or_received" = '' OR "sent_or_received" IN ('Sent', 'Received')),
    "communication_date" TIMESTAMPTZ,
    "read_receipt" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_after" TIMESTAMPTZ,
    "sender_full_name" VARCHAR(255),
    "read_by_recipient" BOOLEAN NOT NULL DEFAULT FALSE,
    "read_by_recipient_on" TIMESTAMPTZ,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "reference_owner" VARCHAR(255),
    "email_account" VARCHAR(140),
    "in_reply_to" VARCHAR(140),
    "user" VARCHAR(140),
    "email_template" VARCHAR(140),
    "unread_notification_sent" BOOLEAN NOT NULL DEFAULT FALSE,
    "seen" BOOLEAN NOT NULL DEFAULT FALSE,
    "_user_tags" VARCHAR(255),
    "message_id" TEXT,
    "uid" BIGINT NOT NULL DEFAULT 0,
    "imap_folder" VARCHAR(255),
    "email_status" VARCHAR(140) CHECK ("email_status" IS NULL OR "email_status" = '' OR "email_status" IN ('Open', 'Spam', 'Trash')),
    "has_attachment" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_communication_reference_doctype" ON "doc_communication" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_communication_email_account" ON "doc_communication" ("email_account");
CREATE INDEX IF NOT EXISTS "idx_communication_in_reply_to" ON "doc_communication" ("in_reply_to");
CREATE INDEX IF NOT EXISTS "idx_communication_user" ON "doc_communication" ("user");
CREATE INDEX IF NOT EXISTS "idx_communication_email_template" ON "doc_communication" ("email_template");
CREATE INDEX IF NOT EXISTS "idx_communication_company" ON "doc_communication" ("company");
CREATE INDEX IF NOT EXISTS "idx_communication_reference_doctype_reference_name" ON "doc_communication" ("reference_doctype", "reference_name");
ALTER TABLE "doc_communication" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_communication" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_communication";
CREATE POLICY "company_isolation" ON "doc_communication"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('communication', 'Communication', 'document', 'doc_communication', 47)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Communication Link (Komunikasi Tautan)
CREATE TABLE IF NOT EXISTS "doc_communication_link" (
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
    "link_doctype" VARCHAR(140),
    "link_name" VARCHAR(140),
    "link_title" VARCHAR(255),
    "communication_date" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS "idx_communication_link_parent_lookup" ON "doc_communication_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_communication_link_link_doctype" ON "doc_communication_link" ("link_doctype");
CREATE INDEX IF NOT EXISTS "idx_communication_link_link_doctype_link_name" ON "doc_communication_link" ("link_doctype", "link_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('communication_link', 'Communication Link', 'child_table', 'doc_communication_link', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Custom DocPerm (Kustom DocPerm)
CREATE TABLE IF NOT EXISTS "doc_custom_docperm" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(255),
    "role" VARCHAR(140),
    "if_owner" BOOLEAN NOT NULL DEFAULT FALSE,
    "permlevel" BIGINT NOT NULL DEFAULT 0,
    "select" BOOLEAN NOT NULL DEFAULT FALSE,
    "read" BOOLEAN NOT NULL DEFAULT FALSE,
    "write" BOOLEAN NOT NULL DEFAULT FALSE,
    "create" BOOLEAN NOT NULL DEFAULT FALSE,
    "delete" BOOLEAN NOT NULL DEFAULT FALSE,
    "submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "cancel" BOOLEAN NOT NULL DEFAULT FALSE,
    "amend" BOOLEAN NOT NULL DEFAULT FALSE,
    "mask" BOOLEAN NOT NULL DEFAULT FALSE,
    "report" BOOLEAN NOT NULL DEFAULT FALSE,
    "export" BOOLEAN NOT NULL DEFAULT FALSE,
    "import" BOOLEAN NOT NULL DEFAULT FALSE,
    "share" BOOLEAN NOT NULL DEFAULT FALSE,
    "print" BOOLEAN NOT NULL DEFAULT FALSE,
    "email" BOOLEAN NOT NULL DEFAULT FALSE,
    "impersonate" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_custom_docperm_role" ON "doc_custom_docperm" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('custom_docperm', 'Custom DocPerm', 'document', 'doc_custom_docperm', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Custom Role (Kustom Peran)
CREATE TABLE IF NOT EXISTS "doc_custom_role" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "page" VARCHAR(140),
    "report" VARCHAR(140),
    "ref_doctype" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_custom_role_page" ON "doc_custom_role" ("page");
CREATE INDEX IF NOT EXISTS "idx_custom_role_report" ON "doc_custom_role" ("report");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('custom_role', 'Custom Role', 'document', 'doc_custom_role', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Data Export (data_export) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('data_export', 'Data Export', 'single', NULL, 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Data Import (Impor Data)
CREATE TABLE IF NOT EXISTS "doc_data_import" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "reference_doctype" VARCHAR(140),
    "import_type" VARCHAR(140) CHECK ("import_type" IS NULL OR "import_type" = '' OR "import_type" IN ('Insert New Records', 'Update Existing Records', 'Insert or Update Records')),
    "import_file" TEXT,
    "payload_count" BIGINT NOT NULL DEFAULT 0,
    "google_sheets_url" VARCHAR(255),
    "use_csv_sniffer" BOOLEAN NOT NULL DEFAULT FALSE,
    "custom_delimiters" BOOLEAN NOT NULL DEFAULT FALSE,
    "delimiter_options" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'In Progress', 'Success', 'Partial Success', 'Error', 'Timed Out')),
    "submit_after_import" BOOLEAN NOT NULL DEFAULT FALSE,
    "mute_emails" BOOLEAN NOT NULL DEFAULT FALSE,
    "template_options" TEXT,
    "tree_parent_overrides" TEXT,
    "template_warnings" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_data_import_reference_doctype" ON "doc_data_import" ("reference_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('data_import', 'Data Import', 'document', 'doc_data_import', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Data Import Log (Data Impor Log)
CREATE TABLE IF NOT EXISTS "doc_data_import_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "data_import" VARCHAR(140),
    "row_indexes" TEXT,
    "success" BOOLEAN NOT NULL DEFAULT FALSE,
    "import_action" VARCHAR(140) CHECK ("import_action" IS NULL OR "import_action" = '' OR "import_action" IN ('Insert', 'Update')),
    "docname" VARCHAR(255),
    "messages" TEXT,
    "exception" TEXT,
    "log_index" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_data_import_log_data_import" ON "doc_data_import_log" ("data_import");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('data_import_log', 'Data Import Log', 'document', 'doc_data_import_log', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Data Import Skipped Row (Data Impor Skipped Row)
CREATE TABLE IF NOT EXISTS "doc_data_import_skipped_row" (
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
    "row_number" BIGINT NOT NULL DEFAULT 0,
    "row_data" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_data_import_skipped_row_parent_lookup" ON "doc_data_import_skipped_row" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('data_import_skipped_row', 'Data Import Skipped Row', 'child_table', 'doc_data_import_skipped_row', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Data Import Value Mapping (Data Impor Nilai Pemetaan)
CREATE TABLE IF NOT EXISTS "doc_data_import_value_mapping" (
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
    "column_label" VARCHAR(255),
    "source_value" VARCHAR(255),
    "no_of_rows" VARCHAR(255),
    "row_numbers" TEXT,
    "target_value" VARCHAR(255),
    "create_new" BOOLEAN NOT NULL DEFAULT FALSE,
    "can_create" BOOLEAN NOT NULL DEFAULT FALSE,
    "column" BIGINT NOT NULL DEFAULT 0,
    "fieldname" VARCHAR(255),
    "parent_field" VARCHAR(255),
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Select', 'Link')),
    "link_doctype" VARCHAR(140),
    "select_options" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_data_import_value_mapping_parent_lookup" ON "doc_data_import_value_mapping" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_data_import_value_mapping_link_doctype" ON "doc_data_import_value_mapping" ("link_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('data_import_value_mapping', 'Data Import Value Mapping', 'child_table', 'doc_data_import_value_mapping', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DefaultValue (DefaultValue)
CREATE TABLE IF NOT EXISTS "doc_defaultvalue" (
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
    "defkey" VARCHAR(255),
    "defvalue" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_defaultvalue_parent_lookup" ON "doc_defaultvalue" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('defaultvalue', 'DefaultValue', 'child_table', 'doc_defaultvalue', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Deleted Document (Deleted Dokumen)
CREATE TABLE IF NOT EXISTS "doc_deleted_document" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "deleted_name" VARCHAR(255),
    "deleted_doctype" VARCHAR(255),
    "restored" BOOLEAN NOT NULL DEFAULT FALSE,
    "new_name" VARCHAR(255),
    "data" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('deleted_document', 'Deleted Document', 'document', 'doc_deleted_document', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocField (DocField)
CREATE TABLE IF NOT EXISTS "doc_docfield" (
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
    "label" VARCHAR(255),
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Autocomplete', 'Attach', 'Attach Image', 'Attachment Gallery', 'Barcode', 'Button', 'Check', 'Code', 'Color', 'Column Break', 'Currency', 'Data', 'Date', 'Datetime', 'Duration', 'Dynamic Link', 'Float', 'Fold', 'Geolocation', 'Heading', 'HTML', 'HTML Editor', 'Icon', 'Image', 'Int', 'JSON', 'Link', 'Long Text', 'Markdown Editor', 'Password', 'Percent', 'Phone', 'Read Only', 'Rating', 'Section Break', 'Select', 'Signature', 'Small Text', 'Tab Break', 'Table', 'Table MultiSelect', 'Text', 'Text Editor', 'Time', 'Vue Component')),
    "fieldname" VARCHAR(255),
    "length" BIGINT NOT NULL DEFAULT 0,
    "precision" VARCHAR(140) CHECK ("precision" IS NULL OR "precision" = '' OR "precision" IN ('0', '1', '2', '3', '4', '5', '6', '7', '8', '9')),
    "non_negative" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_days" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_seconds" BOOLEAN NOT NULL DEFAULT FALSE,
    "reqd" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_virtual" BOOLEAN NOT NULL DEFAULT FALSE,
    "search_index" BOOLEAN NOT NULL DEFAULT FALSE,
    "not_nullable" BOOLEAN NOT NULL DEFAULT FALSE,
    "mask" BOOLEAN NOT NULL DEFAULT FALSE,
    "options" TEXT,
    "sort_options" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_dashboard" BOOLEAN NOT NULL DEFAULT FALSE,
    "link_filters" JSONB,
    "default" TEXT,
    "fetch_from" TEXT,
    "fetch_if_empty" BOOLEAN NOT NULL DEFAULT FALSE,
    "button_color" VARCHAR(140) CHECK ("button_color" IS NULL OR "button_color" = '' OR "button_color" IN ('Default', 'Primary', 'Info', 'Success', 'Warning', 'Danger')),
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_on_timeline" BOOLEAN NOT NULL DEFAULT FALSE,
    "bold" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_in_quick_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "translatable" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_hide" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_hide_if_no_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "report_hide" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_import_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "depends_on" TEXT,
    "collapsible" BOOLEAN NOT NULL DEFAULT FALSE,
    "collapsible_depends_on" TEXT,
    "hide_border" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_list_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_standard_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_preview" BOOLEAN NOT NULL DEFAULT FALSE,
    "sticky" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_global_search" BOOLEAN NOT NULL DEFAULT FALSE,
    "read_only" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_on_submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_user_permissions" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_bulk_edit" BOOLEAN NOT NULL DEFAULT FALSE,
    "make_attachment_public" BOOLEAN NOT NULL DEFAULT FALSE,
    "permlevel" BIGINT NOT NULL DEFAULT 0,
    "ignore_xss_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "unique" BOOLEAN NOT NULL DEFAULT FALSE,
    "no_copy" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_only_once" BOOLEAN NOT NULL DEFAULT FALSE,
    "remember_last_selected_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "mandatory_depends_on" TEXT,
    "read_only_depends_on" TEXT,
    "alignment" VARCHAR(140) CHECK ("alignment" IS NULL OR "alignment" = '' OR "alignment" IN ('Left', 'Center', 'Right')),
    "print_width" VARCHAR(255),
    "width" VARCHAR(255),
    "max_height" VARCHAR(255),
    "columns" BIGINT NOT NULL DEFAULT 0,
    "description" TEXT,
    "documentation_url" VARCHAR(255),
    "placeholder" VARCHAR(255),
    "oldfieldname" VARCHAR(255),
    "oldfieldtype" VARCHAR(255),
    "show_description_on_click" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_docfield_parent_lookup" ON "doc_docfield" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('docfield', 'DocField', 'child_table', 'doc_docfield', 78)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocPerm (DocPerm)
CREATE TABLE IF NOT EXISTS "doc_docperm" (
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
    "role" VARCHAR(140),
    "if_owner" BOOLEAN NOT NULL DEFAULT FALSE,
    "permlevel" BIGINT NOT NULL DEFAULT 0,
    "select" BOOLEAN NOT NULL DEFAULT FALSE,
    "read" BOOLEAN NOT NULL DEFAULT FALSE,
    "write" BOOLEAN NOT NULL DEFAULT FALSE,
    "create" BOOLEAN NOT NULL DEFAULT FALSE,
    "delete" BOOLEAN NOT NULL DEFAULT FALSE,
    "submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "cancel" BOOLEAN NOT NULL DEFAULT FALSE,
    "amend" BOOLEAN NOT NULL DEFAULT FALSE,
    "mask" BOOLEAN NOT NULL DEFAULT FALSE,
    "report" BOOLEAN NOT NULL DEFAULT FALSE,
    "export" BOOLEAN NOT NULL DEFAULT FALSE,
    "import" BOOLEAN NOT NULL DEFAULT FALSE,
    "share" BOOLEAN NOT NULL DEFAULT FALSE,
    "print" BOOLEAN NOT NULL DEFAULT FALSE,
    "email" BOOLEAN NOT NULL DEFAULT FALSE,
    "impersonate" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_docperm_parent_lookup" ON "doc_docperm" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_docperm_role" ON "doc_docperm" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('docperm', 'DocPerm', 'child_table', 'doc_docperm', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocShare (DocShare)
CREATE TABLE IF NOT EXISTS "doc_docshare" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "user" VARCHAR(140),
    "share_doctype" VARCHAR(140),
    "share_name" VARCHAR(140),
    "read" BOOLEAN NOT NULL DEFAULT FALSE,
    "write" BOOLEAN NOT NULL DEFAULT FALSE,
    "share" BOOLEAN NOT NULL DEFAULT FALSE,
    "submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "everyone" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_by_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "impersonate" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_docshare_user" ON "doc_docshare" ("user");
CREATE INDEX IF NOT EXISTS "idx_docshare_share_doctype" ON "doc_docshare" ("share_doctype");
CREATE INDEX IF NOT EXISTS "idx_docshare_share_doctype_share_name" ON "doc_docshare" ("share_doctype", "share_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('docshare', 'DocShare', 'document', 'doc_docshare', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType (Definisi Entitas (DocType))
CREATE TABLE IF NOT EXISTS "doc_doctype" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "restrict_to_domain" VARCHAR(140),
    "read_only" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_create" BOOLEAN NOT NULL DEFAULT FALSE,
    "protect_attached_files" BOOLEAN NOT NULL DEFAULT FALSE,
    "naming_rule" VARCHAR(140) CHECK ("naming_rule" IS NULL OR "naming_rule" = '' OR "naming_rule" IN ('Set by user', 'Autoincrement', 'By fieldname', 'By "Naming Series" field', 'Expression', 'Expression (old style)', 'Random', 'UUID', 'By script')),
    "autoname" VARCHAR(255),
    "title_field" VARCHAR(255),
    "allow_rename" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "is_submittable" BOOLEAN NOT NULL DEFAULT FALSE,
    "istable" BOOLEAN NOT NULL DEFAULT FALSE,
    "issingle" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_tree" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_calendar_and_gantt" BOOLEAN NOT NULL DEFAULT FALSE,
    "editable_grid" BOOLEAN NOT NULL DEFAULT FALSE,
    "quick_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "grid_page_length" BIGINT NOT NULL DEFAULT 0,
    "rows_threshold_for_grid_search" BIGINT NOT NULL DEFAULT 0,
    "allow_bulk_edit" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_changes" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_seen" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_views" BOOLEAN NOT NULL DEFAULT FALSE,
    "custom" BOOLEAN NOT NULL DEFAULT FALSE,
    "beta" BOOLEAN NOT NULL DEFAULT FALSE,
    "deprecated" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_virtual" BOOLEAN NOT NULL DEFAULT FALSE,
    "queue_in_background" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "image_field" VARCHAR(255),
    "timeline_field" VARCHAR(255),
    "nsm_parent_field" VARCHAR(255),
    "max_attachments" BIGINT NOT NULL DEFAULT 0,
    "documentation" VARCHAR(255),
    "hide_toolbar" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_copy" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_import" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_events_in_timeline" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_auto_repeat" BOOLEAN NOT NULL DEFAULT FALSE,
    "make_attachments_public" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_upload_first_workflow" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_title_field_in_link" BOOLEAN NOT NULL DEFAULT FALSE,
    "translated_doctype" BOOLEAN NOT NULL DEFAULT FALSE,
    "link_display_mode" VARCHAR(140) CHECK ("link_display_mode" IS NULL OR "link_display_mode" = '' OR "link_display_mode" IN ('Search', 'Select')),
    "show_image_in_link" BOOLEAN NOT NULL DEFAULT FALSE,
    "search_fields" VARCHAR(255),
    "default_print_format" VARCHAR(255),
    "sort_field" VARCHAR(255),
    "sort_order" VARCHAR(140) CHECK ("sort_order" IS NULL OR "sort_order" = '' OR "sort_order" IN ('ASC', 'DESC')),
    "default_view" VARCHAR(140),
    "force_re_route_to_default_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "document_type" VARCHAR(140) CHECK ("document_type" IS NULL OR "document_type" = '' OR "document_type" IN ('Document', 'Setup', 'System', 'Other')),
    "icon" VARCHAR(64),
    "color" VARCHAR(255),
    "show_preview_popup" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_name_in_global_search" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_email_template" VARCHAR(140),
    "email_append_to" BOOLEAN NOT NULL DEFAULT FALSE,
    "sender_field" VARCHAR(255),
    "sender_name_field" VARCHAR(255),
    "recipient_account_field" VARCHAR(255),
    "subject_field" VARCHAR(255),
    "has_web_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_guest_to_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "index_web_pages_for_search" BOOLEAN NOT NULL DEFAULT FALSE,
    "route" VARCHAR(255),
    "is_published_field" VARCHAR(255),
    "website_search_field" VARCHAR(255),
    "engine" VARCHAR(140) CHECK ("engine" IS NULL OR "engine" = '' OR "engine" IN ('InnoDB', 'MyISAM')),
    "migration_hash" VARCHAR(255),
    "row_format" VARCHAR(140) CHECK ("row_format" IS NULL OR "row_format" = '' OR "row_format" IN ('Dynamic', 'Compressed'))
);
CREATE INDEX IF NOT EXISTS "idx_doctype_restrict_to_domain" ON "doc_doctype" ("restrict_to_domain");
CREATE INDEX IF NOT EXISTS "idx_doctype_module" ON "doc_doctype" ("module");
CREATE INDEX IF NOT EXISTS "idx_doctype_default_email_template" ON "doc_doctype" ("default_email_template");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype', 'DocType', 'document', 'doc_doctype', 97)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType Action (DocType Action)
CREATE TABLE IF NOT EXISTS "doc_doctype_action" (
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
    "label" VARCHAR(255),
    "action_type" VARCHAR(140) CHECK ("action_type" IS NULL OR "action_type" = '' OR "action_type" IN ('Server Action', 'Route')),
    "action" TEXT,
    "group" VARCHAR(255),
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "custom" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_doctype_action_parent_lookup" ON "doc_doctype_action" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_action', 'DocType Action', 'child_table', 'doc_doctype_action', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType Link (DocType Tautan)
CREATE TABLE IF NOT EXISTS "doc_doctype_link" (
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
    "link_doctype" VARCHAR(140),
    "link_fieldname" VARCHAR(255),
    "parent_doctype" VARCHAR(140),
    "table_fieldname" VARCHAR(255),
    "group" VARCHAR(255),
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_child_table" BOOLEAN NOT NULL DEFAULT FALSE,
    "custom" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_doctype_link_parent_lookup" ON "doc_doctype_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_doctype_link_link_doctype" ON "doc_doctype_link" ("link_doctype");
CREATE INDEX IF NOT EXISTS "idx_doctype_link_parent_doctype" ON "doc_doctype_link" ("parent_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_link', 'DocType Link', 'child_table', 'doc_doctype_link', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType Settings Map (DocType Pengaturan Map)
CREATE TABLE IF NOT EXISTS "doc_doctype_settings_map" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "applies_to_doctype" VARCHAR(140),
    "module" VARCHAR(140),
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_active" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_doctype_settings_map_applies_to_doctype" ON "doc_doctype_settings_map" ("applies_to_doctype");
CREATE INDEX IF NOT EXISTS "idx_doctype_settings_map_module" ON "doc_doctype_settings_map" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_settings_map', 'DocType Settings Map', 'document', 'doc_doctype_settings_map', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType Settings Map Item (DocType Pengaturan Map Barang)
CREATE TABLE IF NOT EXISTS "doc_doctype_settings_map_item" (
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
    "settings_doctype" VARCHAR(140),
    "setting_field" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_doctype_settings_map_item_parent_lookup" ON "doc_doctype_settings_map_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_doctype_settings_map_item_settings_doctype" ON "doc_doctype_settings_map_item" ("settings_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_settings_map_item', 'DocType Settings Map Item', 'child_table', 'doc_doctype_settings_map_item', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType State (DocType Status)
CREATE TABLE IF NOT EXISTS "doc_doctype_state" (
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
    "title" VARCHAR(255),
    "color" VARCHAR(140) CHECK ("color" IS NULL OR "color" = '' OR "color" IN ('Blue', 'Cyan', 'Gray', 'Green', 'Light Blue', 'Orange', 'Pink', 'Purple', 'Red', 'Yellow')),
    "custom" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_doctype_state_parent_lookup" ON "doc_doctype_state" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_state', 'DocType State', 'child_table', 'doc_doctype_state', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Doctype To Sync (Doctype ke Sync)
CREATE TABLE IF NOT EXISTS "doc_doctype_to_sync" (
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
    "doc_type" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_doctype_to_sync_parent_lookup" ON "doc_doctype_to_sync" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_doctype_to_sync_doc_type" ON "doc_doctype_to_sync" ("doc_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_to_sync', 'Doctype To Sync', 'child_table', 'doc_doctype_to_sync', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Document Naming Rule (Dokumen Penomoran Aturan)
CREATE TABLE IF NOT EXISTS "doc_document_naming_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "priority" BIGINT NOT NULL DEFAULT 0,
    "prefix" VARCHAR(255),
    "counter" BIGINT NOT NULL DEFAULT 0,
    "prefix_digits" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_document_naming_rule_document_type" ON "doc_document_naming_rule" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('document_naming_rule', 'Document Naming Rule', 'document', 'doc_document_naming_rule', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Document Naming Rule Condition (Dokumen Penomoran Aturan Syarat)
CREATE TABLE IF NOT EXISTS "doc_document_naming_rule_condition" (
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
    "field" VARCHAR(140),
    "condition" VARCHAR(140) CHECK ("condition" IS NULL OR "condition" = '' OR "condition" IN ('=', '!=', '>', '<', '>=', '<=')),
    "value" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_document_naming_rule_condition_parent_lookup" ON "doc_document_naming_rule_condition" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('document_naming_rule_condition', 'Document Naming Rule Condition', 'child_table', 'doc_document_naming_rule_condition', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Document Naming Settings (document_naming_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('document_naming_settings', 'Document Naming Settings', 'single', NULL, 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Document Share Key (Dokumen Bagikan Kunci)
CREATE TABLE IF NOT EXISTS "doc_document_share_key" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "reference_doctype" VARCHAR(140),
    "reference_docname" VARCHAR(140),
    "key" VARCHAR(255),
    "expires_on" DATE
);
CREATE INDEX IF NOT EXISTS "idx_document_share_key_reference_doctype" ON "doc_document_share_key" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_document_share_key_reference_doctype_reference_docname" ON "doc_document_share_key" ("reference_doctype", "reference_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('document_share_key', 'Document Share Key', 'document', 'doc_document_share_key', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Domain (Domain)
CREATE TABLE IF NOT EXISTS "doc_domain" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "domain" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_domain_domain" ON "doc_domain" ("domain") WHERE "domain" IS NOT NULL AND "domain" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('domain', 'Domain', 'document', 'doc_domain', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Domain Settings (domain_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('domain_settings', 'Domain Settings', 'single', NULL, 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DuckDB Sync (DuckDB Sync)
CREATE TABLE IF NOT EXISTS "doc_duckdb_sync" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "doc_type" VARCHAR(140),
    "filename" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_duckdb_sync_amended_from" ON "doc_duckdb_sync" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_duckdb_sync_doc_type" ON "doc_duckdb_sync" ("doc_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('duckdb_sync', 'DuckDB Sync', 'submittable', 'doc_duckdb_sync', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DuckDB Sync Item (DuckDB Sync Barang)
CREATE TABLE IF NOT EXISTS "doc_duckdb_sync_item" (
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
    "table" VARCHAR(255),
    "synced" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_duckdb_sync_item_parent_lookup" ON "doc_duckdb_sync_item" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('duckdb_sync_item', 'DuckDB Sync Item', 'child_table', 'doc_duckdb_sync_item', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dynamic Link (Dynamic Tautan)
CREATE TABLE IF NOT EXISTS "doc_dynamic_link" (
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
    "link_doctype" VARCHAR(140),
    "link_name" VARCHAR(140),
    "link_title" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_dynamic_link_parent_lookup" ON "doc_dynamic_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_dynamic_link_link_doctype" ON "doc_dynamic_link" ("link_doctype");
CREATE INDEX IF NOT EXISTS "idx_dynamic_link_link_doctype_link_name" ON "doc_dynamic_link" ("link_doctype", "link_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dynamic_link', 'Dynamic Link', 'child_table', 'doc_dynamic_link', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Error Log (Log Kesalahan)
CREATE TABLE IF NOT EXISTS "doc_error_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "seen" BOOLEAN NOT NULL DEFAULT FALSE,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(255),
    "method" VARCHAR(255),
    "error" TEXT,
    "trace_id" VARCHAR(255),
    "fingerprint" VARCHAR(255),
    "metadata" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_error_log_reference_doctype" ON "doc_error_log" ("reference_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('error_log', 'Error Log', 'document', 'doc_error_log', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: File (Berkas / Lampiran)
CREATE TABLE IF NOT EXISTS "doc_file" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "file_name" VARCHAR(255),
    "is_private" BOOLEAN NOT NULL DEFAULT FALSE,
    "file_type" VARCHAR(255),
    "is_home_folder" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_attachments_folder" BOOLEAN NOT NULL DEFAULT FALSE,
    "file_size" BIGINT NOT NULL DEFAULT 0,
    "file_url" TEXT,
    "thumbnail_url" TEXT,
    "folder" VARCHAR(140),
    "is_folder" BOOLEAN NOT NULL DEFAULT FALSE,
    "attached_to_doctype" VARCHAR(140),
    "attached_to_name" VARCHAR(255),
    "attached_to_field" VARCHAR(255),
    "old_parent" VARCHAR(255),
    "content_hash" VARCHAR(255),
    "uploaded_to_dropbox" BOOLEAN NOT NULL DEFAULT FALSE,
    "uploaded_to_google_drive" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_file_folder" ON "doc_file" ("folder");
CREATE INDEX IF NOT EXISTS "idx_file_attached_to_doctype" ON "doc_file" ("attached_to_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('file', 'File', 'document', 'doc_file', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Has Domain (Memiliki Domain)
CREATE TABLE IF NOT EXISTS "doc_has_domain" (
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
    "domain" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_has_domain_parent_lookup" ON "doc_has_domain" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_has_domain_domain" ON "doc_has_domain" ("domain");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('has_domain', 'Has Domain', 'child_table', 'doc_has_domain', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Has Role (Memiliki Peran)
CREATE TABLE IF NOT EXISTS "doc_has_role" (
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
    "role" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_has_role_parent_lookup" ON "doc_has_role" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_has_role_role" ON "doc_has_role" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('has_role', 'Has Role', 'child_table', 'doc_has_role', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Installed Application (Terpasang Application)
CREATE TABLE IF NOT EXISTS "doc_installed_application" (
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
    "app_name" VARCHAR(255),
    "app_version" VARCHAR(255),
    "git_branch" VARCHAR(255),
    "has_setup_wizard" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_setup_complete" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_installed_application_parent_lookup" ON "doc_installed_application" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('installed_application', 'Installed Application', 'child_table', 'doc_installed_application', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Installed Applications (installed_applications) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('installed_applications', 'Installed Applications', 'single', NULL, 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Language (Bahasa)
CREATE TABLE IF NOT EXISTS "doc_language" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "language_code" VARCHAR(255),
    "language_name" VARCHAR(255),
    "flag" VARCHAR(255),
    "based_on" VARCHAR(140),
    "date_format" VARCHAR(140) CHECK ("date_format" IS NULL OR "date_format" = '' OR "date_format" IN ('yyyy-mm-dd', 'dd-mm-yyyy', 'dd/mm/yyyy', 'dd.mm.yyyy', 'mm/dd/yyyy', 'mm-dd-yyyy')),
    "time_format" VARCHAR(140) CHECK ("time_format" IS NULL OR "time_format" = '' OR "time_format" IN ('HH:mm:ss', 'HH:mm')),
    "number_format" VARCHAR(140) CHECK ("number_format" IS NULL OR "number_format" = '' OR "number_format" IN ('#,###.##', '#.###,##', '# ###.##', '# ###,##', '#''###.##', '#, ###.##', '#,##,###.##', '#,###.###', '#.###', '#,###')),
    "first_day_of_the_week" VARCHAR(140) CHECK ("first_day_of_the_week" IS NULL OR "first_day_of_the_week" = '' OR "first_day_of_the_week" IN ('Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_language_language_code" ON "doc_language" ("language_code") WHERE "language_code" IS NOT NULL AND "language_code" <> '';
CREATE INDEX IF NOT EXISTS "idx_language_based_on" ON "doc_language" ("based_on");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('language', 'Language', 'document', 'doc_language', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Log Setting User (Log Setting Pengguna)
CREATE TABLE IF NOT EXISTS "doc_log_setting_user" (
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
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_log_setting_user_parent_lookup" ON "doc_log_setting_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_log_setting_user_user" ON "doc_log_setting_user" ("user");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_log_setting_user_user" ON "doc_log_setting_user" ("user") WHERE "user" IS NOT NULL AND "user" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('log_setting_user', 'Log Setting User', 'child_table', 'doc_log_setting_user', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Log Settings (log_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('log_settings', 'Log Settings', 'single', NULL, 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Logs To Clear (Log ke Clear)
CREATE TABLE IF NOT EXISTS "doc_logs_to_clear" (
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
    "ref_doctype" VARCHAR(140),
    "days" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_logs_to_clear_parent_lookup" ON "doc_logs_to_clear" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_logs_to_clear_ref_doctype" ON "doc_logs_to_clear" ("ref_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('logs_to_clear', 'Logs To Clear', 'child_table', 'doc_logs_to_clear', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Module Def (Definisi Modul)
CREATE TABLE IF NOT EXISTS "doc_module_def" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "module_name" VARCHAR(255),
    "app_name" VARCHAR(140),
    "restrict_to_domain" VARCHAR(140),
    "package" VARCHAR(140),
    "custom" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_module_def_module_name" ON "doc_module_def" ("module_name") WHERE "module_name" IS NOT NULL AND "module_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_module_def_restrict_to_domain" ON "doc_module_def" ("restrict_to_domain");
CREATE INDEX IF NOT EXISTS "idx_module_def_package" ON "doc_module_def" ("package");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('module_def', 'Module Def', 'document', 'doc_module_def', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Module Profile (Profil Modul)
CREATE TABLE IF NOT EXISTS "doc_module_profile" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "module_profile_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_module_profile_module_profile_name" ON "doc_module_profile" ("module_profile_name") WHERE "module_profile_name" IS NOT NULL AND "module_profile_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('module_profile', 'Module Profile', 'document', 'doc_module_profile', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Navbar Item (Bilah Atas Barang)
CREATE TABLE IF NOT EXISTS "doc_navbar_item" (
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
    "item_label" VARCHAR(255),
    "item_type" VARCHAR(140) CHECK ("item_type" IS NULL OR "item_type" = '' OR "item_type" IN ('Route', 'Action', 'Separator')),
    "route" VARCHAR(255),
    "action" VARCHAR(255),
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "icon" VARCHAR(64),
    "condition" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_navbar_item_parent_lookup" ON "doc_navbar_item" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('navbar_item', 'Navbar Item', 'child_table', 'doc_navbar_item', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Navbar Settings (navbar_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('navbar_settings', 'Navbar Settings', 'single', NULL, 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Package (Paket Aplikasi)
CREATE TABLE IF NOT EXISTS "doc_package" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "package_name" VARCHAR(255),
    "readme" TEXT,
    "license_type" VARCHAR(140) CHECK ("license_type" IS NULL OR "license_type" = '' OR "license_type" IN ('MIT License', 'GNU General Public License', 'GNU Affero General Public License')),
    "license" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('package', 'Package', 'document', 'doc_package', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Package Import (Impor Paket)
CREATE TABLE IF NOT EXISTS "doc_package_import" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "attach_package" TEXT,
    "activate" BOOLEAN NOT NULL DEFAULT FALSE,
    "force" BOOLEAN NOT NULL DEFAULT FALSE,
    "log" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('package_import', 'Package Import', 'document', 'doc_package_import', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Package Release (Paket Release)
CREATE TABLE IF NOT EXISTS "doc_package_release" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "package" VARCHAR(140),
    "publish" BOOLEAN NOT NULL DEFAULT FALSE,
    "path" TEXT,
    "major" BIGINT NOT NULL DEFAULT 0,
    "minor" BIGINT NOT NULL DEFAULT 0,
    "patch" BIGINT NOT NULL DEFAULT 0,
    "release_notes" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_package_release_package" ON "doc_package_release" ("package");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('package_release', 'Package Release', 'document', 'doc_package_release', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Page (Halaman Khusus)
CREATE TABLE IF NOT EXISTS "doc_page" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "system_page" BOOLEAN NOT NULL DEFAULT FALSE,
    "shared_page" BOOLEAN NOT NULL DEFAULT FALSE,
    "page_name" VARCHAR(255),
    "title" VARCHAR(255),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Frappe UI')),
    "island" VARCHAR(255),
    "icon" VARCHAR(255),
    "module" VARCHAR(140),
    "restrict_to_domain" VARCHAR(140),
    "standard" VARCHAR(140) CHECK ("standard" IS NULL OR "standard" = '' OR "standard" IN ('Yes', 'No'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_page_page_name" ON "doc_page" ("page_name") WHERE "page_name" IS NOT NULL AND "page_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_page_module" ON "doc_page" ("module");
CREATE INDEX IF NOT EXISTS "idx_page_restrict_to_domain" ON "doc_page" ("restrict_to_domain");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('page', 'Page', 'document', 'doc_page', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Patch Log (Tambalan Log)
CREATE TABLE IF NOT EXISTS "doc_patch_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "patch" TEXT,
    "skipped" BOOLEAN NOT NULL DEFAULT FALSE,
    "traceback" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('patch_log', 'Patch Log', 'document', 'doc_patch_log', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Permission Inspector (permission_inspector) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('permission_inspector', 'Permission Inspector', 'single', NULL, 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Permission Log (Izin Log)
CREATE TABLE IF NOT EXISTS "doc_permission_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "changed_by" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Updated', 'Removed', 'Added')),
    "for_doctype" VARCHAR(140),
    "for_document" VARCHAR(140),
    "reference_type" VARCHAR(140),
    "reference" VARCHAR(140),
    "changes" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_permission_log_changed_by" ON "doc_permission_log" ("changed_by");
CREATE INDEX IF NOT EXISTS "idx_permission_log_for_doctype" ON "doc_permission_log" ("for_doctype");
CREATE INDEX IF NOT EXISTS "idx_permission_log_reference_type" ON "doc_permission_log" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_permission_log_for_doctype_for_document" ON "doc_permission_log" ("for_doctype", "for_document");
CREATE INDEX IF NOT EXISTS "idx_permission_log_reference_type_reference" ON "doc_permission_log" ("reference_type", "reference");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('permission_log', 'Permission Log', 'document', 'doc_permission_log', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Permission Type (Izin Tipe)
CREATE TABLE IF NOT EXISTS "doc_permission_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "perm_type" VARCHAR(255),
    "doc_type" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_permission_type_doc_type" ON "doc_permission_type" ("doc_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('permission_type', 'Permission Type', 'document', 'doc_permission_type', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Prepared Report (Prepared Laporan)
CREATE TABLE IF NOT EXISTS "doc_prepared_report" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Error', 'Queued', 'Completed', 'Started', 'Cancelled')),
    "report_name" VARCHAR(255),
    "job_id" VARCHAR(255),
    "report_end_time" TIMESTAMPTZ,
    "peak_memory_usage" BIGINT NOT NULL DEFAULT 0,
    "error_message" TEXT,
    "filters" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('prepared_report', 'Prepared Report', 'document', 'doc_prepared_report', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [virtual] Recorder (recorder) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('recorder', 'Recorder', 'virtual', NULL, 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Recorder Event (Perekam Acara)
CREATE TABLE IF NOT EXISTS "doc_recorder_event" (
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
    "label" VARCHAR(255),
    "ref_doctype" VARCHAR(255),
    "ref_name" VARCHAR(255),
    "apps" VARCHAR(255),
    "queries" BIGINT NOT NULL DEFAULT 0,
    "duration" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "method" VARCHAR(255),
    "depth" BIGINT NOT NULL DEFAULT 0,
    "seq" BIGINT NOT NULL DEFAULT 0,
    "handlers" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_recorder_event_parent_lookup" ON "doc_recorder_event" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('recorder_event', 'Recorder Event', 'child_table', 'doc_recorder_event', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Recorder Query (Perekam Query)
CREATE TABLE IF NOT EXISTS "doc_recorder_query" (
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
    "index" BIGINT NOT NULL DEFAULT 0,
    "query" VARCHAR(255),
    "duration" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "exact_copies" BIGINT NOT NULL DEFAULT 0,
    "normalized_query" VARCHAR(255),
    "normalized_copies" BIGINT NOT NULL DEFAULT 0,
    "stack" TEXT,
    "explain_result" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_recorder_query_parent_lookup" ON "doc_recorder_query" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('recorder_query', 'Recorder Query', 'child_table', 'doc_recorder_query', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Recorder Suggested Index (Perekam Suggested Indeks)
CREATE TABLE IF NOT EXISTS "doc_recorder_suggested_index" (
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
    "table" VARCHAR(255),
    "column" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_recorder_suggested_index_parent_lookup" ON "doc_recorder_suggested_index" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('recorder_suggested_index', 'Recorder Suggested Index', 'child_table', 'doc_recorder_suggested_index', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Report (Laporan)
CREATE TABLE IF NOT EXISTS "doc_report" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "report_name" VARCHAR(255),
    "ref_doctype" VARCHAR(140),
    "reference_report" VARCHAR(255),
    "is_standard" VARCHAR(140) CHECK ("is_standard" IS NULL OR "is_standard" = '' OR "is_standard" IN ('No', 'Yes')),
    "module" VARCHAR(140),
    "documentation_url" VARCHAR(255),
    "report_type" VARCHAR(140) CHECK ("report_type" IS NULL OR "report_type" = '' OR "report_type" IN ('Report Builder', 'Query Report', 'Script Report', 'Custom Report')),
    "letter_head" VARCHAR(140),
    "add_total_row" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "prepared_report" BOOLEAN NOT NULL DEFAULT FALSE,
    "snapshot_report" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_prepared_report_automation" BOOLEAN NOT NULL DEFAULT FALSE,
    "add_translate_data" BOOLEAN NOT NULL DEFAULT FALSE,
    "timeout" BIGINT NOT NULL DEFAULT 0,
    "query" TEXT,
    "report_script" TEXT,
    "javascript" TEXT,
    "json" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_report_report_name" ON "doc_report" ("report_name") WHERE "report_name" IS NOT NULL AND "report_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_report_ref_doctype" ON "doc_report" ("ref_doctype");
CREATE INDEX IF NOT EXISTS "idx_report_module" ON "doc_report" ("module");
CREATE INDEX IF NOT EXISTS "idx_report_letter_head" ON "doc_report" ("letter_head");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('report', 'Report', 'document', 'doc_report', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Report Column (Laporan Kolom)
CREATE TABLE IF NOT EXISTS "doc_report_column" (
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
    "fieldname" VARCHAR(255),
    "label" VARCHAR(255),
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Check', 'Currency', 'Data', 'Date', 'Datetime', 'Duration', 'Dynamic Link', 'Float', 'Fold', 'Int', 'Link', 'Select', 'Time')),
    "options" VARCHAR(255),
    "width" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_report_column_parent_lookup" ON "doc_report_column" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('report_column', 'Report Column', 'child_table', 'doc_report_column', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Report Filter (Laporan Filter)
CREATE TABLE IF NOT EXISTS "doc_report_filter" (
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
    "label" VARCHAR(255),
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Check', 'Currency', 'Data', 'Date', 'Datetime', 'Dynamic Link', 'Float', 'Fold', 'Int', 'Link', 'Select', 'Time')),
    "fieldname" VARCHAR(255),
    "mandatory" BOOLEAN NOT NULL DEFAULT FALSE,
    "wildcard_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "options" TEXT,
    "default" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_report_filter_parent_lookup" ON "doc_report_filter" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('report_filter', 'Report Filter', 'child_table', 'doc_report_filter', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Role (Peran Akses (Role))
CREATE TABLE IF NOT EXISTS "doc_role" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "role_name" VARCHAR(255),
    "home_page" VARCHAR(255),
    "restrict_to_domain" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_custom" BOOLEAN NOT NULL DEFAULT FALSE,
    "desk_access" BOOLEAN NOT NULL DEFAULT FALSE,
    "two_factor_auth" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_role_role_name" ON "doc_role" ("role_name") WHERE "role_name" IS NOT NULL AND "role_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_role_restrict_to_domain" ON "doc_role" ("restrict_to_domain");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('role', 'Role', 'document', 'doc_role', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Role Permission for Page and Report (role_permission_for_page_and_report) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('role_permission_for_page_and_report', 'Role Permission for Page and Report', 'single', NULL, 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Role Profile (Profil Peran)
CREATE TABLE IF NOT EXISTS "doc_role_profile" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "role_profile" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_role_profile_role_profile" ON "doc_role_profile" ("role_profile") WHERE "role_profile" IS NOT NULL AND "role_profile" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('role_profile', 'Role Profile', 'document', 'doc_role_profile', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [virtual] RQ Job (rq_job) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('rq_job', 'RQ Job', 'virtual', NULL, 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [virtual] RQ Worker (rq_worker) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('rq_worker', 'RQ Worker', 'virtual', NULL, 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Scheduled Job Log (Scheduled Pekerjaan Log)
CREATE TABLE IF NOT EXISTS "doc_scheduled_job_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Scheduled', 'Complete', 'Failed')),
    "scheduled_job_type" VARCHAR(140),
    "details" TEXT,
    "debug_log" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_scheduled_job_log_scheduled_job_type" ON "doc_scheduled_job_log" ("scheduled_job_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('scheduled_job_log', 'Scheduled Job Log', 'document', 'doc_scheduled_job_log', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Scheduled Job Type (Scheduled Pekerjaan Tipe)
CREATE TABLE IF NOT EXISTS "doc_scheduled_job_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "stopped" BOOLEAN NOT NULL DEFAULT FALSE,
    "method" VARCHAR(255),
    "server_script" VARCHAR(140),
    "scheduler_event" VARCHAR(140),
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('All', 'Hourly', 'Hourly Long', 'Hourly Maintenance', 'Daily', 'Daily Long', 'Daily Maintenance', 'Weekly', 'Weekly Long', 'Monthly', 'Monthly Long', 'Cron', 'Yearly', 'Annual')),
    "cron_format" VARCHAR(255),
    "create_log" BOOLEAN NOT NULL DEFAULT FALSE,
    "last_execution" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS "idx_scheduled_job_type_server_script" ON "doc_scheduled_job_type" ("server_script");
CREATE INDEX IF NOT EXISTS "idx_scheduled_job_type_scheduler_event" ON "doc_scheduled_job_type" ("scheduler_event");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('scheduled_job_type', 'Scheduled Job Type', 'document', 'doc_scheduled_job_type', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Scheduler Event (Scheduler Acara)
CREATE TABLE IF NOT EXISTS "doc_scheduler_event" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "scheduled_against" VARCHAR(140),
    "method" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_scheduler_event_scheduled_against" ON "doc_scheduler_event" ("scheduled_against");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('scheduler_event', 'Scheduler Event', 'document', 'doc_scheduler_event', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Security Settings (security_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('security_settings', 'Security Settings', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Security Settings Contact (Keamanan Pengaturan Kontak)
CREATE TABLE IF NOT EXISTS "doc_security_settings_contact" (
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
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Website', 'Email', 'Phone')),
    "contact" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_security_settings_contact_parent_lookup" ON "doc_security_settings_contact" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('security_settings_contact', 'Security Settings Contact', 'child_table', 'doc_security_settings_contact', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Security Settings Language (Keamanan Pengaturan Bahasa)
CREATE TABLE IF NOT EXISTS "doc_security_settings_language" (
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
    "language" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_security_settings_language_parent_lookup" ON "doc_security_settings_language" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_security_settings_language_language" ON "doc_security_settings_language" ("language");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('security_settings_language', 'Security Settings Language', 'child_table', 'doc_security_settings_language', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Server Script (Skrip Server)
CREATE TABLE IF NOT EXISTS "doc_server_script" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "script_type" VARCHAR(140) CHECK ("script_type" IS NULL OR "script_type" = '' OR "script_type" IN ('DocType Event', 'Scheduler Event', 'Permission Query', 'API', 'Workflow Task')),
    "reference_doctype" VARCHAR(140),
    "event_frequency" VARCHAR(140) CHECK ("event_frequency" IS NULL OR "event_frequency" = '' OR "event_frequency" IN ('All', 'Hourly', 'Daily', 'Weekly', 'Monthly', 'Yearly', 'Hourly Long', 'Daily Long', 'Weekly Long', 'Monthly Long', 'Cron')),
    "cron_format" VARCHAR(255),
    "doctype_event" VARCHAR(140) CHECK ("doctype_event" IS NULL OR "doctype_event" = '' OR "doctype_event" IN ('Before Insert', 'Before Validate', 'Before Save', 'After Insert', 'After Save', 'Before Rename', 'After Rename', 'Before Submit', 'After Submit', 'Before Cancel', 'After Cancel', 'Before Discard', 'After Discard', 'Before Delete', 'After Delete', 'Before Save (Submitted Document)', 'After Save (Submitted Document)', 'Before Print', 'On Payment Authorization', 'On Payment Paid', 'On Payment Failed', 'On Payment Charge Processed', 'On Payment Mandate Charge Processed', 'On Payment Mandate Acquisition Processed')),
    "api_method" VARCHAR(255),
    "allow_guest" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "script" TEXT,
    "enable_rate_limit" BOOLEAN NOT NULL DEFAULT FALSE,
    "rate_limit_count" BIGINT NOT NULL DEFAULT 0,
    "rate_limit_seconds" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_server_script_reference_doctype" ON "doc_server_script" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_server_script_module" ON "doc_server_script" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('server_script', 'Server Script', 'document', 'doc_server_script', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Session Default (Sesi Bawaan)
CREATE TABLE IF NOT EXISTS "doc_session_default" (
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
    "ref_doctype" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_session_default_parent_lookup" ON "doc_session_default" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_session_default_ref_doctype" ON "doc_session_default" ("ref_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('session_default', 'Session Default', 'child_table', 'doc_session_default', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Session Default Settings (session_default_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('session_default_settings', 'Session Default Settings', 'single', NULL, 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: SMS Log (SMS Log)
CREATE TABLE IF NOT EXISTS "doc_sms_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "sender_name" VARCHAR(255),
    "sent_on" DATE,
    "message" TEXT,
    "no_of_requested_sms" BIGINT NOT NULL DEFAULT 0,
    "requested_numbers" TEXT,
    "no_of_sent_sms" BIGINT NOT NULL DEFAULT 0,
    "sent_to" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sms_log', 'SMS Log', 'document', 'doc_sms_log', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: SMS Parameter (SMS Parameter)
CREATE TABLE IF NOT EXISTS "doc_sms_parameter" (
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
    "parameter" VARCHAR(255),
    "value" VARCHAR(255),
    "header" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_sms_parameter_parent_lookup" ON "doc_sms_parameter" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sms_parameter', 'SMS Parameter', 'child_table', 'doc_sms_parameter', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] SMS Settings (sms_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sms_settings', 'SMS Settings', 'single', NULL, 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Submission Queue (Submission Antrean)
CREATE TABLE IF NOT EXISTS "doc_submission_queue" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'Finished', 'Failed')),
    "job_id" VARCHAR(140),
    "ended_at" TIMESTAMPTZ,
    "ref_doctype" VARCHAR(140),
    "ref_docname" VARCHAR(140),
    "exception" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_submission_queue_job_id" ON "doc_submission_queue" ("job_id");
CREATE INDEX IF NOT EXISTS "idx_submission_queue_ref_doctype" ON "doc_submission_queue" ("ref_doctype");
CREATE INDEX IF NOT EXISTS "idx_submission_queue_ref_doctype_ref_docname" ON "doc_submission_queue" ("ref_doctype", "ref_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('submission_queue', 'Submission Queue', 'document', 'doc_submission_queue', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Success Action (Success Action)
CREATE TABLE IF NOT EXISTS "doc_success_action" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "ref_doctype" VARCHAR(140),
    "first_success_message" VARCHAR(255),
    "message" VARCHAR(255),
    "next_actions" VARCHAR(255),
    "action_timeout" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_success_action_ref_doctype" ON "doc_success_action" ("ref_doctype");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_success_action_ref_doctype" ON "doc_success_action" ("ref_doctype") WHERE "ref_doctype" IS NOT NULL AND "ref_doctype" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('success_action', 'Success Action', 'document', 'doc_success_action', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] System Settings (system_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_settings', 'System Settings', 'single', NULL, 131)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Translation (Terjemahan)
CREATE TABLE IF NOT EXISTS "doc_translation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "contributed" BOOLEAN NOT NULL DEFAULT FALSE,
    "language" VARCHAR(140),
    "source_text" TEXT,
    "context" VARCHAR(255),
    "translated_text" TEXT,
    "contribution_status" VARCHAR(140) CHECK ("contribution_status" IS NULL OR "contribution_status" = '' OR "contribution_status" IN ('Pending', 'Verified', 'Rejected')),
    "contribution_docname" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_translation_language" ON "doc_translation" ("language");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('translation', 'Translation', 'document', 'doc_translation', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User (Pengguna Sistem)
CREATE TABLE IF NOT EXISTS "doc_user" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "email" VARCHAR(255),
    "first_name" VARCHAR(255),
    "middle_name" VARCHAR(255),
    "last_name" VARCHAR(255),
    "full_name" VARCHAR(255),
    "username" VARCHAR(255),
    "language" VARCHAR(140),
    "time_zone" VARCHAR(255),
    "send_welcome_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "unsubscribed" BOOLEAN NOT NULL DEFAULT FALSE,
    "user_image" TEXT,
    "role_profile_name" VARCHAR(140),
    "module_profile" VARCHAR(140),
    "home_settings" TEXT,
    "gender" VARCHAR(140),
    "birth_date" DATE,
    "interest" TEXT,
    "phone" VARCHAR(255),
    "location" VARCHAR(255),
    "bio" TEXT,
    "mobile_no" VARCHAR(255),
    "mute_sounds" BOOLEAN NOT NULL DEFAULT FALSE,
    "desk_theme" VARCHAR(140) CHECK ("desk_theme" IS NULL OR "desk_theme" = '' OR "desk_theme" IN ('Light', 'Dark', 'Automatic')),
    "code_editor_type" VARCHAR(140) CHECK ("code_editor_type" IS NULL OR "code_editor_type" = '' OR "code_editor_type" IN ('vscode', 'vim', 'emacs')),
    "banner_image" TEXT,
    "search_bar" BOOLEAN NOT NULL DEFAULT FALSE,
    "notifications" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_my_space" BOOLEAN NOT NULL DEFAULT FALSE,
    "dock_mode" VARCHAR(140) CHECK ("dock_mode" IS NULL OR "dock_mode" = '' OR "dock_mode" IN ('Floating', 'Pinned')),
    "list_sidebar" BOOLEAN NOT NULL DEFAULT FALSE,
    "bulk_actions" BOOLEAN NOT NULL DEFAULT FALSE,
    "view_switcher" BOOLEAN NOT NULL DEFAULT FALSE,
    "form_sidebar" BOOLEAN NOT NULL DEFAULT FALSE,
    "form_navigation_buttons" BOOLEAN NOT NULL DEFAULT FALSE,
    "timeline" BOOLEAN NOT NULL DEFAULT FALSE,
    "dashboard" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_absolute_datetime_in_timeline" BOOLEAN NOT NULL DEFAULT FALSE,
    "report_split_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "new_password" BYTEA,
    "logout_all_sessions" BOOLEAN NOT NULL DEFAULT FALSE,
    "reset_password_key" VARCHAR(255),
    "last_reset_password_key_generated_on" TIMESTAMPTZ,
    "last_password_reset_date" DATE,
    "redirect_url" TEXT,
    "document_follow_notify" BOOLEAN NOT NULL DEFAULT FALSE,
    "document_follow_frequency" VARCHAR(140) CHECK ("document_follow_frequency" IS NULL OR "document_follow_frequency" = '' OR "document_follow_frequency" IN ('Hourly', 'Daily', 'Weekly')),
    "follow_created_documents" BOOLEAN NOT NULL DEFAULT FALSE,
    "follow_commented_documents" BOOLEAN NOT NULL DEFAULT FALSE,
    "follow_liked_documents" BOOLEAN NOT NULL DEFAULT FALSE,
    "follow_assigned_documents" BOOLEAN NOT NULL DEFAULT FALSE,
    "follow_shared_documents" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_signature" TEXT,
    "thread_notify" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_me_a_copy" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_read_receipt" BOOLEAN NOT NULL DEFAULT FALSE,
    "allowed_in_mentions" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_workspace" VARCHAR(140),
    "default_app" VARCHAR(140),
    "simultaneous_sessions" BIGINT NOT NULL DEFAULT 0,
    "restrict_ip" TEXT,
    "last_ip" VARCHAR(255),
    "login_after" BIGINT NOT NULL DEFAULT 0,
    "user_type" VARCHAR(140),
    "last_active" TIMESTAMPTZ,
    "login_before" BIGINT NOT NULL DEFAULT 0,
    "bypass_restrict_ip_check_if_2fa_enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "last_login" VARCHAR(255),
    "last_known_versions" TEXT,
    "api_key" VARCHAR(255),
    "api_secret" BYTEA,
    "onboarding_status" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_user_username" ON "doc_user" ("username") WHERE "username" IS NOT NULL AND "username" <> '';
CREATE INDEX IF NOT EXISTS "idx_user_language" ON "doc_user" ("language");
CREATE INDEX IF NOT EXISTS "idx_user_role_profile_name" ON "doc_user" ("role_profile_name");
CREATE INDEX IF NOT EXISTS "idx_user_module_profile" ON "doc_user" ("module_profile");
CREATE INDEX IF NOT EXISTS "idx_user_gender" ON "doc_user" ("gender");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_user_mobile_no" ON "doc_user" ("mobile_no") WHERE "mobile_no" IS NOT NULL AND "mobile_no" <> '';
CREATE INDEX IF NOT EXISTS "idx_user_default_workspace" ON "doc_user" ("default_workspace");
CREATE INDEX IF NOT EXISTS "idx_user_user_type" ON "doc_user" ("user_type");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_user_api_key" ON "doc_user" ("api_key") WHERE "api_key" IS NOT NULL AND "api_key" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user', 'User', 'document', 'doc_user', 113)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Document Type (Pengguna Dokumen Tipe)
CREATE TABLE IF NOT EXISTS "doc_user_document_type" (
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
    "document_type" VARCHAR(140),
    "is_custom" BOOLEAN NOT NULL DEFAULT FALSE,
    "read" BOOLEAN NOT NULL DEFAULT FALSE,
    "write" BOOLEAN NOT NULL DEFAULT FALSE,
    "create" BOOLEAN NOT NULL DEFAULT FALSE,
    "submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "cancel" BOOLEAN NOT NULL DEFAULT FALSE,
    "amend" BOOLEAN NOT NULL DEFAULT FALSE,
    "delete" BOOLEAN NOT NULL DEFAULT FALSE,
    "email" BOOLEAN NOT NULL DEFAULT FALSE,
    "share" BOOLEAN NOT NULL DEFAULT FALSE,
    "print" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_user_document_type_parent_lookup" ON "doc_user_document_type" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_document_type_document_type" ON "doc_user_document_type" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_document_type', 'User Document Type', 'child_table', 'doc_user_document_type', 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Email (Pengguna Email)
CREATE TABLE IF NOT EXISTS "doc_user_email" (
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
    "email_account" VARCHAR(140),
    "email_id" VARCHAR(255),
    "awaiting_password" BOOLEAN NOT NULL DEFAULT FALSE,
    "used_oauth" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_outgoing" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_user_email_parent_lookup" ON "doc_user_email" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_email_email_account" ON "doc_user_email" ("email_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_email', 'User Email', 'child_table', 'doc_user_email', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Group (Pengguna Grup)
CREATE TABLE IF NOT EXISTS "doc_user_group" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_group', 'User Group', 'document', 'doc_user_group', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Group Member (Pengguna Grup Anggota)
CREATE TABLE IF NOT EXISTS "doc_user_group_member" (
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
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_group_member_parent_lookup" ON "doc_user_group_member" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_group_member_user" ON "doc_user_group_member" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_group_member', 'User Group Member', 'child_table', 'doc_user_group_member', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Invitation (Pengguna Invitation)
CREATE TABLE IF NOT EXISTS "doc_user_invitation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "email" VARCHAR(255),
    "app_name" VARCHAR(140),
    "redirect_to_path" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Accepted', 'Expired', 'Cancelled')),
    "invited_by" VARCHAR(140),
    "key" VARCHAR(255),
    "user" VARCHAR(140),
    "email_sent_at" TIMESTAMPTZ,
    "accepted_at" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS "idx_user_invitation_invited_by" ON "doc_user_invitation" ("invited_by");
CREATE INDEX IF NOT EXISTS "idx_user_invitation_user" ON "doc_user_invitation" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_invitation', 'User Invitation', 'document', 'doc_user_invitation', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Permission (Batasan Data Pengguna)
CREATE TABLE IF NOT EXISTS "doc_user_permission" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "user" VARCHAR(140),
    "allow" VARCHAR(140),
    "for_value" VARCHAR(140),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_to_all_doctypes" BOOLEAN NOT NULL DEFAULT FALSE,
    "applicable_for" VARCHAR(140),
    "hide_descendants" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_user_permission_user" ON "doc_user_permission" ("user");
CREATE INDEX IF NOT EXISTS "idx_user_permission_allow" ON "doc_user_permission" ("allow");
CREATE INDEX IF NOT EXISTS "idx_user_permission_applicable_for" ON "doc_user_permission" ("applicable_for");
CREATE INDEX IF NOT EXISTS "idx_user_permission_allow_for_value" ON "doc_user_permission" ("allow", "for_value");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_permission', 'User Permission', 'document', 'doc_user_permission', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Role (Pengguna Peran)
CREATE TABLE IF NOT EXISTS "doc_user_role" (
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
    "role" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_role_parent_lookup" ON "doc_user_role" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_role_role" ON "doc_user_role" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_role', 'User Role', 'child_table', 'doc_user_role', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Role Profile (Pengguna Peran Profil)
CREATE TABLE IF NOT EXISTS "doc_user_role_profile" (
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
    "role_profile" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_role_profile_parent_lookup" ON "doc_user_role_profile" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_role_profile_role_profile" ON "doc_user_role_profile" ("role_profile");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_role_profile', 'User Role Profile', 'child_table', 'doc_user_role_profile', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Select Document Type (Pengguna Pilih Dokumen Tipe)
CREATE TABLE IF NOT EXISTS "doc_user_select_document_type" (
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
    "document_type" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_select_document_type_parent_lookup" ON "doc_user_select_document_type" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_select_document_type_document_type" ON "doc_user_select_document_type" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_select_document_type', 'User Select Document Type', 'child_table', 'doc_user_select_document_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Session Display (Pengguna Sesi Tampilan)
CREATE TABLE IF NOT EXISTS "doc_user_session_display" (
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
    "id" VARCHAR(255),
    "is_current" BOOLEAN NOT NULL DEFAULT FALSE,
    "ip_address" VARCHAR(255),
    "user_agent" TEXT,
    "session_created" TIMESTAMPTZ,
    "last_updated" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS "idx_user_session_display_parent_lookup" ON "doc_user_session_display" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_session_display', 'User Session Display', 'child_table', 'doc_user_session_display', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Social Login (Pengguna Sosial Login)
CREATE TABLE IF NOT EXISTS "doc_user_social_login" (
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
    "provider" VARCHAR(255),
    "username" VARCHAR(255),
    "userid" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_user_social_login_parent_lookup" ON "doc_user_social_login" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_social_login', 'User Social Login', 'child_table', 'doc_user_social_login', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Type (Pengguna Tipe)
CREATE TABLE IF NOT EXISTS "doc_user_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "role" VARCHAR(140),
    "apply_user_permission_on" VARCHAR(140),
    "user_id_field" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_type_role" ON "doc_user_type" ("role");
CREATE INDEX IF NOT EXISTS "idx_user_type_apply_user_permission_on" ON "doc_user_type" ("apply_user_permission_on");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_type', 'User Type', 'document', 'doc_user_type', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Type Module (Pengguna Tipe Modul)
CREATE TABLE IF NOT EXISTS "doc_user_type_module" (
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
    "module" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_type_module_parent_lookup" ON "doc_user_type_module" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_type_module_module" ON "doc_user_type_module" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_type_module', 'User Type Module', 'child_table', 'doc_user_type_module', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: User Workspaces (Pengguna Workspaces)
CREATE TABLE IF NOT EXISTS "doc_user_workspaces" (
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
    "workspace" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_user_workspaces_parent_lookup" ON "doc_user_workspaces" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_user_workspaces_workspace" ON "doc_user_workspaces" ("workspace");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('user_workspaces', 'User Workspaces', 'child_table', 'doc_user_workspaces', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Version (Versi)
CREATE TABLE IF NOT EXISTS "doc_version" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "ref_doctype" VARCHAR(140),
    "docname" VARCHAR(255),
    "data" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_version_ref_doctype" ON "doc_version" ("ref_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('version', 'Version', 'document', 'doc_version', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: View Log (Tampilan Log)
CREATE TABLE IF NOT EXISTS "doc_view_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "viewed_by" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_view_log_reference_doctype" ON "doc_view_log" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_view_log_reference_doctype_reference_name" ON "doc_view_log" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('view_log', 'View Log', 'document', 'doc_view_log', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_access_log", "doc_activity_log", "doc_amended_document_naming_settings", "doc_api_request_log", "doc_attachment_queue", "doc_block_module", "doc_comment", "doc_communication", "doc_communication_link", "doc_custom_docperm", "doc_custom_role", "doc_data_import", "doc_data_import_log", "doc_data_import_skipped_row", "doc_data_import_value_mapping", "doc_defaultvalue", "doc_deleted_document", "doc_docfield", "doc_docperm", "doc_docshare", "doc_doctype", "doc_doctype_action", "doc_doctype_link", "doc_doctype_settings_map", "doc_doctype_settings_map_item", "doc_doctype_state", "doc_doctype_to_sync", "doc_document_naming_rule", "doc_document_naming_rule_condition", "doc_document_share_key", "doc_domain", "doc_duckdb_sync", "doc_duckdb_sync_item", "doc_dynamic_link", "doc_error_log", "doc_file", "doc_has_domain", "doc_has_role", "doc_installed_application", "doc_language", "doc_log_setting_user", "doc_logs_to_clear", "doc_module_def", "doc_module_profile", "doc_navbar_item", "doc_package", "doc_package_import", "doc_package_release", "doc_page", "doc_patch_log", "doc_permission_log", "doc_permission_type", "doc_prepared_report", "doc_recorder_event", "doc_recorder_query", "doc_recorder_suggested_index", "doc_report", "doc_report_column", "doc_report_filter", "doc_role", "doc_role_profile", "doc_scheduled_job_log", "doc_scheduled_job_type", "doc_scheduler_event", "doc_security_settings_contact", "doc_security_settings_language", "doc_server_script", "doc_session_default", "doc_sms_log", "doc_sms_parameter", "doc_submission_queue", "doc_success_action", "doc_translation", "doc_user", "doc_user_document_type", "doc_user_email", "doc_user_group", "doc_user_group_member", "doc_user_invitation", "doc_user_permission", "doc_user_role", "doc_user_role_profile", "doc_user_select_document_type", "doc_user_session_display", "doc_user_social_login", "doc_user_type", "doc_user_type_module", "doc_user_workspaces", "doc_version", "doc_view_log" TO "countimo_app";
    END IF;
END $$;
