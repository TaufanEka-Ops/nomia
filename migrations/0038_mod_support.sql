-- Countimo Clean-Room Migration 0038: Module Support (10 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Issue (Tiket Dukungan)
CREATE TABLE IF NOT EXISTS "doc_issue" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "subject" VARCHAR(255),
    "customer" VARCHAR(140),
    "raised_by" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Replied', 'On Hold', 'Resolved', 'Closed')),
    "priority" VARCHAR(140),
    "issue_type" VARCHAR(140),
    "issue_split_from" VARCHAR(140),
    "description" TEXT,
    "service_level_agreement" VARCHAR(140),
    "response_by" TIMESTAMPTZ,
    "agreement_status" VARCHAR(140) CHECK ("agreement_status" IS NULL OR "agreement_status" = '' OR "agreement_status" IN ('First Response Due', 'Resolution Due', 'Fulfilled', 'Failed')),
    "sla_resolution_by" TIMESTAMPTZ,
    "service_level_agreement_creation" TIMESTAMPTZ,
    "on_hold_since" TIMESTAMPTZ,
    "total_hold_time" BIGINT NOT NULL DEFAULT 0,
    "first_response_time" BIGINT NOT NULL DEFAULT 0,
    "first_responded_on" TIMESTAMPTZ,
    "avg_response_time" BIGINT NOT NULL DEFAULT 0,
    "resolution_details" TEXT,
    "opening_date" DATE,
    "opening_time" TIME,
    "sla_resolution_date" TIMESTAMPTZ,
    "resolution_time" BIGINT NOT NULL DEFAULT 0,
    "user_resolution_time" BIGINT NOT NULL DEFAULT 0,
    "lead" VARCHAR(140),
    "contact" VARCHAR(140),
    "email_account" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "project" VARCHAR(140),
    "company" VARCHAR(140),
    "via_customer_portal" BOOLEAN NOT NULL DEFAULT FALSE,
    "attachment" TEXT,
    "content_type" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_issue_customer" ON "doc_issue" ("customer");
CREATE INDEX IF NOT EXISTS "idx_issue_priority" ON "doc_issue" ("priority");
CREATE INDEX IF NOT EXISTS "idx_issue_issue_type" ON "doc_issue" ("issue_type");
CREATE INDEX IF NOT EXISTS "idx_issue_issue_split_from" ON "doc_issue" ("issue_split_from");
CREATE INDEX IF NOT EXISTS "idx_issue_service_level_agreement" ON "doc_issue" ("service_level_agreement");
CREATE INDEX IF NOT EXISTS "idx_issue_lead" ON "doc_issue" ("lead");
CREATE INDEX IF NOT EXISTS "idx_issue_contact" ON "doc_issue" ("contact");
CREATE INDEX IF NOT EXISTS "idx_issue_email_account" ON "doc_issue" ("email_account");
CREATE INDEX IF NOT EXISTS "idx_issue_project" ON "doc_issue" ("project");
CREATE INDEX IF NOT EXISTS "idx_issue_company" ON "doc_issue" ("company");
ALTER TABLE "doc_issue" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_issue" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_issue";
CREATE POLICY "company_isolation" ON "doc_issue"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('issue', 'Issue', 'document', 'doc_issue', 46)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Issue Priority (Tiket Prioritas)
CREATE TABLE IF NOT EXISTS "doc_issue_priority" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "description" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('issue_priority', 'Issue Priority', 'document', 'doc_issue_priority', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Issue Type (Tiket Tipe)
CREATE TABLE IF NOT EXISTS "doc_issue_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "description" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('issue_type', 'Issue Type', 'document', 'doc_issue_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pause SLA On Status (Pause SLA pada Status)
CREATE TABLE IF NOT EXISTS "doc_pause_sla_on_status" (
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
    "status" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pause_sla_on_status_parent_lookup" ON "doc_pause_sla_on_status" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pause_sla_on_status', 'Pause SLA On Status', 'child_table', 'doc_pause_sla_on_status', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Service Day (Layanan Hari)
CREATE TABLE IF NOT EXISTS "doc_service_day" (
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
    "workday" VARCHAR(140) CHECK ("workday" IS NULL OR "workday" = '' OR "workday" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')),
    "start_time" TIME,
    "end_time" TIME
);
CREATE INDEX IF NOT EXISTS "idx_service_day_parent_lookup" ON "doc_service_day" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('service_day', 'Service Day', 'child_table', 'doc_service_day', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Service Level Agreement (Perjanjian Tingkat Layanan (SLA))
CREATE TABLE IF NOT EXISTS "doc_service_level_agreement" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "default_priority" VARCHAR(140),
    "service_level" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_service_level_agreement" BOOLEAN NOT NULL DEFAULT FALSE,
    "entity_type" VARCHAR(140) CHECK ("entity_type" IS NULL OR "entity_type" = '' OR "entity_type" IN ('Customer', 'Customer Group', 'Territory')),
    "entity" VARCHAR(140),
    "condition" TEXT,
    "start_date" DATE,
    "end_date" DATE,
    "apply_sla_for_resolution" BOOLEAN NOT NULL DEFAULT FALSE,
    "holiday_list" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_service_level_agreement_document_type" ON "doc_service_level_agreement" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_service_level_agreement_default_priority" ON "doc_service_level_agreement" ("default_priority");
CREATE INDEX IF NOT EXISTS "idx_service_level_agreement_holiday_list" ON "doc_service_level_agreement" ("holiday_list");
CREATE INDEX IF NOT EXISTS "idx_service_level_agreement_entity_type_entity" ON "doc_service_level_agreement" ("entity_type", "entity");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('service_level_agreement', 'Service Level Agreement', 'document', 'doc_service_level_agreement', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Service Level Priority (Layanan Tingkat Prioritas)
CREATE TABLE IF NOT EXISTS "doc_service_level_priority" (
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
    "default_priority" BOOLEAN NOT NULL DEFAULT FALSE,
    "priority" VARCHAR(140),
    "response_time" BIGINT NOT NULL DEFAULT 0,
    "resolution_time" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_service_level_priority_parent_lookup" ON "doc_service_level_priority" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_service_level_priority_priority" ON "doc_service_level_priority" ("priority");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('service_level_priority', 'Service Level Priority', 'child_table', 'doc_service_level_priority', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: SLA Fulfilled On Status (SLA Fulfilled pada Status)
CREATE TABLE IF NOT EXISTS "doc_sla_fulfilled_on_status" (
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
    "status" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sla_fulfilled_on_status_parent_lookup" ON "doc_sla_fulfilled_on_status" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sla_fulfilled_on_status', 'SLA Fulfilled On Status', 'child_table', 'doc_sla_fulfilled_on_status', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Support Search Source (Dukungan Pencarian Sumber)
CREATE TABLE IF NOT EXISTS "doc_support_search_source" (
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
    "source_name" VARCHAR(255),
    "source_type" VARCHAR(140) CHECK ("source_type" IS NULL OR "source_type" = '' OR "source_type" IN ('API', 'Link')),
    "base_url" VARCHAR(255),
    "query_route" VARCHAR(255),
    "search_term_param_name" VARCHAR(255),
    "response_result_key_path" VARCHAR(255),
    "post_route" VARCHAR(255),
    "post_route_key_list" VARCHAR(255),
    "post_title_key" VARCHAR(255),
    "post_description_key" VARCHAR(255),
    "source_doctype" VARCHAR(140),
    "result_title_field" VARCHAR(255),
    "result_preview_field" VARCHAR(255),
    "result_route_field" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_support_search_source_parent_lookup" ON "doc_support_search_source" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_support_search_source_source_doctype" ON "doc_support_search_source" ("source_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('support_search_source', 'Support Search Source', 'child_table', 'doc_support_search_source', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Support Settings (support_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('support_settings', 'Support Settings', 'single', NULL, 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Warranty Claim (Klaim Garansi)
CREATE TABLE IF NOT EXISTS "doc_warranty_claim" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Closed', 'Work In Progress', 'Cancelled')),
    "complaint_date" DATE,
    "customer" VARCHAR(140),
    "serial_no" VARCHAR(140),
    "complaint" TEXT,
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "warranty_amc_status" VARCHAR(140) CHECK ("warranty_amc_status" IS NULL OR "warranty_amc_status" = '' OR "warranty_amc_status" IN ('Under Warranty', 'Out of Warranty', 'Under AMC', 'Out of AMC')),
    "warranty_expiry_date" DATE,
    "amc_expiry_date" DATE,
    "resolution_date" TIMESTAMPTZ,
    "resolved_by" VARCHAR(140),
    "resolution_details" TEXT,
    "customer_name" VARCHAR(255),
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" VARCHAR(255),
    "contact_email" VARCHAR(255),
    "territory" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "service_address" TEXT,
    "company" VARCHAR(140),
    "complaint_raised_by" VARCHAR(255),
    "from_company" VARCHAR(255),
    "amended_from" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_customer" ON "doc_warranty_claim" ("customer");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_serial_no" ON "doc_warranty_claim" ("serial_no");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_item_code" ON "doc_warranty_claim" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_resolved_by" ON "doc_warranty_claim" ("resolved_by");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_contact_person" ON "doc_warranty_claim" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_territory" ON "doc_warranty_claim" ("territory");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_customer_group" ON "doc_warranty_claim" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_customer_address" ON "doc_warranty_claim" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_company" ON "doc_warranty_claim" ("company");
CREATE INDEX IF NOT EXISTS "idx_warranty_claim_amended_from" ON "doc_warranty_claim" ("amended_from");
ALTER TABLE "doc_warranty_claim" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_warranty_claim" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_warranty_claim";
CREATE POLICY "company_isolation" ON "doc_warranty_claim"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('warranty_claim', 'Warranty Claim', 'document', 'doc_warranty_claim', 38)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_issue", "doc_issue_priority", "doc_issue_type", "doc_pause_sla_on_status", "doc_service_day", "doc_service_level_agreement", "doc_service_level_priority", "doc_sla_fulfilled_on_status", "doc_support_search_source", "doc_warranty_claim" TO "countimo_app";
    END IF;
END $$;
