-- Countimo Clean-Room Migration 0028: Module Maintenance (5 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Maintenance Schedule (Jadwal Pemeliharaan)
CREATE TABLE IF NOT EXISTS "doc_maintenance_schedule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "customer" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Cancelled')),
    "transaction_date" DATE,
    "customer_name" VARCHAR(255),
    "contact_person" VARCHAR(140),
    "contact_mobile" VARCHAR(255),
    "contact_email" VARCHAR(255),
    "contact_display" TEXT,
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "territory" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "company" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_amended_from" ON "doc_maintenance_schedule" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_customer" ON "doc_maintenance_schedule" ("customer");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_contact_person" ON "doc_maintenance_schedule" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_customer_address" ON "doc_maintenance_schedule" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_territory" ON "doc_maintenance_schedule" ("territory");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_customer_group" ON "doc_maintenance_schedule" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_company" ON "doc_maintenance_schedule" ("company");
ALTER TABLE "doc_maintenance_schedule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_maintenance_schedule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_maintenance_schedule";
CREATE POLICY "company_isolation" ON "doc_maintenance_schedule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('maintenance_schedule', 'Maintenance Schedule', 'submittable', 'doc_maintenance_schedule', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Maintenance Schedule Detail (Pemeliharaan Jadwal Rincian)
CREATE TABLE IF NOT EXISTS "doc_maintenance_schedule_detail" (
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
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "scheduled_date" DATE,
    "actual_date" DATE,
    "sales_person" VARCHAR(140),
    "completion_status" VARCHAR(140) CHECK ("completion_status" IS NULL OR "completion_status" = '' OR "completion_status" IN ('Pending', 'Partially Completed', 'Fully Completed')),
    "serial_no" TEXT,
    "item_reference" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_detail_parent_lookup" ON "doc_maintenance_schedule_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_detail_item_code" ON "doc_maintenance_schedule_detail" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_detail_sales_person" ON "doc_maintenance_schedule_detail" ("sales_person");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_detail_item_reference" ON "doc_maintenance_schedule_detail" ("item_reference");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('maintenance_schedule_detail', 'Maintenance Schedule Detail', 'child_table', 'doc_maintenance_schedule_detail', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Maintenance Schedule Item (Pemeliharaan Jadwal Barang)
CREATE TABLE IF NOT EXISTS "doc_maintenance_schedule_item" (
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
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "start_date" DATE,
    "end_date" DATE,
    "periodicity" VARCHAR(140) CHECK ("periodicity" IS NULL OR "periodicity" = '' OR "periodicity" IN ('Weekly', 'Monthly', 'Quarterly', 'Half Yearly', 'Yearly', 'Random')),
    "no_of_visits" BIGINT NOT NULL DEFAULT 0,
    "sales_person" VARCHAR(140),
    "serial_no" TEXT,
    "sales_order" VARCHAR(140),
    "serial_and_batch_bundle" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_item_parent_lookup" ON "doc_maintenance_schedule_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_item_item_code" ON "doc_maintenance_schedule_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_item_sales_person" ON "doc_maintenance_schedule_item" ("sales_person");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_item_sales_order" ON "doc_maintenance_schedule_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_maintenance_schedule_item_serial_and_batch_bundle" ON "doc_maintenance_schedule_item" ("serial_and_batch_bundle");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('maintenance_schedule_item', 'Maintenance Schedule Item', 'child_table', 'doc_maintenance_schedule_item', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Maintenance Visit (Kunjungan Pemeliharaan)
CREATE TABLE IF NOT EXISTS "doc_maintenance_visit" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "address_display" TEXT,
    "contact_display" TEXT,
    "contact_mobile" VARCHAR(255),
    "contact_email" VARCHAR(255),
    "maintenance_schedule" VARCHAR(140),
    "maintenance_schedule_detail" VARCHAR(140),
    "mntc_date" DATE,
    "mntc_time" TIME,
    "completion_status" VARCHAR(140) CHECK ("completion_status" IS NULL OR "completion_status" = '' OR "completion_status" IN ('Partially Completed', 'Fully Completed')),
    "maintenance_type" VARCHAR(140) CHECK ("maintenance_type" IS NULL OR "maintenance_type" = '' OR "maintenance_type" IN ('Scheduled', 'Unscheduled', 'Breakdown')),
    "customer_feedback" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Cancelled', 'Submitted')),
    "company" VARCHAR(140),
    "customer_address" VARCHAR(140),
    "contact_person" VARCHAR(140),
    "territory" VARCHAR(140),
    "customer_group" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_amended_from" ON "doc_maintenance_visit" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_customer" ON "doc_maintenance_visit" ("customer");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_maintenance_schedule" ON "doc_maintenance_visit" ("maintenance_schedule");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_maintenance_schedule_detail" ON "doc_maintenance_visit" ("maintenance_schedule_detail");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_company" ON "doc_maintenance_visit" ("company");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_customer_address" ON "doc_maintenance_visit" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_contact_person" ON "doc_maintenance_visit" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_territory" ON "doc_maintenance_visit" ("territory");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_customer_group" ON "doc_maintenance_visit" ("customer_group");
ALTER TABLE "doc_maintenance_visit" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_maintenance_visit" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_maintenance_visit";
CREATE POLICY "company_isolation" ON "doc_maintenance_visit"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('maintenance_visit', 'Maintenance Visit', 'submittable', 'doc_maintenance_visit', 32)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Maintenance Visit Purpose (Pemeliharaan Kunjungan Purpose)
CREATE TABLE IF NOT EXISTS "doc_maintenance_visit_purpose" (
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
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "service_person" VARCHAR(140),
    "serial_no" VARCHAR(140),
    "description" TEXT,
    "work_done" TEXT,
    "prevdoc_doctype" VARCHAR(140),
    "prevdoc_docname" VARCHAR(140),
    "maintenance_schedule_detail" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_purpose_parent_lookup" ON "doc_maintenance_visit_purpose" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_purpose_item_code" ON "doc_maintenance_visit_purpose" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_purpose_service_person" ON "doc_maintenance_visit_purpose" ("service_person");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_purpose_serial_no" ON "doc_maintenance_visit_purpose" ("serial_no");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_purpose_prevdoc_doctype" ON "doc_maintenance_visit_purpose" ("prevdoc_doctype");
CREATE INDEX IF NOT EXISTS "idx_maintenance_visit_purpose_prevdoc_doctype_prevdoc_docname" ON "doc_maintenance_visit_purpose" ("prevdoc_doctype", "prevdoc_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('maintenance_visit_purpose', 'Maintenance Visit Purpose', 'child_table', 'doc_maintenance_visit_purpose', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_maintenance_schedule", "doc_maintenance_schedule_detail", "doc_maintenance_schedule_item", "doc_maintenance_visit", "doc_maintenance_visit_purpose" TO "countimo_app";
    END IF;
END $$;
