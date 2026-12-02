-- Countimo Clean-Room Migration 0035: Module Setup (38 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- [single] Authorization Control (authorization_control) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('authorization_control', 'Authorization Control', 'single', NULL, 0)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Authorization Rule (Aturan Otorisasi)
CREATE TABLE IF NOT EXISTS "doc_authorization_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "transaction" VARCHAR(140) CHECK ("transaction" IS NULL OR "transaction" = '' OR "transaction" IN ('Sales Order', 'Purchase Order', 'Quotation', 'Delivery Note', 'Sales Invoice', 'Purchase Invoice', 'Purchase Receipt')),
    "based_on" VARCHAR(140) CHECK ("based_on" IS NULL OR "based_on" = '' OR "based_on" IN ('Grand Total', 'Average Discount', 'Customerwise Discount', 'Itemwise Discount', 'Item Group wise Discount', 'Not Applicable')),
    "customer_or_item" VARCHAR(140) CHECK ("customer_or_item" IS NULL OR "customer_or_item" = '' OR "customer_or_item" IN ('Customer', 'Item', 'Item Group')),
    "master_name" VARCHAR(140),
    "company" VARCHAR(140),
    "value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "system_role" VARCHAR(140),
    "to_emp" VARCHAR(140),
    "system_user" VARCHAR(140),
    "to_designation" VARCHAR(140),
    "approving_role" VARCHAR(140),
    "approving_user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_company" ON "doc_authorization_rule" ("company");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_system_role" ON "doc_authorization_rule" ("system_role");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_to_emp" ON "doc_authorization_rule" ("to_emp");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_system_user" ON "doc_authorization_rule" ("system_user");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_to_designation" ON "doc_authorization_rule" ("to_designation");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_approving_role" ON "doc_authorization_rule" ("approving_role");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_approving_user" ON "doc_authorization_rule" ("approving_user");
CREATE INDEX IF NOT EXISTS "idx_authorization_rule_customer_or_item_master_name" ON "doc_authorization_rule" ("customer_or_item", "master_name");
ALTER TABLE "doc_authorization_rule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_authorization_rule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_authorization_rule";
CREATE POLICY "company_isolation" ON "doc_authorization_rule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('authorization_rule', 'Authorization Rule', 'document', 'doc_authorization_rule', 18)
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

-- DocType: Brand (Merek)
CREATE TABLE IF NOT EXISTS "doc_brand" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "brand" VARCHAR(255),
    "image" TEXT,
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_brand_brand" ON "doc_brand" ("brand") WHERE "brand" IS NOT NULL AND "brand" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('brand', 'Brand', 'document', 'doc_brand', 5)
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
ALTER TABLE "doc_company" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_company" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_company";
CREATE POLICY "company_isolation" ON "doc_company"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "name" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "name" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('company', 'Company', 'tree', 'doc_company', 136)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Currency Exchange (Kurs Mata Uang)
CREATE TABLE IF NOT EXISTS "doc_currency_exchange" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "date" DATE,
    "from_currency" VARCHAR(140),
    "to_currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "for_buying" BOOLEAN NOT NULL DEFAULT FALSE,
    "for_selling" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_currency_exchange_from_currency" ON "doc_currency_exchange" ("from_currency");
CREATE INDEX IF NOT EXISTS "idx_currency_exchange_to_currency" ON "doc_currency_exchange" ("to_currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('currency_exchange', 'Currency Exchange', 'document', 'doc_currency_exchange', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customer Group (Grup Pelanggan)
CREATE TABLE IF NOT EXISTS "doc_customer_group" (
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
    "parent_customer_group" VARCHAR(140),
    "customer_group_name" VARCHAR(255),
    "default_price_list" VARCHAR(140),
    "payment_terms" VARCHAR(140),
    "old_parent" VARCHAR(140),
    "customer_tax_code" VARCHAR(255),
    "kode_pajak" VARCHAR(140) CHECK ("kode_pajak" IS NULL OR "kode_pajak" = '' OR "kode_pajak" IN ('1 - Kepada Pihak yang Bukan Pemungut PPN', '2 - Kepada Pemungut Bendaharawan', '3 - Kepada Pemungut Selain Bendaharawan', '4 - DPP Nilai Lain', '5 - Besaran Tertentu (Pasal 9A ayat (1) UU PPN)', '6 - Penyerahan Lainnya', '7 - Penyerahan yang PPN-nya Tidak Dipungut', '8 - Penyerahan yang PPN-nya Dibebaskan', '9 - Penyerahan Aktiva (Pasal 16D UU PPN)'))
);
CREATE INDEX IF NOT EXISTS "idx_customer_group_lft_rgt" ON "doc_customer_group" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_customer_group_parent_customer_group" ON "doc_customer_group" ("parent_customer_group");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_customer_group_customer_group_name" ON "doc_customer_group" ("customer_group_name") WHERE "customer_group_name" IS NOT NULL AND "customer_group_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_customer_group_default_price_list" ON "doc_customer_group" ("default_price_list");
CREATE INDEX IF NOT EXISTS "idx_customer_group_payment_terms" ON "doc_customer_group" ("payment_terms");
CREATE INDEX IF NOT EXISTS "idx_customer_group_old_parent" ON "doc_customer_group" ("old_parent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customer_group', 'Customer Group', 'tree', 'doc_customer_group', 15)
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
ALTER TABLE "doc_department" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_department" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_department";
CREATE POLICY "company_isolation" ON "doc_department"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('department', 'Department', 'tree', 'doc_department', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Designation (Jabatan)
CREATE TABLE IF NOT EXISTS "doc_designation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "designation_name" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_designation_designation_name" ON "doc_designation" ("designation_name") WHERE "designation_name" IS NOT NULL AND "designation_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('designation', 'Designation', 'document', 'doc_designation', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Driver (Pengemudi)
CREATE TABLE IF NOT EXISTS "doc_driver" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "full_name" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Suspended', 'Left')),
    "transporter" VARCHAR(140),
    "employee" VARCHAR(140),
    "cell_number" VARCHAR(255),
    "address" VARCHAR(140),
    "user" VARCHAR(140),
    "license_number" VARCHAR(255),
    "issuing_date" DATE,
    "expiry_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_driver_transporter" ON "doc_driver" ("transporter");
CREATE INDEX IF NOT EXISTS "idx_driver_employee" ON "doc_driver" ("employee");
CREATE INDEX IF NOT EXISTS "idx_driver_address" ON "doc_driver" ("address");
CREATE INDEX IF NOT EXISTS "idx_driver_user" ON "doc_driver" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('driver', 'Driver', 'document', 'doc_driver', 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Driving License Category (Driving License Kategori)
CREATE TABLE IF NOT EXISTS "doc_driving_license_category" (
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
    "class" VARCHAR(255),
    "description" VARCHAR(255),
    "issuing_date" DATE,
    "expiry_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_driving_license_category_parent_lookup" ON "doc_driving_license_category" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('driving_license_category', 'Driving License Category', 'child_table', 'doc_driving_license_category', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Digest (Email Digest)
CREATE TABLE IF NOT EXISTS "doc_email_digest" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('Daily', 'Weekly', 'Monthly')),
    "next_send" VARCHAR(255),
    "income" BOOLEAN NOT NULL DEFAULT FALSE,
    "expenses_booked" BOOLEAN NOT NULL DEFAULT FALSE,
    "income_year_to_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "expense_year_to_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "bank_balance" BOOLEAN NOT NULL DEFAULT FALSE,
    "credit_balance" BOOLEAN NOT NULL DEFAULT FALSE,
    "invoiced_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "payables" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_orders_to_bill" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_orders_to_bill" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_orders_to_deliver" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_orders_to_receive" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_invoice" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_invoice" BOOLEAN NOT NULL DEFAULT FALSE,
    "new_quotations" BOOLEAN NOT NULL DEFAULT FALSE,
    "pending_quotations" BOOLEAN NOT NULL DEFAULT FALSE,
    "issue" BOOLEAN NOT NULL DEFAULT FALSE,
    "project" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_orders_items_overdue" BOOLEAN NOT NULL DEFAULT FALSE,
    "calendar_events" BOOLEAN NOT NULL DEFAULT FALSE,
    "todo_list" BOOLEAN NOT NULL DEFAULT FALSE,
    "notifications" BOOLEAN NOT NULL DEFAULT FALSE,
    "add_quote" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_email_digest_company" ON "doc_email_digest" ("company");
ALTER TABLE "doc_email_digest" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_email_digest" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_email_digest";
CREATE POLICY "company_isolation" ON "doc_email_digest"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_digest', 'Email Digest', 'document', 'doc_email_digest', 43)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Digest Recipient (Email Digest Recipient)
CREATE TABLE IF NOT EXISTS "doc_email_digest_recipient" (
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
    "recipient" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_email_digest_recipient_parent_lookup" ON "doc_email_digest_recipient" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_email_digest_recipient_recipient" ON "doc_email_digest_recipient" ("recipient");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_digest_recipient', 'Email Digest Recipient', 'child_table', 'doc_email_digest_recipient', 1)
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
ALTER TABLE "doc_employee" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_employee" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_employee";
CREATE POLICY "company_isolation" ON "doc_employee"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee', 'Employee', 'tree', 'doc_employee', 109)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Employee Education (Karyawan Education)
CREATE TABLE IF NOT EXISTS "doc_employee_education" (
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
    "school_univ" TEXT,
    "qualification" VARCHAR(255),
    "level" VARCHAR(140) CHECK ("level" IS NULL OR "level" = '' OR "level" IN ('Graduate', 'Post Graduate', 'Under Graduate')),
    "year_of_passing" BIGINT NOT NULL DEFAULT 0,
    "class_per" VARCHAR(255),
    "maj_opt_subj" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_employee_education_parent_lookup" ON "doc_employee_education" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee_education', 'Employee Education', 'child_table', 'doc_employee_education', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Employee External Work History (Karyawan External Kerja Riwayat)
CREATE TABLE IF NOT EXISTS "doc_employee_external_work_history" (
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
    "company_name" VARCHAR(255),
    "designation" VARCHAR(255),
    "salary" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "address" TEXT,
    "contact" VARCHAR(255),
    "total_experience" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_employee_external_work_history_parent_lookup" ON "doc_employee_external_work_history" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee_external_work_history', 'Employee External Work History', 'child_table', 'doc_employee_external_work_history', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Employee Group (Karyawan Grup)
CREATE TABLE IF NOT EXISTS "doc_employee_group" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "employee_group_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_employee_group_employee_group_name" ON "doc_employee_group" ("employee_group_name") WHERE "employee_group_name" IS NOT NULL AND "employee_group_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee_group', 'Employee Group', 'document', 'doc_employee_group', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Employee Group Table (Karyawan Grup Tabel)
CREATE TABLE IF NOT EXISTS "doc_employee_group_table" (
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
    "employee" VARCHAR(140),
    "employee_name" VARCHAR(255),
    "user_id" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_employee_group_table_parent_lookup" ON "doc_employee_group_table" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_employee_group_table_employee" ON "doc_employee_group_table" ("employee");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee_group_table', 'Employee Group Table', 'child_table', 'doc_employee_group_table', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Employee Internal Work History (Karyawan Internal Kerja Riwayat)
CREATE TABLE IF NOT EXISTS "doc_employee_internal_work_history" (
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
    "branch" VARCHAR(140),
    "department" VARCHAR(140),
    "designation" VARCHAR(140),
    "from_date" DATE,
    "to_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_employee_internal_work_history_parent_lookup" ON "doc_employee_internal_work_history" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_employee_internal_work_history_branch" ON "doc_employee_internal_work_history" ("branch");
CREATE INDEX IF NOT EXISTS "idx_employee_internal_work_history_department" ON "doc_employee_internal_work_history" ("department");
CREATE INDEX IF NOT EXISTS "idx_employee_internal_work_history_designation" ON "doc_employee_internal_work_history" ("designation");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('employee_internal_work_history', 'Employee Internal Work History', 'child_table', 'doc_employee_internal_work_history', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Global Defaults (global_defaults) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('global_defaults', 'Global Defaults', 'single', NULL, 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Holiday (Hari Libur)
CREATE TABLE IF NOT EXISTS "doc_holiday" (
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
    "holiday_date" DATE,
    "weekly_off" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "is_half_day" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_holiday_parent_lookup" ON "doc_holiday" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('holiday', 'Holiday', 'child_table', 'doc_holiday', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Holiday List (Daftar Hari Libur)
CREATE TABLE IF NOT EXISTS "doc_holiday_list" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "holiday_list_name" VARCHAR(255),
    "from_date" DATE,
    "to_date" DATE,
    "total_holidays" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weekly_off" VARCHAR(140) CHECK ("weekly_off" IS NULL OR "weekly_off" = '' OR "weekly_off" IN ('Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday')),
    "is_half_day" BOOLEAN NOT NULL DEFAULT FALSE,
    "country" VARCHAR(255),
    "subdivision" VARCHAR(255),
    "color" VARCHAR(16)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_holiday_list_holiday_list_name" ON "doc_holiday_list" ("holiday_list_name") WHERE "holiday_list_name" IS NOT NULL AND "holiday_list_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('holiday_list', 'Holiday List', 'document', 'doc_holiday_list', 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Incoterm (Incoterm)
CREATE TABLE IF NOT EXISTS "doc_incoterm" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code" VARCHAR(255),
    "title" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_incoterm_code" ON "doc_incoterm" ("code") WHERE "code" IS NOT NULL AND "code" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('incoterm', 'Incoterm', 'document', 'doc_incoterm', 3)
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

-- DocType: Party Type (Pihak Tipe)
CREATE TABLE IF NOT EXISTS "doc_party_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "party_type" VARCHAR(140),
    "account_type" VARCHAR(140) CHECK ("account_type" IS NULL OR "account_type" = '' OR "account_type" IN ('Payable', 'Receivable'))
);
CREATE INDEX IF NOT EXISTS "idx_party_type_party_type" ON "doc_party_type" ("party_type");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_party_type_party_type" ON "doc_party_type" ("party_type") WHERE "party_type" IS NOT NULL AND "party_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('party_type', 'Party Type', 'document', 'doc_party_type', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quotation Lost Reason (Penawaran Hilang Alasan)
CREATE TABLE IF NOT EXISTS "doc_quotation_lost_reason" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "order_lost_reason" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quotation_lost_reason_order_lost_reason" ON "doc_quotation_lost_reason" ("order_lost_reason") WHERE "order_lost_reason" IS NOT NULL AND "order_lost_reason" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quotation_lost_reason', 'Quotation Lost Reason', 'document', 'doc_quotation_lost_reason', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quotation Lost Reason Detail (Penawaran Hilang Alasan Rincian)
CREATE TABLE IF NOT EXISTS "doc_quotation_lost_reason_detail" (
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
    "lost_reason" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_quotation_lost_reason_detail_parent_lookup" ON "doc_quotation_lost_reason_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quotation_lost_reason_detail_lost_reason" ON "doc_quotation_lost_reason_detail" ("lost_reason");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quotation_lost_reason_detail', 'Quotation Lost Reason Detail', 'child_table', 'doc_quotation_lost_reason_detail', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Partner (Penjualan Mitra)
CREATE TABLE IF NOT EXISTS "doc_sales_partner" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "partner_name" VARCHAR(255),
    "partner_type" VARCHAR(140),
    "territory" VARCHAR(140),
    "commission_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "show_in_website" BOOLEAN NOT NULL DEFAULT FALSE,
    "referral_code" VARCHAR(255),
    "route" VARCHAR(255),
    "logo" TEXT,
    "partner_website" VARCHAR(255),
    "introduction" TEXT,
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sales_partner_partner_name" ON "doc_sales_partner" ("partner_name") WHERE "partner_name" IS NOT NULL AND "partner_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_sales_partner_partner_type" ON "doc_sales_partner" ("partner_type");
CREATE INDEX IF NOT EXISTS "idx_sales_partner_territory" ON "doc_sales_partner" ("territory");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sales_partner_referral_code" ON "doc_sales_partner" ("referral_code") WHERE "referral_code" IS NOT NULL AND "referral_code" <> '';
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sales_partner_route" ON "doc_sales_partner" ("route") WHERE "route" IS NOT NULL AND "route" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_partner', 'Sales Partner', 'document', 'doc_sales_partner', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Person (Tenaga Penjual)
CREATE TABLE IF NOT EXISTS "doc_sales_person" (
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
    "parent_sales_person" VARCHAR(140),
    "sales_person_name" VARCHAR(255),
    "commission_rate" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "employee" VARCHAR(140),
    "department" VARCHAR(140),
    "old_parent" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_sales_person_lft_rgt" ON "doc_sales_person" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_sales_person_parent_sales_person" ON "doc_sales_person" ("parent_sales_person");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sales_person_sales_person_name" ON "doc_sales_person" ("sales_person_name") WHERE "sales_person_name" IS NOT NULL AND "sales_person_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_sales_person_employee" ON "doc_sales_person" ("employee");
CREATE INDEX IF NOT EXISTS "idx_sales_person_department" ON "doc_sales_person" ("department");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_person', 'Sales Person', 'tree', 'doc_sales_person', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Group (Grup Pemasok)
CREATE TABLE IF NOT EXISTS "doc_supplier_group" (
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
    "parent_supplier_group" VARCHAR(140),
    "supplier_group_name" VARCHAR(255),
    "payment_terms" VARCHAR(140),
    "old_parent" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_group_lft_rgt" ON "doc_supplier_group" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_supplier_group_parent_supplier_group" ON "doc_supplier_group" ("parent_supplier_group");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_group_supplier_group_name" ON "doc_supplier_group" ("supplier_group_name") WHERE "supplier_group_name" IS NOT NULL AND "supplier_group_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_supplier_group_payment_terms" ON "doc_supplier_group" ("payment_terms");
CREATE INDEX IF NOT EXISTS "idx_supplier_group_old_parent" ON "doc_supplier_group" ("old_parent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_group', 'Supplier Group', 'tree', 'doc_supplier_group', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Target Detail (Target Rincian)
CREATE TABLE IF NOT EXISTS "doc_target_detail" (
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
    "item_group" VARCHAR(140),
    "fiscal_year" VARCHAR(140),
    "target_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "target_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distribution_id" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_target_detail_parent_lookup" ON "doc_target_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_target_detail_item_group" ON "doc_target_detail" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_target_detail_fiscal_year" ON "doc_target_detail" ("fiscal_year");
CREATE INDEX IF NOT EXISTS "idx_target_detail_distribution_id" ON "doc_target_detail" ("distribution_id");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('target_detail', 'Target Detail', 'child_table', 'doc_target_detail', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Terms and Conditions (Syarat & Ketentuan)
CREATE TABLE IF NOT EXISTS "doc_terms_and_conditions" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "copy_attachments_to_transaction" BOOLEAN NOT NULL DEFAULT FALSE,
    "selling" BOOLEAN NOT NULL DEFAULT FALSE,
    "buying" BOOLEAN NOT NULL DEFAULT FALSE,
    "terms" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_terms_and_conditions_title" ON "doc_terms_and_conditions" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('terms_and_conditions', 'Terms and Conditions', 'document', 'doc_terms_and_conditions', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Territory (Wilayah Pemasaran)
CREATE TABLE IF NOT EXISTS "doc_territory" (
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
    "parent_territory" VARCHAR(140),
    "territory_name" VARCHAR(255),
    "territory_manager" VARCHAR(140),
    "old_parent" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_territory_lft_rgt" ON "doc_territory" ("lft", "rgt");
CREATE INDEX IF NOT EXISTS "idx_territory_parent_territory" ON "doc_territory" ("parent_territory");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_territory_territory_name" ON "doc_territory" ("territory_name") WHERE "territory_name" IS NOT NULL AND "territory_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_territory_territory_manager" ON "doc_territory" ("territory_manager");
CREATE INDEX IF NOT EXISTS "idx_territory_old_parent" ON "doc_territory" ("old_parent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('territory', 'Territory', 'tree', 'doc_territory', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Transaction Deletion Record (Transaksi Deletion Rekaman)
CREATE TABLE IF NOT EXISTS "doc_transaction_deletion_record" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'Running', 'Failed', 'Completed', 'Cancelled')),
    "error_log" TEXT,
    "delete_bin_data_status" VARCHAR(140) CHECK ("delete_bin_data_status" IS NULL OR "delete_bin_data_status" = '' OR "delete_bin_data_status" IN ('Pending', 'Completed', 'Skipped')),
    "delete_leads_and_addresses_status" VARCHAR(140) CHECK ("delete_leads_and_addresses_status" IS NULL OR "delete_leads_and_addresses_status" = '' OR "delete_leads_and_addresses_status" IN ('Pending', 'Completed', 'Skipped')),
    "reset_company_default_values_status" VARCHAR(140) CHECK ("reset_company_default_values_status" IS NULL OR "reset_company_default_values_status" = '' OR "reset_company_default_values_status" IN ('Pending', 'Completed', 'Skipped')),
    "clear_notifications_status" VARCHAR(140) CHECK ("clear_notifications_status" IS NULL OR "clear_notifications_status" = '' OR "clear_notifications_status" IN ('Pending', 'Completed', 'Skipped')),
    "initialize_doctypes_table_status" VARCHAR(140) CHECK ("initialize_doctypes_table_status" IS NULL OR "initialize_doctypes_table_status" = '' OR "initialize_doctypes_table_status" IN ('Pending', 'Completed', 'Skipped')),
    "delete_transactions_status" VARCHAR(140) CHECK ("delete_transactions_status" IS NULL OR "delete_transactions_status" = '' OR "delete_transactions_status" IN ('Pending', 'Completed', 'Skipped')),
    "process_in_single_transaction" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_amended_from" ON "doc_transaction_deletion_record" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_company" ON "doc_transaction_deletion_record" ("company");
ALTER TABLE "doc_transaction_deletion_record" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_transaction_deletion_record" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_transaction_deletion_record";
CREATE POLICY "company_isolation" ON "doc_transaction_deletion_record"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('transaction_deletion_record', 'Transaction Deletion Record', 'submittable', 'doc_transaction_deletion_record', 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Transaction Deletion Record Item (Transaksi Deletion Rekaman Barang)
CREATE TABLE IF NOT EXISTS "doc_transaction_deletion_record_item" (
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
    "doctype_name" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_item_parent_lookup" ON "doc_transaction_deletion_record_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_item_doctype_name" ON "doc_transaction_deletion_record_item" ("doctype_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('transaction_deletion_record_item', 'Transaction Deletion Record Item', 'child_table', 'doc_transaction_deletion_record_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Transaction Deletion Record To Delete (Transaksi Deletion Rekaman ke Delete)
CREATE TABLE IF NOT EXISTS "doc_transaction_deletion_record_to_delete" (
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
    "doctype_name" VARCHAR(140),
    "company_field" VARCHAR(255),
    "document_count" BIGINT NOT NULL DEFAULT 0,
    "child_doctypes" TEXT,
    "deleted" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_to_delete_parent_lookup" ON "doc_transaction_deletion_record_to_delete" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_to_delete_doctype_name" ON "doc_transaction_deletion_record_to_delete" ("doctype_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('transaction_deletion_record_to_delete', 'Transaction Deletion Record To Delete', 'child_table', 'doc_transaction_deletion_record_to_delete', 5)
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

-- DocType: UOM Conversion Factor (Satuan (UOM) Konversi Factor)
CREATE TABLE IF NOT EXISTS "doc_uom_conversion_factor" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "category" VARCHAR(140),
    "from_uom" VARCHAR(140),
    "to_uom" VARCHAR(140),
    "value" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_uom_conversion_factor_category" ON "doc_uom_conversion_factor" ("category");
CREATE INDEX IF NOT EXISTS "idx_uom_conversion_factor_from_uom" ON "doc_uom_conversion_factor" ("from_uom");
CREATE INDEX IF NOT EXISTS "idx_uom_conversion_factor_to_uom" ON "doc_uom_conversion_factor" ("to_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('uom_conversion_factor', 'UOM Conversion Factor', 'document', 'doc_uom_conversion_factor', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Vehicle (Kendaraan)
CREATE TABLE IF NOT EXISTS "doc_vehicle" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "license_plate" VARCHAR(255),
    "make" VARCHAR(255),
    "model" VARCHAR(255),
    "company" VARCHAR(140),
    "last_odometer" BIGINT NOT NULL DEFAULT 0,
    "acquisition_date" DATE,
    "location" VARCHAR(255),
    "chassis_no" VARCHAR(255),
    "vehicle_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "employee" VARCHAR(140),
    "insurance_company" VARCHAR(255),
    "policy_no" VARCHAR(255),
    "start_date" DATE,
    "end_date" DATE,
    "fuel_type" VARCHAR(140) CHECK ("fuel_type" IS NULL OR "fuel_type" = '' OR "fuel_type" IN ('Petrol', 'Diesel', 'Natural Gas', 'Electric')),
    "uom" VARCHAR(140),
    "carbon_check_date" DATE,
    "color" VARCHAR(255),
    "wheels" BIGINT NOT NULL DEFAULT 0,
    "doors" BIGINT NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_vehicle_license_plate" ON "doc_vehicle" ("license_plate") WHERE "license_plate" IS NOT NULL AND "license_plate" <> '';
CREATE INDEX IF NOT EXISTS "idx_vehicle_company" ON "doc_vehicle" ("company");
CREATE INDEX IF NOT EXISTS "idx_vehicle_employee" ON "doc_vehicle" ("employee");
CREATE INDEX IF NOT EXISTS "idx_vehicle_uom" ON "doc_vehicle" ("uom");
CREATE INDEX IF NOT EXISTS "idx_vehicle_amended_from" ON "doc_vehicle" ("amended_from");
ALTER TABLE "doc_vehicle" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_vehicle" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_vehicle";
CREATE POLICY "company_isolation" ON "doc_vehicle"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('vehicle', 'Vehicle', 'document', 'doc_vehicle', 28)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Website Item Group (Website Barang Grup)
CREATE TABLE IF NOT EXISTS "doc_website_item_group" (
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
    "item_group" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_website_item_group_parent_lookup" ON "doc_website_item_group" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_website_item_group_item_group" ON "doc_website_item_group" ("item_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('website_item_group', 'Website Item Group', 'child_table', 'doc_website_item_group', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_authorization_rule", "doc_branch", "doc_brand", "doc_company", "doc_currency_exchange", "doc_customer_group", "doc_department", "doc_designation", "doc_driver", "doc_driving_license_category", "doc_email_digest", "doc_email_digest_recipient", "doc_employee", "doc_employee_education", "doc_employee_external_work_history", "doc_employee_group", "doc_employee_group_table", "doc_employee_internal_work_history", "doc_holiday", "doc_holiday_list", "doc_incoterm", "doc_item_group", "doc_party_type", "doc_quotation_lost_reason", "doc_quotation_lost_reason_detail", "doc_sales_partner", "doc_sales_person", "doc_supplier_group", "doc_target_detail", "doc_terms_and_conditions", "doc_territory", "doc_transaction_deletion_record", "doc_transaction_deletion_record_item", "doc_transaction_deletion_record_to_delete", "doc_uom", "doc_uom_conversion_factor", "doc_vehicle", "doc_website_item_group" TO "countimo_app";
    END IF;
END $$;
