-- Countimo Clean-Room Migration 0011: Module Assets (26 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Asset (Aset Tetap)
CREATE TABLE IF NOT EXISTS "doc_asset" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "asset_name" VARCHAR(255),
    "location" VARCHAR(140),
    "image" TEXT,
    "company" VARCHAR(140),
    "asset_category" VARCHAR(140),
    "asset_type" VARCHAR(140) CHECK ("asset_type" IS NULL OR "asset_type" = '' OR "asset_type" IN ('Existing Asset', 'Composite Asset', 'Composite Component')),
    "maintenance_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "calculate_depreciation" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_receipt" VARCHAR(140),
    "purchase_receipt_item" VARCHAR(255),
    "purchase_invoice" VARCHAR(140),
    "purchase_invoice_item" VARCHAR(255),
    "purchase_date" DATE,
    "available_for_use_date" DATE,
    "disposal_date" DATE,
    "net_purchase_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "purchase_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "asset_quantity" BIGINT NOT NULL DEFAULT 0,
    "additional_asset_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "value_adjustment_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_asset_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "opening_accumulated_depreciation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_fully_depreciated" BOOLEAN NOT NULL DEFAULT FALSE,
    "opening_number_of_booked_depreciations" BIGINT NOT NULL DEFAULT 0,
    "depreciation_method" VARCHAR(140) CHECK ("depreciation_method" IS NULL OR "depreciation_method" = '' OR "depreciation_method" IN ('Straight Line', 'Double Declining Balance', 'Written Down Value', 'Manual')),
    "value_after_depreciation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "frequency_of_depreciation" BIGINT NOT NULL DEFAULT 0,
    "next_depreciation_date" DATE,
    "total_number_of_depreciations" BIGINT NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "asset_owner" VARCHAR(140) CHECK ("asset_owner" IS NULL OR "asset_owner" = '' OR "asset_owner" IN ('Company', 'Supplier', 'Customer')),
    "asset_owner_company" VARCHAR(140),
    "customer" VARCHAR(140),
    "supplier" VARCHAR(140),
    "policy_number" VARCHAR(255),
    "insurer" VARCHAR(255),
    "insured_value" VARCHAR(255),
    "insurance_start_date" DATE,
    "insurance_end_date" DATE,
    "comprehensive_insurance" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Cancelled', 'Partially Depreciated', 'Fully Depreciated', 'Sold', 'Scrapped', 'In Maintenance', 'Out of Order', 'Issue', 'Receipt', 'Capitalized', 'Work In Progress')),
    "custodian" VARCHAR(140),
    "department" VARCHAR(140),
    "default_finance_book" VARCHAR(140),
    "depr_entry_posting_status" VARCHAR(140) CHECK ("depr_entry_posting_status" IS NULL OR "depr_entry_posting_status" = '' OR "depr_entry_posting_status" IN ('Successful', 'Failed')),
    "journal_entry_for_scrap" VARCHAR(140),
    "split_from" VARCHAR(140),
    "booked_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_amended_from" ON "doc_asset" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_item_code" ON "doc_asset" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_asset_location" ON "doc_asset" ("location");
CREATE INDEX IF NOT EXISTS "idx_asset_company" ON "doc_asset" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_asset_category" ON "doc_asset" ("asset_category");
CREATE INDEX IF NOT EXISTS "idx_asset_purchase_receipt" ON "doc_asset" ("purchase_receipt");
CREATE INDEX IF NOT EXISTS "idx_asset_purchase_invoice" ON "doc_asset" ("purchase_invoice");
CREATE INDEX IF NOT EXISTS "idx_asset_cost_center" ON "doc_asset" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_asset_asset_owner_company" ON "doc_asset" ("asset_owner_company");
CREATE INDEX IF NOT EXISTS "idx_asset_customer" ON "doc_asset" ("customer");
CREATE INDEX IF NOT EXISTS "idx_asset_supplier" ON "doc_asset" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_asset_custodian" ON "doc_asset" ("custodian");
CREATE INDEX IF NOT EXISTS "idx_asset_department" ON "doc_asset" ("department");
CREATE INDEX IF NOT EXISTS "idx_asset_default_finance_book" ON "doc_asset" ("default_finance_book");
CREATE INDEX IF NOT EXISTS "idx_asset_journal_entry_for_scrap" ON "doc_asset" ("journal_entry_for_scrap");
CREATE INDEX IF NOT EXISTS "idx_asset_split_from" ON "doc_asset" ("split_from");
ALTER TABLE "doc_asset" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset";
CREATE POLICY "company_isolation" ON "doc_asset"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset', 'Asset', 'submittable', 'doc_asset', 77)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Activity (Aktivitas Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_activity" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "asset" VARCHAR(140),
    "date" TIMESTAMPTZ,
    "user" VARCHAR(140),
    "subject" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_asset_activity_asset" ON "doc_asset_activity" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_activity_user" ON "doc_asset_activity" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_activity', 'Asset Activity', 'document', 'doc_asset_activity', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Capitalization (Kapitalisasi Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_capitalization" (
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
    "target_asset" VARCHAR(140),
    "target_asset_name" VARCHAR(255),
    "finance_book" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "target_item_code" VARCHAR(140),
    "stock_items_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "asset_items_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "service_items_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "target_incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "target_fixed_asset_account" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_amended_from" ON "doc_asset_capitalization" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_company" ON "doc_asset_capitalization" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_target_asset" ON "doc_asset_capitalization" ("target_asset");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_finance_book" ON "doc_asset_capitalization" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_target_item_code" ON "doc_asset_capitalization" ("target_item_code");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_cost_center" ON "doc_asset_capitalization" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_project" ON "doc_asset_capitalization" ("project");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_target_fixed_asset_account" ON "doc_asset_capitalization" ("target_fixed_asset_account");
ALTER TABLE "doc_asset_capitalization" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_capitalization" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_capitalization";
CREATE POLICY "company_isolation" ON "doc_asset_capitalization"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_capitalization', 'Asset Capitalization', 'submittable', 'doc_asset_capitalization', 39)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Capitalization Asset Item (Aset Kapitalisasi Aset Barang)
CREATE TABLE IF NOT EXISTS "doc_asset_capitalization_asset_item" (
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
    "asset" VARCHAR(140),
    "asset_name" VARCHAR(255),
    "finance_book" VARCHAR(140),
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "current_asset_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "asset_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "fixed_asset_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_parent_lookup" ON "doc_asset_capitalization_asset_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_asset" ON "doc_asset_capitalization_asset_item" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_finance_book" ON "doc_asset_capitalization_asset_item" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_item_code" ON "doc_asset_capitalization_asset_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_cost_center" ON "doc_asset_capitalization_asset_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_project" ON "doc_asset_capitalization_asset_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_asset_item_fixed_asset_account" ON "doc_asset_capitalization_asset_item" ("fixed_asset_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_capitalization_asset_item', 'Asset Capitalization Asset Item', 'child_table', 'doc_asset_capitalization_asset_item', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Capitalization Service Item (Aset Kapitalisasi Layanan Barang)
CREATE TABLE IF NOT EXISTS "doc_asset_capitalization_service_item" (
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
    "expense_account" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_service_item_parent_lookup" ON "doc_asset_capitalization_service_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_service_item_item_code" ON "doc_asset_capitalization_service_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_service_item_expense_account" ON "doc_asset_capitalization_service_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_service_item_uom" ON "doc_asset_capitalization_service_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_service_item_cost_center" ON "doc_asset_capitalization_service_item" ("cost_center");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_capitalization_service_item', 'Asset Capitalization Service Item', 'child_table', 'doc_asset_capitalization_service_item', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Capitalization Stock Item (Aset Kapitalisasi Stok Barang)
CREATE TABLE IF NOT EXISTS "doc_asset_capitalization_stock_item" (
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
    "warehouse" VARCHAR(140),
    "purchase_receipt_item" VARCHAR(255),
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_parent_lookup" ON "doc_asset_capitalization_stock_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_item_code" ON "doc_asset_capitalization_stock_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_warehouse" ON "doc_asset_capitalization_stock_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_stock_uom" ON "doc_asset_capitalization_stock_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_serial_and_batch_bundle" ON "doc_asset_capitalization_stock_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_batch_no" ON "doc_asset_capitalization_stock_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_asset_capitalization_stock_item_cost_center" ON "doc_asset_capitalization_stock_item" ("cost_center");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_capitalization_stock_item', 'Asset Capitalization Stock Item', 'child_table', 'doc_asset_capitalization_stock_item', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Category (Kategori Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_category" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "asset_category_name" VARCHAR(255),
    "enable_cwip_accounting" BOOLEAN NOT NULL DEFAULT FALSE,
    "non_depreciable_category" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_asset_category_asset_category_name" ON "doc_asset_category" ("asset_category_name") WHERE "asset_category_name" IS NOT NULL AND "asset_category_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_category', 'Asset Category', 'document', 'doc_asset_category', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Category Account (Aset Kategori Akun)
CREATE TABLE IF NOT EXISTS "doc_asset_category_account" (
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
    "company_name" VARCHAR(140),
    "fixed_asset_account" VARCHAR(140),
    "accumulated_depreciation_account" VARCHAR(140),
    "depreciation_expense_account" VARCHAR(140),
    "capital_work_in_progress_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_asset_category_account_parent_lookup" ON "doc_asset_category_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_category_account_company_name" ON "doc_asset_category_account" ("company_name");
CREATE INDEX IF NOT EXISTS "idx_asset_category_account_fixed_asset_account" ON "doc_asset_category_account" ("fixed_asset_account");
CREATE INDEX IF NOT EXISTS "idx_asset_category_account_accumulated_depreciation_account" ON "doc_asset_category_account" ("accumulated_depreciation_account");
CREATE INDEX IF NOT EXISTS "idx_asset_category_account_depreciation_expense_account" ON "doc_asset_category_account" ("depreciation_expense_account");
CREATE INDEX IF NOT EXISTS "idx_asset_category_account_capital_work_in_progress_account" ON "doc_asset_category_account" ("capital_work_in_progress_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_category_account', 'Asset Category Account', 'child_table', 'doc_asset_category_account', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Depreciation Schedule (Jadwal Penyusutan Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_depreciation_schedule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "asset" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "company" VARCHAR(140),
    "net_purchase_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "opening_accumulated_depreciation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "opening_number_of_booked_depreciations" BIGINT NOT NULL DEFAULT 0,
    "finance_book" VARCHAR(140),
    "finance_book_id" BIGINT NOT NULL DEFAULT 0,
    "depreciation_method" VARCHAR(140) CHECK ("depreciation_method" IS NULL OR "depreciation_method" = '' OR "depreciation_method" IN ('Straight Line', 'Double Declining Balance', 'Written Down Value', 'Manual')),
    "total_number_of_depreciations" BIGINT NOT NULL DEFAULT 0,
    "rate_of_depreciation" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "daily_prorata_based" BOOLEAN NOT NULL DEFAULT FALSE,
    "shift_based" BOOLEAN NOT NULL DEFAULT FALSE,
    "frequency_of_depreciation" BIGINT NOT NULL DEFAULT 0,
    "expected_value_after_useful_life" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "value_after_depreciation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "notes" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Active', 'Cancelled')),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_depreciation_schedule_amended_from" ON "doc_asset_depreciation_schedule" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_depreciation_schedule_asset" ON "doc_asset_depreciation_schedule" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_depreciation_schedule_company" ON "doc_asset_depreciation_schedule" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_depreciation_schedule_finance_book" ON "doc_asset_depreciation_schedule" ("finance_book");
ALTER TABLE "doc_asset_depreciation_schedule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_depreciation_schedule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_depreciation_schedule";
CREATE POLICY "company_isolation" ON "doc_asset_depreciation_schedule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_depreciation_schedule', 'Asset Depreciation Schedule', 'submittable', 'doc_asset_depreciation_schedule', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Finance Book (Aset Keuangan Book)
CREATE TABLE IF NOT EXISTS "doc_asset_finance_book" (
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
    "finance_book" VARCHAR(140),
    "depreciation_method" VARCHAR(140) CHECK ("depreciation_method" IS NULL OR "depreciation_method" = '' OR "depreciation_method" IN ('Straight Line', 'Double Declining Balance', 'Written Down Value', 'Manual')),
    "frequency_of_depreciation" BIGINT NOT NULL DEFAULT 0,
    "total_number_of_depreciations" BIGINT NOT NULL DEFAULT 0,
    "increase_in_asset_life" BIGINT NOT NULL DEFAULT 0,
    "depreciation_start_date" DATE,
    "salvage_value_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "expected_value_after_useful_life" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_of_depreciation" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "is_rate_of_depreciation_entered" BOOLEAN NOT NULL DEFAULT FALSE,
    "daily_prorata_based" BOOLEAN NOT NULL DEFAULT FALSE,
    "shift_based" BOOLEAN NOT NULL DEFAULT FALSE,
    "value_after_depreciation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "value_adjustment_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_number_of_booked_depreciations" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_asset_finance_book_parent_lookup" ON "doc_asset_finance_book" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_finance_book_finance_book" ON "doc_asset_finance_book" ("finance_book");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_finance_book', 'Asset Finance Book', 'child_table', 'doc_asset_finance_book', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Maintenance (Pemeliharaan Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_maintenance" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "asset_name" VARCHAR(140),
    "asset_category" VARCHAR(140),
    "company" VARCHAR(140),
    "item_code" VARCHAR(255),
    "item_name" VARCHAR(255),
    "maintenance_team" VARCHAR(140),
    "maintenance_manager" VARCHAR(255),
    "maintenance_manager_name" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_asset_name" ON "doc_asset_maintenance" ("asset_name");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_asset_maintenance_asset_name" ON "doc_asset_maintenance" ("asset_name") WHERE "asset_name" IS NOT NULL AND "asset_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_asset_category" ON "doc_asset_maintenance" ("asset_category");
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_company" ON "doc_asset_maintenance" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_maintenance_team" ON "doc_asset_maintenance" ("maintenance_team");
ALTER TABLE "doc_asset_maintenance" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_maintenance" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_maintenance";
CREATE POLICY "company_isolation" ON "doc_asset_maintenance"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_maintenance', 'Asset Maintenance', 'document', 'doc_asset_maintenance', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Maintenance Log (Log Pemeliharaan Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_maintenance_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "asset_maintenance" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "asset_name" VARCHAR(255),
    "item_code" VARCHAR(255),
    "item_name" VARCHAR(255),
    "task" VARCHAR(140),
    "task_name" VARCHAR(255),
    "maintenance_type" VARCHAR(255),
    "periodicity" VARCHAR(255),
    "has_certificate" BOOLEAN NOT NULL DEFAULT FALSE,
    "certificate_attachement" TEXT,
    "maintenance_status" VARCHAR(140) CHECK ("maintenance_status" IS NULL OR "maintenance_status" = '' OR "maintenance_status" IN ('Planned', 'Completed', 'Cancelled', 'Overdue')),
    "assign_to_name" VARCHAR(255),
    "task_assignee_email" VARCHAR(255),
    "due_date" DATE,
    "completion_date" DATE,
    "description" VARCHAR(255),
    "actions_performed" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_log_amended_from" ON "doc_asset_maintenance_log" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_log_asset_maintenance" ON "doc_asset_maintenance_log" ("asset_maintenance");
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_log_task" ON "doc_asset_maintenance_log" ("task");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_maintenance_log', 'Asset Maintenance Log', 'submittable', 'doc_asset_maintenance_log', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Maintenance Task (Aset Pemeliharaan Tugas)
CREATE TABLE IF NOT EXISTS "doc_asset_maintenance_task" (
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
    "maintenance_task" VARCHAR(255),
    "maintenance_type" VARCHAR(140) CHECK ("maintenance_type" IS NULL OR "maintenance_type" = '' OR "maintenance_type" IN ('Preventive Maintenance', 'Calibration')),
    "maintenance_status" VARCHAR(140) CHECK ("maintenance_status" IS NULL OR "maintenance_status" = '' OR "maintenance_status" IN ('Planned', 'Overdue', 'Cancelled')),
    "start_date" DATE,
    "periodicity" VARCHAR(140) CHECK ("periodicity" IS NULL OR "periodicity" = '' OR "periodicity" IN ('Daily', 'Weekly', 'Monthly', 'Quarterly', 'Half-yearly', 'Yearly', '2 Yearly', '3 Yearly')),
    "end_date" DATE,
    "certificate_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "assign_to" VARCHAR(140),
    "assign_to_name" VARCHAR(255),
    "next_due_date" DATE,
    "last_completion_date" DATE,
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_task_parent_lookup" ON "doc_asset_maintenance_task" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_task_assign_to" ON "doc_asset_maintenance_task" ("assign_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_maintenance_task', 'Asset Maintenance Task', 'child_table', 'doc_asset_maintenance_task', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Maintenance Team (Tim Pemeliharaan Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_maintenance_team" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "maintenance_team_name" VARCHAR(255),
    "maintenance_manager" VARCHAR(140),
    "maintenance_manager_name" VARCHAR(255),
    "company" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_asset_maintenance_team_maintenance_team_name" ON "doc_asset_maintenance_team" ("maintenance_team_name") WHERE "maintenance_team_name" IS NOT NULL AND "maintenance_team_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_team_maintenance_manager" ON "doc_asset_maintenance_team" ("maintenance_manager");
CREATE INDEX IF NOT EXISTS "idx_asset_maintenance_team_company" ON "doc_asset_maintenance_team" ("company");
ALTER TABLE "doc_asset_maintenance_team" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_maintenance_team" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_maintenance_team";
CREATE POLICY "company_isolation" ON "doc_asset_maintenance_team"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_maintenance_team', 'Asset Maintenance Team', 'document', 'doc_asset_maintenance_team', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Movement (Perpindahan Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_movement" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "purpose" VARCHAR(140) CHECK ("purpose" IS NULL OR "purpose" = '' OR "purpose" IN ('Issue', 'Receipt', 'Transfer', 'Transfer and Issue')),
    "transaction_date" TIMESTAMPTZ,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_movement_amended_from" ON "doc_asset_movement" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_company" ON "doc_asset_movement" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_reference_doctype" ON "doc_asset_movement" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_reference_doctype_reference_name" ON "doc_asset_movement" ("reference_doctype", "reference_name");
ALTER TABLE "doc_asset_movement" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_movement" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_movement";
CREATE POLICY "company_isolation" ON "doc_asset_movement"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_movement', 'Asset Movement', 'submittable', 'doc_asset_movement', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Movement Item (Aset Perpindahan Barang)
CREATE TABLE IF NOT EXISTS "doc_asset_movement_item" (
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
    "company" VARCHAR(140),
    "asset" VARCHAR(140),
    "source_location" VARCHAR(140),
    "from_employee" VARCHAR(140),
    "asset_name" VARCHAR(255),
    "target_location" VARCHAR(140),
    "to_employee" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_parent_lookup" ON "doc_asset_movement_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_company" ON "doc_asset_movement_item" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_asset" ON "doc_asset_movement_item" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_source_location" ON "doc_asset_movement_item" ("source_location");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_from_employee" ON "doc_asset_movement_item" ("from_employee");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_target_location" ON "doc_asset_movement_item" ("target_location");
CREATE INDEX IF NOT EXISTS "idx_asset_movement_item_to_employee" ON "doc_asset_movement_item" ("to_employee");
ALTER TABLE "doc_asset_movement_item" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_movement_item" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_movement_item";
CREATE POLICY "company_isolation" ON "doc_asset_movement_item"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_movement_item', 'Asset Movement Item', 'child_table', 'doc_asset_movement_item', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Repair (Perbaikan Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_repair" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "company" VARCHAR(140),
    "asset" VARCHAR(140),
    "asset_name" VARCHAR(255),
    "repair_status" VARCHAR(140) CHECK ("repair_status" IS NULL OR "repair_status" = '' OR "repair_status" IN ('Pending', 'Completed', 'Cancelled')),
    "failure_date" TIMESTAMPTZ,
    "completion_date" TIMESTAMPTZ,
    "downtime" VARCHAR(255),
    "description" TEXT,
    "actions_performed" TEXT,
    "repair_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_items_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "capitalize_repair_cost" BOOLEAN NOT NULL DEFAULT FALSE,
    "increase_in_asset_life" BIGINT NOT NULL DEFAULT 0,
    "asset_value_updated" BOOLEAN NOT NULL DEFAULT FALSE,
    "total_repair_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_repair_amended_from" ON "doc_asset_repair" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_company" ON "doc_asset_repair" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_asset" ON "doc_asset_repair" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_cost_center" ON "doc_asset_repair" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_project" ON "doc_asset_repair" ("project");
ALTER TABLE "doc_asset_repair" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_repair" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_repair";
CREATE POLICY "company_isolation" ON "doc_asset_repair"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_repair', 'Asset Repair', 'submittable', 'doc_asset_repair', 38)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Repair Consumed Item (Aset Perbaikan Consumed Barang)
CREATE TABLE IF NOT EXISTS "doc_asset_repair_consumed_item" (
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
    "warehouse" VARCHAR(140),
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_quantity" VARCHAR(255),
    "total_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "serial_no" TEXT,
    "serial_and_batch_bundle" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_asset_repair_consumed_item_parent_lookup" ON "doc_asset_repair_consumed_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_consumed_item_item_code" ON "doc_asset_repair_consumed_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_consumed_item_warehouse" ON "doc_asset_repair_consumed_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_consumed_item_serial_and_batch_bundle" ON "doc_asset_repair_consumed_item" ("serial_and_batch_bundle");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_repair_consumed_item', 'Asset Repair Consumed Item', 'child_table', 'doc_asset_repair_consumed_item', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Repair Purchase Invoice (Aset Perbaikan Pembelian Faktur)
CREATE TABLE IF NOT EXISTS "doc_asset_repair_purchase_invoice" (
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
    "purchase_invoice" VARCHAR(140),
    "expense_account" VARCHAR(140),
    "repair_cost" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_asset_repair_purchase_invoice_parent_lookup" ON "doc_asset_repair_purchase_invoice" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_purchase_invoice_purchase_invoice" ON "doc_asset_repair_purchase_invoice" ("purchase_invoice");
CREATE INDEX IF NOT EXISTS "idx_asset_repair_purchase_invoice_expense_account" ON "doc_asset_repair_purchase_invoice" ("expense_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_repair_purchase_invoice', 'Asset Repair Purchase Invoice', 'child_table', 'doc_asset_repair_purchase_invoice', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Shift Allocation (Aset Shift Alokasi)
CREATE TABLE IF NOT EXISTS "doc_asset_shift_allocation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "asset" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "finance_book" VARCHAR(140),
    "previous_depreciation_schedule" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_shift_allocation_amended_from" ON "doc_asset_shift_allocation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_shift_allocation_asset" ON "doc_asset_shift_allocation" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_shift_allocation_finance_book" ON "doc_asset_shift_allocation" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_asset_shift_allocation_previous_depreciation_schedule" ON "doc_asset_shift_allocation" ("previous_depreciation_schedule");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_shift_allocation', 'Asset Shift Allocation', 'submittable', 'doc_asset_shift_allocation', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Shift Factor (Aset Shift Factor)
CREATE TABLE IF NOT EXISTS "doc_asset_shift_factor" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "shift_name" VARCHAR(255),
    "shift_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "default" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_asset_shift_factor_shift_name" ON "doc_asset_shift_factor" ("shift_name") WHERE "shift_name" IS NOT NULL AND "shift_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_shift_factor', 'Asset Shift Factor', 'document', 'doc_asset_shift_factor', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Asset Value Adjustment (Penyesuaian Nilai Aset)
CREATE TABLE IF NOT EXISTS "doc_asset_value_adjustment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "asset" VARCHAR(140),
    "asset_category" VARCHAR(255),
    "date" DATE,
    "finance_book" VARCHAR(140),
    "current_asset_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "new_asset_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference_account" VARCHAR(140),
    "journal_entry" VARCHAR(140),
    "cost_center" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_amended_from" ON "doc_asset_value_adjustment" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_company" ON "doc_asset_value_adjustment" ("company");
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_asset" ON "doc_asset_value_adjustment" ("asset");
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_finance_book" ON "doc_asset_value_adjustment" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_difference_account" ON "doc_asset_value_adjustment" ("difference_account");
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_journal_entry" ON "doc_asset_value_adjustment" ("journal_entry");
CREATE INDEX IF NOT EXISTS "idx_asset_value_adjustment_cost_center" ON "doc_asset_value_adjustment" ("cost_center");
ALTER TABLE "doc_asset_value_adjustment" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_asset_value_adjustment" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_asset_value_adjustment";
CREATE POLICY "company_isolation" ON "doc_asset_value_adjustment"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('asset_value_adjustment', 'Asset Value Adjustment', 'submittable', 'doc_asset_value_adjustment', 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Depreciation Schedule (Jadwal Penyusutan)
CREATE TABLE IF NOT EXISTS "doc_depreciation_schedule" (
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
    "schedule_date" DATE,
    "depreciation_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "accumulated_depreciation_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "journal_entry" VARCHAR(140),
    "shift" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_depreciation_schedule_parent_lookup" ON "doc_depreciation_schedule" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_depreciation_schedule_journal_entry" ON "doc_depreciation_schedule" ("journal_entry");
CREATE INDEX IF NOT EXISTS "idx_depreciation_schedule_shift" ON "doc_depreciation_schedule" ("shift");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('depreciation_schedule', 'Depreciation Schedule', 'child_table', 'doc_depreciation_schedule', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Linked Location (Linked Lokasi)
CREATE TABLE IF NOT EXISTS "doc_linked_location" (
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
    "location" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_linked_location_parent_lookup" ON "doc_linked_location" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_linked_location_location" ON "doc_linked_location" ("location");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('linked_location', 'Linked Location', 'child_table', 'doc_linked_location', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Location (Lokasi)
CREATE TABLE IF NOT EXISTS "doc_location" (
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
    "parent_location" VARCHAR(140),
    "location_name" VARCHAR(255),
    "is_container" BOOLEAN NOT NULL DEFAULT FALSE,
    "latitude" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "longitude" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "area" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "area_uom" VARCHAR(140),
    "location" JSONB,
    "old_parent" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_location_lft_rgt" ON "doc_location" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_location_parent_location" ON "doc_location" ("parent_location");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_location_location_name" ON "doc_location" ("location_name") WHERE "location_name" IS NOT NULL AND "location_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_location_area_uom" ON "doc_location" ("area_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('location', 'Location', 'tree', 'doc_location', 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Maintenance Team Member (Pemeliharaan Tim Anggota)
CREATE TABLE IF NOT EXISTS "doc_maintenance_team_member" (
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
    "team_member" VARCHAR(140),
    "full_name" VARCHAR(255),
    "maintenance_role" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_maintenance_team_member_parent_lookup" ON "doc_maintenance_team_member" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_maintenance_team_member_team_member" ON "doc_maintenance_team_member" ("team_member");
CREATE INDEX IF NOT EXISTS "idx_maintenance_team_member_maintenance_role" ON "doc_maintenance_team_member" ("maintenance_role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('maintenance_team_member', 'Maintenance Team Member', 'child_table', 'doc_maintenance_team_member', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_asset", "doc_asset_activity", "doc_asset_capitalization", "doc_asset_capitalization_asset_item", "doc_asset_capitalization_service_item", "doc_asset_capitalization_stock_item", "doc_asset_category", "doc_asset_category_account", "doc_asset_depreciation_schedule", "doc_asset_finance_book", "doc_asset_maintenance", "doc_asset_maintenance_log", "doc_asset_maintenance_task", "doc_asset_maintenance_team", "doc_asset_movement", "doc_asset_movement_item", "doc_asset_repair", "doc_asset_repair_consumed_item", "doc_asset_repair_purchase_invoice", "doc_asset_shift_allocation", "doc_asset_shift_factor", "doc_asset_value_adjustment", "doc_depreciation_schedule", "doc_linked_location", "doc_location", "doc_maintenance_team_member" TO "countimo_app";
    END IF;
END $$;
