-- Countimo Clean-Room Migration 0012: Module Automation (15 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Assignment Rule (Aturan Penugasan)
CREATE TABLE IF NOT EXISTS "doc_assignment_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "due_date_based_on" VARCHAR(140),
    "priority" BIGINT NOT NULL DEFAULT 0,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "assign_condition" TEXT,
    "unassign_condition" TEXT,
    "close_condition" TEXT,
    "rule" VARCHAR(140) CHECK ("rule" IS NULL OR "rule" = '' OR "rule" IN ('Round Robin', 'Load Balancing', 'Based on Field', 'Weighted Distribution')),
    "field" VARCHAR(140),
    "last_user" VARCHAR(140),
    "current_index" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_assignment_rule_document_type" ON "doc_assignment_rule" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_assignment_rule_last_user" ON "doc_assignment_rule" ("last_user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('assignment_rule', 'Assignment Rule', 'document', 'doc_assignment_rule', 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Assignment Rule Day (Penugasan Aturan Hari)
CREATE TABLE IF NOT EXISTS "doc_assignment_rule_day" (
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
    "day" VARCHAR(140) CHECK ("day" IS NULL OR "day" = '' OR "day" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'))
);
CREATE INDEX IF NOT EXISTS "idx_assignment_rule_day_parent_lookup" ON "doc_assignment_rule_day" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('assignment_rule_day', 'Assignment Rule Day', 'child_table', 'doc_assignment_rule_day', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Assignment Rule User (Penugasan Aturan Pengguna)
CREATE TABLE IF NOT EXISTS "doc_assignment_rule_user" (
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
    "user" VARCHAR(140),
    "weight" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_assignment_rule_user_parent_lookup" ON "doc_assignment_rule_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_assignment_rule_user_user" ON "doc_assignment_rule_user" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('assignment_rule_user', 'Assignment Rule User', 'child_table', 'doc_assignment_rule_user', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Auto Repeat (Transaksi Berulang)
CREATE TABLE IF NOT EXISTS "doc_auto_repeat" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "reference_doctype" VARCHAR(140),
    "reference_document" VARCHAR(140),
    "submit_on_creation" BOOLEAN NOT NULL DEFAULT FALSE,
    "start_date" DATE,
    "end_date" DATE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('Daily', 'Weekly', 'Fortnightly', 'Monthly', 'Quarterly', 'Half-yearly', 'Yearly')),
    "repeat_on_day" BIGINT NOT NULL DEFAULT 0,
    "repeat_on_last_day" BOOLEAN NOT NULL DEFAULT FALSE,
    "next_schedule_date" DATE,
    "generate_separate_documents_for_each_assignee" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_by_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "recipients" TEXT,
    "template" VARCHAR(140),
    "subject" VARCHAR(255),
    "message" TEXT,
    "print_format" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Disabled', 'Completed'))
);
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_reference_doctype" ON "doc_auto_repeat" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_template" ON "doc_auto_repeat" ("template");
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_print_format" ON "doc_auto_repeat" ("print_format");
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_reference_doctype_reference_document" ON "doc_auto_repeat" ("reference_doctype", "reference_document");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('auto_repeat', 'Auto Repeat', 'document', 'doc_auto_repeat', 28)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Auto Repeat Day (Otomatis Berulang Hari)
CREATE TABLE IF NOT EXISTS "doc_auto_repeat_day" (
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
    "day" VARCHAR(140) CHECK ("day" IS NULL OR "day" = '' OR "day" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'))
);
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_day_parent_lookup" ON "doc_auto_repeat_day" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('auto_repeat_day', 'Auto Repeat Day', 'child_table', 'doc_auto_repeat_day', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Auto Repeat User (Otomatis Berulang Pengguna)
CREATE TABLE IF NOT EXISTS "doc_auto_repeat_user" (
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
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_user_parent_lookup" ON "doc_auto_repeat_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_auto_repeat_user_user" ON "doc_auto_repeat_user" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('auto_repeat_user', 'Auto Repeat User', 'child_table', 'doc_auto_repeat_user', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Automation Action (Otomasi Action)
CREATE TABLE IF NOT EXISTS "doc_automation_action" (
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
    "step_key" VARCHAR(255),
    "step_type" VARCHAR(255),
    "action_type" VARCHAR(140),
    "target" VARCHAR(255),
    "output_alias" VARCHAR(255),
    "params" JSONB,
    "step_condition" TEXT,
    "related_condition" JSONB,
    "parent_step" BIGINT NOT NULL DEFAULT 0,
    "branch" VARCHAR(140) CHECK ("branch" IS NULL OR "branch" = '' OR "branch" IN ('If', 'Else'))
);
CREATE INDEX IF NOT EXISTS "idx_automation_action_parent_lookup" ON "doc_automation_action" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_action', 'Automation Action', 'child_table', 'doc_automation_action', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Automation Event Subscription (Otomasi Acara Langganan)
CREATE TABLE IF NOT EXISTS "doc_automation_event_subscription" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "event_name" VARCHAR(255),
    "correlation_key" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Waiting', 'Matched', 'Timed Out', 'Cancelled')),
    "expires_at" TIMESTAMPTZ,
    "run" VARCHAR(140),
    "step_key" VARCHAR(255),
    "resume_queue" VARCHAR(140),
    "event_payload" JSONB
);
CREATE INDEX IF NOT EXISTS "idx_automation_event_subscription_run" ON "doc_automation_event_subscription" ("run");
CREATE INDEX IF NOT EXISTS "idx_automation_event_subscription_resume_queue" ON "doc_automation_event_subscription" ("resume_queue");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_event_subscription', 'Automation Event Subscription', 'document', 'doc_automation_event_subscription', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Automation Flow (Alur Otomasi)
CREATE TABLE IF NOT EXISTS "doc_automation_flow" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "document_type" VARCHAR(140),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled_reason" TEXT,
    "trigger_type" VARCHAR(140) CHECK ("trigger_type" IS NULL OR "trigger_type" = '' OR "trigger_type" IN ('Doc Created', 'Doc Updated', 'Field Value Changed', 'Doc Deleted', 'Doc Submitted', 'Doc Cancelled', 'Date Based', 'Scheduled', 'Custom Event', 'Manual')),
    "trigger_field" VARCHAR(140),
    "from_value" VARCHAR(255),
    "to_value" VARCHAR(255),
    "custom_event" VARCHAR(255),
    "date_field" VARCHAR(140),
    "date_offset" BIGINT NOT NULL DEFAULT 0,
    "date_direction" VARCHAR(140) CHECK ("date_direction" IS NULL OR "date_direction" = '' OR "date_direction" IN ('Before', 'After')),
    "cron_expression" VARCHAR(255),
    "next_run" TIMESTAMPTZ,
    "filters" TEXT,
    "condition" TEXT,
    "relationships" JSONB,
    "revalidate_on_run" BOOLEAN NOT NULL DEFAULT FALSE,
    "run_as" VARCHAR(140) CHECK ("run_as" IS NULL OR "run_as" = '' OR "run_as" IN ('Triggering User', 'Document Owner', 'Automation User')),
    "automation_user" VARCHAR(140),
    "stop_on_error" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_automation_flow_document_type" ON "doc_automation_flow" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_automation_flow_automation_user" ON "doc_automation_flow" ("automation_user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_flow', 'Automation Flow', 'document', 'doc_automation_flow', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Automation Run (Otomasi Eksekusi)
CREATE TABLE IF NOT EXISTS "doc_automation_run" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "automation" VARCHAR(140),
    "automation_title" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Running', 'Waiting', 'Success', 'Partially Failed', 'Failed', 'Skipped')),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "user" VARCHAR(140),
    "depth" BIGINT NOT NULL DEFAULT 0,
    "queue_row" VARCHAR(255),
    "started_at" TIMESTAMPTZ,
    "ended_at" TIMESTAMPTZ,
    "error_summary" TEXT,
    "actions_snapshot" JSONB,
    "relationships" JSONB,
    "run_state" JSONB
);
CREATE INDEX IF NOT EXISTS "idx_automation_run_automation" ON "doc_automation_run" ("automation");
CREATE INDEX IF NOT EXISTS "idx_automation_run_reference_doctype" ON "doc_automation_run" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_automation_run_user" ON "doc_automation_run" ("user");
CREATE INDEX IF NOT EXISTS "idx_automation_run_reference_doctype_reference_name" ON "doc_automation_run" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_run', 'Automation Run', 'document', 'doc_automation_run', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Automation Run Step (Otomasi Eksekusi Langkah)
CREATE TABLE IF NOT EXISTS "doc_automation_run_step" (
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
    "step_idx" BIGINT NOT NULL DEFAULT 0,
    "step_key" VARCHAR(255),
    "action_type" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Success', 'Failed', 'Skipped', 'Waiting')),
    "duration_ms" BIGINT NOT NULL DEFAULT 0,
    "detail" TEXT,
    "message" TEXT,
    "exception" VARCHAR(255),
    "traceback" TEXT,
    "condition" TEXT,
    "condition_values" JSONB,
    "output" JSONB
);
CREATE INDEX IF NOT EXISTS "idx_automation_run_step_parent_lookup" ON "doc_automation_run_step" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_run_step', 'Automation Run Step', 'child_table', 'doc_automation_run_step', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Automation Settings (automation_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_settings', 'Automation Settings', 'single', NULL, 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Automation Trigger Queue (Antrean Pemicu Otomasi)
CREATE TABLE IF NOT EXISTS "doc_automation_trigger_queue" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "automation" VARCHAR(140),
    "ref_doctype" VARCHAR(255),
    "ref_name" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Scheduled', 'Running', 'Done', 'Failed', 'Skipped')),
    "triggered_at" TIMESTAMPTZ,
    "run_after" TIMESTAMPTZ,
    "attempt" BIGINT NOT NULL DEFAULT 0,
    "depth" BIGINT NOT NULL DEFAULT 0,
    "triggered_by" VARCHAR(140),
    "event_payload" JSONB,
    "resume_run" VARCHAR(255),
    "resume_from_idx" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_automation_trigger_queue_automation" ON "doc_automation_trigger_queue" ("automation");
CREATE INDEX IF NOT EXISTS "idx_automation_trigger_queue_triggered_by" ON "doc_automation_trigger_queue" ("triggered_by");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('automation_trigger_queue', 'Automation Trigger Queue', 'document', 'doc_automation_trigger_queue', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Milestone (Tonggak Pencapaian)
CREATE TABLE IF NOT EXISTS "doc_milestone" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(255),
    "track_field" VARCHAR(255),
    "value" VARCHAR(255),
    "milestone_tracker" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_milestone_reference_type" ON "doc_milestone" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_milestone_milestone_tracker" ON "doc_milestone" ("milestone_tracker");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('milestone', 'Milestone', 'document', 'doc_milestone', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Milestone Tracker (Tonggak Tracker)
CREATE TABLE IF NOT EXISTS "doc_milestone_tracker" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "track_field" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_milestone_tracker_document_type" ON "doc_milestone_tracker" ("document_type");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_milestone_tracker_document_type" ON "doc_milestone_tracker" ("document_type") WHERE "document_type" IS NOT NULL AND "document_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('milestone_tracker', 'Milestone Tracker', 'document', 'doc_milestone_tracker', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Reminder (Pengingat)
CREATE TABLE IF NOT EXISTS "doc_reminder" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "user" VARCHAR(140),
    "remind_at" TIMESTAMPTZ,
    "description" TEXT,
    "reminder_doctype" VARCHAR(140),
    "reminder_docname" VARCHAR(140),
    "notified" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_reminder_user" ON "doc_reminder" ("user");
CREATE INDEX IF NOT EXISTS "idx_reminder_reminder_doctype" ON "doc_reminder" ("reminder_doctype");
CREATE INDEX IF NOT EXISTS "idx_reminder_reminder_doctype_reminder_docname" ON "doc_reminder" ("reminder_doctype", "reminder_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('reminder', 'Reminder', 'document', 'doc_reminder', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_assignment_rule", "doc_assignment_rule_day", "doc_assignment_rule_user", "doc_auto_repeat", "doc_auto_repeat_day", "doc_auto_repeat_user", "doc_automation_action", "doc_automation_event_subscription", "doc_automation_flow", "doc_automation_run", "doc_automation_run_step", "doc_automation_trigger_queue", "doc_milestone", "doc_milestone_tracker", "doc_reminder" TO "countimo_app";
    END IF;
END $$;
