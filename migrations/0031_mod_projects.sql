-- Countimo Clean-Room Migration 0031: Module Projects (14 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Activity Cost (Aktivitas Biaya)
CREATE TABLE IF NOT EXISTS "doc_activity_cost" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "activity_type" VARCHAR(140),
    "employee" VARCHAR(140),
    "employee_name" VARCHAR(255),
    "department" VARCHAR(140),
    "billing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "costing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "title" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_activity_cost_activity_type" ON "doc_activity_cost" ("activity_type");
CREATE INDEX IF NOT EXISTS "idx_activity_cost_employee" ON "doc_activity_cost" ("employee");
CREATE INDEX IF NOT EXISTS "idx_activity_cost_department" ON "doc_activity_cost" ("department");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('activity_cost', 'Activity Cost', 'document', 'doc_activity_cost', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Activity Type (Aktivitas Tipe)
CREATE TABLE IF NOT EXISTS "doc_activity_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "activity_type" VARCHAR(255),
    "costing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_activity_type_activity_type" ON "doc_activity_type" ("activity_type") WHERE "activity_type" IS NOT NULL AND "activity_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('activity_type', 'Activity Type', 'document', 'doc_activity_type', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dependent Task (Tergantung Tugas)
CREATE TABLE IF NOT EXISTS "doc_dependent_task" (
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
    "task" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_dependent_task_parent_lookup" ON "doc_dependent_task" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_dependent_task_task" ON "doc_dependent_task" ("task");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dependent_task', 'Dependent Task', 'child_table', 'doc_dependent_task', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Project (Proyek)
CREATE TABLE IF NOT EXISTS "doc_project" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "project_name" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'On hold', 'Completed', 'Cancelled')),
    "project_type" VARCHAR(140),
    "percent_complete_method" VARCHAR(140) CHECK ("percent_complete_method" IS NULL OR "percent_complete_method" = '' OR "percent_complete_method" IN ('Manual', 'Task Completion', 'Task Progress', 'Task Weight')),
    "project_template" VARCHAR(140),
    "priority" VARCHAR(140) CHECK ("priority" IS NULL OR "priority" = '' OR "priority" IN ('Low', 'Medium', 'High')),
    "department" VARCHAR(140),
    "is_active" VARCHAR(140) CHECK ("is_active" IS NULL OR "is_active" = '' OR "is_active" IN ('Yes', 'No')),
    "percent_complete" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "expected_start_date" DATE,
    "expected_end_date" DATE,
    "actual_start_date" DATE,
    "actual_end_date" DATE,
    "actual_time" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "estimated_costing" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "customer" VARCHAR(140),
    "sales_order" VARCHAR(140),
    "notes" TEXT,
    "total_costing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_purchase_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_sales_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billable_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billed_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_consumed_material_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gross_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "per_gross_margin" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "collect_progress" BOOLEAN NOT NULL DEFAULT FALSE,
    "holiday_list" VARCHAR(140),
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('Hourly', 'Twice Daily', 'Daily', 'Weekly')),
    "from_time" TIME,
    "to_time" TIME,
    "first_email" TIME,
    "second_email" TIME,
    "daily_time_to_send" TIME,
    "day_to_send" VARCHAR(140) CHECK ("day_to_send" IS NULL OR "day_to_send" = '' OR "day_to_send" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')),
    "weekly_time_to_send" TIME,
    "subject" VARCHAR(255),
    "message" TEXT,
    "copied_from" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_project_project_name" ON "doc_project" ("project_name") WHERE "project_name" IS NOT NULL AND "project_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_project_project_type" ON "doc_project" ("project_type");
CREATE INDEX IF NOT EXISTS "idx_project_project_template" ON "doc_project" ("project_template");
CREATE INDEX IF NOT EXISTS "idx_project_department" ON "doc_project" ("department");
CREATE INDEX IF NOT EXISTS "idx_project_company" ON "doc_project" ("company");
CREATE INDEX IF NOT EXISTS "idx_project_cost_center" ON "doc_project" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_project_customer" ON "doc_project" ("customer");
CREATE INDEX IF NOT EXISTS "idx_project_sales_order" ON "doc_project" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_project_holiday_list" ON "doc_project" ("holiday_list");
ALTER TABLE "doc_project" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_project" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_project";
CREATE POLICY "company_isolation" ON "doc_project"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('project', 'Project', 'document', 'doc_project', 71)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Project Template (Proyek Templat)
CREATE TABLE IF NOT EXISTS "doc_project_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "project_type" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_project_template_project_type" ON "doc_project_template" ("project_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('project_template', 'Project Template', 'document', 'doc_project_template', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Project Template Task (Proyek Templat Tugas)
CREATE TABLE IF NOT EXISTS "doc_project_template_task" (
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
    "subject" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_project_template_task_parent_lookup" ON "doc_project_template_task" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_project_template_task_task" ON "doc_project_template_task" ("task");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('project_template_task', 'Project Template Task', 'child_table', 'doc_project_template_task', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Project Type (Proyek Tipe)
CREATE TABLE IF NOT EXISTS "doc_project_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "project_type" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_project_type_project_type" ON "doc_project_type" ("project_type") WHERE "project_type" IS NOT NULL AND "project_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('project_type', 'Project Type', 'document', 'doc_project_type', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Project Update (Proyek Pembaruan)
CREATE TABLE IF NOT EXISTS "doc_project_update" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(255),
    "project" VARCHAR(140),
    "sent" BOOLEAN NOT NULL DEFAULT FALSE,
    "date" DATE,
    "time" TIME,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_project_update_amended_from" ON "doc_project_update" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_project_update_project" ON "doc_project_update" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('project_update', 'Project Update', 'submittable', 'doc_project_update', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Project User (Proyek Pengguna)
CREATE TABLE IF NOT EXISTS "doc_project_user" (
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
    "email" VARCHAR(255),
    "image" VARCHAR(255),
    "full_name" VARCHAR(255),
    "welcome_email_sent" BOOLEAN NOT NULL DEFAULT FALSE,
    "view_attachments" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_timesheets" BOOLEAN NOT NULL DEFAULT FALSE,
    "project_status" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_project_user_parent_lookup" ON "doc_project_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_project_user_user" ON "doc_project_user" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('project_user', 'Project User', 'child_table', 'doc_project_user', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Projects Settings (projects_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('projects_settings', 'Projects Settings', 'single', NULL, 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Task (Tugas Proyek)
CREATE TABLE IF NOT EXISTS "doc_task" (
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
    "parent_task" VARCHAR(140),
    "subject" VARCHAR(255),
    "project" VARCHAR(140),
    "issue" VARCHAR(140),
    "type" VARCHAR(140),
    "color" VARCHAR(16),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Working', 'Pending Review', 'Overdue', 'Template', 'Completed', 'Cancelled')),
    "priority" VARCHAR(140) CHECK ("priority" IS NULL OR "priority" = '' OR "priority" IN ('Low', 'Medium', 'High', 'Urgent')),
    "task_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "completed_by" VARCHAR(140),
    "completed_on" DATE,
    "is_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "start" BIGINT NOT NULL DEFAULT 0,
    "duration" BIGINT NOT NULL DEFAULT 0,
    "exp_start_date" TIMESTAMPTZ,
    "expected_time" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "exp_end_date" TIMESTAMPTZ,
    "progress" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "is_milestone" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "depends_on_tasks" TEXT,
    "act_start_date" DATE,
    "actual_time" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "act_end_date" DATE,
    "total_costing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "review_date" DATE,
    "closing_date" DATE,
    "department" VARCHAR(140),
    "old_parent" VARCHAR(255),
    "template_task" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_task_lft_rgt" ON "doc_task" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_task_parent_task" ON "doc_task" ("parent_task");
CREATE INDEX IF NOT EXISTS "idx_task_project" ON "doc_task" ("project");
CREATE INDEX IF NOT EXISTS "idx_task_issue" ON "doc_task" ("issue");
CREATE INDEX IF NOT EXISTS "idx_task_type" ON "doc_task" ("type");
CREATE INDEX IF NOT EXISTS "idx_task_completed_by" ON "doc_task" ("completed_by");
CREATE INDEX IF NOT EXISTS "idx_task_company" ON "doc_task" ("company");
CREATE INDEX IF NOT EXISTS "idx_task_department" ON "doc_task" ("department");
ALTER TABLE "doc_task" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_task" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_task";
CREATE POLICY "company_isolation" ON "doc_task"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('task', 'Task', 'tree', 'doc_task', 51)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Task Depends On (Tugas Depends pada)
CREATE TABLE IF NOT EXISTS "doc_task_depends_on" (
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
    "subject" TEXT,
    "project" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_task_depends_on_parent_lookup" ON "doc_task_depends_on" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_task_depends_on_task" ON "doc_task_depends_on" ("task");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('task_depends_on', 'Task Depends On', 'child_table', 'doc_task_depends_on', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Task Type (Tugas Tipe)
CREATE TABLE IF NOT EXISTS "doc_task_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('task_type', 'Task Type', 'document', 'doc_task_type', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Timesheet (Catatan Jam Kerja)
CREATE TABLE IF NOT EXISTS "doc_timesheet" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "title" VARCHAR(255),
    "naming_series" VARCHAR(140),
    "company" VARCHAR(140),
    "customer" VARCHAR(140),
    "currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_invoice" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Partially Billed', 'Billed', 'Payslip', 'Completed', 'Cancelled')),
    "parent_project" VARCHAR(140),
    "user" VARCHAR(140),
    "start_date" DATE,
    "end_date" DATE,
    "employee" VARCHAR(140),
    "department" VARCHAR(140),
    "employee_name" VARCHAR(255),
    "total_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billable_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billable_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_costing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_billable_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_costing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billed_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billed_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_billed_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "per_billed" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "note" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_timesheet_amended_from" ON "doc_timesheet" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_timesheet_company" ON "doc_timesheet" ("company");
CREATE INDEX IF NOT EXISTS "idx_timesheet_customer" ON "doc_timesheet" ("customer");
CREATE INDEX IF NOT EXISTS "idx_timesheet_currency" ON "doc_timesheet" ("currency");
CREATE INDEX IF NOT EXISTS "idx_timesheet_sales_invoice" ON "doc_timesheet" ("sales_invoice");
CREATE INDEX IF NOT EXISTS "idx_timesheet_parent_project" ON "doc_timesheet" ("parent_project");
CREATE INDEX IF NOT EXISTS "idx_timesheet_user" ON "doc_timesheet" ("user");
CREATE INDEX IF NOT EXISTS "idx_timesheet_employee" ON "doc_timesheet" ("employee");
CREATE INDEX IF NOT EXISTS "idx_timesheet_department" ON "doc_timesheet" ("department");
ALTER TABLE "doc_timesheet" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_timesheet" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_timesheet";
CREATE POLICY "company_isolation" ON "doc_timesheet"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('timesheet', 'Timesheet', 'submittable', 'doc_timesheet', 37)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Timesheet Detail (Catatan Jam Kerja Rincian)
CREATE TABLE IF NOT EXISTS "doc_timesheet_detail" (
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
    "activity_type" VARCHAR(140),
    "from_time" TIMESTAMPTZ,
    "description" TEXT,
    "expected_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "to_time" TIMESTAMPTZ,
    "hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "completed" BOOLEAN NOT NULL DEFAULT FALSE,
    "project" VARCHAR(140),
    "project_name" VARCHAR(255),
    "task" VARCHAR(140),
    "is_billable" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_invoice" VARCHAR(140),
    "billing_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_billing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_billing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_costing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_costing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "costing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "costing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_timesheet_detail_parent_lookup" ON "doc_timesheet_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_timesheet_detail_activity_type" ON "doc_timesheet_detail" ("activity_type");
CREATE INDEX IF NOT EXISTS "idx_timesheet_detail_project" ON "doc_timesheet_detail" ("project");
CREATE INDEX IF NOT EXISTS "idx_timesheet_detail_task" ON "doc_timesheet_detail" ("task");
CREATE INDEX IF NOT EXISTS "idx_timesheet_detail_sales_invoice" ON "doc_timesheet_detail" ("sales_invoice");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('timesheet_detail', 'Timesheet Detail', 'child_table', 'doc_timesheet_detail', 28)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_activity_cost", "doc_activity_type", "doc_dependent_task", "doc_project", "doc_project_template", "doc_project_template_task", "doc_project_type", "doc_project_update", "doc_project_user", "doc_task", "doc_task_depends_on", "doc_task_type", "doc_timesheet", "doc_timesheet_detail" TO "countimo_app";
    END IF;
END $$;
