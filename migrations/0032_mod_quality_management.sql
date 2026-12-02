-- Countimo Clean-Room Migration 0032: Module Quality Management (16 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Non Conformance (Non Conformance)
CREATE TABLE IF NOT EXISTS "doc_non_conformance" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "subject" VARCHAR(255),
    "procedure" VARCHAR(140),
    "process_owner" VARCHAR(255),
    "full_name" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Resolved', 'Cancelled')),
    "details" TEXT,
    "corrective_action" TEXT,
    "preventive_action" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_non_conformance_procedure" ON "doc_non_conformance" ("procedure");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('non_conformance', 'Non Conformance', 'document', 'doc_non_conformance', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Action (Mutu Action)
CREATE TABLE IF NOT EXISTS "doc_quality_action" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "corrective_preventive" VARCHAR(140) CHECK ("corrective_preventive" IS NULL OR "corrective_preventive" = '' OR "corrective_preventive" IN ('Corrective', 'Preventive')),
    "review" VARCHAR(140),
    "feedback" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Completed')),
    "date" DATE,
    "goal" VARCHAR(140),
    "procedure" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_quality_action_review" ON "doc_quality_action" ("review");
CREATE INDEX IF NOT EXISTS "idx_quality_action_feedback" ON "doc_quality_action" ("feedback");
CREATE INDEX IF NOT EXISTS "idx_quality_action_goal" ON "doc_quality_action" ("goal");
CREATE INDEX IF NOT EXISTS "idx_quality_action_procedure" ON "doc_quality_action" ("procedure");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_action', 'Quality Action', 'document', 'doc_quality_action', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Action Resolution (Mutu Action Resolution)
CREATE TABLE IF NOT EXISTS "doc_quality_action_resolution" (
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
    "problem" TEXT,
    "resolution" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Completed')),
    "responsible" VARCHAR(140),
    "completion_by" DATE
);
CREATE INDEX IF NOT EXISTS "idx_quality_action_resolution_parent_lookup" ON "doc_quality_action_resolution" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quality_action_resolution_responsible" ON "doc_quality_action_resolution" ("responsible");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_action_resolution', 'Quality Action Resolution', 'child_table', 'doc_quality_action_resolution', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Feedback (Mutu Umpan Balik)
CREATE TABLE IF NOT EXISTS "doc_quality_feedback" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "template" VARCHAR(140),
    "document_type" VARCHAR(140) CHECK ("document_type" IS NULL OR "document_type" = '' OR "document_type" IN ('User', 'Customer')),
    "document_name" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_quality_feedback_template" ON "doc_quality_feedback" ("template");
CREATE INDEX IF NOT EXISTS "idx_quality_feedback_document_type_document_name" ON "doc_quality_feedback" ("document_type", "document_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_feedback', 'Quality Feedback', 'document', 'doc_quality_feedback', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Feedback Parameter (Mutu Umpan Balik Parameter)
CREATE TABLE IF NOT EXISTS "doc_quality_feedback_parameter" (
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
    "rating" VARCHAR(140) CHECK ("rating" IS NULL OR "rating" = '' OR "rating" IN ('1', '2', '3', '4', '5')),
    "feedback" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_quality_feedback_parameter_parent_lookup" ON "doc_quality_feedback_parameter" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_feedback_parameter', 'Quality Feedback Parameter', 'child_table', 'doc_quality_feedback_parameter', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Feedback Template (Mutu Umpan Balik Templat)
CREATE TABLE IF NOT EXISTS "doc_quality_feedback_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "template" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quality_feedback_template_template" ON "doc_quality_feedback_template" ("template") WHERE "template" IS NOT NULL AND "template" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_feedback_template', 'Quality Feedback Template', 'document', 'doc_quality_feedback_template', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Feedback Template Parameter (Mutu Umpan Balik Templat Parameter)
CREATE TABLE IF NOT EXISTS "doc_quality_feedback_template_parameter" (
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
    "parameter" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_quality_feedback_template_parameter_parent_lookup" ON "doc_quality_feedback_template_parameter" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_feedback_template_parameter', 'Quality Feedback Template Parameter', 'child_table', 'doc_quality_feedback_template_parameter', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Goal (Target Mutu)
CREATE TABLE IF NOT EXISTS "doc_quality_goal" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "goal" VARCHAR(255),
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('None', 'Daily', 'Weekly', 'Monthly', 'Quarterly')),
    "procedure" VARCHAR(140),
    "weekday" VARCHAR(140) CHECK ("weekday" IS NULL OR "weekday" = '' OR "weekday" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')),
    "date" VARCHAR(140) CHECK ("date" IS NULL OR "date" = '' OR "date" IN ('1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17', '18', '19', '20', '21', '22', '23', '24', '25', '26', '27', '28', '29', '30', '31'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quality_goal_goal" ON "doc_quality_goal" ("goal") WHERE "goal" IS NOT NULL AND "goal" <> '';
CREATE INDEX IF NOT EXISTS "idx_quality_goal_procedure" ON "doc_quality_goal" ("procedure");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_goal', 'Quality Goal', 'document', 'doc_quality_goal', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Goal Objective (Mutu Target Sasaran)
CREATE TABLE IF NOT EXISTS "doc_quality_goal_objective" (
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
    "objective" TEXT,
    "target" VARCHAR(255),
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_quality_goal_objective_parent_lookup" ON "doc_quality_goal_objective" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quality_goal_objective_uom" ON "doc_quality_goal_objective" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_goal_objective', 'Quality Goal Objective', 'child_table', 'doc_quality_goal_objective', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Meeting (Mutu Meeting)
CREATE TABLE IF NOT EXISTS "doc_quality_meeting" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Closed'))
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_meeting', 'Quality Meeting', 'document', 'doc_quality_meeting', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Meeting Agenda (Mutu Meeting Agenda)
CREATE TABLE IF NOT EXISTS "doc_quality_meeting_agenda" (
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
    "agenda" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_quality_meeting_agenda_parent_lookup" ON "doc_quality_meeting_agenda" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_meeting_agenda', 'Quality Meeting Agenda', 'child_table', 'doc_quality_meeting_agenda', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Meeting Minutes (Mutu Meeting Minutes)
CREATE TABLE IF NOT EXISTS "doc_quality_meeting_minutes" (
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
    "document_type" VARCHAR(140) CHECK ("document_type" IS NULL OR "document_type" = '' OR "document_type" IN ('Quality Review', 'Quality Action', 'Quality Feedback')),
    "document_name" VARCHAR(140),
    "minute" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_quality_meeting_minutes_parent_lookup" ON "doc_quality_meeting_minutes" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quality_meeting_minutes_document_type_document_name" ON "doc_quality_meeting_minutes" ("document_type", "document_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_meeting_minutes', 'Quality Meeting Minutes', 'child_table', 'doc_quality_meeting_minutes', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Procedure (Prosedur Mutu)
CREATE TABLE IF NOT EXISTS "doc_quality_procedure" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "lft" INTEGER NOT NULL DEFAULT 0,
    "rgt" INTEGER NOT NULL DEFAULT 0,
    "is_group" BOOLEAN NOT NULL DEFAULT FALSE,
    "parent_quality_procedure" VARCHAR(140),
    "quality_procedure_name" VARCHAR(255),
    "process_owner" VARCHAR(140),
    "process_owner_full_name" VARCHAR(255),
    "old_parent" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_quality_procedure_lft_rgt" ON "doc_quality_procedure" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_quality_procedure_parent_quality_procedure" ON "doc_quality_procedure" ("parent_quality_procedure");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quality_procedure_quality_procedure_name" ON "doc_quality_procedure" ("quality_procedure_name") WHERE "quality_procedure_name" IS NOT NULL AND "quality_procedure_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_quality_procedure_process_owner" ON "doc_quality_procedure" ("process_owner");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_procedure', 'Quality Procedure', 'tree', 'doc_quality_procedure', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Procedure Process (Mutu Prosedur Proses)
CREATE TABLE IF NOT EXISTS "doc_quality_procedure_process" (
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
    "process_description" TEXT,
    "procedure" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_quality_procedure_process_parent_lookup" ON "doc_quality_procedure_process" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quality_procedure_process_procedure" ON "doc_quality_procedure_process" ("procedure");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_procedure_process', 'Quality Procedure Process', 'child_table', 'doc_quality_procedure_process', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Review (Tinjauan Mutu)
CREATE TABLE IF NOT EXISTS "doc_quality_review" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "goal" VARCHAR(140),
    "date" DATE,
    "procedure" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Passed', 'Failed')),
    "additional_information" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_quality_review_goal" ON "doc_quality_review" ("goal");
CREATE INDEX IF NOT EXISTS "idx_quality_review_procedure" ON "doc_quality_review" ("procedure");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_review', 'Quality Review', 'document', 'doc_quality_review', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Review Objective (Mutu Tinjauan Sasaran)
CREATE TABLE IF NOT EXISTS "doc_quality_review_objective" (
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
    "objective" TEXT,
    "target" VARCHAR(255),
    "uom" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Passed', 'Failed')),
    "review" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_quality_review_objective_parent_lookup" ON "doc_quality_review_objective" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quality_review_objective_uom" ON "doc_quality_review_objective" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_review_objective', 'Quality Review Objective', 'child_table', 'doc_quality_review_objective', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_non_conformance", "doc_quality_action", "doc_quality_action_resolution", "doc_quality_feedback", "doc_quality_feedback_parameter", "doc_quality_feedback_template", "doc_quality_feedback_template_parameter", "doc_quality_goal", "doc_quality_goal_objective", "doc_quality_meeting", "doc_quality_meeting_agenda", "doc_quality_meeting_minutes", "doc_quality_procedure", "doc_quality_procedure_process", "doc_quality_review", "doc_quality_review_objective" TO "countimo_app";
    END IF;
END $$;
