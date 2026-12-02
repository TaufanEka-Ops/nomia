-- Countimo Clean-Room Migration 0040: Module Workflow (9 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Workflow (Alur Persetujuan)
CREATE TABLE IF NOT EXISTS "doc_workflow" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workflow_name" VARCHAR(255),
    "document_type" VARCHAR(140),
    "is_active" BOOLEAN NOT NULL DEFAULT FALSE,
    "override_status" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_email_alert" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_action_confirmation" BOOLEAN NOT NULL DEFAULT FALSE,
    "workflow_state_field" VARCHAR(255),
    "workflow_data" JSONB
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workflow_workflow_name" ON "doc_workflow" ("workflow_name") WHERE "workflow_name" IS NOT NULL AND "workflow_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_workflow_document_type" ON "doc_workflow" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow', 'Workflow', 'document', 'doc_workflow', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Action (Alur Persetujuan Action)
CREATE TABLE IF NOT EXISTS "doc_workflow_action" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Completed')),
    "reference_name" VARCHAR(140),
    "reference_doctype" VARCHAR(140),
    "workflow_state" VARCHAR(255),
    "completed_by_role" VARCHAR(140),
    "completed_by" VARCHAR(140),
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_workflow_action_reference_doctype" ON "doc_workflow_action" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_workflow_action_completed_by_role" ON "doc_workflow_action" ("completed_by_role");
CREATE INDEX IF NOT EXISTS "idx_workflow_action_completed_by" ON "doc_workflow_action" ("completed_by");
CREATE INDEX IF NOT EXISTS "idx_workflow_action_user" ON "doc_workflow_action" ("user");
CREATE INDEX IF NOT EXISTS "idx_workflow_action_reference_doctype_reference_name" ON "doc_workflow_action" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_action', 'Workflow Action', 'document', 'doc_workflow_action', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Action Master (Master Aksi Persetujuan)
CREATE TABLE IF NOT EXISTS "doc_workflow_action_master" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workflow_action_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workflow_action_master_workflow_action_name" ON "doc_workflow_action_master" ("workflow_action_name") WHERE "workflow_action_name" IS NOT NULL AND "workflow_action_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_action_master', 'Workflow Action Master', 'document', 'doc_workflow_action_master', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Action Permitted Role (Alur Persetujuan Action Permitted Peran)
CREATE TABLE IF NOT EXISTS "doc_workflow_action_permitted_role" (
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
CREATE INDEX IF NOT EXISTS "idx_workflow_action_permitted_role_parent_lookup" ON "doc_workflow_action_permitted_role" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workflow_action_permitted_role_role" ON "doc_workflow_action_permitted_role" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_action_permitted_role', 'Workflow Action Permitted Role', 'child_table', 'doc_workflow_action_permitted_role', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Document State (Alur Persetujuan Dokumen Status)
CREATE TABLE IF NOT EXISTS "doc_workflow_document_state" (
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
    "state" VARCHAR(140),
    "doc_status" VARCHAR(140) CHECK ("doc_status" IS NULL OR "doc_status" = '' OR "doc_status" IN ('0', '1', '2')),
    "update_field" VARCHAR(140),
    "update_value" VARCHAR(255),
    "evaluate_as_expression" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_optional_state" BOOLEAN NOT NULL DEFAULT FALSE,
    "avoid_status_override" BOOLEAN NOT NULL DEFAULT FALSE,
    "next_action_email_template" VARCHAR(140),
    "allow_edit" VARCHAR(140),
    "send_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "message" TEXT,
    "workflow_builder_id" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_workflow_document_state_parent_lookup" ON "doc_workflow_document_state" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workflow_document_state_state" ON "doc_workflow_document_state" ("state");
CREATE INDEX IF NOT EXISTS "idx_workflow_document_state_next_action_email_template" ON "doc_workflow_document_state" ("next_action_email_template");
CREATE INDEX IF NOT EXISTS "idx_workflow_document_state_allow_edit" ON "doc_workflow_document_state" ("allow_edit");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_document_state', 'Workflow Document State', 'child_table', 'doc_workflow_document_state', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow State (Status Alur Persetujuan)
CREATE TABLE IF NOT EXISTS "doc_workflow_state" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workflow_state_name" VARCHAR(255),
    "icon" VARCHAR(64),
    "style" VARCHAR(140) CHECK ("style" IS NULL OR "style" = '' OR "style" IN ('Primary', 'Info', 'Success', 'Warning', 'Danger', 'Inverse'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workflow_state_workflow_state_name" ON "doc_workflow_state" ("workflow_state_name") WHERE "workflow_state_name" IS NOT NULL AND "workflow_state_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_state', 'Workflow State', 'document', 'doc_workflow_state', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Transition (Alur Persetujuan Transition)
CREATE TABLE IF NOT EXISTS "doc_workflow_transition" (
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
    "state" VARCHAR(140),
    "action" VARCHAR(140),
    "next_state" VARCHAR(140),
    "allowed" VARCHAR(140),
    "allow_self_approval" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_email_to_creator" BOOLEAN NOT NULL DEFAULT FALSE,
    "transition_tasks" VARCHAR(140),
    "condition" TEXT,
    "workflow_builder_id" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_parent_lookup" ON "doc_workflow_transition" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_state" ON "doc_workflow_transition" ("state");
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_action" ON "doc_workflow_transition" ("action");
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_next_state" ON "doc_workflow_transition" ("next_state");
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_allowed" ON "doc_workflow_transition" ("allowed");
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_transition_tasks" ON "doc_workflow_transition" ("transition_tasks");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_transition', 'Workflow Transition', 'child_table', 'doc_workflow_transition', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Transition Task (Alur Persetujuan Transition Tugas)
CREATE TABLE IF NOT EXISTS "doc_workflow_transition_task" (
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
    "task" VARCHAR(140),
    "asynchronous" BOOLEAN NOT NULL DEFAULT FALSE,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "link" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_task_parent_lookup" ON "doc_workflow_transition_task" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workflow_transition_task_task_link" ON "doc_workflow_transition_task" ("task", "link");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_transition_task', 'Workflow Transition Task', 'child_table', 'doc_workflow_transition_task', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workflow Transition Tasks (Alur Persetujuan Transition Tugas)
CREATE TABLE IF NOT EXISTS "doc_workflow_transition_tasks" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workflow_transition_tasks', 'Workflow Transition Tasks', 'document', 'doc_workflow_transition_tasks', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_workflow", "doc_workflow_action", "doc_workflow_action_master", "doc_workflow_action_permitted_role", "doc_workflow_document_state", "doc_workflow_state", "doc_workflow_transition", "doc_workflow_transition_task", "doc_workflow_transition_tasks" TO "countimo_app";
    END IF;
END $$;
