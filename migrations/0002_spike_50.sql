-- Countimo Clean-Room Migration 0002: 50 Spike DocTypes (48 Physical Tables + 2 Singles)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Account (Bagan Akun (COA))
CREATE TABLE IF NOT EXISTS "doc_account" (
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
    "parent_account" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "account_name" VARCHAR(255),
    "account_number" VARCHAR(255),
    "company" VARCHAR(140),
    "root_type" VARCHAR(140) CHECK ("root_type" IS NULL OR "root_type" = '' OR "root_type" IN ('Asset', 'Liability', 'Income', 'Expense', 'Equity')),
    "report_type" VARCHAR(140) CHECK ("report_type" IS NULL OR "report_type" = '' OR "report_type" IN ('Balance Sheet', 'Profit and Loss')),
    "account_currency" VARCHAR(140),
    "account_category" VARCHAR(140),
    "account_type" VARCHAR(140) CHECK ("account_type" IS NULL OR "account_type" = '' OR "account_type" IN ('Accumulated Depreciation', 'Asset Received But Not Billed', 'Bank', 'Cash', 'Chargeable', 'Capital Work in Progress', 'Cost of Goods Sold', 'Current Asset', 'Current Liability', 'Depreciation', 'Direct Expense', 'Direct Income', 'Equity', 'Expense Account', 'Expenses Included In Asset Valuation', 'Expenses Included In Valuation', 'Fixed Asset', 'Income Account', 'Indirect Expense', 'Indirect Income', 'Liability', 'Payable', 'Receivable', 'Round Off', 'Round Off for Opening', 'Stock', 'Stock Adjustment', 'Stock Received But Not Billed', 'Service Received But Not Billed', 'Tax', 'Temporary')),
    "tax_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "freeze_account" VARCHAR(140) CHECK ("freeze_account" IS NULL OR "freeze_account" = '' OR "freeze_account" IN ('No', 'Yes')),
    "balance_must_be" VARCHAR(140) CHECK ("balance_must_be" IS NULL OR "balance_must_be" = '' OR "balance_must_be" IN ('Debit', 'Credit')),
    "old_parent" VARCHAR(255),
    "include_in_gross" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_account_lft_rgt" ON "doc_account" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_account_parent_account" ON "doc_account" ("parent_account");
CREATE INDEX IF NOT EXISTS "idx_account_company" ON "doc_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_account_account_currency" ON "doc_account" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_account_account_category" ON "doc_account" ("account_category");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('account', 'Account', 'tree', 'doc_account', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM (Daftar Bahan Baku (BOM))
CREATE TABLE IF NOT EXISTS "doc_bom" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "item" VARCHAR(140),
    "quantity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "cost_allocation_per" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "cost_allocation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "with_operations" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_semi_finished_goods" BOOLEAN NOT NULL DEFAULT FALSE,
    "transfer_material_against" VARCHAR(140) CHECK ("transfer_material_against" IS NULL OR "transfer_material_against" = '' OR "transfer_material_against" IN ('Work Order', 'Job Card')),
    "routing" VARCHAR(140),
    "fg_based_operating_cost" BOOLEAN NOT NULL DEFAULT FALSE,
    "operating_cost_per_bom_quantity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_active" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_rate_of_sub_assembly_item_based_on_bom" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_phantom_bom" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "inspection_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "quality_inspection_template" VARCHAR(140),
    "default_source_warehouse" VARCHAR(140),
    "default_target_warehouse" VARCHAR(140),
    "backflush_based_on" VARCHAR(140) CHECK ("backflush_based_on" IS NULL OR "backflush_based_on" = '' OR "backflush_based_on" IN ('BOM', 'Material Transferred for Manufacture')),
    "operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "raw_material_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "secondary_items_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_raw_material_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_secondary_items_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_cost_as_per" VARCHAR(140) CHECK ("rm_cost_as_per" IS NULL OR "rm_cost_as_per" = '' OR "rm_cost_as_per" IN ('Valuation Rate', 'Last Purchase Rate', 'Price List')),
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_name" VARCHAR(255),
    "image" TEXT,
    "description" TEXT,
    "has_variants" BOOLEAN NOT NULL DEFAULT FALSE,
    "project" VARCHAR(140),
    "show_in_website" BOOLEAN NOT NULL DEFAULT FALSE,
    "route" TEXT,
    "website_image" TEXT,
    "thumbnail" VARCHAR(255),
    "show_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_operations" BOOLEAN NOT NULL DEFAULT FALSE,
    "web_long_description" TEXT,
    "bom_creator" VARCHAR(140),
    "bom_creator_item" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_bom_amended_from" ON "doc_bom" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_bom_company" ON "doc_bom" ("company");
CREATE INDEX IF NOT EXISTS "idx_bom_item" ON "doc_bom" ("item");
CREATE INDEX IF NOT EXISTS "idx_bom_uom" ON "doc_bom" ("uom");
CREATE INDEX IF NOT EXISTS "idx_bom_routing" ON "doc_bom" ("routing");
CREATE INDEX IF NOT EXISTS "idx_bom_quality_inspection_template" ON "doc_bom" ("quality_inspection_template");
CREATE INDEX IF NOT EXISTS "idx_bom_default_source_warehouse" ON "doc_bom" ("default_source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_default_target_warehouse" ON "doc_bom" ("default_target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_buying_price_list" ON "doc_bom" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_bom_price_list_currency" ON "doc_bom" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_bom_currency" ON "doc_bom" ("currency");
CREATE INDEX IF NOT EXISTS "idx_bom_project" ON "doc_bom" ("project");
CREATE INDEX IF NOT EXISTS "idx_bom_bom_creator" ON "doc_bom" ("bom_creator");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom', 'BOM', 'submittable', 'doc_bom', 96)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Item (Baris Bahan Baku BOM)
CREATE TABLE IF NOT EXISTS "doc_bom_item" (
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
    "operation" VARCHAR(140),
    "operation_row_id" BIGINT NOT NULL DEFAULT 0,
    "do_not_explode" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom_no" VARCHAR(140),
    "source_warehouse" VARCHAR(140),
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_stock_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty_consumed_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "has_variants" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_item_in_manufacturing" BOOLEAN NOT NULL DEFAULT FALSE,
    "original_item" VARCHAR(140),
    "sourced_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_sub_assembly_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_phantom_item" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_bom_item_parent_lookup" ON "doc_bom_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_item_item_code" ON "doc_bom_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bom_item_operation" ON "doc_bom_item" ("operation");
CREATE INDEX IF NOT EXISTS "idx_bom_item_bom_no" ON "doc_bom_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_bom_item_source_warehouse" ON "doc_bom_item" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_item_uom" ON "doc_bom_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_bom_item_stock_uom" ON "doc_bom_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_bom_item_original_item" ON "doc_bom_item" ("original_item");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_item', 'BOM Item', 'child_table', 'doc_bom_item', 38)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Branch (Cabang)
CREATE TABLE IF NOT EXISTS "doc_branch" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "branch" VARCHAR(255),
    "branchs_nitku" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_branch_branch" ON "doc_branch" ("branch") WHERE "branch" IS NOT NULL AND "branch" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('branch', 'Branch', 'document', 'doc_branch', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Company (Perusahaan)
CREATE TABLE IF NOT EXISTS "doc_company" (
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
    "parent_company" VARCHAR(140),
    "company_name" VARCHAR(255),
    "abbr" VARCHAR(255),
    "default_currency" VARCHAR(140),
    "country" VARCHAR(140),
    "default_holiday_list" VARCHAR(140),
    "default_letter_head" VARCHAR(140),
    "tax_id" VARCHAR(255),
    "domain" VARCHAR(255),
    "date_of_establishment" DATE,
    "reporting_currency" VARCHAR(140),
    "company_logo" TEXT,
    "date_of_incorporation" DATE,
    "phone_no" VARCHAR(255),
    "email" VARCHAR(255),
    "company_description" TEXT,
    "date_of_commencement" DATE,
    "fax" VARCHAR(255),
    "website" VARCHAR(255),
    "registration_details" TEXT,
    "old_parent" VARCHAR(255),
    "create_chart_of_accounts_based_on" VARCHAR(140) CHECK ("create_chart_of_accounts_based_on" IS NULL OR "create_chart_of_accounts_based_on" = '' OR "create_chart_of_accounts_based_on" IN ('Standard Template', 'Existing Company')),
    "existing_company" VARCHAR(140),
    "chart_of_accounts" VARCHAR(140),
    "default_bank_account" VARCHAR(140),
    "default_cash_account" VARCHAR(140),
    "default_receivable_account" VARCHAR(140),
    "default_payable_account" VARCHAR(140),
    "write_off_account" VARCHAR(140),
    "unrealized_profit_loss_account" VARCHAR(140),
    "allow_account_creation_against_child_company" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_expense_account" VARCHAR(140),
    "default_income_account" VARCHAR(140),
    "default_discount_account" VARCHAR(140),
    "payment_terms" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "default_finance_book" VARCHAR(140),
    "exchange_gain_loss_account" VARCHAR(140),
    "unrealized_exchange_gain_loss_account" VARCHAR(140),
    "round_off_account" VARCHAR(140),
    "round_off_cost_center" VARCHAR(140),
    "round_off_for_opening" VARCHAR(140),
    "default_deferred_revenue_account" VARCHAR(140),
    "default_deferred_expense_account" VARCHAR(140),
    "book_advance_payments_in_separate_party_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "reconcile_on_advance_payment_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "reconciliation_takes_effect_on" VARCHAR(140) CHECK ("reconciliation_takes_effect_on" IS NULL OR "reconciliation_takes_effect_on" = '' OR "reconciliation_takes_effect_on" IN ('Advance Payment Date', 'Oldest Of Invoice Or Advance', 'Reconciliation Date')),
    "default_advance_received_account" VARCHAR(140),
    "default_advance_paid_account" VARCHAR(140),
    "auto_exchange_rate_revaluation" BOOLEAN NOT NULL DEFAULT FALSE,
    "auto_err_frequency" VARCHAR(140) CHECK ("auto_err_frequency" IS NULL OR "auto_err_frequency" = '' OR "auto_err_frequency" IN ('Daily', 'Weekly', 'Monthly')),
    "submit_err_jv" BOOLEAN NOT NULL DEFAULT FALSE,
    "exception_budget_approver_role" VARCHAR(140),
    "accumulated_depreciation_account" VARCHAR(140),
    "depreciation_expense_account" VARCHAR(140),
    "series_for_depreciation_entry" VARCHAR(255),
    "disposal_account" VARCHAR(140),
    "depreciation_cost_center" VARCHAR(140),
    "capital_work_in_progress_account" VARCHAR(140),
    "asset_received_but_not_billed" VARCHAR(140),
    "accounts_frozen_till_date" DATE,
    "role_allowed_for_frozen_entries" VARCHAR(140),
    "default_buying_terms" VARCHAR(140),
    "sales_monthly_history" TEXT,
    "monthly_sales_target" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_monthly_sales" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "default_selling_terms" VARCHAR(140),
    "default_sales_contact" VARCHAR(140),
    "credit_limit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transactions_annual_history" TEXT,
    "purchase_expense_account" VARCHAR(140),
    "service_expense_account" VARCHAR(140),
    "purchase_expense_contra_account" VARCHAR(140),
    "expenses_added_to_stock_account" VARCHAR(140),
    "expenses_added_to_stock_contra_account" VARCHAR(140),
    "enable_perpetual_inventory" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_item_wise_inventory_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_provisional_accounting_for_non_stock_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_inventory_account" VARCHAR(140),
    "valuation_method" VARCHAR(140) CHECK ("valuation_method" IS NULL OR "valuation_method" = '' OR "valuation_method" IN ('FIFO', 'Moving Average', 'LIFO')),
    "stock_adjustment_account" VARCHAR(140),
    "stock_received_but_not_billed" VARCHAR(140),
    "default_provisional_account" VARCHAR(140),
    "default_operating_cost_account" VARCHAR(140),
    "default_warehouse" VARCHAR(140),
    "sample_retention_warehouse" VARCHAR(140),
    "default_in_transit_warehouse" VARCHAR(140),
    "default_warehouse_for_sales_return" VARCHAR(140),
    "default_wip_warehouse" VARCHAR(140),
    "default_fg_warehouse" VARCHAR(140),
    "default_scrap_warehouse" VARCHAR(140),
    "companys_nitku" VARCHAR(255),
    "use_company_nitku" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_company_lft_rgt" ON "doc_company" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_company_parent_company" ON "doc_company" ("parent_company");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_company_company_name" ON "doc_company" ("company_name") WHERE "company_name" IS NOT NULL AND "company_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_company_default_currency" ON "doc_company" ("default_currency");
CREATE INDEX IF NOT EXISTS "idx_company_country" ON "doc_company" ("country");
CREATE INDEX IF NOT EXISTS "idx_company_default_holiday_list" ON "doc_company" ("default_holiday_list");
CREATE INDEX IF NOT EXISTS "idx_company_default_letter_head" ON "doc_company" ("default_letter_head");
CREATE INDEX IF NOT EXISTS "idx_company_reporting_currency" ON "doc_company" ("reporting_currency");
CREATE INDEX IF NOT EXISTS "idx_company_existing_company" ON "doc_company" ("existing_company");
CREATE INDEX IF NOT EXISTS "idx_company_default_bank_account" ON "doc_company" ("default_bank_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_cash_account" ON "doc_company" ("default_cash_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_receivable_account" ON "doc_company" ("default_receivable_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_payable_account" ON "doc_company" ("default_payable_account");
CREATE INDEX IF NOT EXISTS "idx_company_write_off_account" ON "doc_company" ("write_off_account");
CREATE INDEX IF NOT EXISTS "idx_company_unrealized_profit_loss_account" ON "doc_company" ("unrealized_profit_loss_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_expense_account" ON "doc_company" ("default_expense_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_income_account" ON "doc_company" ("default_income_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_discount_account" ON "doc_company" ("default_discount_account");
CREATE INDEX IF NOT EXISTS "idx_company_payment_terms" ON "doc_company" ("payment_terms");
CREATE INDEX IF NOT EXISTS "idx_company_cost_center" ON "doc_company" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_company_default_finance_book" ON "doc_company" ("default_finance_book");
CREATE INDEX IF NOT EXISTS "idx_company_exchange_gain_loss_account" ON "doc_company" ("exchange_gain_loss_account");
CREATE INDEX IF NOT EXISTS "idx_company_unrealized_exchange_gain_loss_account" ON "doc_company" ("unrealized_exchange_gain_loss_account");
CREATE INDEX IF NOT EXISTS "idx_company_round_off_account" ON "doc_company" ("round_off_account");
CREATE INDEX IF NOT EXISTS "idx_company_round_off_cost_center" ON "doc_company" ("round_off_cost_center");
CREATE INDEX IF NOT EXISTS "idx_company_round_off_for_opening" ON "doc_company" ("round_off_for_opening");
CREATE INDEX IF NOT EXISTS "idx_company_default_deferred_revenue_account" ON "doc_company" ("default_deferred_revenue_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_deferred_expense_account" ON "doc_company" ("default_deferred_expense_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_advance_received_account" ON "doc_company" ("default_advance_received_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_advance_paid_account" ON "doc_company" ("default_advance_paid_account");
CREATE INDEX IF NOT EXISTS "idx_company_exception_budget_approver_role" ON "doc_company" ("exception_budget_approver_role");
CREATE INDEX IF NOT EXISTS "idx_company_accumulated_depreciation_account" ON "doc_company" ("accumulated_depreciation_account");
CREATE INDEX IF NOT EXISTS "idx_company_depreciation_expense_account" ON "doc_company" ("depreciation_expense_account");
CREATE INDEX IF NOT EXISTS "idx_company_disposal_account" ON "doc_company" ("disposal_account");
CREATE INDEX IF NOT EXISTS "idx_company_depreciation_cost_center" ON "doc_company" ("depreciation_cost_center");
CREATE INDEX IF NOT EXISTS "idx_company_capital_work_in_progress_account" ON "doc_company" ("capital_work_in_progress_account");
CREATE INDEX IF NOT EXISTS "idx_company_asset_received_but_not_billed" ON "doc_company" ("asset_received_but_not_billed");
CREATE INDEX IF NOT EXISTS "idx_company_role_allowed_for_frozen_entries" ON "doc_company" ("role_allowed_for_frozen_entries");
CREATE INDEX IF NOT EXISTS "idx_company_default_buying_terms" ON "doc_company" ("default_buying_terms");
CREATE INDEX IF NOT EXISTS "idx_company_default_selling_terms" ON "doc_company" ("default_selling_terms");
CREATE INDEX IF NOT EXISTS "idx_company_default_sales_contact" ON "doc_company" ("default_sales_contact");
CREATE INDEX IF NOT EXISTS "idx_company_purchase_expense_account" ON "doc_company" ("purchase_expense_account");
CREATE INDEX IF NOT EXISTS "idx_company_service_expense_account" ON "doc_company" ("service_expense_account");
CREATE INDEX IF NOT EXISTS "idx_company_purchase_expense_contra_account" ON "doc_company" ("purchase_expense_contra_account");
CREATE INDEX IF NOT EXISTS "idx_company_expenses_added_to_stock_account" ON "doc_company" ("expenses_added_to_stock_account");
CREATE INDEX IF NOT EXISTS "idx_company_expenses_added_to_stock_contra_account" ON "doc_company" ("expenses_added_to_stock_contra_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_inventory_account" ON "doc_company" ("default_inventory_account");
CREATE INDEX IF NOT EXISTS "idx_company_stock_adjustment_account" ON "doc_company" ("stock_adjustment_account");
CREATE INDEX IF NOT EXISTS "idx_company_stock_received_but_not_billed" ON "doc_company" ("stock_received_but_not_billed");
CREATE INDEX IF NOT EXISTS "idx_company_default_provisional_account" ON "doc_company" ("default_provisional_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_operating_cost_account" ON "doc_company" ("default_operating_cost_account");
CREATE INDEX IF NOT EXISTS "idx_company_default_warehouse" ON "doc_company" ("default_warehouse");
CREATE INDEX IF NOT EXISTS "idx_company_sample_retention_warehouse" ON "doc_company" ("sample_retention_warehouse");
CREATE INDEX IF NOT EXISTS "idx_company_default_in_transit_warehouse" ON "doc_company" ("default_in_transit_warehouse");
CREATE INDEX IF NOT EXISTS "idx_company_default_warehouse_for_sales_return" ON "doc_company" ("default_warehouse_for_sales_return");
CREATE INDEX IF NOT EXISTS "idx_company_default_wip_warehouse" ON "doc_company" ("default_wip_warehouse");
CREATE INDEX IF NOT EXISTS "idx_company_default_fg_warehouse" ON "doc_company" ("default_fg_warehouse");
CREATE INDEX IF NOT EXISTS "idx_company_default_scrap_warehouse" ON "doc_company" ("default_scrap_warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('company', 'Company', 'tree', 'doc_company', 136)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Coretax XML Exporter (Ekspor XML CoreTax DJP)
CREATE TABLE IF NOT EXISTS "doc_coretax_xml_exporter" (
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
    "branch" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('In Process', 'Succeed', 'Failed')),
    "start_invoice_date" DATE,
    "end_invoice_date" DATE,
    "html" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_coretax_xml_exporter_amended_from" ON "doc_coretax_xml_exporter" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_coretax_xml_exporter_company" ON "doc_coretax_xml_exporter" ("company");
CREATE INDEX IF NOT EXISTS "idx_coretax_xml_exporter_branch" ON "doc_coretax_xml_exporter" ("branch");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_xml_exporter', 'Coretax XML Exporter', 'submittable', 'doc_coretax_xml_exporter', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Cost Center (Pusat Biaya)
CREATE TABLE IF NOT EXISTS "doc_cost_center" (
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
    "parent_cost_center" VARCHAR(140),
    "cost_center_name" VARCHAR(255),
    "cost_center_number" VARCHAR(255),
    "company" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "old_parent" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_cost_center_lft_rgt" ON "doc_cost_center" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_cost_center_parent_cost_center" ON "doc_cost_center" ("parent_cost_center");
CREATE INDEX IF NOT EXISTS "idx_cost_center_company" ON "doc_cost_center" ("company");
CREATE INDEX IF NOT EXISTS "idx_cost_center_old_parent" ON "doc_cost_center" ("old_parent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cost_center', 'Cost Center', 'tree', 'doc_cost_center', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customer (Pelanggan)
CREATE TABLE IF NOT EXISTS "doc_customer" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "customer_type" VARCHAR(140) CHECK ("customer_type" IS NULL OR "customer_type" = '' OR "customer_type" IN ('Company', 'Individual', 'Partnership')),
    "alias" VARCHAR(255),
    "gender" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "territory" VARCHAR(140),
    "image" TEXT,
    "default_currency" VARCHAR(140),
    "default_bank_account" VARCHAR(140),
    "default_price_list" VARCHAR(140),
    "payment_terms" VARCHAR(140),
    "loyalty_program" VARCHAR(140),
    "loyalty_program_tier" VARCHAR(255),
    "customer_primary_address" VARCHAR(140),
    "primary_address" TEXT,
    "customer_primary_contact" VARCHAR(140),
    "mobile_no" VARCHAR(255),
    "email_id" VARCHAR(255),
    "first_name" VARCHAR(255),
    "last_name" VARCHAR(255),
    "is_internal_customer" BOOLEAN NOT NULL DEFAULT FALSE,
    "represents_company" VARCHAR(140),
    "tax_id" VARCHAR(255),
    "tax_category" VARCHAR(140),
    "tax_withholding_group" VARCHAR(140),
    "tax_withholding_category" VARCHAR(140),
    "restrict_to_companies" BOOLEAN NOT NULL DEFAULT FALSE,
    "so_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "dn_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_frozen" BOOLEAN NOT NULL DEFAULT FALSE,
    "on_hold" BOOLEAN NOT NULL DEFAULT FALSE,
    "release_date" DATE,
    "account_manager" VARCHAR(140),
    "default_sales_partner" VARCHAR(140),
    "default_commission_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "lead_name" VARCHAR(140),
    "opportunity_name" VARCHAR(140),
    "prospect_name" VARCHAR(140),
    "market_segment" VARCHAR(140),
    "industry" VARCHAR(140),
    "website" VARCHAR(255),
    "language" VARCHAR(140),
    "customer_pos_id" VARCHAR(255),
    "customer_details" TEXT,
    "company_address_tax_id" TEXT,
    "company_name_tax_id" VARCHAR(255),
    "coretax_country" VARCHAR(140),
    "customer_email_as_per_tax_id" VARCHAR(255),
    "customer_id_type" VARCHAR(140) CHECK ("customer_id_type" IS NULL OR "customer_id_type" = '' OR "customer_id_type" IN ('TIN', 'National ID', 'Passport', 'Other ID')),
    "customers_nitku" VARCHAR(255),
    "nik" VARCHAR(255),
    "customer_id_number" VARCHAR(255),
    "tax_country_code" VARCHAR(255),
    "customer_pkp" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_customer_alias" ON "doc_customer" ("alias") WHERE "alias" IS NOT NULL AND "alias" <> '';
CREATE INDEX IF NOT EXISTS "idx_customer_gender" ON "doc_customer" ("gender");
CREATE INDEX IF NOT EXISTS "idx_customer_customer_group" ON "doc_customer" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_customer_territory" ON "doc_customer" ("territory");
CREATE INDEX IF NOT EXISTS "idx_customer_default_currency" ON "doc_customer" ("default_currency");
CREATE INDEX IF NOT EXISTS "idx_customer_default_bank_account" ON "doc_customer" ("default_bank_account");
CREATE INDEX IF NOT EXISTS "idx_customer_default_price_list" ON "doc_customer" ("default_price_list");
CREATE INDEX IF NOT EXISTS "idx_customer_payment_terms" ON "doc_customer" ("payment_terms");
CREATE INDEX IF NOT EXISTS "idx_customer_loyalty_program" ON "doc_customer" ("loyalty_program");
CREATE INDEX IF NOT EXISTS "idx_customer_customer_primary_address" ON "doc_customer" ("customer_primary_address");
CREATE INDEX IF NOT EXISTS "idx_customer_customer_primary_contact" ON "doc_customer" ("customer_primary_contact");
CREATE INDEX IF NOT EXISTS "idx_customer_represents_company" ON "doc_customer" ("represents_company");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_customer_represents_company" ON "doc_customer" ("represents_company") WHERE "represents_company" IS NOT NULL AND "represents_company" <> '';
CREATE INDEX IF NOT EXISTS "idx_customer_tax_category" ON "doc_customer" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_customer_tax_withholding_group" ON "doc_customer" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_customer_tax_withholding_category" ON "doc_customer" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_customer_account_manager" ON "doc_customer" ("account_manager");
CREATE INDEX IF NOT EXISTS "idx_customer_default_sales_partner" ON "doc_customer" ("default_sales_partner");
CREATE INDEX IF NOT EXISTS "idx_customer_lead_name" ON "doc_customer" ("lead_name");
CREATE INDEX IF NOT EXISTS "idx_customer_opportunity_name" ON "doc_customer" ("opportunity_name");
CREATE INDEX IF NOT EXISTS "idx_customer_prospect_name" ON "doc_customer" ("prospect_name");
CREATE INDEX IF NOT EXISTS "idx_customer_market_segment" ON "doc_customer" ("market_segment");
CREATE INDEX IF NOT EXISTS "idx_customer_industry" ON "doc_customer" ("industry");
CREATE INDEX IF NOT EXISTS "idx_customer_language" ON "doc_customer" ("language");
CREATE INDEX IF NOT EXISTS "idx_customer_coretax_country" ON "doc_customer" ("coretax_country");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customer', 'Customer', 'document', 'doc_customer', 113)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Delivery Note (Surat Jalan)
CREATE TABLE IF NOT EXISTS "doc_delivery_note" (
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
    "tax_id" VARCHAR(255),
    "customer_name" VARCHAR(255),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "issue_credit_note" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "selling_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "set_warehouse" VARCHAR(140),
    "set_target_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_category" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "other_charges_calculation" TEXT,
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "shipping_address_name" VARCHAR(140),
    "shipping_address" TEXT,
    "dispatch_address_name" VARCHAR(140),
    "dispatch_address" TEXT,
    "company_address" VARCHAR(140),
    "company_address_display" TEXT,
    "company_contact_person" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "per_billed" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'To Bill', 'Partially Billed', 'Completed', 'Return', 'Return Issued', 'Cancelled', 'Closed')),
    "per_installed" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "installation_status" VARCHAR(140),
    "per_returned" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "transporter" VARCHAR(140),
    "lr_no" VARCHAR(255),
    "delivery_trip" VARCHAR(140),
    "driver" VARCHAR(140),
    "transporter_name" VARCHAR(255),
    "lr_date" DATE,
    "vehicle_no" VARCHAR(255),
    "driver_name" VARCHAR(255),
    "po_no" TEXT,
    "po_date" DATE,
    "sales_partner" VARCHAR(140),
    "amount_eligible_for_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "commission_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "auto_repeat" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "print_without_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(140),
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_content" VARCHAR(255),
    "is_internal_customer" BOOLEAN NOT NULL DEFAULT FALSE,
    "represents_company" VARCHAR(140),
    "inter_company_reference" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "territory" VARCHAR(140),
    "title" VARCHAR(255),
    "excise_page" VARCHAR(255),
    "instructions" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_delivery_note_amended_from" ON "doc_delivery_note" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_customer" ON "doc_delivery_note" ("customer");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_company" ON "doc_delivery_note" ("company");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_return_against" ON "doc_delivery_note" ("return_against");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_cost_center" ON "doc_delivery_note" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_project" ON "doc_delivery_note" ("project");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_currency" ON "doc_delivery_note" ("currency");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_selling_price_list" ON "doc_delivery_note" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_price_list_currency" ON "doc_delivery_note" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_set_warehouse" ON "doc_delivery_note" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_set_target_warehouse" ON "doc_delivery_note" ("set_target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_tax_category" ON "doc_delivery_note" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_taxes_and_charges" ON "doc_delivery_note" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_shipping_rule" ON "doc_delivery_note" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_incoterm" ON "doc_delivery_note" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_customer_address" ON "doc_delivery_note" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_contact_person" ON "doc_delivery_note" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_shipping_address_name" ON "doc_delivery_note" ("shipping_address_name");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_dispatch_address_name" ON "doc_delivery_note" ("dispatch_address_name");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_company_address" ON "doc_delivery_note" ("company_address");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_company_contact_person" ON "doc_delivery_note" ("company_contact_person");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_tc_name" ON "doc_delivery_note" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_transporter" ON "doc_delivery_note" ("transporter");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_delivery_trip" ON "doc_delivery_note" ("delivery_trip");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_driver" ON "doc_delivery_note" ("driver");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_sales_partner" ON "doc_delivery_note" ("sales_partner");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_auto_repeat" ON "doc_delivery_note" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_letter_head" ON "doc_delivery_note" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_select_print_heading" ON "doc_delivery_note" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_language" ON "doc_delivery_note" ("language");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_utm_source" ON "doc_delivery_note" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_utm_medium" ON "doc_delivery_note" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_utm_campaign" ON "doc_delivery_note" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_represents_company" ON "doc_delivery_note" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_inter_company_reference" ON "doc_delivery_note" ("inter_company_reference");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_customer_group" ON "doc_delivery_note" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_territory" ON "doc_delivery_note" ("territory");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_note', 'Delivery Note', 'submittable', 'doc_delivery_note', 164)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Department (Departemen)
CREATE TABLE IF NOT EXISTS "doc_department" (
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
    "parent_department" VARCHAR(140),
    "department_name" VARCHAR(255),
    "company" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "old_parent" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_department_lft_rgt" ON "doc_department" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_department_parent_department" ON "doc_department" ("parent_department");
CREATE INDEX IF NOT EXISTS "idx_department_company" ON "doc_department" ("company");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('department', 'Department', 'tree', 'doc_department', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Employee (Karyawan)
CREATE TABLE IF NOT EXISTS "doc_employee" (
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
    "reports_to" VARCHAR(140),
    "employee" VARCHAR(255),
    "naming_series" VARCHAR(140),
    "first_name" VARCHAR(255),
    "middle_name" VARCHAR(255),
    "last_name" VARCHAR(255),
    "employee_name" VARCHAR(255),
    "gender" VARCHAR(140),
    "date_of_birth" DATE,
    "salutation" VARCHAR(140),
    "date_of_joining" DATE,
    "image" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Inactive', 'Suspended', 'Left')),
    "user_id" VARCHAR(140),
    "create_user_permission" BOOLEAN NOT NULL DEFAULT FALSE,
    "create_user_automatically" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "department" VARCHAR(140),
    "employee_number" VARCHAR(255),
    "designation" VARCHAR(140),
    "branch" VARCHAR(140),
    "cell_number" VARCHAR(255),
    "company_email" VARCHAR(255),
    "personal_email" VARCHAR(255),
    "prefered_contact_email" VARCHAR(140) CHECK ("prefered_contact_email" IS NULL OR "prefered_contact_email" = '' OR "prefered_contact_email" IN ('Company Email', 'Personal Email', 'User ID')),
    "prefered_email" VARCHAR(255),
    "unsubscribed" BOOLEAN NOT NULL DEFAULT FALSE,
    "current_address" TEXT,
    "current_accommodation_type" VARCHAR(140) CHECK ("current_accommodation_type" IS NULL OR "current_accommodation_type" = '' OR "current_accommodation_type" IN ('Rented', 'Owned')),
    "permanent_address" TEXT,
    "permanent_accommodation_type" VARCHAR(140) CHECK ("permanent_accommodation_type" IS NULL OR "permanent_accommodation_type" = '' OR "permanent_accommodation_type" IN ('Rented', 'Owned')),
    "person_to_be_contacted" VARCHAR(255),
    "emergency_phone_number" VARCHAR(255),
    "relation" VARCHAR(255),
    "attendance_device_id" VARCHAR(255),
    "holiday_list" VARCHAR(140),
    "ctc" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "salary_currency" VARCHAR(140),
    "salary_mode" VARCHAR(140) CHECK ("salary_mode" IS NULL OR "salary_mode" = '' OR "salary_mode" IN ('Bank', 'Cash', 'Cheque')),
    "bank_name" VARCHAR(255),
    "bank_ac_no" VARCHAR(255),
    "iban" VARCHAR(255),
    "marital_status" VARCHAR(140) CHECK ("marital_status" IS NULL OR "marital_status" = '' OR "marital_status" IN ('Single', 'Married', 'Divorced', 'Widowed')),
    "family_background" TEXT,
    "blood_group" VARCHAR(140) CHECK ("blood_group" IS NULL OR "blood_group" = '' OR "blood_group" IN ('A+', 'A-', 'B+', 'B-', 'AB+', 'AB-', 'O+', 'O-')),
    "health_details" TEXT,
    "passport_number" VARCHAR(255),
    "valid_upto" DATE,
    "date_of_issue" DATE,
    "place_of_issue" VARCHAR(255),
    "bio" TEXT,
    "scheduled_confirmation_date" DATE,
    "final_confirmation_date" DATE,
    "contract_end_date" DATE,
    "notice_number_of_days" BIGINT NOT NULL DEFAULT 0,
    "date_of_retirement" DATE,
    "resignation_letter_date" DATE,
    "relieving_date" DATE,
    "held_on" DATE,
    "new_workplace" VARCHAR(255),
    "leave_encashed" VARCHAR(140) CHECK ("leave_encashed" IS NULL OR "leave_encashed" = '' OR "leave_encashed" IN ('Yes', 'No')),
    "encashment_date" DATE,
    "reason_for_leaving" TEXT,
    "feedback" TEXT,
    "old_parent" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_employee_lft_rgt" ON "doc_employee" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_employee_reports_to" ON "doc_employee" ("reports_to");
CREATE INDEX IF NOT EXISTS "idx_employee_gender" ON "doc_employee" ("gender");
CREATE INDEX IF NOT EXISTS "idx_employee_salutation" ON "doc_employee" ("salutation");
CREATE INDEX IF NOT EXISTS "idx_employee_user_id" ON "doc_employee" ("user_id");
CREATE INDEX IF NOT EXISTS "idx_employee_company" ON "doc_employee" ("company");
CREATE INDEX IF NOT EXISTS "idx_employee_department" ON "doc_employee" ("department");
CREATE INDEX IF NOT EXISTS "idx_employee_designation" ON "doc_employee" ("designation");
CREATE INDEX IF NOT EXISTS "idx_employee_branch" ON "doc_employee" ("branch");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_employee_attendance_device_id" ON "doc_employee" ("attendance_device_id") WHERE "attendance_device_id" IS NOT NULL AND "attendance_device_id" <> '';
CREATE INDEX IF NOT EXISTS "idx_employee_holiday_list" ON "doc_employee" ("holiday_list");
CREATE INDEX IF NOT EXISTS "idx_employee_salary_currency" ON "doc_employee" ("salary_currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee', 'Employee', 'tree', 'doc_employee', 109)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Run (Log Eksekusi Alat AI (Flow Run))
CREATE TABLE IF NOT EXISTS "doc_flow_run" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "session" VARCHAR(140),
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('Manual', 'Trigger')),
    "trigger" VARCHAR(140),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Running', 'Paused', 'Completed', 'Denied', 'Failed')),
    "iterations" BIGINT NOT NULL DEFAULT 0,
    "daemon_run_id" VARCHAR(255),
    "on_complete" VARCHAR(255),
    "input" TEXT,
    "output" TEXT,
    "tool_calls" JSONB,
    "questions" JSONB,
    "approval_seq" BIGINT NOT NULL DEFAULT 0,
    "usage" JSONB,
    "error" TEXT,
    "feedback_rating" VARCHAR(140) CHECK ("feedback_rating" IS NULL OR "feedback_rating" = '' OR "feedback_rating" IN ('Up', 'Down')),
    "feedback_comment" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_flow_run_session" ON "doc_flow_run" ("session");
CREATE INDEX IF NOT EXISTS "idx_flow_run_trigger" ON "doc_flow_run" ("trigger");
CREATE INDEX IF NOT EXISTS "idx_flow_run_reference_doctype" ON "doc_flow_run" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_flow_run_reference_doctype_reference_name" ON "doc_flow_run" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_run', 'Flow Run', 'document', 'doc_flow_run', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Session (Sesi Percakapan AI)
CREATE TABLE IF NOT EXISTS "doc_flow_session" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "agent" VARCHAR(140),
    "model" VARCHAR(140),
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('Manual', 'Trigger')),
    "personal_trigger" BOOLEAN NOT NULL DEFAULT FALSE,
    "approval_mode" VARCHAR(140) CHECK ("approval_mode" IS NULL OR "approval_mode" = '' OR "approval_mode" IN ('Ask', 'Auto', 'Auto-approve')),
    "general_access" VARCHAR(140) CHECK ("general_access" IS NULL OR "general_access" = '' OR "general_access" IN ('Restricted', 'Everyone')),
    "last_synced_seq" BIGINT NOT NULL DEFAULT 0,
    "guest_token" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_flow_session_agent" ON "doc_flow_session" ("agent");
CREATE INDEX IF NOT EXISTS "idx_flow_session_model" ON "doc_flow_session" ("model");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_session', 'Flow Session', 'document', 'doc_flow_session', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Flow Settings (flow_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_settings', 'Flow Settings', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Tool (Katalog Alat AI (Flow Tool))
CREATE TABLE IF NOT EXISTS "doc_flow_tool" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "slug" VARCHAR(255),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Script', 'Imported', 'Server')),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "requires_confirmation" BOOLEAN NOT NULL DEFAULT FALSE,
    "background" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "summary" TEXT,
    "import_path" VARCHAR(255),
    "code" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_tool_slug" ON "doc_flow_tool" ("slug") WHERE "slug" IS NOT NULL AND "slug" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_tool', 'Flow Tool', 'document', 'doc_flow_tool', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: GL Entry (Catatan Buku Besar (GL))
CREATE TABLE IF NOT EXISTS "doc_gl_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "posting_date" DATE,
    "transaction_date" DATE,
    "fiscal_year" VARCHAR(140),
    "due_date" DATE,
    "account" VARCHAR(140),
    "account_currency" VARCHAR(140),
    "against" TEXT,
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "voucher_subtype" TEXT,
    "transaction_currency" VARCHAR(140),
    "against_voucher_type" VARCHAR(140),
    "against_voucher" VARCHAR(140),
    "voucher_detail_no" VARCHAR(255),
    "transaction_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reporting_currency_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit_in_transaction_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit_in_reporting_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_in_transaction_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_in_reporting_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "finance_book" VARCHAR(140),
    "company" VARCHAR(140),
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "is_advance" VARCHAR(140) CHECK ("is_advance" IS NULL OR "is_advance" = '' OR "is_advance" IN ('No', 'Yes')),
    "to_rename" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_cancelled" BOOLEAN NOT NULL DEFAULT FALSE,
    "remarks" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_gl_entry_fiscal_year" ON "doc_gl_entry" ("fiscal_year");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_account" ON "doc_gl_entry" ("account");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_account_currency" ON "doc_gl_entry" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_party_type" ON "doc_gl_entry" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_voucher_type" ON "doc_gl_entry" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_transaction_currency" ON "doc_gl_entry" ("transaction_currency");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_against_voucher_type" ON "doc_gl_entry" ("against_voucher_type");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_cost_center" ON "doc_gl_entry" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_project" ON "doc_gl_entry" ("project");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_finance_book" ON "doc_gl_entry" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_company" ON "doc_gl_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_party_type_party" ON "doc_gl_entry" ("party_type", "party");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_voucher_type_voucher_no" ON "doc_gl_entry" ("voucher_type", "voucher_no");
CREATE INDEX IF NOT EXISTS "idx_gl_entry_against_voucher_type_against_voucher" ON "doc_gl_entry" ("against_voucher_type", "against_voucher");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('gl_entry', 'GL Entry', 'document', 'doc_gl_entry', 47)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Indonesia Localisation Settings (indonesia_localisation_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('indonesia_localisation_settings', 'Indonesia Localisation Settings', 'single', NULL, 38)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item (Master Barang & Jasa)
CREATE TABLE IF NOT EXISTS "doc_item" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "item_code" VARCHAR(255),
    "item_name" VARCHAR(255),
    "item_group" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "image" TEXT,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_stock_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "auto_create_assets" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_grouped_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "asset_category" VARCHAR(140),
    "asset_naming_series" VARCHAR(140),
    "is_sales_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_variants" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_purchase_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_customer_provided_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "standard_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "opening_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "over_delivery_receipt_allowance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "over_billing_allowance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "restrict_to_companies" BOOLEAN NOT NULL DEFAULT FALSE,
    "brand" VARCHAR(140),
    "description" TEXT,
    "enable_deferred_expense" BOOLEAN NOT NULL DEFAULT FALSE,
    "no_of_months_exp" BIGINT NOT NULL DEFAULT 0,
    "enable_deferred_revenue" BOOLEAN NOT NULL DEFAULT FALSE,
    "no_of_months" BIGINT NOT NULL DEFAULT 0,
    "purchase_tax_withholding_category" VARCHAR(140),
    "sales_tax_withholding_category" VARCHAR(140),
    "valuation_method" VARCHAR(140) CHECK ("valuation_method" IS NULL OR "valuation_method" = '' OR "valuation_method" IN ('FIFO', 'Moving Average', 'LIFO')),
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "end_of_life" DATE,
    "default_material_request_type" VARCHAR(140) CHECK ("default_material_request_type" IS NULL OR "default_material_request_type" = '' OR "default_material_request_type" IN ('Purchase', 'Material Transfer', 'Material Issue', 'Manufacture', 'Customer Provided')),
    "warranty_period" VARCHAR(255),
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "allow_negative_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_batch_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "create_new_batch" BOOLEAN NOT NULL DEFAULT FALSE,
    "batch_number_series" VARCHAR(255),
    "has_expiry_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "shelf_life_in_days" BIGINT NOT NULL DEFAULT 0,
    "retain_sample" BOOLEAN NOT NULL DEFAULT FALSE,
    "sample_quantity" BIGINT NOT NULL DEFAULT 0,
    "has_serial_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_no_series" VARCHAR(255),
    "use_serial_no_wise_valuation" BOOLEAN NOT NULL DEFAULT FALSE,
    "variant_of" VARCHAR(140),
    "variant_based_on" VARCHAR(140) CHECK ("variant_based_on" IS NULL OR "variant_based_on" = '' OR "variant_based_on" IN ('Item Attribute', 'Manufacturer')),
    "purchase_uom" VARCHAR(140),
    "min_order_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "safety_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "lead_time_days" BIGINT NOT NULL DEFAULT 0,
    "last_purchase_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "country_of_origin" VARCHAR(140),
    "customs_tariff_number" VARCHAR(140),
    "sales_uom" VARCHAR(140),
    "grant_commission" BOOLEAN NOT NULL DEFAULT FALSE,
    "max_discount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "include_item_in_manufacturing" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_sub_contracted_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_bom" VARCHAR(140),
    "total_projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "default_manufacturer_part_no" VARCHAR(255),
    "default_item_manufacturer" VARCHAR(140),
    "customer_code" TEXT,
    "inspection_required_before_purchase" BOOLEAN NOT NULL DEFAULT FALSE,
    "inspection_required_before_delivery" BOOLEAN NOT NULL DEFAULT FALSE,
    "quality_inspection_template" VARCHAR(140),
    "barang_jasa_opt" VARCHAR(140) CHECK ("barang_jasa_opt" IS NULL OR "barang_jasa_opt" = '' OR "barang_jasa_opt" IN ('A', 'B')),
    "barang_jasa_ref" VARCHAR(140),
    "unit_ref" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_item_item_code" ON "doc_item" ("item_code") WHERE "item_code" IS NOT NULL AND "item_code" <> '';
CREATE INDEX IF NOT EXISTS "idx_item_item_group" ON "doc_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_item_stock_uom" ON "doc_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_item_asset_category" ON "doc_item" ("asset_category");
CREATE INDEX IF NOT EXISTS "idx_item_brand" ON "doc_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_item_purchase_tax_withholding_category" ON "doc_item" ("purchase_tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_item_sales_tax_withholding_category" ON "doc_item" ("sales_tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_item_weight_uom" ON "doc_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_item_variant_of" ON "doc_item" ("variant_of");
CREATE INDEX IF NOT EXISTS "idx_item_purchase_uom" ON "doc_item" ("purchase_uom");
CREATE INDEX IF NOT EXISTS "idx_item_country_of_origin" ON "doc_item" ("country_of_origin");
CREATE INDEX IF NOT EXISTS "idx_item_customs_tariff_number" ON "doc_item" ("customs_tariff_number");
CREATE INDEX IF NOT EXISTS "idx_item_sales_uom" ON "doc_item" ("sales_uom");
CREATE INDEX IF NOT EXISTS "idx_item_default_bom" ON "doc_item" ("default_bom");
CREATE INDEX IF NOT EXISTS "idx_item_default_item_manufacturer" ON "doc_item" ("default_item_manufacturer");
CREATE INDEX IF NOT EXISTS "idx_item_quality_inspection_template" ON "doc_item" ("quality_inspection_template");
CREATE INDEX IF NOT EXISTS "idx_item_barang_jasa_ref" ON "doc_item" ("barang_jasa_ref");
CREATE INDEX IF NOT EXISTS "idx_item_unit_ref" ON "doc_item" ("unit_ref");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item', 'Item', 'document', 'doc_item', 139)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Group (Kelompok Barang)
CREATE TABLE IF NOT EXISTS "doc_item_group" (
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
    "parent_item_group" VARCHAR(140),
    "item_group_name" VARCHAR(255),
    "image" TEXT,
    "old_parent" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_item_group_lft_rgt" ON "doc_item_group" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_item_group_parent_item_group" ON "doc_item_group" ("parent_item_group");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_item_group_item_group_name" ON "doc_item_group" ("item_group_name") WHERE "item_group_name" IS NOT NULL AND "item_group_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_item_group_old_parent" ON "doc_item_group" ("old_parent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_group', 'Item Group', 'tree', 'doc_item_group', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Job Card (Kartu Kerja (Job Card))
CREATE TABLE IF NOT EXISTS "doc_job_card" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "work_order" VARCHAR(140),
    "operation" VARCHAR(140),
    "for_quantity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "workstation" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "production_item" VARCHAR(140),
    "bom_no" VARCHAR(140),
    "company" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "posting_date" DATE,
    "finished_good" VARCHAR(140),
    "semi_fg_bom" VARCHAR(140),
    "workstation_type" VARCHAR(140),
    "source_warehouse" VARCHAR(140),
    "skip_material_transfer" BOOLEAN NOT NULL DEFAULT FALSE,
    "backflush_from_wip_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_semi_finished_goods" BOOLEAN NOT NULL DEFAULT FALSE,
    "wip_warehouse" VARCHAR(140),
    "target_warehouse" VARCHAR(140),
    "pending_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_completed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "manufactured_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "quality_inspection_template" VARCHAR(140),
    "quality_inspection" VARCHAR(140),
    "expected_start_date" TIMESTAMPTZ,
    "time_required" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expected_end_date" TIMESTAMPTZ,
    "actual_start_date" TIMESTAMPTZ,
    "total_time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_end_date" TIMESTAMPTZ,
    "for_job_card" VARCHAR(140),
    "is_corrective_job_card" BOOLEAN NOT NULL DEFAULT FALSE,
    "hour_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "for_operation" VARCHAR(140),
    "item_name" VARCHAR(255),
    "requested_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_paused" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "project" VARCHAR(140),
    "remarks" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Work In Progress', 'Partially Transferred', 'Material Transferred', 'On Hold', 'Submitted', 'To Manufacture', 'Cancelled', 'Completed')),
    "operation_row_id" BIGINT NOT NULL DEFAULT 0,
    "operation_id" VARCHAR(255),
    "sequence_id" BIGINT NOT NULL DEFAULT 0,
    "serial_no" TEXT,
    "serial_and_batch_bundle" VARCHAR(140),
    "barcode" VARCHAR(140),
    "batch_no" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_job_card_amended_from" ON "doc_job_card" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_job_card_work_order" ON "doc_job_card" ("work_order");
CREATE INDEX IF NOT EXISTS "idx_job_card_operation" ON "doc_job_card" ("operation");
CREATE INDEX IF NOT EXISTS "idx_job_card_workstation" ON "doc_job_card" ("workstation");
CREATE INDEX IF NOT EXISTS "idx_job_card_stock_uom" ON "doc_job_card" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_job_card_production_item" ON "doc_job_card" ("production_item");
CREATE INDEX IF NOT EXISTS "idx_job_card_bom_no" ON "doc_job_card" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_job_card_company" ON "doc_job_card" ("company");
CREATE INDEX IF NOT EXISTS "idx_job_card_finished_good" ON "doc_job_card" ("finished_good");
CREATE INDEX IF NOT EXISTS "idx_job_card_semi_fg_bom" ON "doc_job_card" ("semi_fg_bom");
CREATE INDEX IF NOT EXISTS "idx_job_card_workstation_type" ON "doc_job_card" ("workstation_type");
CREATE INDEX IF NOT EXISTS "idx_job_card_source_warehouse" ON "doc_job_card" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_job_card_wip_warehouse" ON "doc_job_card" ("wip_warehouse");
CREATE INDEX IF NOT EXISTS "idx_job_card_target_warehouse" ON "doc_job_card" ("target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_job_card_quality_inspection_template" ON "doc_job_card" ("quality_inspection_template");
CREATE INDEX IF NOT EXISTS "idx_job_card_quality_inspection" ON "doc_job_card" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_job_card_for_job_card" ON "doc_job_card" ("for_job_card");
CREATE INDEX IF NOT EXISTS "idx_job_card_for_operation" ON "doc_job_card" ("for_operation");
CREATE INDEX IF NOT EXISTS "idx_job_card_project" ON "doc_job_card" ("project");
CREATE INDEX IF NOT EXISTS "idx_job_card_serial_and_batch_bundle" ON "doc_job_card" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_job_card_batch_no" ON "doc_job_card" ("batch_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card', 'Job Card', 'submittable', 'doc_job_card', 90)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Journal Entry (Jurnal Umum)
CREATE TABLE IF NOT EXISTS "doc_journal_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "voucher_type" VARCHAR(140) CHECK ("voucher_type" IS NULL OR "voucher_type" = '' OR "voucher_type" IN ('Journal Entry', 'Inter Company Journal Entry', 'Bank Entry', 'Cash Entry', 'Credit Card Entry', 'Debit Note', 'Credit Note', 'Contra Entry', 'Excise Entry', 'Write Off Entry', 'Opening Entry', 'Depreciation Entry', 'Asset Disposal', 'Periodic Accounting Entry', 'Exchange Rate Revaluation', 'Exchange Gain Or Loss', 'Deferred Revenue', 'Deferred Expense')),
    "naming_series" VARCHAR(140),
    "posting_date" DATE,
    "multi_currency" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_tds" BOOLEAN NOT NULL DEFAULT FALSE,
    "tax_withholding_category" VARCHAR(140),
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "for_all_stock_asset_accounts" BOOLEAN NOT NULL DEFAULT FALSE,
    "stock_asset_account" VARCHAR(140),
    "periodic_entry_difference_account" VARCHAR(140),
    "total_debit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_credit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cheque_no" VARCHAR(255),
    "cheque_date" DATE,
    "clearance_date" DATE,
    "user_remark" TEXT,
    "auto_repeat" VARCHAR(140),
    "tax_withholding_group" VARCHAR(140),
    "ignore_tax_withholding_threshold" BOOLEAN NOT NULL DEFAULT FALSE,
    "override_tax_withholding_entries" BOOLEAN NOT NULL DEFAULT FALSE,
    "bill_no" VARCHAR(255),
    "bill_date" DATE,
    "due_date" DATE,
    "inter_company_journal_entry_reference" VARCHAR(140),
    "process_deferred_accounting" VARCHAR(140),
    "reversal_of" VARCHAR(140),
    "payment_order" VARCHAR(140),
    "stock_entry" VARCHAR(140),
    "pay_to_recd_from" VARCHAR(255),
    "letter_head" VARCHAR(140),
    "select_print_heading" VARCHAR(140),
    "total_amount_currency" VARCHAR(140),
    "total_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_amount_in_words" VARCHAR(255),
    "write_off_based_on" VARCHAR(140) CHECK ("write_off_based_on" IS NULL OR "write_off_based_on" = '' OR "write_off_based_on" IN ('Accounts Receivable', 'Accounts Payable')),
    "write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "finance_book" VARCHAR(140),
    "from_template" VARCHAR(140),
    "title" VARCHAR(255),
    "custom_remark" BOOLEAN NOT NULL DEFAULT FALSE,
    "remark" TEXT,
    "mode_of_payment" VARCHAR(140),
    "party_not_required" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_journal_entry_amended_from" ON "doc_journal_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_company" ON "doc_journal_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_tax_withholding_category" ON "doc_journal_entry" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_stock_asset_account" ON "doc_journal_entry" ("stock_asset_account");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_periodic_entry_difference_account" ON "doc_journal_entry" ("periodic_entry_difference_account");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_auto_repeat" ON "doc_journal_entry" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_tax_withholding_group" ON "doc_journal_entry" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_inter_company_journal_entry_reference" ON "doc_journal_entry" ("inter_company_journal_entry_reference");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_process_deferred_accounting" ON "doc_journal_entry" ("process_deferred_accounting");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_reversal_of" ON "doc_journal_entry" ("reversal_of");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_payment_order" ON "doc_journal_entry" ("payment_order");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_stock_entry" ON "doc_journal_entry" ("stock_entry");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_letter_head" ON "doc_journal_entry" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_select_print_heading" ON "doc_journal_entry" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_total_amount_currency" ON "doc_journal_entry" ("total_amount_currency");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_finance_book" ON "doc_journal_entry" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_from_template" ON "doc_journal_entry" ("from_template");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_mode_of_payment" ON "doc_journal_entry" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('journal_entry', 'Journal Entry', 'submittable', 'doc_journal_entry', 74)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Journal Entry Account (Baris Akun Jurnal Umum)
CREATE TABLE IF NOT EXISTS "doc_journal_entry_account" (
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
    "account" VARCHAR(140),
    "account_type" VARCHAR(255),
    "bank_account" VARCHAR(140),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "account_currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reference_type" VARCHAR(140) CHECK ("reference_type" IS NULL OR "reference_type" = '' OR "reference_type" IN ('Sales Invoice', 'Purchase Invoice', 'Journal Entry', 'Sales Order', 'Purchase Order', 'Expense Claim', 'Asset', 'Loan', 'Payroll Entry', 'Employee Advance', 'Exchange Rate Revaluation', 'Invoice Discounting', 'Fees', 'Full and Final Statement', 'Payment Entry', 'Bank Transaction')),
    "reference_name" VARCHAR(140),
    "reference_due_date" DATE,
    "reference_detail_no" VARCHAR(255),
    "advance_voucher_type" VARCHAR(140),
    "advance_voucher_no" VARCHAR(140),
    "is_tax_withholding_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_advance" VARCHAR(140) CHECK ("is_advance" IS NULL OR "is_advance" = '' OR "is_advance" IN ('No', 'Yes')),
    "user_remark" TEXT,
    "against_account" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_parent_lookup" ON "doc_journal_entry_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_account" ON "doc_journal_entry_account" ("account");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_bank_account" ON "doc_journal_entry_account" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_party_type" ON "doc_journal_entry_account" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_cost_center" ON "doc_journal_entry_account" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_project" ON "doc_journal_entry_account" ("project");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_account_currency" ON "doc_journal_entry_account" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_advance_voucher_type" ON "doc_journal_entry_account" ("advance_voucher_type");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_party_type_party" ON "doc_journal_entry_account" ("party_type", "party");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_reference_type_reference_name" ON "doc_journal_entry_account" ("reference_type", "reference_name");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_account_advance_voucher_type_advance_dfce7871" ON "doc_journal_entry_account" ("advance_voucher_type", "advance_voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('journal_entry_account', 'Journal Entry Account', 'child_table', 'doc_journal_entry_account', 32)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Material Request (Permintaan Material)
CREATE TABLE IF NOT EXISTS "doc_material_request" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "title" VARCHAR(255),
    "material_request_type" VARCHAR(140) CHECK ("material_request_type" IS NULL OR "material_request_type" = '' OR "material_request_type" IN ('Purchase', 'Material Transfer', 'Material Issue', 'Manufacture', 'Subcontracting', 'Customer Provided')),
    "customer" VARCHAR(140),
    "company" VARCHAR(140),
    "auto_created_via_reorder" BOOLEAN NOT NULL DEFAULT FALSE,
    "transaction_date" DATE,
    "schedule_date" DATE,
    "buying_price_list" VARCHAR(140),
    "scan_barcode" VARCHAR(255),
    "set_from_warehouse" VARCHAR(140),
    "set_warehouse" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Stopped', 'Cancelled', 'Pending', 'Partially Ordered', 'Partially Received', 'Ordered', 'Issued', 'Transferred', 'Received')),
    "per_ordered" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "transfer_status" VARCHAR(140) CHECK ("transfer_status" IS NULL OR "transfer_status" = '' OR "transfer_status" IN ('Not Started', 'In Transit', 'Completed')),
    "per_received" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "letter_head" VARCHAR(140),
    "select_print_heading" VARCHAR(140),
    "job_card" VARCHAR(140),
    "work_order" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_material_request_amended_from" ON "doc_material_request" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_material_request_customer" ON "doc_material_request" ("customer");
CREATE INDEX IF NOT EXISTS "idx_material_request_company" ON "doc_material_request" ("company");
CREATE INDEX IF NOT EXISTS "idx_material_request_buying_price_list" ON "doc_material_request" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_material_request_set_from_warehouse" ON "doc_material_request" ("set_from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_material_request_set_warehouse" ON "doc_material_request" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_material_request_tc_name" ON "doc_material_request" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_material_request_letter_head" ON "doc_material_request" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_material_request_select_print_heading" ON "doc_material_request" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_material_request_job_card" ON "doc_material_request" ("job_card");
CREATE INDEX IF NOT EXISTS "idx_material_request_work_order" ON "doc_material_request" ("work_order");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('material_request', 'Material Request', 'submittable', 'doc_material_request', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Operation (Tahap Operasi Produksi)
CREATE TABLE IF NOT EXISTS "doc_operation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workstation" VARCHAR(140),
    "is_corrective_operation" BOOLEAN NOT NULL DEFAULT FALSE,
    "create_job_card_based_on_batch_size" BOOLEAN NOT NULL DEFAULT FALSE,
    "quality_inspection_template" VARCHAR(140),
    "batch_size" BIGINT NOT NULL DEFAULT 0,
    "total_operation_time" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_operation_workstation" ON "doc_operation" ("workstation");
CREATE INDEX IF NOT EXISTS "idx_operation_quality_inspection_template" ON "doc_operation" ("quality_inspection_template");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('operation', 'Operation', 'document', 'doc_operation', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Entry (Bukti Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_payment_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "payment_type" VARCHAR(140) CHECK ("payment_type" IS NULL OR "payment_type" = '' OR "payment_type" IN ('Receive', 'Pay', 'Internal Transfer')),
    "payment_order_status" VARCHAR(140) CHECK ("payment_order_status" IS NULL OR "payment_order_status" = '' OR "payment_order_status" IN ('Initiated', 'Payment Ordered')),
    "posting_date" DATE,
    "company" VARCHAR(140),
    "mode_of_payment" VARCHAR(140),
    "bank_account" VARCHAR(140),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "party_name" VARCHAR(255),
    "book_advance_payments_in_separate_party_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "reconcile_on_advance_payment_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_tds" BOOLEAN NOT NULL DEFAULT FALSE,
    "tax_withholding_category" VARCHAR(140),
    "party_bank_account" VARCHAR(140),
    "contact_person" VARCHAR(140),
    "contact_email" VARCHAR(255),
    "paid_from" VARCHAR(140),
    "paid_from_account_type" VARCHAR(255),
    "paid_from_account_currency" VARCHAR(140),
    "reference_no" VARCHAR(255),
    "paid_to" VARCHAR(140),
    "paid_to_account_type" VARCHAR(255),
    "paid_to_account_currency" VARCHAR(140),
    "reference_date" DATE,
    "clearance_date" DATE,
    "paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "paid_amount_after_tax" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "source_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_paid_amount_after_tax" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_amount_after_tax" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "target_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_received_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_received_amount_after_tax" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "payment_term_discounts_calculated" BOOLEAN NOT NULL DEFAULT FALSE,
    "total_allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "unallocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "purchase_taxes_and_charges_template" VARCHAR(140),
    "sales_taxes_and_charges_template" VARCHAR(140),
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_withholding_group" VARCHAR(140),
    "ignore_tax_withholding_threshold" BOOLEAN NOT NULL DEFAULT FALSE,
    "override_tax_withholding_entries" BOOLEAN NOT NULL DEFAULT FALSE,
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Cancelled')),
    "custom_remarks" BOOLEAN NOT NULL DEFAULT FALSE,
    "remarks" TEXT,
    "base_in_words" TEXT,
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "title" VARCHAR(255),
    "letter_head" VARCHAR(140),
    "print_heading" VARCHAR(140),
    "bank" VARCHAR(255),
    "bank_account_no" VARCHAR(255),
    "payment_order" VARCHAR(140),
    "in_words" TEXT,
    "auto_repeat" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_payment_entry_amended_from" ON "doc_payment_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_company" ON "doc_payment_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_mode_of_payment" ON "doc_payment_entry" ("mode_of_payment");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_bank_account" ON "doc_payment_entry" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_party_type" ON "doc_payment_entry" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_tax_withholding_category" ON "doc_payment_entry" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_party_bank_account" ON "doc_payment_entry" ("party_bank_account");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_contact_person" ON "doc_payment_entry" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_paid_from" ON "doc_payment_entry" ("paid_from");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_paid_from_account_currency" ON "doc_payment_entry" ("paid_from_account_currency");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_paid_to" ON "doc_payment_entry" ("paid_to");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_paid_to_account_currency" ON "doc_payment_entry" ("paid_to_account_currency");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_purchase_taxes_and_charges_template" ON "doc_payment_entry" ("purchase_taxes_and_charges_template");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_sales_taxes_and_charges_template" ON "doc_payment_entry" ("sales_taxes_and_charges_template");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_tax_withholding_group" ON "doc_payment_entry" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_project" ON "doc_payment_entry" ("project");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_cost_center" ON "doc_payment_entry" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_letter_head" ON "doc_payment_entry" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_print_heading" ON "doc_payment_entry" ("print_heading");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_payment_order" ON "doc_payment_entry" ("payment_order");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_auto_repeat" ON "doc_payment_entry" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_party_type_party" ON "doc_payment_entry" ("party_type", "party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_entry', 'Payment Entry', 'submittable', 'doc_payment_entry', 92)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Ledger Entry (Catatan Buku Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_payment_ledger_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "posting_date" DATE,
    "company" VARCHAR(140),
    "account_type" VARCHAR(140) CHECK ("account_type" IS NULL OR "account_type" = '' OR "account_type" IN ('Receivable', 'Payable')),
    "account" VARCHAR(140),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "due_date" DATE,
    "voucher_detail_no" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "finance_book" VARCHAR(140),
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "against_voucher_type" VARCHAR(140),
    "against_voucher_no" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_currency" VARCHAR(140),
    "amount_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delinked" BOOLEAN NOT NULL DEFAULT FALSE,
    "remarks" TEXT,
    "project" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_company" ON "doc_payment_ledger_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_account" ON "doc_payment_ledger_entry" ("account");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_party_type" ON "doc_payment_ledger_entry" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_cost_center" ON "doc_payment_ledger_entry" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_finance_book" ON "doc_payment_ledger_entry" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_voucher_type" ON "doc_payment_ledger_entry" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_against_voucher_type" ON "doc_payment_ledger_entry" ("against_voucher_type");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_account_currency" ON "doc_payment_ledger_entry" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_project" ON "doc_payment_ledger_entry" ("project");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_party_type_party" ON "doc_payment_ledger_entry" ("party_type", "party");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_voucher_type_voucher_no" ON "doc_payment_ledger_entry" ("voucher_type", "voucher_no");
CREATE INDEX IF NOT EXISTS "idx_payment_ledger_entry_against_voucher_type_against__4a5a7d5c" ON "doc_payment_ledger_entry" ("against_voucher_type", "against_voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_ledger_entry', 'Payment Ledger Entry', 'document', 'doc_payment_ledger_entry', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan (Rencana Produksi)
CREATE TABLE IF NOT EXISTS "doc_production_plan" (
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
    "get_items_from" VARCHAR(140) CHECK ("get_items_from" IS NULL OR "get_items_from" = '' OR "get_items_from" IN ('Sales Order', 'Material Request')),
    "posting_date" DATE,
    "reserve_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "consider_process_loss" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_code" VARCHAR(140),
    "customer" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "project" VARCHAR(140),
    "sales_order_status" VARCHAR(140) CHECK ("sales_order_status" IS NULL OR "sales_order_status" = '' OR "sales_order_status" IN ('To Deliver and Bill', 'To Bill', 'To Deliver')),
    "from_date" DATE,
    "to_date" DATE,
    "from_delivery_date" DATE,
    "to_delivery_date" DATE,
    "combine_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "sub_assembly_warehouse" VARCHAR(140),
    "skip_available_sub_assembly_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "combine_sub_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_non_stock_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_subcontracted_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "consider_minimum_order_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_safety_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_existing_ordered_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "raw_material_group_warehouse" VARCHAR(140),
    "for_warehouse" VARCHAR(140),
    "total_planned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Not Started', 'In Process', 'Completed', 'Closed', 'Cancelled', 'Material Requested')),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_amended_from" ON "doc_production_plan" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_production_plan_company" ON "doc_production_plan" ("company");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_code" ON "doc_production_plan" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_production_plan_customer" ON "doc_production_plan" ("customer");
CREATE INDEX IF NOT EXISTS "idx_production_plan_warehouse" ON "doc_production_plan" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_production_plan_project" ON "doc_production_plan" ("project");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_warehouse" ON "doc_production_plan" ("sub_assembly_warehouse");
CREATE INDEX IF NOT EXISTS "idx_production_plan_raw_material_group_warehouse" ON "doc_production_plan" ("raw_material_group_warehouse");
CREATE INDEX IF NOT EXISTS "idx_production_plan_for_warehouse" ON "doc_production_plan" ("for_warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan', 'Production Plan', 'submittable', 'doc_production_plan', 60)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Invoice (Faktur Pembelian)
CREATE TABLE IF NOT EXISTS "doc_purchase_invoice" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "supplier" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "tax_id" VARCHAR(255),
    "company" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "due_date" DATE,
    "is_paid" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140),
    "update_outstanding_for_self" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_billed_amount_in_purchase_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_billed_amount_in_purchase_receipt" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_tds" BOOLEAN NOT NULL DEFAULT FALSE,
    "bill_no" VARCHAR(255),
    "bill_date" DATE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "use_transaction_date_exchange_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "update_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_warehouse" VARCHAR(140),
    "set_from_warehouse" VARCHAR(140),
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "rejected_warehouse" VARCHAR(140),
    "supplier_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "claimed_landed_cost_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_category" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "base_taxes_and_charges_added" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_taxes_and_charges_deducted" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges_added" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges_deducted" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "use_company_roundoff_cost_center" BOOLEAN NOT NULL DEFAULT FALSE,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_advance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_withholding_group" VARCHAR(140),
    "ignore_tax_withholding_threshold" BOOLEAN NOT NULL DEFAULT FALSE,
    "override_tax_withholding_entries" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "other_charges_calculation" TEXT,
    "mode_of_payment" VARCHAR(140),
    "base_paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "clearance_date" DATE,
    "cash_bank_account" VARCHAR(140),
    "paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allocate_advances_automatically" BOOLEAN NOT NULL DEFAULT FALSE,
    "only_include_allocated_payments" BOOLEAN NOT NULL DEFAULT FALSE,
    "write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "write_off_account" VARCHAR(140),
    "write_off_cost_center" VARCHAR(140),
    "supplier_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" TEXT,
    "dispatch_address" VARCHAR(140),
    "dispatch_address_display" TEXT,
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "payment_terms_template" VARCHAR(140),
    "ignore_default_payment_terms_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Return', 'Debit Note Issued', 'Submitted', 'Paid', 'Partly Paid', 'Unpaid', 'Overdue', 'Cancelled', 'Internal Transfer')),
    "per_received" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "credit_to" VARCHAR(140),
    "party_account_currency" VARCHAR(140),
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "against_expense_account" TEXT,
    "unrealized_profit_loss_account" VARCHAR(140),
    "subscription" VARCHAR(140),
    "from_date" DATE,
    "to_date" DATE,
    "auto_repeat" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(255),
    "on_hold" BOOLEAN NOT NULL DEFAULT FALSE,
    "release_date" DATE,
    "hold_comment" TEXT,
    "is_internal_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "title" VARCHAR(255),
    "represents_company" VARCHAR(140),
    "supplier_group" VARCHAR(140),
    "sender" VARCHAR(255),
    "inter_company_invoice_reference" VARCHAR(140),
    "is_old_subcontracting_flow" BOOLEAN NOT NULL DEFAULT FALSE,
    "remarks" TEXT,
    "invoice_received_date" DATE,
    "kode_objek_pajak" VARCHAR(255),
    "no_bukti_potong" VARCHAR(255),
    "nomor_faktur_pajak" VARCHAR(255),
    "tanggal_faktur_pajak" DATE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_amended_from" ON "doc_purchase_invoice" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_supplier" ON "doc_purchase_invoice" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_company" ON "doc_purchase_invoice" ("company");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_return_against" ON "doc_purchase_invoice" ("return_against");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_cost_center" ON "doc_purchase_invoice" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_project" ON "doc_purchase_invoice" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_currency" ON "doc_purchase_invoice" ("currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_buying_price_list" ON "doc_purchase_invoice" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_price_list_currency" ON "doc_purchase_invoice" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_set_warehouse" ON "doc_purchase_invoice" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_set_from_warehouse" ON "doc_purchase_invoice" ("set_from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_rejected_warehouse" ON "doc_purchase_invoice" ("rejected_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_supplier_warehouse" ON "doc_purchase_invoice" ("supplier_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_tax_category" ON "doc_purchase_invoice" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_taxes_and_charges" ON "doc_purchase_invoice" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_shipping_rule" ON "doc_purchase_invoice" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_incoterm" ON "doc_purchase_invoice" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_tax_withholding_group" ON "doc_purchase_invoice" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_mode_of_payment" ON "doc_purchase_invoice" ("mode_of_payment");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_cash_bank_account" ON "doc_purchase_invoice" ("cash_bank_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_write_off_account" ON "doc_purchase_invoice" ("write_off_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_write_off_cost_center" ON "doc_purchase_invoice" ("write_off_cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_supplier_address" ON "doc_purchase_invoice" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_contact_person" ON "doc_purchase_invoice" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_dispatch_address" ON "doc_purchase_invoice" ("dispatch_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_shipping_address" ON "doc_purchase_invoice" ("shipping_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_billing_address" ON "doc_purchase_invoice" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_payment_terms_template" ON "doc_purchase_invoice" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_tc_name" ON "doc_purchase_invoice" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_credit_to" ON "doc_purchase_invoice" ("credit_to");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_party_account_currency" ON "doc_purchase_invoice" ("party_account_currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_unrealized_profit_loss_account" ON "doc_purchase_invoice" ("unrealized_profit_loss_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_subscription" ON "doc_purchase_invoice" ("subscription");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_auto_repeat" ON "doc_purchase_invoice" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_letter_head" ON "doc_purchase_invoice" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_select_print_heading" ON "doc_purchase_invoice" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_represents_company" ON "doc_purchase_invoice" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_supplier_group" ON "doc_purchase_invoice" ("supplier_group");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_inter_company_invoice_reference" ON "doc_purchase_invoice" ("inter_company_invoice_reference");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_invoice', 'Purchase Invoice', 'submittable', 'doc_purchase_invoice', 205)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Invoice Item (Baris Barang Faktur Pembelian)
CREATE TABLE IF NOT EXISTS "doc_purchase_invoice_item" (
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
    "product_bundle" VARCHAR(140),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "brand" VARCHAR(140),
    "item_group" VARCHAR(140),
    "image" TEXT,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rejected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_type" VARCHAR(140) CHECK ("margin_type" IS NULL OR "margin_type" = '' OR "margin_type" IN ('Percentage', 'Amount')),
    "margin_rate_or_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distributed_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "mapped_additional_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "tax_withholding_category" VARCHAR(140),
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "stock_uom_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_tds" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "landed_cost_voucher_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_supp_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "from_warehouse" VARCHAR(140),
    "quality_inspection" VARCHAR(140),
    "rejected_warehouse" VARCHAR(140),
    "rejected_serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "rejected_serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "expense_account" VARCHAR(140),
    "wip_composite_asset" VARCHAR(140),
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "asset_location" VARCHAR(140),
    "asset_category" VARCHAR(140),
    "deferred_expense_account" VARCHAR(140),
    "service_stop_date" DATE,
    "enable_deferred_expense" BOOLEAN NOT NULL DEFAULT FALSE,
    "service_start_date" DATE,
    "service_end_date" DATE,
    "item_tax_rate" TEXT,
    "bom" VARCHAR(140),
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_invoice_item" VARCHAR(255),
    "purchase_order" VARCHAR(140),
    "po_detail" VARCHAR(255),
    "purchase_receipt" VARCHAR(140),
    "pr_detail" VARCHAR(255),
    "sales_invoice_item" VARCHAR(255),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_parent_lookup" ON "doc_purchase_invoice_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_item_code" ON "doc_purchase_invoice_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_product_bundle" ON "doc_purchase_invoice_item" ("product_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_brand" ON "doc_purchase_invoice_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_item_group" ON "doc_purchase_invoice_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_uom" ON "doc_purchase_invoice_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_stock_uom" ON "doc_purchase_invoice_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_item_tax_template" ON "doc_purchase_invoice_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_tax_withholding_category" ON "doc_purchase_invoice_item" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_warehouse" ON "doc_purchase_invoice_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_serial_and_batch_bundle" ON "doc_purchase_invoice_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_from_warehouse" ON "doc_purchase_invoice_item" ("from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_quality_inspection" ON "doc_purchase_invoice_item" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_rejected_warehouse" ON "doc_purchase_invoice_item" ("rejected_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_rejected_serial_and_batch_bundle" ON "doc_purchase_invoice_item" ("rejected_serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_batch_no" ON "doc_purchase_invoice_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_manufacturer" ON "doc_purchase_invoice_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_expense_account" ON "doc_purchase_invoice_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_wip_composite_asset" ON "doc_purchase_invoice_item" ("wip_composite_asset");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_asset_location" ON "doc_purchase_invoice_item" ("asset_location");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_asset_category" ON "doc_purchase_invoice_item" ("asset_category");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_deferred_expense_account" ON "doc_purchase_invoice_item" ("deferred_expense_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_bom" ON "doc_purchase_invoice_item" ("bom");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_purchase_order" ON "doc_purchase_invoice_item" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_purchase_receipt" ON "doc_purchase_invoice_item" ("purchase_receipt");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_material_request" ON "doc_purchase_invoice_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_weight_uom" ON "doc_purchase_invoice_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_project" ON "doc_purchase_invoice_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_item_cost_center" ON "doc_purchase_invoice_item" ("cost_center");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_invoice_item', 'Purchase Invoice Item', 'child_table', 'doc_purchase_invoice_item', 116)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Order (Pesanan Pembelian (PO))
CREATE TABLE IF NOT EXISTS "doc_purchase_order" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "supplier" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "order_confirmation_no" VARCHAR(255),
    "order_confirmation_date" DATE,
    "transaction_date" DATE,
    "transaction_time" TIME,
    "schedule_date" DATE,
    "company" VARCHAR(140),
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_unit_price_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "supplier_warehouse" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "set_from_warehouse" VARCHAR(140),
    "set_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "set_reserve_warehouse" VARCHAR(140),
    "tax_category" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "base_taxes_and_charges_added" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_taxes_and_charges_deducted" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges_added" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges_deducted" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "advance_paid" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "other_charges_calculation" TEXT,
    "supplier_address" VARCHAR(140),
    "address_display" TEXT,
    "supplier_group" VARCHAR(140),
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" TEXT,
    "dispatch_address" VARCHAR(140),
    "dispatch_address_display" TEXT,
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "customer_contact_person" VARCHAR(140),
    "customer_contact_display" TEXT,
    "customer_contact_mobile" TEXT,
    "customer_contact_email" TEXT,
    "payment_terms_template" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'On Hold', 'To Pay', 'To Receive and Bill', 'To Bill', 'To Receive', 'Completed', 'Cancelled', 'Closed', 'Delivered')),
    "advance_payment_status" VARCHAR(140) CHECK ("advance_payment_status" IS NULL OR "advance_payment_status" = '' OR "advance_payment_status" IN ('Not Initiated', 'Initiated', 'Partially Paid', 'Fully Paid')),
    "per_billed" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_received" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(255),
    "from_date" DATE,
    "to_date" DATE,
    "auto_repeat" VARCHAR(140),
    "title" VARCHAR(255),
    "party_account_currency" VARCHAR(140),
    "represents_company" VARCHAR(140),
    "ref_sq" VARCHAR(140),
    "mps" VARCHAR(140),
    "is_internal_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "inter_company_order_reference" VARCHAR(140),
    "is_old_subcontracting_flow" BOOLEAN NOT NULL DEFAULT FALSE,
    "remarks" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_purchase_order_amended_from" ON "doc_purchase_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_supplier" ON "doc_purchase_order" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_company" ON "doc_purchase_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_supplier_warehouse" ON "doc_purchase_order" ("supplier_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_cost_center" ON "doc_purchase_order" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_project" ON "doc_purchase_order" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_currency" ON "doc_purchase_order" ("currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_buying_price_list" ON "doc_purchase_order" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_price_list_currency" ON "doc_purchase_order" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_set_from_warehouse" ON "doc_purchase_order" ("set_from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_set_warehouse" ON "doc_purchase_order" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_set_reserve_warehouse" ON "doc_purchase_order" ("set_reserve_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_tax_category" ON "doc_purchase_order" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_taxes_and_charges" ON "doc_purchase_order" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_shipping_rule" ON "doc_purchase_order" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_incoterm" ON "doc_purchase_order" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_supplier_address" ON "doc_purchase_order" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_supplier_group" ON "doc_purchase_order" ("supplier_group");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_contact_person" ON "doc_purchase_order" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_dispatch_address" ON "doc_purchase_order" ("dispatch_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_shipping_address" ON "doc_purchase_order" ("shipping_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_billing_address" ON "doc_purchase_order" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_customer" ON "doc_purchase_order" ("customer");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_customer_contact_person" ON "doc_purchase_order" ("customer_contact_person");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_payment_terms_template" ON "doc_purchase_order" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_tc_name" ON "doc_purchase_order" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_letter_head" ON "doc_purchase_order" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_select_print_heading" ON "doc_purchase_order" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_auto_repeat" ON "doc_purchase_order" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_party_account_currency" ON "doc_purchase_order" ("party_account_currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_represents_company" ON "doc_purchase_order" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_ref_sq" ON "doc_purchase_order" ("ref_sq");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_mps" ON "doc_purchase_order" ("mps");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_inter_company_order_reference" ON "doc_purchase_order" ("inter_company_order_reference");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_order', 'Purchase Order', 'submittable', 'doc_purchase_order', 158)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Receipt (Penerimaan Barang)
CREATE TABLE IF NOT EXISTS "doc_purchase_receipt" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "supplier" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "supplier_delivery_note" VARCHAR(255),
    "subcontracting_receipt" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "apply_putaway_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "use_transaction_date_exchange_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "set_warehouse" VARCHAR(140),
    "set_from_warehouse" VARCHAR(140),
    "rejected_warehouse" VARCHAR(140),
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "supplier_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_category" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "base_taxes_and_charges_added" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_taxes_and_charges_deducted" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges_added" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges_deducted" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "other_charges_calculation" TEXT,
    "supplier_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" TEXT,
    "dispatch_address" VARCHAR(140),
    "dispatch_address_display" TEXT,
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Partly Billed', 'To Bill', 'Completed', 'Return', 'Return Issued', 'Cancelled', 'Closed')),
    "per_billed" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_returned" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "auto_repeat" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(255),
    "transporter_name" VARCHAR(255),
    "lr_no" VARCHAR(255),
    "lr_date" DATE,
    "instructions" TEXT,
    "is_internal_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "represents_company" VARCHAR(140),
    "title" VARCHAR(255),
    "inter_company_reference" VARCHAR(140),
    "remarks" TEXT,
    "range" VARCHAR(255),
    "is_old_subcontracting_flow" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_amended_from" ON "doc_purchase_receipt" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_supplier" ON "doc_purchase_receipt" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_subcontracting_receipt" ON "doc_purchase_receipt" ("subcontracting_receipt");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_company" ON "doc_purchase_receipt" ("company");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_return_against" ON "doc_purchase_receipt" ("return_against");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_cost_center" ON "doc_purchase_receipt" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_project" ON "doc_purchase_receipt" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_currency" ON "doc_purchase_receipt" ("currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_buying_price_list" ON "doc_purchase_receipt" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_price_list_currency" ON "doc_purchase_receipt" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_set_warehouse" ON "doc_purchase_receipt" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_set_from_warehouse" ON "doc_purchase_receipt" ("set_from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_rejected_warehouse" ON "doc_purchase_receipt" ("rejected_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_supplier_warehouse" ON "doc_purchase_receipt" ("supplier_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_tax_category" ON "doc_purchase_receipt" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_taxes_and_charges" ON "doc_purchase_receipt" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_shipping_rule" ON "doc_purchase_receipt" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_incoterm" ON "doc_purchase_receipt" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_supplier_address" ON "doc_purchase_receipt" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_contact_person" ON "doc_purchase_receipt" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_dispatch_address" ON "doc_purchase_receipt" ("dispatch_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_shipping_address" ON "doc_purchase_receipt" ("shipping_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_billing_address" ON "doc_purchase_receipt" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_tc_name" ON "doc_purchase_receipt" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_auto_repeat" ON "doc_purchase_receipt" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_letter_head" ON "doc_purchase_receipt" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_select_print_heading" ON "doc_purchase_receipt" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_represents_company" ON "doc_purchase_receipt" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_inter_company_reference" ON "doc_purchase_receipt" ("inter_company_reference");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_receipt', 'Purchase Receipt', 'submittable', 'doc_purchase_receipt', 149)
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

-- DocType: Sales Invoice (Faktur Penjualan)
CREATE TABLE IF NOT EXISTS "doc_sales_invoice" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "company_tax_id" VARCHAR(255),
    "naming_series" VARCHAR(140),
    "customer" VARCHAR(140),
    "customer_name" TEXT,
    "tax_id" VARCHAR(255),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "due_date" DATE,
    "is_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "pos_profile" VARCHAR(140),
    "is_consolidated" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140),
    "update_outstanding_for_self" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_billed_amount_in_sales_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_billed_amount_in_delivery_note" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_debit_note" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_tds" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_created_using_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "pos_closing_entry" VARCHAR(140),
    "has_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "selling_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "update_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_warehouse" VARCHAR(140),
    "set_target_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_category" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "use_company_roundoff_cost_center" BOOLEAN NOT NULL DEFAULT FALSE,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" TEXT,
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" TEXT,
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_advance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_withholding_group" VARCHAR(140),
    "ignore_tax_withholding_threshold" BOOLEAN NOT NULL DEFAULT FALSE,
    "override_tax_withholding_entries" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "coupon_code" VARCHAR(140),
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_cash_or_non_trade_discount" BOOLEAN NOT NULL DEFAULT FALSE,
    "additional_discount_account" VARCHAR(140),
    "other_charges_calculation" TEXT,
    "total_billing_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_billing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cash_bank_account" VARCHAR(140),
    "base_paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_change_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "change_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_for_change_amount" VARCHAR(140),
    "allocate_advances_automatically" BOOLEAN NOT NULL DEFAULT FALSE,
    "only_include_allocated_payments" BOOLEAN NOT NULL DEFAULT FALSE,
    "write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "write_off_outstanding_amount_automatically" BOOLEAN NOT NULL DEFAULT FALSE,
    "write_off_account" VARCHAR(140),
    "write_off_cost_center" VARCHAR(140),
    "redeem_loyalty_points" BOOLEAN NOT NULL DEFAULT FALSE,
    "loyalty_points" BIGINT NOT NULL DEFAULT 0,
    "loyalty_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "loyalty_program" VARCHAR(140),
    "dont_create_loyalty_points" BOOLEAN NOT NULL DEFAULT FALSE,
    "loyalty_redemption_account" VARCHAR(140),
    "loyalty_redemption_cost_center" VARCHAR(140),
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "territory" VARCHAR(140),
    "shipping_address_name" VARCHAR(140),
    "shipping_address" TEXT,
    "dispatch_address_name" VARCHAR(140),
    "dispatch_address" TEXT,
    "company_address" VARCHAR(140),
    "company_address_display" TEXT,
    "company_contact_person" VARCHAR(140),
    "ignore_default_payment_terms_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "payment_terms_template" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "po_no" VARCHAR(255),
    "po_date" DATE,
    "debit_to" VARCHAR(140),
    "party_account_currency" VARCHAR(140),
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "unrealized_profit_loss_account" VARCHAR(140),
    "against_income_account" TEXT,
    "sales_partner" VARCHAR(140),
    "amount_eligible_for_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "commission_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(140),
    "subscription" VARCHAR(140),
    "from_date" DATE,
    "to_date" DATE,
    "auto_repeat" VARCHAR(140),
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_content" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Return', 'Credit Note Issued', 'Submitted', 'Paid', 'Partly Paid', 'Unpaid', 'Unpaid and Discounted', 'Partly Paid and Discounted', 'Overdue and Discounted', 'Overdue', 'Cancelled', 'Internal Transfer')),
    "remarks" TEXT,
    "customer_group" VARCHAR(140),
    "title" VARCHAR(255),
    "is_internal_customer" BOOLEAN NOT NULL DEFAULT FALSE,
    "represents_company" VARCHAR(140),
    "inter_company_invoice_reference" VARCHAR(140),
    "is_discounted" BOOLEAN NOT NULL DEFAULT FALSE,
    "coretax_status" VARCHAR(140) CHECK ("coretax_status" IS NULL OR "coretax_status" = '' OR "coretax_status" IN ('APPROVED', 'AMENDED', 'REJECTED')),
    "coretax_xml_exporter" VARCHAR(255),
    "customer_pkp" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_xml_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "nomor_faktur_pajak" VARCHAR(255),
    "custom_si_had_tin_before" BOOLEAN NOT NULL DEFAULT FALSE,
    "tanggal_faktur_pajak" DATE,
    "tax_additional_info" VARCHAR(140),
    "tax_custom_document" VARCHAR(255),
    "tax_custom_document_period" DATE,
    "tax_facility_stamp" VARCHAR(140),
    "tax_invoice_number" VARCHAR(255),
    "tax_invoice_type" VARCHAR(140) CHECK ("tax_invoice_type" IS NULL OR "tax_invoice_type" = '' OR "tax_invoice_type" IN ('Normal')),
    "total_luxury_goods_tax" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_other_tax_base" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transaction_code" VARCHAR(140),
    "linking_sales_invoice_to_tax_invoice_number" BOOLEAN NOT NULL DEFAULT FALSE,
    "tax_additional_description" VARCHAR(255),
    "tax_additional_reference" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_amended_from" ON "doc_sales_invoice" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_company" ON "doc_sales_invoice" ("company");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_customer" ON "doc_sales_invoice" ("customer");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_pos_profile" ON "doc_sales_invoice" ("pos_profile");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_return_against" ON "doc_sales_invoice" ("return_against");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_pos_closing_entry" ON "doc_sales_invoice" ("pos_closing_entry");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_cost_center" ON "doc_sales_invoice" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_project" ON "doc_sales_invoice" ("project");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_currency" ON "doc_sales_invoice" ("currency");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_selling_price_list" ON "doc_sales_invoice" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_price_list_currency" ON "doc_sales_invoice" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_set_warehouse" ON "doc_sales_invoice" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_set_target_warehouse" ON "doc_sales_invoice" ("set_target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_tax_category" ON "doc_sales_invoice" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_taxes_and_charges" ON "doc_sales_invoice" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_shipping_rule" ON "doc_sales_invoice" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_incoterm" ON "doc_sales_invoice" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_tax_withholding_group" ON "doc_sales_invoice" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_coupon_code" ON "doc_sales_invoice" ("coupon_code");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_additional_discount_account" ON "doc_sales_invoice" ("additional_discount_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_cash_bank_account" ON "doc_sales_invoice" ("cash_bank_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_account_for_change_amount" ON "doc_sales_invoice" ("account_for_change_amount");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_write_off_account" ON "doc_sales_invoice" ("write_off_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_write_off_cost_center" ON "doc_sales_invoice" ("write_off_cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_loyalty_program" ON "doc_sales_invoice" ("loyalty_program");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_loyalty_redemption_account" ON "doc_sales_invoice" ("loyalty_redemption_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_loyalty_redemption_cost_center" ON "doc_sales_invoice" ("loyalty_redemption_cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_customer_address" ON "doc_sales_invoice" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_contact_person" ON "doc_sales_invoice" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_territory" ON "doc_sales_invoice" ("territory");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_shipping_address_name" ON "doc_sales_invoice" ("shipping_address_name");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_dispatch_address_name" ON "doc_sales_invoice" ("dispatch_address_name");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_company_address" ON "doc_sales_invoice" ("company_address");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_company_contact_person" ON "doc_sales_invoice" ("company_contact_person");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_payment_terms_template" ON "doc_sales_invoice" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_tc_name" ON "doc_sales_invoice" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_debit_to" ON "doc_sales_invoice" ("debit_to");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_party_account_currency" ON "doc_sales_invoice" ("party_account_currency");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_unrealized_profit_loss_account" ON "doc_sales_invoice" ("unrealized_profit_loss_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_sales_partner" ON "doc_sales_invoice" ("sales_partner");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_letter_head" ON "doc_sales_invoice" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_select_print_heading" ON "doc_sales_invoice" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_language" ON "doc_sales_invoice" ("language");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_subscription" ON "doc_sales_invoice" ("subscription");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_auto_repeat" ON "doc_sales_invoice" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_utm_source" ON "doc_sales_invoice" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_utm_medium" ON "doc_sales_invoice" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_utm_campaign" ON "doc_sales_invoice" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_customer_group" ON "doc_sales_invoice" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_represents_company" ON "doc_sales_invoice" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_inter_company_invoice_reference" ON "doc_sales_invoice" ("inter_company_invoice_reference");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_tax_additional_info" ON "doc_sales_invoice" ("tax_additional_info");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_tax_facility_stamp" ON "doc_sales_invoice" ("tax_facility_stamp");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_transaction_code" ON "doc_sales_invoice" ("transaction_code");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice', 'Sales Invoice', 'submittable', 'doc_sales_invoice', 255)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Invoice Item (Baris Barang Faktur Penjualan)
CREATE TABLE IF NOT EXISTS "doc_sales_invoice_item" (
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
    "barcode" VARCHAR(255),
    "has_item_scanned" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "customer_item_code" VARCHAR(255),
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(255),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_type" VARCHAR(140) CHECK ("margin_type" IS NULL OR "margin_type" = '' OR "margin_type" IN ('Percentage', 'Amount')),
    "margin_rate_or_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distributed_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "mapped_additional_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "tax_withholding_category" VARCHAR(140),
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "stock_uom_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_tds" BOOLEAN NOT NULL DEFAULT FALSE,
    "grant_commission" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "income_account" VARCHAR(140),
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "asset" VARCHAR(140),
    "finance_book" VARCHAR(140),
    "asset_gross_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "asset_value_after_depreciation" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expense_account" VARCHAR(140),
    "discount_account" VARCHAR(140),
    "deferred_revenue_account" VARCHAR(140),
    "service_stop_date" DATE,
    "enable_deferred_revenue" BOOLEAN NOT NULL DEFAULT FALSE,
    "service_start_date" DATE,
    "service_end_date" DATE,
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "target_warehouse" VARCHAR(140),
    "quality_inspection" VARCHAR(140),
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_rate" TEXT,
    "actual_batch_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company_total_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_order" VARCHAR(140),
    "so_detail" VARCHAR(255),
    "sales_invoice_item" VARCHAR(255),
    "pick_list_item" VARCHAR(255),
    "delivery_note" VARCHAR(140),
    "dn_detail" VARCHAR(255),
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pos_invoice" VARCHAR(140),
    "pos_invoice_item" VARCHAR(255),
    "scio_detail" VARCHAR(255),
    "against_pick_list" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "purchase_order_item" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "kode_barang_jasa_opt" VARCHAR(255),
    "kode_barang_jasa_ref" VARCHAR(255),
    "luxury_goods_tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "luxury_goods_tax_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "other_tax_base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "unit_ref" VARCHAR(255),
    "vat_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_parent_lookup" ON "doc_sales_invoice_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_item_code" ON "doc_sales_invoice_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_item_group" ON "doc_sales_invoice_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_stock_uom" ON "doc_sales_invoice_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_uom" ON "doc_sales_invoice_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_item_tax_template" ON "doc_sales_invoice_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_tax_withholding_category" ON "doc_sales_invoice_item" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_income_account" ON "doc_sales_invoice_item" ("income_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_asset" ON "doc_sales_invoice_item" ("asset");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_finance_book" ON "doc_sales_invoice_item" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_expense_account" ON "doc_sales_invoice_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_discount_account" ON "doc_sales_invoice_item" ("discount_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_deferred_revenue_account" ON "doc_sales_invoice_item" ("deferred_revenue_account");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_weight_uom" ON "doc_sales_invoice_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_warehouse" ON "doc_sales_invoice_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_target_warehouse" ON "doc_sales_invoice_item" ("target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_quality_inspection" ON "doc_sales_invoice_item" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_serial_and_batch_bundle" ON "doc_sales_invoice_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_batch_no" ON "doc_sales_invoice_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_sales_order" ON "doc_sales_invoice_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_delivery_note" ON "doc_sales_invoice_item" ("delivery_note");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_pos_invoice" ON "doc_sales_invoice_item" ("pos_invoice");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_against_pick_list" ON "doc_sales_invoice_item" ("against_pick_list");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_purchase_order" ON "doc_sales_invoice_item" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_cost_center" ON "doc_sales_invoice_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_item_project" ON "doc_sales_invoice_item" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice_item', 'Sales Invoice Item', 'child_table', 'doc_sales_invoice_item', 129)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Order (Pesanan Penjualan)
CREATE TABLE IF NOT EXISTS "doc_sales_order" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "order_type" VARCHAR(140) CHECK ("order_type" IS NULL OR "order_type" = '' OR "order_type" IN ('Sales', 'Maintenance', 'Shopping Cart')),
    "transaction_date" DATE,
    "transaction_time" TIME,
    "delivery_date" DATE,
    "tax_id" VARCHAR(255),
    "skip_delivery_note" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_unit_price_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "selling_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "set_warehouse" VARCHAR(140),
    "reserve_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_category" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "advance_paid" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "coupon_code" VARCHAR(140),
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "other_charges_calculation" TEXT,
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "customer_group" VARCHAR(140),
    "territory" VARCHAR(140),
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_phone" VARCHAR(255),
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "shipping_address_name" VARCHAR(140),
    "shipping_address" TEXT,
    "dispatch_address_name" VARCHAR(140),
    "dispatch_address" TEXT,
    "company_address" VARCHAR(140),
    "company_address_display" TEXT,
    "company_contact_person" VARCHAR(140),
    "ignore_default_payment_terms_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "payment_terms_template" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'On Hold', 'To Pay', 'To Deliver and Bill', 'To Bill', 'To Deliver', 'Completed', 'Cancelled', 'Closed')),
    "delivery_status" VARCHAR(140) CHECK ("delivery_status" IS NULL OR "delivery_status" = '' OR "delivery_status" IN ('Not Delivered', 'Fully Delivered', 'Partly Delivered', 'Closed', 'Not Applicable')),
    "per_delivered" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_billed" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_picked" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "billing_status" VARCHAR(140) CHECK ("billing_status" IS NULL OR "billing_status" = '' OR "billing_status" IN ('Not Billed', 'Fully Billed', 'Partly Billed', 'Closed')),
    "advance_payment_status" VARCHAR(140) CHECK ("advance_payment_status" IS NULL OR "advance_payment_status" = '' OR "advance_payment_status" IN ('Not Requested', 'Requested', 'Partially Paid', 'Fully Paid')),
    "sales_partner" VARCHAR(140),
    "amount_eligible_for_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "commission_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "loyalty_points" BIGINT NOT NULL DEFAULT 0,
    "loyalty_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "from_date" DATE,
    "to_date" DATE,
    "auto_repeat" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(140),
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_content" VARCHAR(255),
    "is_internal_customer" BOOLEAN NOT NULL DEFAULT FALSE,
    "po_no" VARCHAR(255),
    "po_date" DATE,
    "represents_company" VARCHAR(140),
    "title" VARCHAR(255),
    "inter_company_order_reference" VARCHAR(140),
    "party_account_currency" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_sales_order_amended_from" ON "doc_sales_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_sales_order_company" ON "doc_sales_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_sales_order_customer" ON "doc_sales_order" ("customer");
CREATE INDEX IF NOT EXISTS "idx_sales_order_cost_center" ON "doc_sales_order" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_order_project" ON "doc_sales_order" ("project");
CREATE INDEX IF NOT EXISTS "idx_sales_order_currency" ON "doc_sales_order" ("currency");
CREATE INDEX IF NOT EXISTS "idx_sales_order_selling_price_list" ON "doc_sales_order" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_sales_order_price_list_currency" ON "doc_sales_order" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_sales_order_set_warehouse" ON "doc_sales_order" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_order_tax_category" ON "doc_sales_order" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_sales_order_taxes_and_charges" ON "doc_sales_order" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_sales_order_shipping_rule" ON "doc_sales_order" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_sales_order_incoterm" ON "doc_sales_order" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_sales_order_coupon_code" ON "doc_sales_order" ("coupon_code");
CREATE INDEX IF NOT EXISTS "idx_sales_order_customer_address" ON "doc_sales_order" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_sales_order_customer_group" ON "doc_sales_order" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_sales_order_territory" ON "doc_sales_order" ("territory");
CREATE INDEX IF NOT EXISTS "idx_sales_order_contact_person" ON "doc_sales_order" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_sales_order_shipping_address_name" ON "doc_sales_order" ("shipping_address_name");
CREATE INDEX IF NOT EXISTS "idx_sales_order_dispatch_address_name" ON "doc_sales_order" ("dispatch_address_name");
CREATE INDEX IF NOT EXISTS "idx_sales_order_company_address" ON "doc_sales_order" ("company_address");
CREATE INDEX IF NOT EXISTS "idx_sales_order_company_contact_person" ON "doc_sales_order" ("company_contact_person");
CREATE INDEX IF NOT EXISTS "idx_sales_order_payment_terms_template" ON "doc_sales_order" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_sales_order_tc_name" ON "doc_sales_order" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_sales_order_sales_partner" ON "doc_sales_order" ("sales_partner");
CREATE INDEX IF NOT EXISTS "idx_sales_order_auto_repeat" ON "doc_sales_order" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_sales_order_letter_head" ON "doc_sales_order" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_sales_order_select_print_heading" ON "doc_sales_order" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_sales_order_language" ON "doc_sales_order" ("language");
CREATE INDEX IF NOT EXISTS "idx_sales_order_utm_source" ON "doc_sales_order" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_sales_order_utm_medium" ON "doc_sales_order" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_sales_order_utm_campaign" ON "doc_sales_order" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_sales_order_represents_company" ON "doc_sales_order" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_sales_order_inter_company_order_reference" ON "doc_sales_order" ("inter_company_order_reference");
CREATE INDEX IF NOT EXISTS "idx_sales_order_party_account_currency" ON "doc_sales_order" ("party_account_currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_order', 'Sales Order', 'submittable', 'doc_sales_order', 172)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Order Item (Baris Barang Pesanan Penjualan)
CREATE TABLE IF NOT EXISTS "doc_sales_order_item" (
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
    "fg_item" VARCHAR(140),
    "fg_item_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "customer_item_code" VARCHAR(255),
    "ensure_delivery_based_on_produced_serial_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_stock_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "reserve_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "delivery_date" DATE,
    "item_name" VARCHAR(255),
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(140),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "subcontracted_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_type" VARCHAR(140) CHECK ("margin_type" IS NULL OR "margin_type" = '' OR "margin_type" IN ('Percentage', 'Amount')),
    "margin_rate_or_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distributed_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "mapped_additional_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "stock_uom_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "grant_commission" BOOLEAN NOT NULL DEFAULT FALSE,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billed_amt" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gross_profit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "supplier" VARCHAR(140),
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "target_warehouse" VARCHAR(140),
    "prevdoc_docname" VARCHAR(140),
    "quotation_item" VARCHAR(255),
    "against_blanket_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "blanket_order" VARCHAR(140),
    "blanket_order_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company_total_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bom_no" VARCHAR(140),
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "planned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "production_plan_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "requested_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "work_order_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "picked_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_notes" TEXT,
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_tax_rate" TEXT,
    "transaction_date" DATE,
    "material_request" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "purchase_order_item" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_parent_lookup" ON "doc_sales_order_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_fg_item" ON "doc_sales_order_item" ("fg_item");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_item_code" ON "doc_sales_order_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_item_group" ON "doc_sales_order_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_brand" ON "doc_sales_order_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_stock_uom" ON "doc_sales_order_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_uom" ON "doc_sales_order_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_item_tax_template" ON "doc_sales_order_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_supplier" ON "doc_sales_order_item" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_weight_uom" ON "doc_sales_order_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_warehouse" ON "doc_sales_order_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_target_warehouse" ON "doc_sales_order_item" ("target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_prevdoc_docname" ON "doc_sales_order_item" ("prevdoc_docname");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_blanket_order" ON "doc_sales_order_item" ("blanket_order");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_bom_no" ON "doc_sales_order_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_material_request" ON "doc_sales_order_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_purchase_order" ON "doc_sales_order_item" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_cost_center" ON "doc_sales_order_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_order_item_project" ON "doc_sales_order_item" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_order_item', 'Sales Order Item', 'child_table', 'doc_sales_order_item', 112)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Taxes and Charges (Rincian Pajak Penjualan)
CREATE TABLE IF NOT EXISTS "doc_sales_taxes_and_charges" (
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
    "charge_type" VARCHAR(140) CHECK ("charge_type" IS NULL OR "charge_type" = '' OR "charge_type" IN ('Actual', 'On Net Total', 'On Previous Row Amount', 'On Previous Row Total', 'On Item Quantity')),
    "row_id" VARCHAR(255),
    "account_head" VARCHAR(140),
    "description" TEXT,
    "included_in_print_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "included_in_paid_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_by_item_tax_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_tax_withholding_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_currency" VARCHAR(140),
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_amount_after_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_tax_amount_after_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "dont_recompute_tax" BOOLEAN NOT NULL DEFAULT FALSE,
    "temporary_rate" BIGINT NOT NULL DEFAULT 0,
    "use_temporary_rate" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_parent_lookup" ON "doc_sales_taxes_and_charges" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_account_head" ON "doc_sales_taxes_and_charges" ("account_head");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_cost_center" ON "doc_sales_taxes_and_charges" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_project" ON "doc_sales_taxes_and_charges" ("project");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_account_currency" ON "doc_sales_taxes_and_charges" ("account_currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_taxes_and_charges', 'Sales Taxes and Charges', 'child_table', 'doc_sales_taxes_and_charges', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Serial and Batch Bundle (Bundel Nomor Seri & Batch)
CREATE TABLE IF NOT EXISTS "doc_serial_and_batch_bundle" (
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
    "item_name" VARCHAR(255),
    "has_serial_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_batch_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "type_of_transaction" VARCHAR(140) CHECK ("type_of_transaction" IS NULL OR "type_of_transaction" = '' OR "type_of_transaction" IN ('Inward', 'Outward', 'Maintenance', 'Asset Repair')),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_group" VARCHAR(140),
    "avg_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "voucher_detail_no" VARCHAR(255),
    "posting_datetime" TIMESTAMPTZ,
    "returned_against" VARCHAR(255),
    "is_cancelled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_packed" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_rejected" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_amended_from" ON "doc_serial_and_batch_bundle" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_company" ON "doc_serial_and_batch_bundle" ("company");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_item_code" ON "doc_serial_and_batch_bundle" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_warehouse" ON "doc_serial_and_batch_bundle" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_item_group" ON "doc_serial_and_batch_bundle" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_voucher_type" ON "doc_serial_and_batch_bundle" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_bundle_voucher_type_voucher_no" ON "doc_serial_and_batch_bundle" ("voucher_type", "voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('serial_and_batch_bundle', 'Serial and Batch Bundle', 'submittable', 'doc_serial_and_batch_bundle', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Entry (Mutasi Stok)
CREATE TABLE IF NOT EXISTS "doc_stock_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "stock_entry_type" VARCHAR(140),
    "purpose" VARCHAR(140) CHECK ("purpose" IS NULL OR "purpose" = '' OR "purpose" IN ('Material Issue', 'Material Receipt', 'Material Transfer', 'Material Transfer for Manufacture', 'Material Consumption for Manufacture', 'Manufacture', 'Repack', 'Send to Subcontractor', 'Disassemble', 'Receive from Customer', 'Return Raw Material to Customer', 'Subcontracting Delivery', 'Subcontracting Return')),
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "posting_date" DATE,
    "posting_time" TIME,
    "add_to_transit" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_putaway_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "inspection_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "work_order" VARCHAR(140),
    "subcontracting_order" VARCHAR(140),
    "outgoing_stock_entry" VARCHAR(140),
    "source_stock_entry" VARCHAR(140),
    "from_bom" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_multi_level_bom" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom_no" VARCHAR(140),
    "fg_completed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "from_warehouse" VARCHAR(140),
    "source_warehouse_address" VARCHAR(140),
    "source_address_display" TEXT,
    "to_warehouse" VARCHAR(140),
    "target_warehouse_address" VARCHAR(140),
    "target_address_display" TEXT,
    "scan_barcode" VARCHAR(255),
    "total_outgoing_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_incoming_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "value_difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_additional_costs" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "supplier" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "supplier_address" VARCHAR(140),
    "address_display" TEXT,
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "select_print_heading" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "delivery_note_no" VARCHAR(140),
    "sales_invoice_no" VARCHAR(140),
    "job_card" VARCHAR(140),
    "pick_list" VARCHAR(140),
    "asset_repair" VARCHAR(140),
    "purchase_receipt_no" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "subcontracting_inward_order" VARCHAR(140),
    "is_additional_transfer_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "remarks" TEXT,
    "per_transferred" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "total_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_note" VARCHAR(140),
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_stock_entry_amended_from" ON "doc_stock_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_company" ON "doc_stock_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_stock_entry_type" ON "doc_stock_entry" ("stock_entry_type");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_work_order" ON "doc_stock_entry" ("work_order");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_subcontracting_order" ON "doc_stock_entry" ("subcontracting_order");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_outgoing_stock_entry" ON "doc_stock_entry" ("outgoing_stock_entry");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_source_stock_entry" ON "doc_stock_entry" ("source_stock_entry");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_bom_no" ON "doc_stock_entry" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_from_warehouse" ON "doc_stock_entry" ("from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_source_warehouse_address" ON "doc_stock_entry" ("source_warehouse_address");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_to_warehouse" ON "doc_stock_entry" ("to_warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_target_warehouse_address" ON "doc_stock_entry" ("target_warehouse_address");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_supplier" ON "doc_stock_entry" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_supplier_address" ON "doc_stock_entry" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_project" ON "doc_stock_entry" ("project");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_cost_center" ON "doc_stock_entry" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_select_print_heading" ON "doc_stock_entry" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_letter_head" ON "doc_stock_entry" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_delivery_note_no" ON "doc_stock_entry" ("delivery_note_no");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_sales_invoice_no" ON "doc_stock_entry" ("sales_invoice_no");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_job_card" ON "doc_stock_entry" ("job_card");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_pick_list" ON "doc_stock_entry" ("pick_list");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_asset_repair" ON "doc_stock_entry" ("asset_repair");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_purchase_receipt_no" ON "doc_stock_entry" ("purchase_receipt_no");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_purchase_order" ON "doc_stock_entry" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_subcontracting_inward_order" ON "doc_stock_entry" ("subcontracting_inward_order");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_credit_note" ON "doc_stock_entry" ("credit_note");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_entry', 'Stock Entry', 'submittable', 'doc_stock_entry', 87)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Entry Detail (Baris Mutasi Stok)
CREATE TABLE IF NOT EXISTS "doc_stock_entry_detail" (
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
    "barcode" VARCHAR(255),
    "has_item_scanned" BOOLEAN NOT NULL DEFAULT FALSE,
    "s_warehouse" VARCHAR(140),
    "t_warehouse" VARCHAR(140),
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "is_finished_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "valuation_type" VARCHAR(140) CHECK ("valuation_type" IS NULL OR "valuation_type" = '' OR "valuation_type" IN ('Valuation Rate', '% of Component Cost', 'Manual')),
    "secondary_item_type" VARCHAR(140) CHECK ("secondary_item_type" IS NULL OR "secondary_item_type" = '' OR "secondary_item_type" IN ('Co-Product', 'By-Product', 'Scrap', 'Additional Finished Good')),
    "quality_inspection" VARCHAR(140),
    "subcontracted_item" VARCHAR(140),
    "against_fg" VARCHAR(140),
    "description" TEXT,
    "item_group" VARCHAR(255),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transfer_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "retain_sample" BOOLEAN NOT NULL DEFAULT FALSE,
    "uom" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sample_quantity" BIGINT NOT NULL DEFAULT 0,
    "basic_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "customer_provided_item_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "landed_cost_voucher_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_basic_rate_manually" BOOLEAN NOT NULL DEFAULT FALSE,
    "basic_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "expense_account" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bom_no" VARCHAR(140),
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(140),
    "pick_list_item" VARCHAR(140),
    "original_item" VARCHAR(140),
    "against_stock_entry" VARCHAR(140),
    "ste_detail" VARCHAR(255),
    "po_detail" VARCHAR(255),
    "sco_rm_detail" VARCHAR(255),
    "scio_detail" VARCHAR(255),
    "putaway_rule" VARCHAR(140),
    "reference_purchase_receipt" VARCHAR(140),
    "job_card_item" VARCHAR(255),
    "bom_secondary_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_parent_lookup" ON "doc_stock_entry_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_s_warehouse" ON "doc_stock_entry_detail" ("s_warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_t_warehouse" ON "doc_stock_entry_detail" ("t_warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_item_code" ON "doc_stock_entry_detail" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_quality_inspection" ON "doc_stock_entry_detail" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_subcontracted_item" ON "doc_stock_entry_detail" ("subcontracted_item");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_against_fg" ON "doc_stock_entry_detail" ("against_fg");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_uom" ON "doc_stock_entry_detail" ("uom");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_stock_uom" ON "doc_stock_entry_detail" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_serial_and_batch_bundle" ON "doc_stock_entry_detail" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_batch_no" ON "doc_stock_entry_detail" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_expense_account" ON "doc_stock_entry_detail" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_cost_center" ON "doc_stock_entry_detail" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_project" ON "doc_stock_entry_detail" ("project");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_bom_no" ON "doc_stock_entry_detail" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_material_request" ON "doc_stock_entry_detail" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_material_request_item" ON "doc_stock_entry_detail" ("material_request_item");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_pick_list_item" ON "doc_stock_entry_detail" ("pick_list_item");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_original_item" ON "doc_stock_entry_detail" ("original_item");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_against_stock_entry" ON "doc_stock_entry_detail" ("against_stock_entry");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_putaway_rule" ON "doc_stock_entry_detail" ("putaway_rule");
CREATE INDEX IF NOT EXISTS "idx_stock_entry_detail_reference_purchase_receipt" ON "doc_stock_entry_detail" ("reference_purchase_receipt");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_entry_detail', 'Stock Entry Detail', 'child_table', 'doc_stock_entry_detail', 78)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Ledger Entry (Catatan Kartu Stok)
CREATE TABLE IF NOT EXISTS "doc_stock_ledger_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "posting_datetime" TIMESTAMPTZ,
    "is_adjustment_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "auto_created_serial_and_batch_bundle" BOOLEAN NOT NULL DEFAULT FALSE,
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "voucher_detail_no" VARCHAR(255),
    "serial_and_batch_bundle" VARCHAR(140),
    "dependant_sle_voucher_detail_no" VARCHAR(255),
    "recalculate_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty_after_transaction" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outgoing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_value_difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_queue" TEXT,
    "company" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "project" VARCHAR(140),
    "fiscal_year" VARCHAR(255),
    "has_batch_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_serial_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_cancelled" BOOLEAN NOT NULL DEFAULT FALSE,
    "to_rename" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_no" TEXT,
    "batch_no" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_item_code" ON "doc_stock_ledger_entry" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_warehouse" ON "doc_stock_ledger_entry" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_voucher_type" ON "doc_stock_ledger_entry" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_serial_and_batch_bundle" ON "doc_stock_ledger_entry" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_company" ON "doc_stock_ledger_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_stock_uom" ON "doc_stock_ledger_entry" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_project" ON "doc_stock_ledger_entry" ("project");
CREATE INDEX IF NOT EXISTS "idx_stock_ledger_entry_voucher_type_voucher_no" ON "doc_stock_ledger_entry" ("voucher_type", "voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_ledger_entry', 'Stock Ledger Entry', 'document', 'doc_stock_ledger_entry', 36)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier (Pemasok (Supplier))
CREATE TABLE IF NOT EXISTS "doc_supplier" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "supplier_type" VARCHAR(140) CHECK ("supplier_type" IS NULL OR "supplier_type" = '' OR "supplier_type" IN ('Company', 'Individual', 'Partnership')),
    "alias" VARCHAR(255),
    "gender" VARCHAR(140),
    "supplier_group" VARCHAR(140),
    "country" VARCHAR(140),
    "image" TEXT,
    "default_currency" VARCHAR(140),
    "default_bank_account" VARCHAR(140),
    "default_price_list" VARCHAR(140),
    "payment_terms" VARCHAR(140),
    "supplier_primary_address" VARCHAR(140),
    "primary_address" TEXT,
    "supplier_primary_contact" VARCHAR(140),
    "mobile_no" VARCHAR(255),
    "email_id" VARCHAR(255),
    "is_internal_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "represents_company" VARCHAR(140),
    "tax_id" VARCHAR(255),
    "tax_category" VARCHAR(140),
    "tax_withholding_category" VARCHAR(140),
    "tax_withholding_group" VARCHAR(140),
    "restrict_to_companies" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_transporter" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_purchase_invoice_creation_without_purchase_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_purchase_invoice_creation_without_purchase_receipt" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_frozen" BOOLEAN NOT NULL DEFAULT FALSE,
    "on_hold" BOOLEAN NOT NULL DEFAULT FALSE,
    "hold_type" VARCHAR(140) CHECK ("hold_type" IS NULL OR "hold_type" = '' OR "hold_type" IN ('All', 'Invoices', 'Payments')),
    "release_date" DATE,
    "warn_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "warn_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "website" VARCHAR(255),
    "language" VARCHAR(140),
    "supplier_details" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_alias" ON "doc_supplier" ("alias") WHERE "alias" IS NOT NULL AND "alias" <> '';
CREATE INDEX IF NOT EXISTS "idx_supplier_gender" ON "doc_supplier" ("gender");
CREATE INDEX IF NOT EXISTS "idx_supplier_supplier_group" ON "doc_supplier" ("supplier_group");
CREATE INDEX IF NOT EXISTS "idx_supplier_country" ON "doc_supplier" ("country");
CREATE INDEX IF NOT EXISTS "idx_supplier_default_currency" ON "doc_supplier" ("default_currency");
CREATE INDEX IF NOT EXISTS "idx_supplier_default_bank_account" ON "doc_supplier" ("default_bank_account");
CREATE INDEX IF NOT EXISTS "idx_supplier_default_price_list" ON "doc_supplier" ("default_price_list");
CREATE INDEX IF NOT EXISTS "idx_supplier_payment_terms" ON "doc_supplier" ("payment_terms");
CREATE INDEX IF NOT EXISTS "idx_supplier_supplier_primary_address" ON "doc_supplier" ("supplier_primary_address");
CREATE INDEX IF NOT EXISTS "idx_supplier_supplier_primary_contact" ON "doc_supplier" ("supplier_primary_contact");
CREATE INDEX IF NOT EXISTS "idx_supplier_represents_company" ON "doc_supplier" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_supplier_tax_category" ON "doc_supplier" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_supplier_tax_withholding_category" ON "doc_supplier" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_supplier_tax_withholding_group" ON "doc_supplier" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_supplier_language" ON "doc_supplier" ("language");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier', 'Supplier', 'document', 'doc_supplier', 82)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Invoice Number (Nomor Seri Faktur Pajak)
CREATE TABLE IF NOT EXISTS "doc_tax_invoice_number" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "tax_invoice_number" VARCHAR(255),
    "tax_invoice_number_formatted" VARCHAR(255),
    "company" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Available', 'Used')),
    "is_invoice_cancelled" BOOLEAN NOT NULL DEFAULT FALSE,
    "creation_datetime" TIMESTAMPTZ,
    "linked_datetime" TIMESTAMPTZ,
    "linked_si" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_tax_invoice_number_tax_invoice_number_formatted" ON "doc_tax_invoice_number" ("tax_invoice_number_formatted") WHERE "tax_invoice_number_formatted" IS NOT NULL AND "tax_invoice_number_formatted" <> '';
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_number_company" ON "doc_tax_invoice_number" ("company");
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_number_linked_si" ON "doc_tax_invoice_number" ("linked_si");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_invoice_number', 'Tax Invoice Number', 'document', 'doc_tax_invoice_number', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: UOM (Satuan (UOM))
CREATE TABLE IF NOT EXISTS "doc_uom" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "uom_name" VARCHAR(255),
    "symbol" VARCHAR(255),
    "common_code" VARCHAR(255),
    "description" TEXT,
    "category" VARCHAR(140),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "must_be_whole_number" BOOLEAN NOT NULL DEFAULT FALSE,
    "unit_ref" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_uom_uom_name" ON "doc_uom" ("uom_name") WHERE "uom_name" IS NOT NULL AND "uom_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_uom_category" ON "doc_uom" ("category");
CREATE INDEX IF NOT EXISTS "idx_uom_unit_ref" ON "doc_uom" ("unit_ref");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('uom', 'UOM', 'document', 'doc_uom', 10)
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

-- DocType: VAT Output Metadata (Metadata PPN Keluaran (CoreTax))
CREATE TABLE IF NOT EXISTS "doc_vat_output_metadata" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('To Be Reviewed', 'Draft', 'Approved', 'Received PDF')),
    "parent_doctype" VARCHAR(255),
    "autouploaddjp" BOOLEAN NOT NULL DEFAULT FALSE,
    "pengganti" BOOLEAN NOT NULL DEFAULT FALSE,
    "nofa" VARCHAR(255),
    "noinvoice" VARCHAR(255),
    "kdjenistransaksi" VARCHAR(255),
    "idketerangantambahan" VARCHAR(255),
    "tanggalfaktur" VARCHAR(255),
    "masapajak" VARCHAR(255),
    "tahunpajak" VARCHAR(255),
    "tarifppn" VARCHAR(255),
    "terminpembayaran" VARCHAR(255),
    "termindpp" VARCHAR(255),
    "terminppn" VARCHAR(255),
    "terminppnbm" VARCHAR(255),
    "npwp" VARCHAR(255),
    "nikpassport" VARCHAR(255),
    "nama" VARCHAR(140),
    "customername" VARCHAR(255),
    "alamatjalan" VARCHAR(255),
    "kota" VARCHAR(255),
    "telp" VARCHAR(255),
    "nama_penandatangan" VARCHAR(255),
    "kota_penandatangan" VARCHAR(255),
    "create_vat_response" TEXT,
    "transactionid" VARCHAR(255),
    "last_called_create_vat" VARCHAR(255),
    "get_vat_pdf_response" TEXT,
    "last_called_get_vat_pdf" VARCHAR(255),
    "vat_output_pdf_response" TEXT,
    "last_called_vat_output_pdf" VARCHAR(255),
    "base64" TEXT,
    "vat_upload_success" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_vat_output_metadata_nama" ON "doc_vat_output_metadata" ("nama");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('vat_output_metadata', 'VAT Output Metadata', 'document', 'doc_vat_output_metadata', 46)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Warehouse (Gudang)
CREATE TABLE IF NOT EXISTS "doc_warehouse" (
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
    "parent_warehouse" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "warehouse_name" VARCHAR(255),
    "company" VARCHAR(140),
    "is_rejected_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "account" VARCHAR(140),
    "customer" VARCHAR(140),
    "email_id" VARCHAR(255),
    "phone_no" VARCHAR(255),
    "mobile_no" VARCHAR(255),
    "address_line_1" VARCHAR(255),
    "address_line_2" VARCHAR(255),
    "city" VARCHAR(255),
    "state" VARCHAR(255),
    "pin" VARCHAR(255),
    "warehouse_type" VARCHAR(140),
    "default_in_transit_warehouse" VARCHAR(140),
    "old_parent" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_warehouse_lft_rgt" ON "doc_warehouse" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_warehouse_parent_warehouse" ON "doc_warehouse" ("parent_warehouse");
CREATE INDEX IF NOT EXISTS "idx_warehouse_company" ON "doc_warehouse" ("company");
CREATE INDEX IF NOT EXISTS "idx_warehouse_account" ON "doc_warehouse" ("account");
CREATE INDEX IF NOT EXISTS "idx_warehouse_customer" ON "doc_warehouse" ("customer");
CREATE INDEX IF NOT EXISTS "idx_warehouse_warehouse_type" ON "doc_warehouse" ("warehouse_type");
CREATE INDEX IF NOT EXISTS "idx_warehouse_default_in_transit_warehouse" ON "doc_warehouse" ("default_in_transit_warehouse");
CREATE INDEX IF NOT EXISTS "idx_warehouse_old_parent" ON "doc_warehouse" ("old_parent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('warehouse', 'Warehouse', 'tree', 'doc_warehouse', 35)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Work Order (Perintah Kerja Produksi)
CREATE TABLE IF NOT EXISTS "doc_work_order" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "production_item" VARCHAR(140),
    "bom_no" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_order" VARCHAR(140),
    "reserve_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "disassembled_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "material_transferred_for_manufacturing" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_producible_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "wip_warehouse" VARCHAR(140),
    "fg_warehouse" VARCHAR(140),
    "scrap_warehouse" VARCHAR(140),
    "skip_transfer" BOOLEAN NOT NULL DEFAULT FALSE,
    "from_wip_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "transfer_material_against" VARCHAR(140) CHECK ("transfer_material_against" IS NULL OR "transfer_material_against" = '' OR "transfer_material_against" IN ('Work Order', 'Job Card')),
    "use_multi_level_bom" BOOLEAN NOT NULL DEFAULT FALSE,
    "source_warehouse" VARCHAR(140),
    "planned_start_date" TIMESTAMPTZ,
    "planned_end_date" TIMESTAMPTZ,
    "expected_delivery_date" DATE,
    "actual_start_date" TIMESTAMPTZ,
    "actual_end_date" TIMESTAMPTZ,
    "lead_time" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "planned_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "corrective_operation_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "image" TEXT,
    "item_name" VARCHAR(255),
    "stock_uom" VARCHAR(140),
    "description" TEXT,
    "has_serial_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_batch_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "batch_size" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "update_consumed_material_cost_in_project" BOOLEAN NOT NULL DEFAULT FALSE,
    "project" VARCHAR(140),
    "subcontracting_inward_order" VARCHAR(140),
    "production_plan" VARCHAR(140),
    "mps" VARCHAR(140),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "subcontracting_inward_order_item" VARCHAR(255),
    "sales_order_item" VARCHAR(255),
    "production_plan_sub_assembly_item" VARCHAR(255),
    "production_plan_item" VARCHAR(255),
    "product_bundle_item" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Not Started', 'In Process', 'Stock Reserved', 'Stock Partially Reserved', 'Completed', 'Stopped', 'Closed', 'Cancelled')),
    "track_semi_finished_goods" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_work_order_amended_from" ON "doc_work_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_work_order_company" ON "doc_work_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_work_order_production_item" ON "doc_work_order" ("production_item");
CREATE INDEX IF NOT EXISTS "idx_work_order_bom_no" ON "doc_work_order" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_work_order_sales_order" ON "doc_work_order" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_work_order_wip_warehouse" ON "doc_work_order" ("wip_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_fg_warehouse" ON "doc_work_order" ("fg_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_scrap_warehouse" ON "doc_work_order" ("scrap_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_source_warehouse" ON "doc_work_order" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_stock_uom" ON "doc_work_order" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_work_order_project" ON "doc_work_order" ("project");
CREATE INDEX IF NOT EXISTS "idx_work_order_subcontracting_inward_order" ON "doc_work_order" ("subcontracting_inward_order");
CREATE INDEX IF NOT EXISTS "idx_work_order_production_plan" ON "doc_work_order" ("production_plan");
CREATE INDEX IF NOT EXISTS "idx_work_order_mps" ON "doc_work_order" ("mps");
CREATE INDEX IF NOT EXISTS "idx_work_order_material_request" ON "doc_work_order" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_work_order_product_bundle_item" ON "doc_work_order" ("product_bundle_item");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('work_order', 'Work Order', 'submittable', 'doc_work_order', 90)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workstation (Stasiun Kerja / Mesin)
CREATE TABLE IF NOT EXISTS "doc_workstation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workstation_name" VARCHAR(255),
    "workstation_type" VARCHAR(140),
    "plant_floor" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "production_capacity" BIGINT NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Production', 'Off', 'Idle', 'Problem', 'Maintenance', 'Setup')),
    "on_status_image" TEXT,
    "off_status_image" TEXT,
    "hour_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "holiday_list" VARCHAR(140),
    "total_working_hours" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workstation_workstation_name" ON "doc_workstation" ("workstation_name") WHERE "workstation_name" IS NOT NULL AND "workstation_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_workstation_workstation_type" ON "doc_workstation" ("workstation_type");
CREATE INDEX IF NOT EXISTS "idx_workstation_plant_floor" ON "doc_workstation" ("plant_floor");
CREATE INDEX IF NOT EXISTS "idx_workstation_warehouse" ON "doc_workstation" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_workstation_holiday_list" ON "doc_workstation" ("holiday_list");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workstation', 'Workstation', 'document', 'doc_workstation', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

