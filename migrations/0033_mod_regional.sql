-- Countimo Clean-Room Migration 0033: Module Regional (5 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Import Supplier Invoice (Impor Pemasok Faktur)
CREATE TABLE IF NOT EXISTS "doc_import_supplier_invoice" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "invoice_series" VARCHAR(140) CHECK ("invoice_series" IS NULL OR "invoice_series" = '' OR "invoice_series" IN ('ACC-PINV-.YYYY.-')),
    "company" VARCHAR(140),
    "item_code" VARCHAR(140),
    "supplier_group" VARCHAR(140),
    "tax_account" VARCHAR(140),
    "default_buying_price_list" VARCHAR(140),
    "zip_file" TEXT,
    "status" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_import_supplier_invoice_company" ON "doc_import_supplier_invoice" ("company");
CREATE INDEX IF NOT EXISTS "idx_import_supplier_invoice_item_code" ON "doc_import_supplier_invoice" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_import_supplier_invoice_supplier_group" ON "doc_import_supplier_invoice" ("supplier_group");
CREATE INDEX IF NOT EXISTS "idx_import_supplier_invoice_tax_account" ON "doc_import_supplier_invoice" ("tax_account");
CREATE INDEX IF NOT EXISTS "idx_import_supplier_invoice_default_buying_price_list" ON "doc_import_supplier_invoice" ("default_buying_price_list");
ALTER TABLE "doc_import_supplier_invoice" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_import_supplier_invoice" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_import_supplier_invoice";
CREATE POLICY "company_isolation" ON "doc_import_supplier_invoice"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('import_supplier_invoice', 'Import Supplier Invoice', 'document', 'doc_import_supplier_invoice', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Lower Deduction Certificate (Lower Deduction Certificate)
CREATE TABLE IF NOT EXISTS "doc_lower_deduction_certificate" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "tax_withholding_category" VARCHAR(140),
    "fiscal_year" VARCHAR(140),
    "company" VARCHAR(140),
    "certificate_no" VARCHAR(255),
    "supplier" VARCHAR(140),
    "pan_no" VARCHAR(255),
    "valid_from" DATE,
    "valid_upto" DATE,
    "rate" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "certificate_limit" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_lower_deduction_certificate_tax_withholding_category" ON "doc_lower_deduction_certificate" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_lower_deduction_certificate_fiscal_year" ON "doc_lower_deduction_certificate" ("fiscal_year");
CREATE INDEX IF NOT EXISTS "idx_lower_deduction_certificate_company" ON "doc_lower_deduction_certificate" ("company");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_lower_deduction_certificate_certificate_no" ON "doc_lower_deduction_certificate" ("certificate_no") WHERE "certificate_no" IS NOT NULL AND "certificate_no" <> '';
CREATE INDEX IF NOT EXISTS "idx_lower_deduction_certificate_supplier" ON "doc_lower_deduction_certificate" ("supplier");
ALTER TABLE "doc_lower_deduction_certificate" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_lower_deduction_certificate" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_lower_deduction_certificate";
CREATE POLICY "company_isolation" ON "doc_lower_deduction_certificate"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('lower_deduction_certificate', 'Lower Deduction Certificate', 'document', 'doc_lower_deduction_certificate', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: South Africa VAT Settings (South Africa PPN Pengaturan)
CREATE TABLE IF NOT EXISTS "doc_south_africa_vat_settings" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_south_africa_vat_settings_company" ON "doc_south_africa_vat_settings" ("company");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_south_africa_vat_settings_company" ON "doc_south_africa_vat_settings" ("company") WHERE "company" IS NOT NULL AND "company" <> '';
ALTER TABLE "doc_south_africa_vat_settings" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_south_africa_vat_settings" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_south_africa_vat_settings";
CREATE POLICY "company_isolation" ON "doc_south_africa_vat_settings"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('south_africa_vat_settings', 'South Africa VAT Settings', 'document', 'doc_south_africa_vat_settings', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: UAE VAT Account (UAE PPN Akun)
CREATE TABLE IF NOT EXISTS "doc_uae_vat_account" (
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
    "account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_uae_vat_account_parent_lookup" ON "doc_uae_vat_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_uae_vat_account_account" ON "doc_uae_vat_account" ("account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('uae_vat_account', 'UAE VAT Account', 'child_table', 'doc_uae_vat_account', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: UAE VAT Settings (UAE PPN Pengaturan)
CREATE TABLE IF NOT EXISTS "doc_uae_vat_settings" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_uae_vat_settings_company" ON "doc_uae_vat_settings" ("company");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_uae_vat_settings_company" ON "doc_uae_vat_settings" ("company") WHERE "company" IS NOT NULL AND "company" <> '';
ALTER TABLE "doc_uae_vat_settings" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_uae_vat_settings" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_uae_vat_settings";
CREATE POLICY "company_isolation" ON "doc_uae_vat_settings"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('uae_vat_settings', 'UAE VAT Settings', 'document', 'doc_uae_vat_settings', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_import_supplier_invoice", "doc_lower_deduction_certificate", "doc_south_africa_vat_settings", "doc_uae_vat_account", "doc_uae_vat_settings" TO "countimo_app";
    END IF;
END $$;
