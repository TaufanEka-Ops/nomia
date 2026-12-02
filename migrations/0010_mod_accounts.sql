-- Countimo Clean-Room Migration 0010: Module Accounts (179 physical, 12 single, 0 virtual)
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
ALTER TABLE "doc_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_account";
CREATE POLICY "company_isolation" ON "doc_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('account', 'Account', 'tree', 'doc_account', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Account Category (Kategori Akun)
CREATE TABLE IF NOT EXISTS "doc_account_category" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "account_category_name" VARCHAR(255),
    "root_type" VARCHAR(140) CHECK ("root_type" IS NULL OR "root_type" = '' OR "root_type" IN ('Asset', 'Liability', 'Income', 'Expense', 'Equity')),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_account_category_account_category_name" ON "doc_account_category" ("account_category_name") WHERE "account_category_name" IS NOT NULL AND "account_category_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('account_category', 'Account Category', 'document', 'doc_account_category', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Account Closing Balance (Akun Penutupan Saldo)
CREATE TABLE IF NOT EXISTS "doc_account_closing_balance" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "closing_date" DATE,
    "account" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "debit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reporting_currency_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit_in_reporting_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_in_reporting_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_currency" VARCHAR(140),
    "debit_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "credit_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "project" VARCHAR(140),
    "company" VARCHAR(140),
    "finance_book" VARCHAR(140),
    "period_closing_voucher" VARCHAR(140),
    "is_period_closing_voucher_entry" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_account" ON "doc_account_closing_balance" ("account");
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_cost_center" ON "doc_account_closing_balance" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_account_currency" ON "doc_account_closing_balance" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_project" ON "doc_account_closing_balance" ("project");
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_company" ON "doc_account_closing_balance" ("company");
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_finance_book" ON "doc_account_closing_balance" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_account_closing_balance_period_closing_voucher" ON "doc_account_closing_balance" ("period_closing_voucher");
ALTER TABLE "doc_account_closing_balance" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_account_closing_balance" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_account_closing_balance";
CREATE POLICY "company_isolation" ON "doc_account_closing_balance"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('account_closing_balance', 'Account Closing Balance', 'document', 'doc_account_closing_balance', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Accounting Dimension (Dimensi Akuntansi)
CREATE TABLE IF NOT EXISTS "doc_accounting_dimension" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "label" VARCHAR(255),
    "fieldname" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_document_type" ON "doc_accounting_dimension" ("document_type");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_accounting_dimension_label" ON "doc_accounting_dimension" ("label") WHERE "label" IS NOT NULL AND "label" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('accounting_dimension', 'Accounting Dimension', 'document', 'doc_accounting_dimension', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Accounting Dimension Detail (Akuntansi Dimensi Rincian)
CREATE TABLE IF NOT EXISTS "doc_accounting_dimension_detail" (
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
    "reference_document" VARCHAR(140),
    "default_dimension" VARCHAR(140),
    "mandatory_for_bs" BOOLEAN NOT NULL DEFAULT FALSE,
    "mandatory_for_pl" BOOLEAN NOT NULL DEFAULT FALSE,
    "automatically_post_balancing_accounting_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "offsetting_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_detail_parent_lookup" ON "doc_accounting_dimension_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_detail_company" ON "doc_accounting_dimension_detail" ("company");
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_detail_reference_document" ON "doc_accounting_dimension_detail" ("reference_document");
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_detail_offsetting_account" ON "doc_accounting_dimension_detail" ("offsetting_account");
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_detail_reference_document_def_c3d0cbf8" ON "doc_accounting_dimension_detail" ("reference_document", "default_dimension");
ALTER TABLE "doc_accounting_dimension_detail" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_accounting_dimension_detail" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_accounting_dimension_detail";
CREATE POLICY "company_isolation" ON "doc_accounting_dimension_detail"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('accounting_dimension_detail', 'Accounting Dimension Detail', 'child_table', 'doc_accounting_dimension_detail', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Accounting Dimension Filter (Akuntansi Dimensi Filter)
CREATE TABLE IF NOT EXISTS "doc_accounting_dimension_filter" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "accounting_dimension" VARCHAR(140),
    "fieldname" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "apply_restriction_on_values" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_or_restrict" VARCHAR(140) CHECK ("allow_or_restrict" IS NULL OR "allow_or_restrict" = '' OR "allow_or_restrict" IN ('Allow', 'Restrict'))
);
CREATE INDEX IF NOT EXISTS "idx_accounting_dimension_filter_company" ON "doc_accounting_dimension_filter" ("company");
ALTER TABLE "doc_accounting_dimension_filter" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_accounting_dimension_filter" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_accounting_dimension_filter";
CREATE POLICY "company_isolation" ON "doc_accounting_dimension_filter"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('accounting_dimension_filter', 'Accounting Dimension Filter', 'document', 'doc_accounting_dimension_filter', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Accounting Period (Akuntansi Periode)
CREATE TABLE IF NOT EXISTS "doc_accounting_period" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "period_name" VARCHAR(255),
    "start_date" DATE,
    "end_date" DATE,
    "company" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "exempted_role" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_accounting_period_period_name" ON "doc_accounting_period" ("period_name") WHERE "period_name" IS NOT NULL AND "period_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_accounting_period_company" ON "doc_accounting_period" ("company");
CREATE INDEX IF NOT EXISTS "idx_accounting_period_exempted_role" ON "doc_accounting_period" ("exempted_role");
ALTER TABLE "doc_accounting_period" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_accounting_period" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_accounting_period";
CREATE POLICY "company_isolation" ON "doc_accounting_period"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('accounting_period', 'Accounting Period', 'document', 'doc_accounting_period', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Accounts Settings (accounts_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('accounts_settings', 'Accounts Settings', 'single', NULL, 112)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Advance Payment Ledger Entry (Uang Muka Pembayaran Buku Besar Entri)
CREATE TABLE IF NOT EXISTS "doc_advance_payment_ledger_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "against_voucher_type" VARCHAR(140),
    "against_voucher_no" VARCHAR(140),
    "currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "event" VARCHAR(255),
    "delinked" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_advance_payment_ledger_entry_company" ON "doc_advance_payment_ledger_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_advance_payment_ledger_entry_voucher_type" ON "doc_advance_payment_ledger_entry" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_advance_payment_ledger_entry_against_voucher_type" ON "doc_advance_payment_ledger_entry" ("against_voucher_type");
CREATE INDEX IF NOT EXISTS "idx_advance_payment_ledger_entry_currency" ON "doc_advance_payment_ledger_entry" ("currency");
CREATE INDEX IF NOT EXISTS "idx_advance_payment_ledger_entry_voucher_type_voucher_no" ON "doc_advance_payment_ledger_entry" ("voucher_type", "voucher_no");
CREATE INDEX IF NOT EXISTS "idx_advance_payment_ledger_entry_against_voucher_type__99b7962b" ON "doc_advance_payment_ledger_entry" ("against_voucher_type", "against_voucher_no");
ALTER TABLE "doc_advance_payment_ledger_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_advance_payment_ledger_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_advance_payment_ledger_entry";
CREATE POLICY "company_isolation" ON "doc_advance_payment_ledger_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('advance_payment_ledger_entry', 'Advance Payment Ledger Entry', 'document', 'doc_advance_payment_ledger_entry', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Advance Taxes and Charges (Uang Muka Pajak & Biaya)
CREATE TABLE IF NOT EXISTS "doc_advance_taxes_and_charges" (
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
    "add_deduct_tax" VARCHAR(140) CHECK ("add_deduct_tax" IS NULL OR "add_deduct_tax" = '' OR "add_deduct_tax" IN ('Add', 'Deduct')),
    "charge_type" VARCHAR(140) CHECK ("charge_type" IS NULL OR "charge_type" = '' OR "charge_type" IN ('Actual', 'On Paid Amount', 'On Previous Row Amount', 'On Previous Row Total')),
    "row_id" VARCHAR(255),
    "account_head" VARCHAR(140),
    "description" TEXT,
    "included_in_paid_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_by_item_tax_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_tax_withholding_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_advance_taxes_and_charges_parent_lookup" ON "doc_advance_taxes_and_charges" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_advance_taxes_and_charges_account_head" ON "doc_advance_taxes_and_charges" ("account_head");
CREATE INDEX IF NOT EXISTS "idx_advance_taxes_and_charges_cost_center" ON "doc_advance_taxes_and_charges" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_advance_taxes_and_charges_project" ON "doc_advance_taxes_and_charges" ("project");
CREATE INDEX IF NOT EXISTS "idx_advance_taxes_and_charges_currency" ON "doc_advance_taxes_and_charges" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('advance_taxes_and_charges', 'Advance Taxes and Charges', 'child_table', 'doc_advance_taxes_and_charges', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Allowed Dimension (Diizinkan Dimensi)
CREATE TABLE IF NOT EXISTS "doc_allowed_dimension" (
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
    "accounting_dimension" VARCHAR(140),
    "dimension_value" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_allowed_dimension_parent_lookup" ON "doc_allowed_dimension" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_allowed_dimension_accounting_dimension" ON "doc_allowed_dimension" ("accounting_dimension");
CREATE INDEX IF NOT EXISTS "idx_allowed_dimension_accounting_dimension_dimension_value" ON "doc_allowed_dimension" ("accounting_dimension", "dimension_value");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('allowed_dimension', 'Allowed Dimension', 'child_table', 'doc_allowed_dimension', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Allowed To Transact With (Diizinkan ke Transact dengan)
CREATE TABLE IF NOT EXISTS "doc_allowed_to_transact_with" (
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
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_allowed_to_transact_with_parent_lookup" ON "doc_allowed_to_transact_with" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_allowed_to_transact_with_company" ON "doc_allowed_to_transact_with" ("company");
ALTER TABLE "doc_allowed_to_transact_with" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_allowed_to_transact_with" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_allowed_to_transact_with";
CREATE POLICY "company_isolation" ON "doc_allowed_to_transact_with"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('allowed_to_transact_with', 'Allowed To Transact With', 'child_table', 'doc_allowed_to_transact_with', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Applicable On Account (Applicable pada Akun)
CREATE TABLE IF NOT EXISTS "doc_applicable_on_account" (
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
    "applicable_on_account" VARCHAR(140),
    "is_mandatory" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_applicable_on_account_parent_lookup" ON "doc_applicable_on_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_applicable_on_account_applicable_on_account" ON "doc_applicable_on_account" ("applicable_on_account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('applicable_on_account', 'Applicable On Account', 'child_table', 'doc_applicable_on_account', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank (Bank)
CREATE TABLE IF NOT EXISTS "doc_bank" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "bank_name" VARCHAR(255),
    "swift_number" VARCHAR(255),
    "website" VARCHAR(255),
    "plaid_access_token" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_bank_name" ON "doc_bank" ("bank_name") WHERE "bank_name" IS NOT NULL AND "bank_name" <> '';
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_swift_number" ON "doc_bank" ("swift_number") WHERE "swift_number" IS NOT NULL AND "swift_number" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank', 'Bank', 'document', 'doc_bank', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Account (Rekening Bank)
CREATE TABLE IF NOT EXISTS "doc_bank_account" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "account_name" VARCHAR(255),
    "account" VARCHAR(140),
    "bank" VARCHAR(140),
    "account_type" VARCHAR(140),
    "account_subtype" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_company_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "is_credit_card" BOOLEAN NOT NULL DEFAULT FALSE,
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "iban" VARCHAR(255),
    "branch_code" VARCHAR(255),
    "bank_account_no" VARCHAR(255),
    "statement_password" BYTEA,
    "integration_id" VARCHAR(255),
    "last_integration_date" DATE,
    "mask" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_bank_account_account" ON "doc_bank_account" ("account");
CREATE INDEX IF NOT EXISTS "idx_bank_account_bank" ON "doc_bank_account" ("bank");
CREATE INDEX IF NOT EXISTS "idx_bank_account_account_type" ON "doc_bank_account" ("account_type");
CREATE INDEX IF NOT EXISTS "idx_bank_account_account_subtype" ON "doc_bank_account" ("account_subtype");
CREATE INDEX IF NOT EXISTS "idx_bank_account_company" ON "doc_bank_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_bank_account_party_type" ON "doc_bank_account" ("party_type");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_account_integration_id" ON "doc_bank_account" ("integration_id") WHERE "integration_id" IS NOT NULL AND "integration_id" <> '';
CREATE INDEX IF NOT EXISTS "idx_bank_account_party_type_party" ON "doc_bank_account" ("party_type", "party");
ALTER TABLE "doc_bank_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bank_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bank_account";
CREATE POLICY "company_isolation" ON "doc_bank_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_account', 'Bank Account', 'document', 'doc_bank_account', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Account Balance (Bank Akun Saldo)
CREATE TABLE IF NOT EXISTS "doc_bank_account_balance" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "bank_account" VARCHAR(140),
    "date" DATE,
    "balance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_bank_account_balance_bank_account" ON "doc_bank_account_balance" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_bank_account_balance_company" ON "doc_bank_account_balance" ("company");
ALTER TABLE "doc_bank_account_balance" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bank_account_balance" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bank_account_balance";
CREATE POLICY "company_isolation" ON "doc_bank_account_balance"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_account_balance', 'Bank Account Balance', 'document', 'doc_bank_account_balance', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Account Subtype (Bank Akun Subtype)
CREATE TABLE IF NOT EXISTS "doc_bank_account_subtype" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "account_subtype" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_account_subtype_account_subtype" ON "doc_bank_account_subtype" ("account_subtype") WHERE "account_subtype" IS NOT NULL AND "account_subtype" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_account_subtype', 'Bank Account Subtype', 'document', 'doc_bank_account_subtype', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Account Type (Bank Akun Tipe)
CREATE TABLE IF NOT EXISTS "doc_bank_account_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "account_type" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_account_type_account_type" ON "doc_bank_account_type" ("account_type") WHERE "account_type" IS NOT NULL AND "account_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_account_type', 'Bank Account Type', 'document', 'doc_bank_account_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Bank Clearance (bank_clearance) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_clearance', 'Bank Clearance', 'single', NULL, 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Clearance Detail (Bank Kliring Rincian)
CREATE TABLE IF NOT EXISTS "doc_bank_clearance_detail" (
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
    "payment_document" VARCHAR(140),
    "payment_entry" VARCHAR(140),
    "against_account" VARCHAR(255),
    "amount" VARCHAR(255),
    "posting_date" DATE,
    "cheque_number" VARCHAR(255),
    "cheque_date" DATE,
    "clearance_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_bank_clearance_detail_parent_lookup" ON "doc_bank_clearance_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bank_clearance_detail_payment_document" ON "doc_bank_clearance_detail" ("payment_document");
CREATE INDEX IF NOT EXISTS "idx_bank_clearance_detail_payment_document_payment_entry" ON "doc_bank_clearance_detail" ("payment_document", "payment_entry");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_clearance_detail', 'Bank Clearance Detail', 'child_table', 'doc_bank_clearance_detail', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Guarantee (Bank Guarantee)
CREATE TABLE IF NOT EXISTS "doc_bank_guarantee" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "bg_type" VARCHAR(140) CHECK ("bg_type" IS NULL OR "bg_type" = '' OR "bg_type" IN ('Receiving', 'Providing')),
    "reference_doctype" VARCHAR(140),
    "reference_docname" VARCHAR(140),
    "customer" VARCHAR(140),
    "supplier" VARCHAR(140),
    "project" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "start_date" DATE,
    "validity" BIGINT NOT NULL DEFAULT 0,
    "end_date" DATE,
    "bank" VARCHAR(140),
    "bank_account" VARCHAR(140),
    "account" VARCHAR(140),
    "bank_account_no" VARCHAR(255),
    "iban" VARCHAR(255),
    "branch_code" VARCHAR(255),
    "swift_number" VARCHAR(255),
    "more_information" TEXT,
    "bank_guarantee_number" VARCHAR(255),
    "name_of_beneficiary" VARCHAR(255),
    "margin_money" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "fixed_deposit_number" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_amended_from" ON "doc_bank_guarantee" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_reference_doctype" ON "doc_bank_guarantee" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_customer" ON "doc_bank_guarantee" ("customer");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_supplier" ON "doc_bank_guarantee" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_project" ON "doc_bank_guarantee" ("project");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_bank" ON "doc_bank_guarantee" ("bank");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_bank_account" ON "doc_bank_guarantee" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_account" ON "doc_bank_guarantee" ("account");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_guarantee_bank_guarantee_number" ON "doc_bank_guarantee" ("bank_guarantee_number") WHERE "bank_guarantee_number" IS NOT NULL AND "bank_guarantee_number" <> '';
CREATE INDEX IF NOT EXISTS "idx_bank_guarantee_reference_doctype_reference_docname" ON "doc_bank_guarantee" ("reference_doctype", "reference_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_guarantee', 'Bank Guarantee', 'submittable', 'doc_bank_guarantee', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Bank Reconciliation Tool (bank_reconciliation_tool) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_reconciliation_tool', 'Bank Reconciliation Tool', 'single', NULL, 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Statement Import (Bank Laporan Impor)
CREATE TABLE IF NOT EXISTS "doc_bank_statement_import" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "bank_account" VARCHAR(140),
    "bank" VARCHAR(140),
    "import_mt940_fromat" BOOLEAN NOT NULL DEFAULT FALSE,
    "custom_delimiters" BOOLEAN NOT NULL DEFAULT FALSE,
    "delimiter_options" VARCHAR(255),
    "google_sheets_url" VARCHAR(255),
    "import_file" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Success', 'Partial Success', 'Error')),
    "template_options" TEXT,
    "use_csv_sniffer" BOOLEAN NOT NULL DEFAULT FALSE,
    "template_warnings" TEXT,
    "show_failed_logs" BOOLEAN NOT NULL DEFAULT FALSE,
    "reference_doctype" VARCHAR(140),
    "import_type" VARCHAR(140) CHECK ("import_type" IS NULL OR "import_type" = '' OR "import_type" IN ('Insert New Records', 'Update Existing Records')),
    "submit_after_import" BOOLEAN NOT NULL DEFAULT FALSE,
    "mute_emails" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_company" ON "doc_bank_statement_import" ("company");
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_bank_account" ON "doc_bank_statement_import" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_bank" ON "doc_bank_statement_import" ("bank");
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_reference_doctype" ON "doc_bank_statement_import" ("reference_doctype");
ALTER TABLE "doc_bank_statement_import" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bank_statement_import" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bank_statement_import";
CREATE POLICY "company_isolation" ON "doc_bank_statement_import"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_statement_import', 'Bank Statement Import', 'document', 'doc_bank_statement_import', 27)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Statement Import Log (Bank Laporan Impor Log)
CREATE TABLE IF NOT EXISTS "doc_bank_statement_import_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "bank_account" VARCHAR(140),
    "file" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Not Started', 'Completed')),
    "currency" VARCHAR(140),
    "number_of_transactions" BIGINT NOT NULL DEFAULT 0,
    "start_date" DATE,
    "end_date" DATE,
    "closing_balance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_debits" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_credits" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_debit_transactions" BIGINT NOT NULL DEFAULT 0,
    "total_credit_transactions" BIGINT NOT NULL DEFAULT 0,
    "detected_date_format" VARCHAR(255),
    "detected_amount_format" VARCHAR(140) CHECK ("detected_amount_format" IS NULL OR "detected_amount_format" = '' OR "detected_amount_format" IN ('Separate columns for withdrawal and deposit', 'Amount column has "CR"/"DR" values', 'Amount column has positive/negative values', 'Transaction type column has "CR"/"DR" values', 'Transaction type column has "Deposit"/"Withdrawal" values', 'Transaction type column has "C"/"D" values')),
    "detected_header_index" BIGINT NOT NULL DEFAULT 0,
    "detected_transaction_starting_index" BIGINT NOT NULL DEFAULT 0,
    "detected_transaction_ending_index" BIGINT NOT NULL DEFAULT 0,
    "pdf_tables" JSONB
);
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_log_bank_account" ON "doc_bank_statement_import_log" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_log_currency" ON "doc_bank_statement_import_log" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_statement_import_log', 'Bank Statement Import Log', 'document', 'doc_bank_statement_import_log', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Statement Import Log Column Map (Bank Laporan Impor Log Kolom Map)
CREATE TABLE IF NOT EXISTS "doc_bank_statement_import_log_column_map" (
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
    "header_text" VARCHAR(255),
    "index" BIGINT NOT NULL DEFAULT 0,
    "maps_to" VARCHAR(140) CHECK ("maps_to" IS NULL OR "maps_to" = '' OR "maps_to" IN ('Do not import', 'Date', 'Withdrawal', 'Deposit', 'Amount', 'Description', 'Reference', 'Transaction Type', 'Debit/Credit', 'Balance', 'Included Fee', 'Excluded Fee', 'Party Name/Account Holder', 'Party Account No.', 'Party IBAN')),
    "variable" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_bank_statement_import_log_column_map_parent_lookup" ON "doc_bank_statement_import_log_column_map" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_statement_import_log_column_map', 'Bank Statement Import Log Column Map', 'child_table', 'doc_bank_statement_import_log_column_map', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Transaction (Bank Transaksi)
CREATE TABLE IF NOT EXISTS "doc_bank_transaction" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "date" DATE,
    "is_rule_evaluated" BOOLEAN NOT NULL DEFAULT FALSE,
    "matched_transaction_rule" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Settled', 'Unreconciled', 'Reconciled', 'Cancelled')),
    "bank_account" VARCHAR(140),
    "company" VARCHAR(140),
    "deposit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "withdrawal" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "description" TEXT,
    "reference_number" TEXT,
    "transaction_id" VARCHAR(255),
    "transaction_type" VARCHAR(255),
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "unallocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "bank_party_name" VARCHAR(255),
    "bank_party_account_number" VARCHAR(255),
    "bank_party_iban" VARCHAR(255),
    "included_fee" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "excluded_fee" NUMERIC(21,9) NOT NULL DEFAULT 0,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_amended_from" ON "doc_bank_transaction" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_matched_transaction_rule" ON "doc_bank_transaction" ("matched_transaction_rule");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_bank_account" ON "doc_bank_transaction" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_company" ON "doc_bank_transaction" ("company");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_currency" ON "doc_bank_transaction" ("currency");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_party_type" ON "doc_bank_transaction" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_party_type_party" ON "doc_bank_transaction" ("party_type", "party");
ALTER TABLE "doc_bank_transaction" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bank_transaction" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bank_transaction";
CREATE POLICY "company_isolation" ON "doc_bank_transaction"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_transaction', 'Bank Transaction', 'submittable', 'doc_bank_transaction', 37)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Transaction Mapping (Bank Transaksi Pemetaan)
CREATE TABLE IF NOT EXISTS "doc_bank_transaction_mapping" (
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
    "bank_transaction_field" VARCHAR(140),
    "file_field" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_mapping_parent_lookup" ON "doc_bank_transaction_mapping" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_transaction_mapping', 'Bank Transaction Mapping', 'child_table', 'doc_bank_transaction_mapping', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Transaction Payments (Bank Transaksi Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_bank_transaction_payments" (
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
    "payment_document" VARCHAR(140),
    "payment_entry" VARCHAR(140),
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "clearance_date" DATE,
    "reconciliation_type" VARCHAR(140) CHECK ("reconciliation_type" IS NULL OR "reconciliation_type" = '' OR "reconciliation_type" IN ('Matched', 'Voucher Created'))
);
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_payments_parent_lookup" ON "doc_bank_transaction_payments" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_payments_payment_document" ON "doc_bank_transaction_payments" ("payment_document");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_payments_payment_document_payment_entry" ON "doc_bank_transaction_payments" ("payment_document", "payment_entry");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_transaction_payments', 'Bank Transaction Payments', 'child_table', 'doc_bank_transaction_payments', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Transaction Rule (Bank Transaksi Aturan)
CREATE TABLE IF NOT EXISTS "doc_bank_transaction_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "rule_name" VARCHAR(255),
    "transaction_type" VARCHAR(140) CHECK ("transaction_type" IS NULL OR "transaction_type" = '' OR "transaction_type" IN ('Any', 'Withdrawal', 'Deposit')),
    "priority" BIGINT NOT NULL DEFAULT 0,
    "min_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rule_description" TEXT,
    "company" VARCHAR(140),
    "classify_as" VARCHAR(140) CHECK ("classify_as" IS NULL OR "classify_as" = '' OR "classify_as" IN ('Bank Entry', 'Payment Entry', 'Transfer')),
    "account" VARCHAR(140),
    "bank_entry_type" VARCHAR(140) CHECK ("bank_entry_type" IS NULL OR "bank_entry_type" = '' OR "bank_entry_type" IN ('Single Account', 'Multiple Accounts')),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bank_transaction_rule_rule_name" ON "doc_bank_transaction_rule" ("rule_name") WHERE "rule_name" IS NOT NULL AND "rule_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_company" ON "doc_bank_transaction_rule" ("company");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_account" ON "doc_bank_transaction_rule" ("account");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_party_type" ON "doc_bank_transaction_rule" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_party_type_party" ON "doc_bank_transaction_rule" ("party_type", "party");
ALTER TABLE "doc_bank_transaction_rule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bank_transaction_rule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bank_transaction_rule";
CREATE POLICY "company_isolation" ON "doc_bank_transaction_rule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_transaction_rule', 'Bank Transaction Rule', 'document', 'doc_bank_transaction_rule', 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Transaction Rule Accounts (Bank Transaksi Aturan Akuntansi)
CREATE TABLE IF NOT EXISTS "doc_bank_transaction_rule_accounts" (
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
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "debit" VARCHAR(255),
    "credit" VARCHAR(255),
    "user_remark" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_accounts_parent_lookup" ON "doc_bank_transaction_rule_accounts" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_accounts_account" ON "doc_bank_transaction_rule_accounts" ("account");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_accounts_party_type" ON "doc_bank_transaction_rule_accounts" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_accounts_party_type_party" ON "doc_bank_transaction_rule_accounts" ("party_type", "party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_transaction_rule_accounts', 'Bank Transaction Rule Accounts', 'child_table', 'doc_bank_transaction_rule_accounts', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bank Transaction Rule Description Conditions (Bank Transaksi Aturan Deskripsi Ketentuan)
CREATE TABLE IF NOT EXISTS "doc_bank_transaction_rule_description_conditions" (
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
    "check" VARCHAR(140) CHECK ("check" IS NULL OR "check" = '' OR "check" IN ('Contains', 'Starts With', 'Ends With', 'Regex')),
    "value" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_bank_transaction_rule_description_conditions_parent_lookup" ON "doc_bank_transaction_rule_description_conditions" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bank_transaction_rule_description_conditions', 'Bank Transaction Rule Description Conditions', 'child_table', 'doc_bank_transaction_rule_description_conditions', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Bisect Accounting Statements (bisect_accounting_statements) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bisect_accounting_statements', 'Bisect Accounting Statements', 'single', NULL, 27)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bisect Nodes (Bisect Nodes)
CREATE TABLE IF NOT EXISTS "doc_bisect_nodes" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "root" VARCHAR(140),
    "left_child" VARCHAR(140),
    "right_child" VARCHAR(140),
    "period_from_date" TIMESTAMPTZ,
    "period_to_date" TIMESTAMPTZ,
    "difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "balance_sheet_summary" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "profit_loss_summary" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "generated" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_bisect_nodes_root" ON "doc_bisect_nodes" ("root");
CREATE INDEX IF NOT EXISTS "idx_bisect_nodes_left_child" ON "doc_bisect_nodes" ("left_child");
CREATE INDEX IF NOT EXISTS "idx_bisect_nodes_right_child" ON "doc_bisect_nodes" ("right_child");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bisect_nodes', 'Bisect Nodes', 'document', 'doc_bisect_nodes', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Budget (Anggaran)
CREATE TABLE IF NOT EXISTS "doc_budget" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "budget_against" VARCHAR(140) CHECK ("budget_against" IS NULL OR "budget_against" = '' OR "budget_against" IN ('Cost Center', 'Project')),
    "company" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "account" VARCHAR(140),
    "from_fiscal_year" VARCHAR(140),
    "to_fiscal_year" VARCHAR(140),
    "budget_start_date" DATE,
    "budget_end_date" DATE,
    "distribution_frequency" VARCHAR(140) CHECK ("distribution_frequency" IS NULL OR "distribution_frequency" = '' OR "distribution_frequency" IN ('Monthly', 'Quarterly', 'Half-Yearly', 'Yearly')),
    "budget_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distribute_equally" BOOLEAN NOT NULL DEFAULT FALSE,
    "budget_distribution_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "applicable_on_material_request" BOOLEAN NOT NULL DEFAULT FALSE,
    "action_if_annual_budget_exceeded_on_mr" VARCHAR(140) CHECK ("action_if_annual_budget_exceeded_on_mr" IS NULL OR "action_if_annual_budget_exceeded_on_mr" = '' OR "action_if_annual_budget_exceeded_on_mr" IN ('Stop', 'Warn', 'Ignore')),
    "action_if_accumulated_monthly_budget_exceeded_on_mr" VARCHAR(140) CHECK ("action_if_accumulated_monthly_budget_exceeded_on_mr" IS NULL OR "action_if_accumulated_monthly_budget_exceeded_on_mr" = '' OR "action_if_accumulated_monthly_budget_exceeded_on_mr" IN ('Stop', 'Warn', 'Ignore')),
    "applicable_on_purchase_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "action_if_annual_budget_exceeded_on_po" VARCHAR(140) CHECK ("action_if_annual_budget_exceeded_on_po" IS NULL OR "action_if_annual_budget_exceeded_on_po" = '' OR "action_if_annual_budget_exceeded_on_po" IN ('Stop', 'Warn', 'Ignore')),
    "action_if_accumulated_monthly_budget_exceeded_on_po" VARCHAR(140) CHECK ("action_if_accumulated_monthly_budget_exceeded_on_po" IS NULL OR "action_if_accumulated_monthly_budget_exceeded_on_po" = '' OR "action_if_accumulated_monthly_budget_exceeded_on_po" IN ('Stop', 'Warn', 'Ignore')),
    "applicable_on_booking_actual_expenses" BOOLEAN NOT NULL DEFAULT FALSE,
    "action_if_annual_budget_exceeded" VARCHAR(140) CHECK ("action_if_annual_budget_exceeded" IS NULL OR "action_if_annual_budget_exceeded" = '' OR "action_if_annual_budget_exceeded" IN ('Stop', 'Warn', 'Ignore')),
    "action_if_accumulated_monthly_budget_exceeded" VARCHAR(140) CHECK ("action_if_accumulated_monthly_budget_exceeded" IS NULL OR "action_if_accumulated_monthly_budget_exceeded" = '' OR "action_if_accumulated_monthly_budget_exceeded" IN ('Stop', 'Warn', 'Ignore')),
    "applicable_on_cumulative_expense" BOOLEAN NOT NULL DEFAULT FALSE,
    "action_if_annual_exceeded_on_cumulative_expense" VARCHAR(140) CHECK ("action_if_annual_exceeded_on_cumulative_expense" IS NULL OR "action_if_annual_exceeded_on_cumulative_expense" = '' OR "action_if_annual_exceeded_on_cumulative_expense" IN ('Stop', 'Warn', 'Ignore')),
    "action_if_accumulated_monthly_exceeded_on_cumulative_expense" VARCHAR(140) CHECK ("action_if_accumulated_monthly_exceeded_on_cumulative_expense" IS NULL OR "action_if_accumulated_monthly_exceeded_on_cumulative_expense" = '' OR "action_if_accumulated_monthly_exceeded_on_cumulative_expense" IN ('Stop', 'Warn', 'Ignore')),
    "revision_of" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_budget_amended_from" ON "doc_budget" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_budget_company" ON "doc_budget" ("company");
CREATE INDEX IF NOT EXISTS "idx_budget_cost_center" ON "doc_budget" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_budget_project" ON "doc_budget" ("project");
CREATE INDEX IF NOT EXISTS "idx_budget_account" ON "doc_budget" ("account");
CREATE INDEX IF NOT EXISTS "idx_budget_from_fiscal_year" ON "doc_budget" ("from_fiscal_year");
CREATE INDEX IF NOT EXISTS "idx_budget_to_fiscal_year" ON "doc_budget" ("to_fiscal_year");
ALTER TABLE "doc_budget" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_budget" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_budget";
CREATE POLICY "company_isolation" ON "doc_budget"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('budget', 'Budget', 'submittable', 'doc_budget', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Budget Account (Anggaran Akun)
CREATE TABLE IF NOT EXISTS "doc_budget_account" (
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
    "budget_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_budget_account_parent_lookup" ON "doc_budget_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_budget_account_account" ON "doc_budget_account" ("account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('budget_account', 'Budget Account', 'child_table', 'doc_budget_account', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Budget Distribution (Anggaran Distribusi)
CREATE TABLE IF NOT EXISTS "doc_budget_distribution" (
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
    "start_date" DATE,
    "end_date" DATE,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "percent" NUMERIC(9,4) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_budget_distribution_parent_lookup" ON "doc_budget_distribution" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('budget_distribution', 'Budget Distribution', 'child_table', 'doc_budget_distribution', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Campaign Item (Kampanye Barang)
CREATE TABLE IF NOT EXISTS "doc_campaign_item" (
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
    "campaign" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_campaign_item_parent_lookup" ON "doc_campaign_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_campaign_item_campaign" ON "doc_campaign_item" ("campaign");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('campaign_item', 'Campaign Item', 'child_table', 'doc_campaign_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Cashier Closing (Kasir Penutupan)
CREATE TABLE IF NOT EXISTS "doc_cashier_closing" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "user" VARCHAR(140),
    "date" DATE,
    "from_time" TIME,
    "time" TIME,
    "expense" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "custody" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returns" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_cashier_closing_amended_from" ON "doc_cashier_closing" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_cashier_closing_user" ON "doc_cashier_closing" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cashier_closing', 'Cashier Closing', 'submittable', 'doc_cashier_closing', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Cashier Closing Payments (Kasir Penutupan Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_cashier_closing_payments" (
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
    "mode_of_payment" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_cashier_closing_payments_parent_lookup" ON "doc_cashier_closing_payments" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_cashier_closing_payments_mode_of_payment" ON "doc_cashier_closing_payments" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cashier_closing_payments', 'Cashier Closing Payments', 'child_table', 'doc_cashier_closing_payments', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Chart of Accounts Importer (chart_of_accounts_importer) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('chart_of_accounts_importer', 'Chart of Accounts Importer', 'single', NULL, 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Cheque Print Template (Cek/Giro Cetak Templat)
CREATE TABLE IF NOT EXISTS "doc_cheque_print_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "has_print_format" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_format_creation" TIMESTAMPTZ,
    "bank_name" VARCHAR(255),
    "cheque_size" VARCHAR(140) CHECK ("cheque_size" IS NULL OR "cheque_size" = '' OR "cheque_size" IN ('Regular', 'A4')),
    "starting_position_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cheque_width" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cheque_height" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "scanned_cheque" TEXT,
    "is_account_payable" BOOLEAN NOT NULL DEFAULT FALSE,
    "acc_pay_dist_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "acc_pay_dist_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "message_to_show" VARCHAR(255),
    "date_dist_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "date_dist_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "payer_name_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "payer_name_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amt_in_words_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amt_in_words_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amt_in_word_width" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amt_in_words_line_spacing" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amt_in_figures_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amt_in_figures_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "acc_no_dist_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "acc_no_dist_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "signatory_from_top_edge" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "signatory_from_left_edge" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_cheque_print_template_bank_name" ON "doc_cheque_print_template" ("bank_name") WHERE "bank_name" IS NOT NULL AND "bank_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cheque_print_template', 'Cheque Print Template', 'document', 'doc_cheque_print_template', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Closed Document (Closed Dokumen)
CREATE TABLE IF NOT EXISTS "doc_closed_document" (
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
    "document_type" VARCHAR(140),
    "closed" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_closed_document_parent_lookup" ON "doc_closed_document" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_closed_document_document_type" ON "doc_closed_document" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('closed_document', 'Closed Document', 'child_table', 'doc_closed_document', 2)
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
ALTER TABLE "doc_cost_center" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_cost_center" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_cost_center";
CREATE POLICY "company_isolation" ON "doc_cost_center"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cost_center', 'Cost Center', 'tree', 'doc_cost_center', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Cost Center Allocation (Alokasi Pusat Biaya)
CREATE TABLE IF NOT EXISTS "doc_cost_center_allocation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "main_cost_center" VARCHAR(140),
    "company" VARCHAR(140),
    "valid_from" DATE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_cost_center_allocation_amended_from" ON "doc_cost_center_allocation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_cost_center_allocation_main_cost_center" ON "doc_cost_center_allocation" ("main_cost_center");
CREATE INDEX IF NOT EXISTS "idx_cost_center_allocation_company" ON "doc_cost_center_allocation" ("company");
ALTER TABLE "doc_cost_center_allocation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_cost_center_allocation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_cost_center_allocation";
CREATE POLICY "company_isolation" ON "doc_cost_center_allocation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cost_center_allocation', 'Cost Center Allocation', 'submittable', 'doc_cost_center_allocation', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Cost Center Allocation Percentage (Biaya Pusat Alokasi Persentase)
CREATE TABLE IF NOT EXISTS "doc_cost_center_allocation_percentage" (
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
    "cost_center" VARCHAR(140),
    "percentage" NUMERIC(9,4) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_cost_center_allocation_percentage_parent_lookup" ON "doc_cost_center_allocation_percentage" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_cost_center_allocation_percentage_cost_center" ON "doc_cost_center_allocation_percentage" ("cost_center");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('cost_center_allocation_percentage', 'Cost Center Allocation Percentage', 'child_table', 'doc_cost_center_allocation_percentage', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Coupon Code (Kode Kupon)
CREATE TABLE IF NOT EXISTS "doc_coupon_code" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "coupon_name" VARCHAR(255),
    "coupon_type" VARCHAR(140) CHECK ("coupon_type" IS NULL OR "coupon_type" = '' OR "coupon_type" IN ('Promotional', 'Gift Card')),
    "customer" VARCHAR(140),
    "coupon_code" VARCHAR(255),
    "from_external_ecomm_platform" BOOLEAN NOT NULL DEFAULT FALSE,
    "pricing_rule" VARCHAR(140),
    "valid_from" DATE,
    "valid_upto" DATE,
    "maximum_use" BIGINT NOT NULL DEFAULT 0,
    "used" BIGINT NOT NULL DEFAULT 0,
    "description" TEXT,
    "amended_from" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_coupon_code_coupon_name" ON "doc_coupon_code" ("coupon_name") WHERE "coupon_name" IS NOT NULL AND "coupon_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_coupon_code_customer" ON "doc_coupon_code" ("customer");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_coupon_code_coupon_code" ON "doc_coupon_code" ("coupon_code") WHERE "coupon_code" IS NOT NULL AND "coupon_code" <> '';
CREATE INDEX IF NOT EXISTS "idx_coupon_code_pricing_rule" ON "doc_coupon_code" ("pricing_rule");
CREATE INDEX IF NOT EXISTS "idx_coupon_code_amended_from" ON "doc_coupon_code" ("amended_from");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coupon_code', 'Coupon Code', 'document', 'doc_coupon_code', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Currency Exchange Settings (currency_exchange_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('currency_exchange_settings', 'Currency Exchange Settings', 'single', NULL, 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Currency Exchange Settings Details (Mata Uang Kurs Pengaturan Rincian)
CREATE TABLE IF NOT EXISTS "doc_currency_exchange_settings_details" (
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
    "key" VARCHAR(255),
    "value" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_currency_exchange_settings_details_parent_lookup" ON "doc_currency_exchange_settings_details" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('currency_exchange_settings_details', 'Currency Exchange Settings Details', 'child_table', 'doc_currency_exchange_settings_details', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Currency Exchange Settings Result (Mata Uang Kurs Pengaturan Result)
CREATE TABLE IF NOT EXISTS "doc_currency_exchange_settings_result" (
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
    "key" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_currency_exchange_settings_result_parent_lookup" ON "doc_currency_exchange_settings_result" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('currency_exchange_settings_result', 'Currency Exchange Settings Result', 'child_table', 'doc_currency_exchange_settings_result', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customer Group Item (Pelanggan Grup Barang)
CREATE TABLE IF NOT EXISTS "doc_customer_group_item" (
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
    "customer_group" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_customer_group_item_parent_lookup" ON "doc_customer_group_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_customer_group_item_customer_group" ON "doc_customer_group_item" ("customer_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customer_group_item', 'Customer Group Item', 'child_table', 'doc_customer_group_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customer Item (Pelanggan Barang)
CREATE TABLE IF NOT EXISTS "doc_customer_item" (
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
    "customer" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_customer_item_parent_lookup" ON "doc_customer_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_customer_item_customer" ON "doc_customer_item" ("customer");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customer_item', 'Customer Item', 'child_table', 'doc_customer_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Discounted Invoice (Discounted Faktur)
CREATE TABLE IF NOT EXISTS "doc_discounted_invoice" (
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
    "sales_invoice" VARCHAR(140),
    "customer" VARCHAR(140),
    "posting_date" DATE,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "debit_to" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_discounted_invoice_parent_lookup" ON "doc_discounted_invoice" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_discounted_invoice_sales_invoice" ON "doc_discounted_invoice" ("sales_invoice");
CREATE INDEX IF NOT EXISTS "idx_discounted_invoice_customer" ON "doc_discounted_invoice" ("customer");
CREATE INDEX IF NOT EXISTS "idx_discounted_invoice_debit_to" ON "doc_discounted_invoice" ("debit_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('discounted_invoice', 'Discounted Invoice', 'child_table', 'doc_discounted_invoice', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dunning (Pengingat Tunggakan)
CREATE TABLE IF NOT EXISTS "doc_dunning" (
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
    "company" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Resolved', 'Unresolved', 'Cancelled')),
    "superseded_by" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "dunning_type" VARCHAR(140),
    "rate_of_interest" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_interest" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "dunning_fee" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "dunning_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_dunning_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "spacer" VARCHAR(255),
    "total_outstanding" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "language" VARCHAR(140),
    "body_text" TEXT,
    "letter_head" VARCHAR(140),
    "closing_text" TEXT,
    "income_account" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "company_address" VARCHAR(140),
    "company_address_display" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_dunning_amended_from" ON "doc_dunning" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_dunning_customer" ON "doc_dunning" ("customer");
CREATE INDEX IF NOT EXISTS "idx_dunning_company" ON "doc_dunning" ("company");
CREATE INDEX IF NOT EXISTS "idx_dunning_superseded_by" ON "doc_dunning" ("superseded_by");
CREATE INDEX IF NOT EXISTS "idx_dunning_currency" ON "doc_dunning" ("currency");
CREATE INDEX IF NOT EXISTS "idx_dunning_dunning_type" ON "doc_dunning" ("dunning_type");
CREATE INDEX IF NOT EXISTS "idx_dunning_language" ON "doc_dunning" ("language");
CREATE INDEX IF NOT EXISTS "idx_dunning_letter_head" ON "doc_dunning" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_dunning_income_account" ON "doc_dunning" ("income_account");
CREATE INDEX IF NOT EXISTS "idx_dunning_cost_center" ON "doc_dunning" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_dunning_customer_address" ON "doc_dunning" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_dunning_contact_person" ON "doc_dunning" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_dunning_company_address" ON "doc_dunning" ("company_address");
ALTER TABLE "doc_dunning" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_dunning" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_dunning";
CREATE POLICY "company_isolation" ON "doc_dunning"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dunning', 'Dunning', 'submittable', 'doc_dunning', 55)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dunning Letter Text (Pengingat Tunggakan Surat Teks)
CREATE TABLE IF NOT EXISTS "doc_dunning_letter_text" (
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
    "language" VARCHAR(140),
    "is_default_language" BOOLEAN NOT NULL DEFAULT FALSE,
    "body_text" TEXT,
    "closing_text" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_dunning_letter_text_parent_lookup" ON "doc_dunning_letter_text" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_dunning_letter_text_language" ON "doc_dunning_letter_text" ("language");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dunning_letter_text', 'Dunning Letter Text', 'child_table', 'doc_dunning_letter_text', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dunning Type (Pengingat Tunggakan Tipe)
CREATE TABLE IF NOT EXISTS "doc_dunning_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "dunning_type" VARCHAR(255),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "dunning_fee" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_of_interest" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "income_account" VARCHAR(140),
    "cost_center" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_dunning_type_dunning_type" ON "doc_dunning_type" ("dunning_type") WHERE "dunning_type" IS NOT NULL AND "dunning_type" <> '';
CREATE INDEX IF NOT EXISTS "idx_dunning_type_company" ON "doc_dunning_type" ("company");
CREATE INDEX IF NOT EXISTS "idx_dunning_type_income_account" ON "doc_dunning_type" ("income_account");
CREATE INDEX IF NOT EXISTS "idx_dunning_type_cost_center" ON "doc_dunning_type" ("cost_center");
ALTER TABLE "doc_dunning_type" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_dunning_type" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_dunning_type";
CREATE POLICY "company_isolation" ON "doc_dunning_type"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dunning_type', 'Dunning Type', 'document', 'doc_dunning_type', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Exchange Rate Revaluation (Kurs Tarif Penilaian Ulang)
CREATE TABLE IF NOT EXISTS "doc_exchange_rate_revaluation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "posting_date" DATE,
    "rounding_loss_allowance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "gain_loss_unbooked" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gain_loss_booked" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_gain_loss" NUMERIC(21,9) NOT NULL DEFAULT 0,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_amended_from" ON "doc_exchange_rate_revaluation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_company" ON "doc_exchange_rate_revaluation" ("company");
ALTER TABLE "doc_exchange_rate_revaluation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_exchange_rate_revaluation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_exchange_rate_revaluation";
CREATE POLICY "company_isolation" ON "doc_exchange_rate_revaluation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('exchange_rate_revaluation', 'Exchange Rate Revaluation', 'submittable', 'doc_exchange_rate_revaluation', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Exchange Rate Revaluation Account (Kurs Tarif Penilaian Ulang Akun)
CREATE TABLE IF NOT EXISTS "doc_exchange_rate_revaluation_account" (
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
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "account_currency" VARCHAR(140),
    "balance_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "new_balance_in_account_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "current_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "new_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "balance_in_base_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "new_balance_in_base_currency" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gain_loss" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "zero_balance" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_account_parent_lookup" ON "doc_exchange_rate_revaluation_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_account_account" ON "doc_exchange_rate_revaluation_account" ("account");
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_account_party_type" ON "doc_exchange_rate_revaluation_account" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_account_account_currency" ON "doc_exchange_rate_revaluation_account" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_exchange_rate_revaluation_account_party_type_party" ON "doc_exchange_rate_revaluation_account" ("party_type", "party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('exchange_rate_revaluation_account', 'Exchange Rate Revaluation Account', 'child_table', 'doc_exchange_rate_revaluation_account', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Finance Book (Keuangan Book)
CREATE TABLE IF NOT EXISTS "doc_finance_book" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "finance_book_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_finance_book_finance_book_name" ON "doc_finance_book" ("finance_book_name") WHERE "finance_book_name" IS NOT NULL AND "finance_book_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('finance_book', 'Finance Book', 'document', 'doc_finance_book', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Financial Report Row (Keuangan Laporan Row)
CREATE TABLE IF NOT EXISTS "doc_financial_report_row" (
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
    "reference_code" VARCHAR(255),
    "display_name" VARCHAR(255),
    "indentation_level" BIGINT NOT NULL DEFAULT 0,
    "data_source" VARCHAR(140) CHECK ("data_source" IS NULL OR "data_source" = '' OR "data_source" IN ('Account Data', 'Calculated Amount', 'Custom API', 'Blank Line', 'Column Break', 'Section Break')),
    "balance_type" VARCHAR(140) CHECK ("balance_type" IS NULL OR "balance_type" = '' OR "balance_type" IN ('Opening Balance', 'Closing Balance', 'Period Movement (Debits - Credits)')),
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Currency', 'Float', 'Int', 'Percent')),
    "color" VARCHAR(16),
    "bold_text" BOOLEAN NOT NULL DEFAULT FALSE,
    "italic_text" BOOLEAN NOT NULL DEFAULT FALSE,
    "hidden_calculation" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_when_empty" BOOLEAN NOT NULL DEFAULT FALSE,
    "reverse_sign" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_in_charts" BOOLEAN NOT NULL DEFAULT FALSE,
    "advanced_filtering" BOOLEAN NOT NULL DEFAULT FALSE,
    "calculation_formula" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_financial_report_row_parent_lookup" ON "doc_financial_report_row" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('financial_report_row', 'Financial Report Row', 'child_table', 'doc_financial_report_row', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Financial Report Template (Templat Laporan Keuangan)
CREATE TABLE IF NOT EXISTS "doc_financial_report_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "template_name" VARCHAR(255),
    "report_type" VARCHAR(140) CHECK ("report_type" IS NULL OR "report_type" = '' OR "report_type" IN ('Profit and Loss Statement', 'Balance Sheet', 'Cash Flow', 'Custom Financial Statement')),
    "module" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_financial_report_template_template_name" ON "doc_financial_report_template" ("template_name") WHERE "template_name" IS NOT NULL AND "template_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_financial_report_template_module" ON "doc_financial_report_template" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('financial_report_template', 'Financial Report Template', 'document', 'doc_financial_report_template', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Fiscal Year (Tahun Buku)
CREATE TABLE IF NOT EXISTS "doc_fiscal_year" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "year" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_short_year" BOOLEAN NOT NULL DEFAULT FALSE,
    "year_start_date" DATE,
    "year_end_date" DATE,
    "auto_created" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_fiscal_year_year" ON "doc_fiscal_year" ("year") WHERE "year" IS NOT NULL AND "year" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('fiscal_year', 'Fiscal Year', 'document', 'doc_fiscal_year', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Fiscal Year Company (Fiskal Tahun Perusahaan)
CREATE TABLE IF NOT EXISTS "doc_fiscal_year_company" (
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
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_fiscal_year_company_parent_lookup" ON "doc_fiscal_year_company" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_fiscal_year_company_company" ON "doc_fiscal_year_company" ("company");
ALTER TABLE "doc_fiscal_year_company" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_fiscal_year_company" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_fiscal_year_company";
CREATE POLICY "company_isolation" ON "doc_fiscal_year_company"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('fiscal_year_company', 'Fiscal Year Company', 'child_table', 'doc_fiscal_year_company', 1)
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
ALTER TABLE "doc_gl_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_gl_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_gl_entry";
CREATE POLICY "company_isolation" ON "doc_gl_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('gl_entry', 'GL Entry', 'document', 'doc_gl_entry', 47)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Invoice Discounting (Faktur Discounting)
CREATE TABLE IF NOT EXISTS "doc_invoice_discounting" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "posting_date" DATE,
    "loan_start_date" DATE,
    "loan_period" BIGINT NOT NULL DEFAULT 0,
    "loan_end_date" DATE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Sanctioned', 'Disbursed', 'Settled', 'Cancelled')),
    "company" VARCHAR(140),
    "total_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bank_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "short_term_loan" VARCHAR(140),
    "bank_account" VARCHAR(140),
    "bank_charges_account" VARCHAR(140),
    "accounts_receivable_credit" VARCHAR(140),
    "accounts_receivable_discounted" VARCHAR(140),
    "accounts_receivable_unpaid" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_amended_from" ON "doc_invoice_discounting" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_company" ON "doc_invoice_discounting" ("company");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_short_term_loan" ON "doc_invoice_discounting" ("short_term_loan");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_bank_account" ON "doc_invoice_discounting" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_bank_charges_account" ON "doc_invoice_discounting" ("bank_charges_account");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_accounts_receivable_credit" ON "doc_invoice_discounting" ("accounts_receivable_credit");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_accounts_receivable_discounted" ON "doc_invoice_discounting" ("accounts_receivable_discounted");
CREATE INDEX IF NOT EXISTS "idx_invoice_discounting_accounts_receivable_unpaid" ON "doc_invoice_discounting" ("accounts_receivable_unpaid");
ALTER TABLE "doc_invoice_discounting" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_invoice_discounting" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_invoice_discounting";
CREATE POLICY "company_isolation" ON "doc_invoice_discounting"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('invoice_discounting', 'Invoice Discounting', 'submittable', 'doc_invoice_discounting', 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Tax Template (Templat Pajak Barang)
CREATE TABLE IF NOT EXISTS "doc_item_tax_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "company" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_item_tax_template_company" ON "doc_item_tax_template" ("company");
ALTER TABLE "doc_item_tax_template" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_item_tax_template" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_item_tax_template";
CREATE POLICY "company_isolation" ON "doc_item_tax_template"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_tax_template', 'Item Tax Template', 'document', 'doc_item_tax_template', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Tax Template Detail (Barang Pajak Templat Rincian)
CREATE TABLE IF NOT EXISTS "doc_item_tax_template_detail" (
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
    "tax_type" VARCHAR(140),
    "tax_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "not_applicable" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_item_tax_template_detail_parent_lookup" ON "doc_item_tax_template_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_tax_template_detail_tax_type" ON "doc_item_tax_template_detail" ("tax_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_tax_template_detail', 'Item Tax Template Detail', 'child_table', 'doc_item_tax_template_detail', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Wise Tax Detail (Barang Wise Pajak Rincian)
CREATE TABLE IF NOT EXISTS "doc_item_wise_tax_detail" (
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
    "item_row" VARCHAR(255),
    "tax_row" VARCHAR(255),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxable_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_item_wise_tax_detail_parent_lookup" ON "doc_item_wise_tax_detail" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_wise_tax_detail', 'Item Wise Tax Detail', 'child_table', 'doc_item_wise_tax_detail', 5)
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
ALTER TABLE "doc_journal_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_journal_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_journal_entry";
CREATE POLICY "company_isolation" ON "doc_journal_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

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

-- DocType: Journal Entry Template (Jurnal Entri Templat)
CREATE TABLE IF NOT EXISTS "doc_journal_entry_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "template_title" VARCHAR(255),
    "voucher_type" VARCHAR(140) CHECK ("voucher_type" IS NULL OR "voucher_type" = '' OR "voucher_type" IN ('Journal Entry', 'Inter Company Journal Entry', 'Bank Entry', 'Cash Entry', 'Credit Card Entry', 'Debit Note', 'Credit Note', 'Contra Entry', 'Excise Entry', 'Write Off Entry', 'Opening Entry', 'Depreciation Entry', 'Exchange Rate Revaluation')),
    "naming_series" VARCHAR(140),
    "company" VARCHAR(140),
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "multi_currency" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_journal_entry_template_template_title" ON "doc_journal_entry_template" ("template_title") WHERE "template_title" IS NOT NULL AND "template_title" <> '';
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_company" ON "doc_journal_entry_template" ("company");
ALTER TABLE "doc_journal_entry_template" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_journal_entry_template" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_journal_entry_template";
CREATE POLICY "company_isolation" ON "doc_journal_entry_template"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('journal_entry_template', 'Journal Entry Template', 'document', 'doc_journal_entry_template', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Journal Entry Template Account (Jurnal Entri Templat Akun)
CREATE TABLE IF NOT EXISTS "doc_journal_entry_template_account" (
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
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_account_parent_lookup" ON "doc_journal_entry_template_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_account_account" ON "doc_journal_entry_template_account" ("account");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_account_party_type" ON "doc_journal_entry_template_account" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_account_cost_center" ON "doc_journal_entry_template_account" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_account_project" ON "doc_journal_entry_template_account" ("project");
CREATE INDEX IF NOT EXISTS "idx_journal_entry_template_account_party_type_party" ON "doc_journal_entry_template_account" ("party_type", "party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('journal_entry_template_account', 'Journal Entry Template Account', 'child_table', 'doc_journal_entry_template_account', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Ledger Health (Buku Besar Kesehatan)
CREATE TABLE IF NOT EXISTS "doc_ledger_health" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "voucher_type" VARCHAR(255),
    "voucher_no" VARCHAR(255),
    "checked_on" TIMESTAMPTZ,
    "debit_credit_mismatch" BOOLEAN NOT NULL DEFAULT FALSE,
    "general_and_payment_ledger_mismatch" BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ledger_health', 'Ledger Health', 'document', 'doc_ledger_health', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Ledger Health Monitor (ledger_health_monitor) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ledger_health_monitor', 'Ledger Health Monitor', 'single', NULL, 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Ledger Health Monitor Company (Buku Besar Kesehatan Pemantau Perusahaan)
CREATE TABLE IF NOT EXISTS "doc_ledger_health_monitor_company" (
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
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_ledger_health_monitor_company_parent_lookup" ON "doc_ledger_health_monitor_company" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_ledger_health_monitor_company_company" ON "doc_ledger_health_monitor_company" ("company");
ALTER TABLE "doc_ledger_health_monitor_company" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_ledger_health_monitor_company" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_ledger_health_monitor_company";
CREATE POLICY "company_isolation" ON "doc_ledger_health_monitor_company"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ledger_health_monitor_company', 'Ledger Health Monitor Company', 'child_table', 'doc_ledger_health_monitor_company', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Ledger Merge (Buku Besar Merge)
CREATE TABLE IF NOT EXISTS "doc_ledger_merge" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "root_type" VARCHAR(140) CHECK ("root_type" IS NULL OR "root_type" = '' OR "root_type" IN ('Asset', 'Liability', 'Income', 'Expense', 'Equity')),
    "account" VARCHAR(140),
    "account_name" VARCHAR(255),
    "company" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Success', 'Partial Success', 'Error')),
    "is_group" BOOLEAN NOT NULL DEFAULT FALSE,
    "account_type" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_ledger_merge_account" ON "doc_ledger_merge" ("account");
CREATE INDEX IF NOT EXISTS "idx_ledger_merge_company" ON "doc_ledger_merge" ("company");
ALTER TABLE "doc_ledger_merge" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_ledger_merge" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_ledger_merge";
CREATE POLICY "company_isolation" ON "doc_ledger_merge"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ledger_merge', 'Ledger Merge', 'document', 'doc_ledger_merge', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Ledger Merge Accounts (Buku Besar Merge Akuntansi)
CREATE TABLE IF NOT EXISTS "doc_ledger_merge_accounts" (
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
    "account_name" VARCHAR(255),
    "merged" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_ledger_merge_accounts_parent_lookup" ON "doc_ledger_merge_accounts" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_ledger_merge_accounts_account" ON "doc_ledger_merge_accounts" ("account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ledger_merge_accounts', 'Ledger Merge Accounts', 'child_table', 'doc_ledger_merge_accounts', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Loyalty Point Entry (Loyalitas Poin Entri)
CREATE TABLE IF NOT EXISTS "doc_loyalty_point_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "loyalty_program" VARCHAR(140),
    "loyalty_program_tier" VARCHAR(255),
    "customer" VARCHAR(140),
    "invoice_type" VARCHAR(140),
    "invoice" VARCHAR(140),
    "redeem_against" VARCHAR(140),
    "loyalty_points" BIGINT NOT NULL DEFAULT 0,
    "purchase_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expiry_date" DATE,
    "posting_date" DATE,
    "company" VARCHAR(140),
    "discretionary_reason" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_loyalty_program" ON "doc_loyalty_point_entry" ("loyalty_program");
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_customer" ON "doc_loyalty_point_entry" ("customer");
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_invoice_type" ON "doc_loyalty_point_entry" ("invoice_type");
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_redeem_against" ON "doc_loyalty_point_entry" ("redeem_against");
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_company" ON "doc_loyalty_point_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_invoice_type_invoice" ON "doc_loyalty_point_entry" ("invoice_type", "invoice");
ALTER TABLE "doc_loyalty_point_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_loyalty_point_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_loyalty_point_entry";
CREATE POLICY "company_isolation" ON "doc_loyalty_point_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('loyalty_point_entry', 'Loyalty Point Entry', 'document', 'doc_loyalty_point_entry', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Loyalty Point Entry Redemption (Loyalitas Poin Entri Redemption)
CREATE TABLE IF NOT EXISTS "doc_loyalty_point_entry_redemption" (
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
    "sales_invoice" VARCHAR(255),
    "redemption_date" DATE,
    "redeemed_points" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_loyalty_point_entry_redemption_parent_lookup" ON "doc_loyalty_point_entry_redemption" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('loyalty_point_entry_redemption', 'Loyalty Point Entry Redemption', 'child_table', 'doc_loyalty_point_entry_redemption', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Loyalty Program (Loyalitas Program)
CREATE TABLE IF NOT EXISTS "doc_loyalty_program" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "loyalty_program_name" VARCHAR(255),
    "loyalty_program_type" VARCHAR(140) CHECK ("loyalty_program_type" IS NULL OR "loyalty_program_type" = '' OR "loyalty_program_type" IN ('Single Tier Program', 'Multiple Tier Program')),
    "from_date" DATE,
    "to_date" DATE,
    "customer_group" VARCHAR(140),
    "customer_territory" VARCHAR(140),
    "auto_opt_in" BOOLEAN NOT NULL DEFAULT FALSE,
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expiry_duration" BIGINT NOT NULL DEFAULT 0,
    "expense_account" VARCHAR(140),
    "company" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_loyalty_program_loyalty_program_name" ON "doc_loyalty_program" ("loyalty_program_name") WHERE "loyalty_program_name" IS NOT NULL AND "loyalty_program_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_customer_group" ON "doc_loyalty_program" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_customer_territory" ON "doc_loyalty_program" ("customer_territory");
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_expense_account" ON "doc_loyalty_program" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_company" ON "doc_loyalty_program" ("company");
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_cost_center" ON "doc_loyalty_program" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_project" ON "doc_loyalty_program" ("project");
ALTER TABLE "doc_loyalty_program" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_loyalty_program" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_loyalty_program";
CREATE POLICY "company_isolation" ON "doc_loyalty_program"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('loyalty_program', 'Loyalty Program', 'document', 'doc_loyalty_program', 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Loyalty Program Collection (Loyalitas Program Collection)
CREATE TABLE IF NOT EXISTS "doc_loyalty_program_collection" (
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
    "tier_name" VARCHAR(255),
    "min_spent" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "collection_factor" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_loyalty_program_collection_parent_lookup" ON "doc_loyalty_program_collection" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('loyalty_program_collection', 'Loyalty Program Collection', 'child_table', 'doc_loyalty_program_collection', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Mode of Payment (Metode Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_mode_of_payment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "mode_of_payment" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Cash', 'Bank', 'General', 'Phone'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_mode_of_payment_mode_of_payment" ON "doc_mode_of_payment" ("mode_of_payment") WHERE "mode_of_payment" IS NOT NULL AND "mode_of_payment" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('mode_of_payment', 'Mode of Payment', 'document', 'doc_mode_of_payment', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Mode of Payment Account (Metode dari Pembayaran Akun)
CREATE TABLE IF NOT EXISTS "doc_mode_of_payment_account" (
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
    "default_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_mode_of_payment_account_parent_lookup" ON "doc_mode_of_payment_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_mode_of_payment_account_company" ON "doc_mode_of_payment_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_mode_of_payment_account_default_account" ON "doc_mode_of_payment_account" ("default_account");
ALTER TABLE "doc_mode_of_payment_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_mode_of_payment_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_mode_of_payment_account";
CREATE POLICY "company_isolation" ON "doc_mode_of_payment_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('mode_of_payment_account', 'Mode of Payment Account', 'child_table', 'doc_mode_of_payment_account', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Monthly Distribution (Distribusi Bulanan)
CREATE TABLE IF NOT EXISTS "doc_monthly_distribution" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "distribution_id" VARCHAR(255),
    "fiscal_year" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_monthly_distribution_distribution_id" ON "doc_monthly_distribution" ("distribution_id") WHERE "distribution_id" IS NOT NULL AND "distribution_id" <> '';
CREATE INDEX IF NOT EXISTS "idx_monthly_distribution_fiscal_year" ON "doc_monthly_distribution" ("fiscal_year");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('monthly_distribution', 'Monthly Distribution', 'document', 'doc_monthly_distribution', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Monthly Distribution Percentage (Bulanan Distribusi Persentase)
CREATE TABLE IF NOT EXISTS "doc_monthly_distribution_percentage" (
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
    "month" VARCHAR(255),
    "percentage_allocation" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_monthly_distribution_percentage_parent_lookup" ON "doc_monthly_distribution_percentage" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('monthly_distribution_percentage', 'Monthly Distribution Percentage', 'child_table', 'doc_monthly_distribution_percentage', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Opening Invoice Creation Tool (opening_invoice_creation_tool) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opening_invoice_creation_tool', 'Opening Invoice Creation Tool', 'single', NULL, 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Opening Invoice Creation Tool Item (Saldo Awal Faktur Pembuatan Alat Barang)
CREATE TABLE IF NOT EXISTS "doc_opening_invoice_creation_tool_item" (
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
    "invoice_number" VARCHAR(255),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "party_name" VARCHAR(255),
    "temporary_opening_account" VARCHAR(140),
    "posting_date" DATE,
    "due_date" DATE,
    "supplier_invoice_date" DATE,
    "item_name" VARCHAR(255),
    "currency" VARCHAR(140),
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_parent_lookup" ON "doc_opening_invoice_creation_tool_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_party_type" ON "doc_opening_invoice_creation_tool_item" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_temporary_openi_293dc1ff" ON "doc_opening_invoice_creation_tool_item" ("temporary_opening_account");
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_currency" ON "doc_opening_invoice_creation_tool_item" ("currency");
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_cost_center" ON "doc_opening_invoice_creation_tool_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_project" ON "doc_opening_invoice_creation_tool_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_opening_invoice_creation_tool_item_party_type_party" ON "doc_opening_invoice_creation_tool_item" ("party_type", "party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opening_invoice_creation_tool_item', 'Opening Invoice Creation Tool Item', 'child_table', 'doc_opening_invoice_creation_tool_item', 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Overdue Payment (Jatuh Tempo Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_overdue_payment" (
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
    "sales_invoice" VARCHAR(140),
    "payment_schedule" VARCHAR(255),
    "dunning_level" BIGINT NOT NULL DEFAULT 0,
    "payment_term" VARCHAR(140),
    "description" TEXT,
    "due_date" DATE,
    "overdue_days" VARCHAR(255),
    "mode_of_payment" VARCHAR(140),
    "invoice_portion" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "payment_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discounted_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "interest" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_overdue_payment_parent_lookup" ON "doc_overdue_payment" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_overdue_payment_sales_invoice" ON "doc_overdue_payment" ("sales_invoice");
CREATE INDEX IF NOT EXISTS "idx_overdue_payment_payment_term" ON "doc_overdue_payment" ("payment_term");
CREATE INDEX IF NOT EXISTS "idx_overdue_payment_mode_of_payment" ON "doc_overdue_payment" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('overdue_payment', 'Overdue Payment', 'child_table', 'doc_overdue_payment', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Party Account (Pihak Akun)
CREATE TABLE IF NOT EXISTS "doc_party_account" (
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
    "account" VARCHAR(140),
    "advance_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_party_account_parent_lookup" ON "doc_party_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_party_account_company" ON "doc_party_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_party_account_account" ON "doc_party_account" ("account");
CREATE INDEX IF NOT EXISTS "idx_party_account_advance_account" ON "doc_party_account" ("advance_account");
ALTER TABLE "doc_party_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_party_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_party_account";
CREATE POLICY "company_isolation" ON "doc_party_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('party_account', 'Party Account', 'child_table', 'doc_party_account', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Party Link (Pihak Tautan)
CREATE TABLE IF NOT EXISTS "doc_party_link" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "primary_role" VARCHAR(140),
    "secondary_role" VARCHAR(140),
    "primary_party" VARCHAR(140),
    "secondary_party" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_party_link_primary_role" ON "doc_party_link" ("primary_role");
CREATE INDEX IF NOT EXISTS "idx_party_link_secondary_role" ON "doc_party_link" ("secondary_role");
CREATE INDEX IF NOT EXISTS "idx_party_link_primary_role_primary_party" ON "doc_party_link" ("primary_role", "primary_party");
CREATE INDEX IF NOT EXISTS "idx_party_link_secondary_role_secondary_party" ON "doc_party_link" ("secondary_role", "secondary_party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('party_link', 'Party Link', 'document', 'doc_party_link', 5)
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
ALTER TABLE "doc_payment_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_payment_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_payment_entry";
CREATE POLICY "company_isolation" ON "doc_payment_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_entry', 'Payment Entry', 'submittable', 'doc_payment_entry', 92)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Entry Deduction (Pembayaran Entri Deduction)
CREATE TABLE IF NOT EXISTS "doc_payment_entry_deduction" (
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
    "cost_center" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_exchange_gain_loss" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "dunning" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_payment_entry_deduction_parent_lookup" ON "doc_payment_entry_deduction" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_deduction_account" ON "doc_payment_entry_deduction" ("account");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_deduction_cost_center" ON "doc_payment_entry_deduction" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_deduction_dunning" ON "doc_payment_entry_deduction" ("dunning");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_entry_deduction', 'Payment Entry Deduction', 'child_table', 'doc_payment_entry_deduction', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Entry Reference (Pembayaran Entri Referensi)
CREATE TABLE IF NOT EXISTS "doc_payment_entry_reference" (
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
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "due_date" DATE,
    "bill_no" VARCHAR(255),
    "payment_term" VARCHAR(140),
    "payment_term_outstanding" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "payment_term_discount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_type" VARCHAR(255),
    "payment_type" VARCHAR(255),
    "reconcile_effect_on" DATE,
    "total_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "exchange_gain_loss" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account" VARCHAR(140),
    "payment_request" VARCHAR(140),
    "advance_voucher_type" VARCHAR(140),
    "advance_voucher_no" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_parent_lookup" ON "doc_payment_entry_reference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_reference_doctype" ON "doc_payment_entry_reference" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_payment_term" ON "doc_payment_entry_reference" ("payment_term");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_account" ON "doc_payment_entry_reference" ("account");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_payment_request" ON "doc_payment_entry_reference" ("payment_request");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_advance_voucher_type" ON "doc_payment_entry_reference" ("advance_voucher_type");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_reference_doctype_reference_name" ON "doc_payment_entry_reference" ("reference_doctype", "reference_name");
CREATE INDEX IF NOT EXISTS "idx_payment_entry_reference_advance_voucher_type_advan_4700e14d" ON "doc_payment_entry_reference" ("advance_voucher_type", "advance_voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_entry_reference', 'Payment Entry Reference', 'child_table', 'doc_payment_entry_reference', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Gateway Account (Pembayaran Gateway Akun)
CREATE TABLE IF NOT EXISTS "doc_payment_gateway_account" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "payment_gateway" VARCHAR(140),
    "payment_channel" VARCHAR(140) CHECK ("payment_channel" IS NULL OR "payment_channel" = '' OR "payment_channel" IN ('Email', 'Phone', 'Other')),
    "company" VARCHAR(140),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "payment_account" VARCHAR(140),
    "currency" VARCHAR(255),
    "message" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_payment_gateway_account_payment_gateway" ON "doc_payment_gateway_account" ("payment_gateway");
CREATE INDEX IF NOT EXISTS "idx_payment_gateway_account_company" ON "doc_payment_gateway_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_payment_gateway_account_payment_account" ON "doc_payment_gateway_account" ("payment_account");
ALTER TABLE "doc_payment_gateway_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_payment_gateway_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_payment_gateway_account";
CREATE POLICY "company_isolation" ON "doc_payment_gateway_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_gateway_account', 'Payment Gateway Account', 'document', 'doc_payment_gateway_account', 10)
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
ALTER TABLE "doc_payment_ledger_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_payment_ledger_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_payment_ledger_entry";
CREATE POLICY "company_isolation" ON "doc_payment_ledger_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_ledger_entry', 'Payment Ledger Entry', 'document', 'doc_payment_ledger_entry', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Order (Pembayaran Pesanan)
CREATE TABLE IF NOT EXISTS "doc_payment_order" (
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
    "payment_order_type" VARCHAR(140) CHECK ("payment_order_type" IS NULL OR "payment_order_type" = '' OR "payment_order_type" IN ('Payment Request', 'Payment Entry')),
    "party" VARCHAR(140),
    "posting_date" DATE,
    "company_bank" VARCHAR(140),
    "company_bank_account" VARCHAR(140),
    "account" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_payment_order_amended_from" ON "doc_payment_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_payment_order_company" ON "doc_payment_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_payment_order_party" ON "doc_payment_order" ("party");
CREATE INDEX IF NOT EXISTS "idx_payment_order_company_bank" ON "doc_payment_order" ("company_bank");
CREATE INDEX IF NOT EXISTS "idx_payment_order_company_bank_account" ON "doc_payment_order" ("company_bank_account");
ALTER TABLE "doc_payment_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_payment_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_payment_order";
CREATE POLICY "company_isolation" ON "doc_payment_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_order', 'Payment Order', 'submittable', 'doc_payment_order', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Order Reference (Pembayaran Pesanan Referensi)
CREATE TABLE IF NOT EXISTS "doc_payment_order_reference" (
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
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "supplier" VARCHAR(140),
    "payment_request" VARCHAR(140),
    "mode_of_payment" VARCHAR(140),
    "bank_account" VARCHAR(140),
    "account" VARCHAR(140),
    "payment_reference" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_parent_lookup" ON "doc_payment_order_reference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_reference_doctype" ON "doc_payment_order_reference" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_supplier" ON "doc_payment_order_reference" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_payment_request" ON "doc_payment_order_reference" ("payment_request");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_mode_of_payment" ON "doc_payment_order_reference" ("mode_of_payment");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_bank_account" ON "doc_payment_order_reference" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_account" ON "doc_payment_order_reference" ("account");
CREATE INDEX IF NOT EXISTS "idx_payment_order_reference_reference_doctype_reference_name" ON "doc_payment_order_reference" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_order_reference', 'Payment Order Reference', 'child_table', 'doc_payment_order_reference', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Payment Reconciliation (payment_reconciliation) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_reconciliation', 'Payment Reconciliation', 'single', NULL, 31)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Reconciliation Allocation (Pembayaran Rekonsiliasi Alokasi)
CREATE TABLE IF NOT EXISTS "doc_payment_reconciliation_allocation" (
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
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "reference_row" VARCHAR(255),
    "invoice_type" VARCHAR(140),
    "invoice_number" VARCHAR(140),
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "unreconciled_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_advance" VARCHAR(255),
    "difference_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gain_loss_posting_date" DATE,
    "debit_or_credit_note_posting_date" DATE,
    "difference_account" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_parent_lookup" ON "doc_payment_reconciliation_allocation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_reference_type" ON "doc_payment_reconciliation_allocation" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_invoice_type" ON "doc_payment_reconciliation_allocation" ("invoice_type");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_difference_account" ON "doc_payment_reconciliation_allocation" ("difference_account");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_currency" ON "doc_payment_reconciliation_allocation" ("currency");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_cost_center" ON "doc_payment_reconciliation_allocation" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_reference_type_r_71447fd1" ON "doc_payment_reconciliation_allocation" ("reference_type", "reference_name");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_allocation_invoice_type_inv_4b50db95" ON "doc_payment_reconciliation_allocation" ("invoice_type", "invoice_number");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_reconciliation_allocation', 'Payment Reconciliation Allocation', 'child_table', 'doc_payment_reconciliation_allocation', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Reconciliation Invoice (Pembayaran Rekonsiliasi Faktur)
CREATE TABLE IF NOT EXISTS "doc_payment_reconciliation_invoice" (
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
    "invoice_type" VARCHAR(140) CHECK ("invoice_type" IS NULL OR "invoice_type" = '' OR "invoice_type" IN ('Sales Invoice', 'Purchase Invoice', 'Journal Entry')),
    "invoice_number" VARCHAR(140),
    "invoice_date" DATE,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_invoice_parent_lookup" ON "doc_payment_reconciliation_invoice" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_invoice_currency" ON "doc_payment_reconciliation_invoice" ("currency");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_invoice_invoice_type_invoice_number" ON "doc_payment_reconciliation_invoice" ("invoice_type", "invoice_number");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_reconciliation_invoice', 'Payment Reconciliation Invoice', 'child_table', 'doc_payment_reconciliation_invoice', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Reconciliation Payment (Pembayaran Rekonsiliasi Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_payment_reconciliation_payment" (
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
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "posting_date" DATE,
    "is_advance" VARCHAR(255),
    "reference_row" VARCHAR(255),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "remarks" TEXT,
    "currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_payment_parent_lookup" ON "doc_payment_reconciliation_payment" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_payment_reference_type" ON "doc_payment_reconciliation_payment" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_payment_currency" ON "doc_payment_reconciliation_payment" ("currency");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_payment_cost_center" ON "doc_payment_reconciliation_payment" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_payment_reconciliation_payment_reference_type_refe_ca8a40f5" ON "doc_payment_reconciliation_payment" ("reference_type", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_reconciliation_payment', 'Payment Reconciliation Payment', 'child_table', 'doc_payment_reconciliation_payment', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Reference (Pembayaran Referensi)
CREATE TABLE IF NOT EXISTS "doc_payment_reference" (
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
    "payment_term" VARCHAR(140),
    "payment_schedule" VARCHAR(140),
    "description" TEXT,
    "due_date" DATE,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_payment_reference_parent_lookup" ON "doc_payment_reference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_reference_payment_term" ON "doc_payment_reference" ("payment_term");
CREATE INDEX IF NOT EXISTS "idx_payment_reference_payment_schedule" ON "doc_payment_reference" ("payment_schedule");
CREATE INDEX IF NOT EXISTS "idx_payment_reference_currency" ON "doc_payment_reference" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_reference', 'Payment Reference', 'child_table', 'doc_payment_reference', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Request (Pembayaran Permintaan)
CREATE TABLE IF NOT EXISTS "doc_payment_request" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "payment_request_type" VARCHAR(140) CHECK ("payment_request_type" IS NULL OR "payment_request_type" = '' OR "payment_request_type" IN ('Outward', 'Inward')),
    "transaction_date" DATE,
    "failed_reason" VARCHAR(255),
    "naming_series" VARCHAR(140),
    "company" VARCHAR(140),
    "mode_of_payment" VARCHAR(140),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "party_name" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "is_a_subscription" BOOLEAN NOT NULL DEFAULT FALSE,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "party_account_currency" VARCHAR(140),
    "bank_account" VARCHAR(140),
    "bank" VARCHAR(140),
    "bank_account_no" VARCHAR(255),
    "account" VARCHAR(255),
    "iban" VARCHAR(255),
    "branch_code" VARCHAR(255),
    "swift_number" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "print_format" VARCHAR(140),
    "email_to" VARCHAR(255),
    "subject" VARCHAR(255),
    "payment_gateway_account" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Requested', 'Initiated', 'Partially Paid', 'Payment Ordered', 'Paid', 'Failed', 'Cancelled')),
    "make_sales_invoice" BOOLEAN NOT NULL DEFAULT FALSE,
    "message" TEXT,
    "mute_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "payment_gateway" VARCHAR(255),
    "payment_account" VARCHAR(255),
    "payment_channel" VARCHAR(140) CHECK ("payment_channel" IS NULL OR "payment_channel" = '' OR "payment_channel" IN ('Email', 'Phone', 'Other')),
    "payment_order" VARCHAR(140),
    "payment_url" VARCHAR(255),
    "phone_number" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_payment_request_amended_from" ON "doc_payment_request" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_payment_request_company" ON "doc_payment_request" ("company");
CREATE INDEX IF NOT EXISTS "idx_payment_request_mode_of_payment" ON "doc_payment_request" ("mode_of_payment");
CREATE INDEX IF NOT EXISTS "idx_payment_request_party_type" ON "doc_payment_request" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_payment_request_reference_doctype" ON "doc_payment_request" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_payment_request_currency" ON "doc_payment_request" ("currency");
CREATE INDEX IF NOT EXISTS "idx_payment_request_party_account_currency" ON "doc_payment_request" ("party_account_currency");
CREATE INDEX IF NOT EXISTS "idx_payment_request_bank_account" ON "doc_payment_request" ("bank_account");
CREATE INDEX IF NOT EXISTS "idx_payment_request_bank" ON "doc_payment_request" ("bank");
CREATE INDEX IF NOT EXISTS "idx_payment_request_cost_center" ON "doc_payment_request" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_payment_request_project" ON "doc_payment_request" ("project");
CREATE INDEX IF NOT EXISTS "idx_payment_request_payment_gateway_account" ON "doc_payment_request" ("payment_gateway_account");
CREATE INDEX IF NOT EXISTS "idx_payment_request_payment_order" ON "doc_payment_request" ("payment_order");
CREATE INDEX IF NOT EXISTS "idx_payment_request_party_type_party" ON "doc_payment_request" ("party_type", "party");
CREATE INDEX IF NOT EXISTS "idx_payment_request_reference_doctype_reference_name" ON "doc_payment_request" ("reference_doctype", "reference_name");
ALTER TABLE "doc_payment_request" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_payment_request" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_payment_request";
CREATE POLICY "company_isolation" ON "doc_payment_request"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_request', 'Payment Request', 'submittable', 'doc_payment_request', 60)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Schedule (Pembayaran Jadwal)
CREATE TABLE IF NOT EXISTS "doc_payment_schedule" (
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
    "payment_term" VARCHAR(140),
    "description" TEXT,
    "due_date" DATE,
    "invoice_portion" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "mode_of_payment" VARCHAR(140),
    "due_date_based_on" VARCHAR(140) CHECK ("due_date_based_on" IS NULL OR "due_date_based_on" = '' OR "due_date_based_on" IN ('Day(s) after invoice date', 'Day(s) after the end of the invoice month', 'Month(s) after the end of the invoice month')),
    "credit_days" BIGINT NOT NULL DEFAULT 0,
    "credit_months" BIGINT NOT NULL DEFAULT 0,
    "discount_date" DATE,
    "discount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_type" VARCHAR(140) CHECK ("discount_type" IS NULL OR "discount_type" = '' OR "discount_type" IN ('Percentage', 'Amount')),
    "discount_validity_based_on" VARCHAR(140) CHECK ("discount_validity_based_on" IS NULL OR "discount_validity_based_on" = '' OR "discount_validity_based_on" IN ('Day(s) after invoice date', 'Day(s) after the end of the invoice month', 'Month(s) after the end of the invoice month')),
    "discount_validity" BIGINT NOT NULL DEFAULT 0,
    "payment_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discounted_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_payment_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_outstanding" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_payment_schedule_parent_lookup" ON "doc_payment_schedule" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_schedule_payment_term" ON "doc_payment_schedule" ("payment_term");
CREATE INDEX IF NOT EXISTS "idx_payment_schedule_mode_of_payment" ON "doc_payment_schedule" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_schedule', 'Payment Schedule', 'child_table', 'doc_payment_schedule', 27)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Term (Pembayaran Ketentuan)
CREATE TABLE IF NOT EXISTS "doc_payment_term" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "payment_term_name" VARCHAR(255),
    "invoice_portion" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "mode_of_payment" VARCHAR(140),
    "due_date_based_on" VARCHAR(140) CHECK ("due_date_based_on" IS NULL OR "due_date_based_on" = '' OR "due_date_based_on" IN ('Day(s) after invoice date', 'Day(s) after the end of the invoice month', 'Month(s) after the end of the invoice month')),
    "credit_days" BIGINT NOT NULL DEFAULT 0,
    "credit_months" BIGINT NOT NULL DEFAULT 0,
    "discount_type" VARCHAR(140) CHECK ("discount_type" IS NULL OR "discount_type" = '' OR "discount_type" IN ('Percentage', 'Amount')),
    "discount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_validity_based_on" VARCHAR(140) CHECK ("discount_validity_based_on" IS NULL OR "discount_validity_based_on" = '' OR "discount_validity_based_on" IN ('Day(s) after invoice date', 'Day(s) after the end of the invoice month', 'Month(s) after the end of the invoice month')),
    "discount_validity" BIGINT NOT NULL DEFAULT 0,
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_payment_term_payment_term_name" ON "doc_payment_term" ("payment_term_name") WHERE "payment_term_name" IS NOT NULL AND "payment_term_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_payment_term_mode_of_payment" ON "doc_payment_term" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_term', 'Payment Term', 'document', 'doc_payment_term', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Terms Template (Templat Termin Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_payment_terms_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "template_name" VARCHAR(255),
    "allocate_payment_based_on_payment_terms" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_payment_terms_template_template_name" ON "doc_payment_terms_template" ("template_name") WHERE "template_name" IS NOT NULL AND "template_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_terms_template', 'Payment Terms Template', 'document', 'doc_payment_terms_template', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Payment Terms Template Detail (Pembayaran Ketentuan Templat Rincian)
CREATE TABLE IF NOT EXISTS "doc_payment_terms_template_detail" (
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
    "payment_term" VARCHAR(140),
    "description" TEXT,
    "invoice_portion" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "mode_of_payment" VARCHAR(140),
    "due_date_based_on" VARCHAR(140) CHECK ("due_date_based_on" IS NULL OR "due_date_based_on" = '' OR "due_date_based_on" IN ('Day(s) after invoice date', 'Day(s) after the end of the invoice month', 'Month(s) after the end of the invoice month')),
    "credit_days" BIGINT NOT NULL DEFAULT 0,
    "credit_months" BIGINT NOT NULL DEFAULT 0,
    "discount_type" VARCHAR(140) CHECK ("discount_type" IS NULL OR "discount_type" = '' OR "discount_type" IN ('Percentage', 'Amount')),
    "discount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_validity_based_on" VARCHAR(140) CHECK ("discount_validity_based_on" IS NULL OR "discount_validity_based_on" = '' OR "discount_validity_based_on" IN ('Day(s) after invoice date', 'Day(s) after the end of the invoice month', 'Month(s) after the end of the invoice month')),
    "discount_validity" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_payment_terms_template_detail_parent_lookup" ON "doc_payment_terms_template_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_payment_terms_template_detail_payment_term" ON "doc_payment_terms_template_detail" ("payment_term");
CREATE INDEX IF NOT EXISTS "idx_payment_terms_template_detail_mode_of_payment" ON "doc_payment_terms_template_detail" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('payment_terms_template_detail', 'Payment Terms Template Detail', 'child_table', 'doc_payment_terms_template_detail', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Pegged Currencies (pegged_currencies) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pegged_currencies', 'Pegged Currencies', 'single', NULL, 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pegged Currency Details (Terpatok Mata Uang Rincian)
CREATE TABLE IF NOT EXISTS "doc_pegged_currency_details" (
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
    "source_currency" VARCHAR(140),
    "pegged_against" VARCHAR(140),
    "pegged_exchange_rate" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_pegged_currency_details_parent_lookup" ON "doc_pegged_currency_details" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pegged_currency_details_source_currency" ON "doc_pegged_currency_details" ("source_currency");
CREATE INDEX IF NOT EXISTS "idx_pegged_currency_details_pegged_against" ON "doc_pegged_currency_details" ("pegged_against");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pegged_currency_details', 'Pegged Currency Details', 'child_table', 'doc_pegged_currency_details', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Period Closing Voucher (Periode Penutupan Voucher)
CREATE TABLE IF NOT EXISTS "doc_period_closing_voucher" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "transaction_date" DATE,
    "company" VARCHAR(140),
    "fiscal_year" VARCHAR(140),
    "period_start_date" DATE,
    "period_end_date" DATE,
    "closing_account_head" VARCHAR(140),
    "stock_value_difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gle_processing_status" VARCHAR(140) CHECK ("gle_processing_status" IS NULL OR "gle_processing_status" = '' OR "gle_processing_status" IN ('In Progress', 'Completed', 'Failed')),
    "remarks" TEXT,
    "error_message" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_period_closing_voucher_amended_from" ON "doc_period_closing_voucher" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_period_closing_voucher_company" ON "doc_period_closing_voucher" ("company");
CREATE INDEX IF NOT EXISTS "idx_period_closing_voucher_fiscal_year" ON "doc_period_closing_voucher" ("fiscal_year");
CREATE INDEX IF NOT EXISTS "idx_period_closing_voucher_closing_account_head" ON "doc_period_closing_voucher" ("closing_account_head");
ALTER TABLE "doc_period_closing_voucher" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_period_closing_voucher" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_period_closing_voucher";
CREATE POLICY "company_isolation" ON "doc_period_closing_voucher"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('period_closing_voucher', 'Period Closing Voucher', 'submittable', 'doc_period_closing_voucher', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Closing Entry (POS Penutupan Entri)
CREATE TABLE IF NOT EXISTS "doc_pos_closing_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "period_start_date" TIMESTAMPTZ,
    "period_end_date" TIMESTAMPTZ,
    "posting_date" DATE,
    "posting_time" TIME,
    "pos_opening_entry" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Queued', 'Failed', 'Cancelled')),
    "company" VARCHAR(140),
    "pos_profile" VARCHAR(140),
    "user" VARCHAR(140),
    "total_quantity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "error_message" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_amended_from" ON "doc_pos_closing_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_pos_opening_entry" ON "doc_pos_closing_entry" ("pos_opening_entry");
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_company" ON "doc_pos_closing_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_pos_profile" ON "doc_pos_closing_entry" ("pos_profile");
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_user" ON "doc_pos_closing_entry" ("user");
ALTER TABLE "doc_pos_closing_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pos_closing_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pos_closing_entry";
CREATE POLICY "company_isolation" ON "doc_pos_closing_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_closing_entry', 'POS Closing Entry', 'submittable', 'doc_pos_closing_entry', 31)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Closing Entry Detail (POS Penutupan Entri Rincian)
CREATE TABLE IF NOT EXISTS "doc_pos_closing_entry_detail" (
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
    "mode_of_payment" VARCHAR(140),
    "opening_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expected_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "closing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_detail_parent_lookup" ON "doc_pos_closing_entry_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_detail_mode_of_payment" ON "doc_pos_closing_entry_detail" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_closing_entry_detail', 'POS Closing Entry Detail', 'child_table', 'doc_pos_closing_entry_detail', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Closing Entry Taxes (POS Penutupan Entri Pajak)
CREATE TABLE IF NOT EXISTS "doc_pos_closing_entry_taxes" (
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
    "account_head" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_taxes_parent_lookup" ON "doc_pos_closing_entry_taxes" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_closing_entry_taxes_account_head" ON "doc_pos_closing_entry_taxes" ("account_head");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_closing_entry_taxes', 'POS Closing Entry Taxes', 'child_table', 'doc_pos_closing_entry_taxes', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Customer Group (POS Pelanggan Grup)
CREATE TABLE IF NOT EXISTS "doc_pos_customer_group" (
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
    "customer_group" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pos_customer_group_parent_lookup" ON "doc_pos_customer_group" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_customer_group_customer_group" ON "doc_pos_customer_group" ("customer_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_customer_group', 'POS Customer Group', 'child_table', 'doc_pos_customer_group', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Field (POS Kolom)
CREATE TABLE IF NOT EXISTS "doc_pos_field" (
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
    "fieldname" VARCHAR(140),
    "label" VARCHAR(255),
    "fieldtype" VARCHAR(255),
    "options" TEXT,
    "default_value" VARCHAR(255),
    "reqd" BOOLEAN NOT NULL DEFAULT FALSE,
    "read_only" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_pos_field_parent_lookup" ON "doc_pos_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_field', 'POS Field', 'child_table', 'doc_pos_field', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Invoice (Faktur Kasir (POS))
CREATE TABLE IF NOT EXISTS "doc_pos_invoice" (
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
    "tax_id" VARCHAR(255),
    "pos_profile" VARCHAR(140),
    "consolidated_invoice" VARCHAR(140),
    "is_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_billed_amount_in_sales_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_billed_amount_in_delivery_note" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "due_date" DATE,
    "return_against" VARCHAR(140),
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "selling_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_warehouse" VARCHAR(140),
    "update_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "total_billing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxes_and_charges" VARCHAR(140),
    "shipping_rule" VARCHAR(140),
    "tax_category" VARCHAR(140),
    "other_charges_calculation" TEXT,
    "base_total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "coupon_code" VARCHAR(140),
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "total_advance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outstanding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cash_bank_account" VARCHAR(140),
    "base_paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "paid_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_change_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "change_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_for_change_amount" VARCHAR(140),
    "allocate_advances_automatically" BOOLEAN NOT NULL DEFAULT FALSE,
    "write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_write_off_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "write_off_outstanding_amount_automatically" BOOLEAN NOT NULL DEFAULT FALSE,
    "write_off_account" VARCHAR(140),
    "write_off_cost_center" VARCHAR(140),
    "loyalty_points" BIGINT NOT NULL DEFAULT 0,
    "loyalty_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "redeem_loyalty_points" BOOLEAN NOT NULL DEFAULT FALSE,
    "loyalty_program" VARCHAR(140),
    "loyalty_redemption_account" VARCHAR(140),
    "loyalty_redemption_cost_center" VARCHAR(140),
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" VARCHAR(255),
    "contact_email" VARCHAR(255),
    "territory" VARCHAR(140),
    "shipping_address_name" VARCHAR(140),
    "shipping_address" TEXT,
    "company_address" VARCHAR(140),
    "company_address_display" TEXT,
    "company_contact_person" VARCHAR(140),
    "payment_terms_template" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "po_no" VARCHAR(255),
    "po_date" DATE,
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "language" VARCHAR(255),
    "select_print_heading" VARCHAR(140),
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "inter_company_invoice_reference" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "is_discounted" BOOLEAN NOT NULL DEFAULT FALSE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Return', 'Credit Note Issued', 'Consolidated', 'Submitted', 'Paid', 'Partly Paid', 'Unpaid', 'Partly Paid and Discounted', 'Unpaid and Discounted', 'Overdue and Discounted', 'Overdue', 'Cancelled')),
    "title" VARCHAR(255),
    "debit_to" VARCHAR(140),
    "party_account_currency" VARCHAR(140),
    "is_opening" VARCHAR(140) CHECK ("is_opening" IS NULL OR "is_opening" = '' OR "is_opening" IN ('No', 'Yes')),
    "remarks" TEXT,
    "sales_partner" VARCHAR(140),
    "amount_eligible_for_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "commission_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_commission" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "from_date" DATE,
    "to_date" DATE,
    "auto_repeat" VARCHAR(140),
    "against_income_account" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_amended_from" ON "doc_pos_invoice" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_customer" ON "doc_pos_invoice" ("customer");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_pos_profile" ON "doc_pos_invoice" ("pos_profile");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_consolidated_invoice" ON "doc_pos_invoice" ("consolidated_invoice");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_company" ON "doc_pos_invoice" ("company");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_return_against" ON "doc_pos_invoice" ("return_against");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_project" ON "doc_pos_invoice" ("project");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_cost_center" ON "doc_pos_invoice" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_currency" ON "doc_pos_invoice" ("currency");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_selling_price_list" ON "doc_pos_invoice" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_price_list_currency" ON "doc_pos_invoice" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_set_warehouse" ON "doc_pos_invoice" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_taxes_and_charges" ON "doc_pos_invoice" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_shipping_rule" ON "doc_pos_invoice" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_tax_category" ON "doc_pos_invoice" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_coupon_code" ON "doc_pos_invoice" ("coupon_code");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_cash_bank_account" ON "doc_pos_invoice" ("cash_bank_account");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_account_for_change_amount" ON "doc_pos_invoice" ("account_for_change_amount");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_write_off_account" ON "doc_pos_invoice" ("write_off_account");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_write_off_cost_center" ON "doc_pos_invoice" ("write_off_cost_center");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_loyalty_program" ON "doc_pos_invoice" ("loyalty_program");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_loyalty_redemption_account" ON "doc_pos_invoice" ("loyalty_redemption_account");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_loyalty_redemption_cost_center" ON "doc_pos_invoice" ("loyalty_redemption_cost_center");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_customer_address" ON "doc_pos_invoice" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_contact_person" ON "doc_pos_invoice" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_territory" ON "doc_pos_invoice" ("territory");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_shipping_address_name" ON "doc_pos_invoice" ("shipping_address_name");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_company_address" ON "doc_pos_invoice" ("company_address");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_company_contact_person" ON "doc_pos_invoice" ("company_contact_person");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_payment_terms_template" ON "doc_pos_invoice" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_tc_name" ON "doc_pos_invoice" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_letter_head" ON "doc_pos_invoice" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_select_print_heading" ON "doc_pos_invoice" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_utm_source" ON "doc_pos_invoice" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_utm_medium" ON "doc_pos_invoice" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_utm_campaign" ON "doc_pos_invoice" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_inter_company_invoice_reference" ON "doc_pos_invoice" ("inter_company_invoice_reference");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_customer_group" ON "doc_pos_invoice" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_debit_to" ON "doc_pos_invoice" ("debit_to");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_party_account_currency" ON "doc_pos_invoice" ("party_account_currency");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_sales_partner" ON "doc_pos_invoice" ("sales_partner");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_auto_repeat" ON "doc_pos_invoice" ("auto_repeat");
ALTER TABLE "doc_pos_invoice" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pos_invoice" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pos_invoice";
CREATE POLICY "company_isolation" ON "doc_pos_invoice"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_invoice', 'POS Invoice', 'submittable', 'doc_pos_invoice', 185)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Invoice Item (POS Faktur Barang)
CREATE TABLE IF NOT EXISTS "doc_pos_invoice_item" (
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
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "grant_commission" BOOLEAN NOT NULL DEFAULT FALSE,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "income_account" VARCHAR(140),
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "asset" VARCHAR(140),
    "finance_book" VARCHAR(140),
    "expense_account" VARCHAR(140),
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
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_tax_rate" TEXT,
    "actual_batch_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "sales_order" VARCHAR(140),
    "so_detail" VARCHAR(255),
    "pos_invoice_item" VARCHAR(255),
    "delivery_note" VARCHAR(140),
    "dn_detail" VARCHAR(255),
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_parent_lookup" ON "doc_pos_invoice_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_item_code" ON "doc_pos_invoice_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_item_group" ON "doc_pos_invoice_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_stock_uom" ON "doc_pos_invoice_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_uom" ON "doc_pos_invoice_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_item_tax_template" ON "doc_pos_invoice_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_income_account" ON "doc_pos_invoice_item" ("income_account");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_asset" ON "doc_pos_invoice_item" ("asset");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_finance_book" ON "doc_pos_invoice_item" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_expense_account" ON "doc_pos_invoice_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_deferred_revenue_account" ON "doc_pos_invoice_item" ("deferred_revenue_account");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_weight_uom" ON "doc_pos_invoice_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_warehouse" ON "doc_pos_invoice_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_target_warehouse" ON "doc_pos_invoice_item" ("target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_quality_inspection" ON "doc_pos_invoice_item" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_serial_and_batch_bundle" ON "doc_pos_invoice_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_batch_no" ON "doc_pos_invoice_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_sales_order" ON "doc_pos_invoice_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_delivery_note" ON "doc_pos_invoice_item" ("delivery_note");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_cost_center" ON "doc_pos_invoice_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_item_project" ON "doc_pos_invoice_item" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_invoice_item', 'POS Invoice Item', 'child_table', 'doc_pos_invoice_item', 100)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Invoice Merge Log (POS Faktur Merge Log)
CREATE TABLE IF NOT EXISTS "doc_pos_invoice_merge_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "merge_invoices_based_on" VARCHAR(140) CHECK ("merge_invoices_based_on" IS NULL OR "merge_invoices_based_on" = '' OR "merge_invoices_based_on" IN ('Customer', 'Customer Group')),
    "pos_closing_entry" VARCHAR(140),
    "customer" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "consolidated_invoice" VARCHAR(140),
    "consolidated_credit_note" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_amended_from" ON "doc_pos_invoice_merge_log" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_company" ON "doc_pos_invoice_merge_log" ("company");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_pos_closing_entry" ON "doc_pos_invoice_merge_log" ("pos_closing_entry");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_customer" ON "doc_pos_invoice_merge_log" ("customer");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_customer_group" ON "doc_pos_invoice_merge_log" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_consolidated_invoice" ON "doc_pos_invoice_merge_log" ("consolidated_invoice");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_merge_log_consolidated_credit_note" ON "doc_pos_invoice_merge_log" ("consolidated_credit_note");
ALTER TABLE "doc_pos_invoice_merge_log" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pos_invoice_merge_log" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pos_invoice_merge_log";
CREATE POLICY "company_isolation" ON "doc_pos_invoice_merge_log"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_invoice_merge_log', 'POS Invoice Merge Log', 'submittable', 'doc_pos_invoice_merge_log', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Invoice Reference (POS Faktur Referensi)
CREATE TABLE IF NOT EXISTS "doc_pos_invoice_reference" (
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
    "pos_invoice" VARCHAR(140),
    "posting_date" DATE,
    "customer" VARCHAR(140),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_reference_parent_lookup" ON "doc_pos_invoice_reference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_reference_pos_invoice" ON "doc_pos_invoice_reference" ("pos_invoice");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_reference_customer" ON "doc_pos_invoice_reference" ("customer");
CREATE INDEX IF NOT EXISTS "idx_pos_invoice_reference_return_against" ON "doc_pos_invoice_reference" ("return_against");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_invoice_reference', 'POS Invoice Reference', 'child_table', 'doc_pos_invoice_reference', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Item Group (POS Barang Grup)
CREATE TABLE IF NOT EXISTS "doc_pos_item_group" (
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
CREATE INDEX IF NOT EXISTS "idx_pos_item_group_parent_lookup" ON "doc_pos_item_group" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_item_group_item_group" ON "doc_pos_item_group" ("item_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_item_group', 'POS Item Group', 'child_table', 'doc_pos_item_group', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Opening Entry (POS Saldo Awal Entri)
CREATE TABLE IF NOT EXISTS "doc_pos_opening_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "period_start_date" TIMESTAMPTZ,
    "period_end_date" DATE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Open', 'Closed', 'Cancelled')),
    "posting_date" DATE,
    "set_posting_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "pos_profile" VARCHAR(140),
    "pos_closing_entry" VARCHAR(255),
    "user" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_pos_opening_entry_amended_from" ON "doc_pos_opening_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_pos_opening_entry_company" ON "doc_pos_opening_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_pos_opening_entry_pos_profile" ON "doc_pos_opening_entry" ("pos_profile");
CREATE INDEX IF NOT EXISTS "idx_pos_opening_entry_user" ON "doc_pos_opening_entry" ("user");
ALTER TABLE "doc_pos_opening_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pos_opening_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pos_opening_entry";
CREATE POLICY "company_isolation" ON "doc_pos_opening_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_opening_entry', 'POS Opening Entry', 'submittable', 'doc_pos_opening_entry', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Opening Entry Detail (POS Saldo Awal Entri Rincian)
CREATE TABLE IF NOT EXISTS "doc_pos_opening_entry_detail" (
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
    "mode_of_payment" VARCHAR(140),
    "opening_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_pos_opening_entry_detail_parent_lookup" ON "doc_pos_opening_entry_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_opening_entry_detail_mode_of_payment" ON "doc_pos_opening_entry_detail" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_opening_entry_detail', 'POS Opening Entry Detail', 'child_table', 'doc_pos_opening_entry_detail', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Payment Method (POS Pembayaran Metode)
CREATE TABLE IF NOT EXISTS "doc_pos_payment_method" (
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
    "default" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_in_returns" BOOLEAN NOT NULL DEFAULT FALSE,
    "mode_of_payment" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pos_payment_method_parent_lookup" ON "doc_pos_payment_method" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_payment_method_mode_of_payment" ON "doc_pos_payment_method" ("mode_of_payment");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_payment_method', 'POS Payment Method', 'child_table', 'doc_pos_payment_method', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Profile (Profil Kasir (POS))
CREATE TABLE IF NOT EXISTS "doc_pos_profile" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "customer" VARCHAR(140),
    "country" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "warehouse" VARCHAR(140),
    "company_address" VARCHAR(140),
    "set_grand_total_to_default_mop" BOOLEAN NOT NULL DEFAULT FALSE,
    "currency" VARCHAR(140),
    "selling_price_list" VARCHAR(140),
    "write_off_account" VARCHAR(140),
    "write_off_cost_center" VARCHAR(140),
    "write_off_limit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "income_account" VARCHAR(140),
    "expense_account" VARCHAR(140),
    "taxes_and_charges" VARCHAR(140),
    "tax_category" VARCHAR(140),
    "account_for_change_amount" VARCHAR(140),
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "allow_partial_payment" BOOLEAN NOT NULL DEFAULT FALSE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "action_on_new_invoice" VARCHAR(140) CHECK ("action_on_new_invoice" IS NULL OR "action_on_new_invoice" = '' OR "action_on_new_invoice" IN ('Always Ask', 'Save Changes and Load New Invoice', 'Discard Changes and Load New Invoice')),
    "validate_stock_on_save" BOOLEAN NOT NULL DEFAULT FALSE,
    "update_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_receipt_on_order_complete" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_images" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_unavailable_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "auto_add_item_to_cart" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_rate_change" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_discount_change" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_format" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "select_print_heading" VARCHAR(140),
    "utm_source" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_medium" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pos_profile_company" ON "doc_pos_profile" ("company");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_customer" ON "doc_pos_profile" ("customer");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_warehouse" ON "doc_pos_profile" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_company_address" ON "doc_pos_profile" ("company_address");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_currency" ON "doc_pos_profile" ("currency");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_selling_price_list" ON "doc_pos_profile" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_write_off_account" ON "doc_pos_profile" ("write_off_account");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_write_off_cost_center" ON "doc_pos_profile" ("write_off_cost_center");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_income_account" ON "doc_pos_profile" ("income_account");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_expense_account" ON "doc_pos_profile" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_taxes_and_charges" ON "doc_pos_profile" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_tax_category" ON "doc_pos_profile" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_account_for_change_amount" ON "doc_pos_profile" ("account_for_change_amount");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_cost_center" ON "doc_pos_profile" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_project" ON "doc_pos_profile" ("project");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_print_format" ON "doc_pos_profile" ("print_format");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_letter_head" ON "doc_pos_profile" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_tc_name" ON "doc_pos_profile" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_select_print_heading" ON "doc_pos_profile" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_utm_source" ON "doc_pos_profile" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_utm_campaign" ON "doc_pos_profile" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_utm_medium" ON "doc_pos_profile" ("utm_medium");
ALTER TABLE "doc_pos_profile" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pos_profile" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pos_profile";
CREATE POLICY "company_isolation" ON "doc_pos_profile"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_profile', 'POS Profile', 'document', 'doc_pos_profile', 76)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Profile User (POS Profil Pengguna)
CREATE TABLE IF NOT EXISTS "doc_pos_profile_user" (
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
    "default" BOOLEAN NOT NULL DEFAULT FALSE,
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pos_profile_user_parent_lookup" ON "doc_pos_profile_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pos_profile_user_user" ON "doc_pos_profile_user" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_profile_user', 'POS Profile User', 'child_table', 'doc_pos_profile_user', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: POS Search Fields (POS Pencarian Kolom)
CREATE TABLE IF NOT EXISTS "doc_pos_search_fields" (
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
    "field" VARCHAR(140),
    "fieldname" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_pos_search_fields_parent_lookup" ON "doc_pos_search_fields" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_search_fields', 'POS Search Fields', 'child_table', 'doc_pos_search_fields', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] POS Settings (pos_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pos_settings', 'POS Settings', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pricing Rule (Aturan Harga & Diskon)
CREATE TABLE IF NOT EXISTS "doc_pricing_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "title" VARCHAR(255),
    "disable" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_on" VARCHAR(140) CHECK ("apply_on" IS NULL OR "apply_on" = '' OR "apply_on" IN ('Item Code', 'Item Group', 'Brand', 'Transaction')),
    "price_or_product_discount" VARCHAR(140) CHECK ("price_or_product_discount" IS NULL OR "price_or_product_discount" = '' OR "price_or_product_discount" IN ('Price', 'Product')),
    "warehouse" VARCHAR(140),
    "mixed_conditions" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_cumulative" BOOLEAN NOT NULL DEFAULT FALSE,
    "coupon_code_based" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_rule_on_other" VARCHAR(140) CHECK ("apply_rule_on_other" IS NULL OR "apply_rule_on_other" = '' OR "apply_rule_on_other" IN ('Item Code', 'Item Group', 'Brand')),
    "other_item_code" VARCHAR(140),
    "other_item_group" VARCHAR(140),
    "other_brand" VARCHAR(140),
    "selling" BOOLEAN NOT NULL DEFAULT FALSE,
    "buying" BOOLEAN NOT NULL DEFAULT FALSE,
    "applicable_for" VARCHAR(140) CHECK ("applicable_for" IS NULL OR "applicable_for" = '' OR "applicable_for" IN ('Customer', 'Customer Group', 'Territory', 'Sales Partner', 'Campaign', 'Supplier', 'Supplier Group')),
    "customer" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "territory" VARCHAR(140),
    "sales_partner" VARCHAR(140),
    "campaign" VARCHAR(140),
    "supplier" VARCHAR(140),
    "supplier_group" VARCHAR(140),
    "min_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "min_amt" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_amt" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "same_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "free_item" VARCHAR(140),
    "free_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "free_item_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "free_item_uom" VARCHAR(140),
    "round_free_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "dont_enforce_free_item_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_recursive" BOOLEAN NOT NULL DEFAULT FALSE,
    "recurse_for" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "apply_recursion_over" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valid_from" DATE,
    "valid_upto" DATE,
    "company" VARCHAR(140),
    "currency" VARCHAR(140),
    "margin_type" VARCHAR(140) CHECK ("margin_type" IS NULL OR "margin_type" = '' OR "margin_type" IN ('Percentage', 'Amount')),
    "margin_rate_or_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_or_discount" VARCHAR(140) CHECK ("rate_or_discount" IS NULL OR "rate_or_discount" = '' OR "rate_or_discount" IN ('Rate', 'Discount Percentage', 'Discount Amount')),
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "for_price_list" VARCHAR(140),
    "condition" TEXT,
    "apply_multiple_pricing_rules" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_discount_on_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "threshold_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "validate_applied_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "rule_description" TEXT,
    "has_priority" BOOLEAN NOT NULL DEFAULT FALSE,
    "priority" VARCHAR(140) CHECK ("priority" IS NULL OR "priority" = '' OR "priority" IN ('1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17', '18', '19', '20')),
    "promotional_scheme_id" VARCHAR(255),
    "promotional_scheme" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_warehouse" ON "doc_pricing_rule" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_other_item_code" ON "doc_pricing_rule" ("other_item_code");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_other_item_group" ON "doc_pricing_rule" ("other_item_group");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_other_brand" ON "doc_pricing_rule" ("other_brand");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_customer" ON "doc_pricing_rule" ("customer");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_customer_group" ON "doc_pricing_rule" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_territory" ON "doc_pricing_rule" ("territory");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_sales_partner" ON "doc_pricing_rule" ("sales_partner");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_campaign" ON "doc_pricing_rule" ("campaign");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_supplier" ON "doc_pricing_rule" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_supplier_group" ON "doc_pricing_rule" ("supplier_group");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_free_item" ON "doc_pricing_rule" ("free_item");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_free_item_uom" ON "doc_pricing_rule" ("free_item_uom");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_company" ON "doc_pricing_rule" ("company");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_currency" ON "doc_pricing_rule" ("currency");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_for_price_list" ON "doc_pricing_rule" ("for_price_list");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_promotional_scheme" ON "doc_pricing_rule" ("promotional_scheme");
ALTER TABLE "doc_pricing_rule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pricing_rule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pricing_rule";
CREATE POLICY "company_isolation" ON "doc_pricing_rule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pricing_rule', 'Pricing Rule', 'document', 'doc_pricing_rule', 88)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pricing Rule Brand (Penetapan Harga Aturan Merek)
CREATE TABLE IF NOT EXISTS "doc_pricing_rule_brand" (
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
    "brand" VARCHAR(140),
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_brand_parent_lookup" ON "doc_pricing_rule_brand" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_brand_brand" ON "doc_pricing_rule_brand" ("brand");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_brand_uom" ON "doc_pricing_rule_brand" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pricing_rule_brand', 'Pricing Rule Brand', 'child_table', 'doc_pricing_rule_brand', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pricing Rule Detail (Penetapan Harga Aturan Rincian)
CREATE TABLE IF NOT EXISTS "doc_pricing_rule_detail" (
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
    "pricing_rule" VARCHAR(140),
    "item_code" VARCHAR(255),
    "margin_type" VARCHAR(255),
    "rate_or_discount" VARCHAR(255),
    "child_docname" VARCHAR(255),
    "rule_applied" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_detail_parent_lookup" ON "doc_pricing_rule_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_detail_pricing_rule" ON "doc_pricing_rule_detail" ("pricing_rule");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pricing_rule_detail', 'Pricing Rule Detail', 'child_table', 'doc_pricing_rule_detail', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pricing Rule Item Code (Penetapan Harga Aturan Barang Kode)
CREATE TABLE IF NOT EXISTS "doc_pricing_rule_item_code" (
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
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_item_code_parent_lookup" ON "doc_pricing_rule_item_code" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_item_code_item_code" ON "doc_pricing_rule_item_code" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_item_code_uom" ON "doc_pricing_rule_item_code" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pricing_rule_item_code', 'Pricing Rule Item Code', 'child_table', 'doc_pricing_rule_item_code', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pricing Rule Item Group (Penetapan Harga Aturan Barang Grup)
CREATE TABLE IF NOT EXISTS "doc_pricing_rule_item_group" (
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
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_item_group_parent_lookup" ON "doc_pricing_rule_item_group" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_item_group_item_group" ON "doc_pricing_rule_item_group" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_pricing_rule_item_group_uom" ON "doc_pricing_rule_item_group" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pricing_rule_item_group', 'Pricing Rule Item Group', 'child_table', 'doc_pricing_rule_item_group', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Deferred Accounting (Proses Ditangguhkan Akuntansi)
CREATE TABLE IF NOT EXISTS "doc_process_deferred_accounting" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Income', 'Expense')),
    "account" VARCHAR(140),
    "posting_date" DATE,
    "start_date" DATE,
    "end_date" DATE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_process_deferred_accounting_amended_from" ON "doc_process_deferred_accounting" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_process_deferred_accounting_company" ON "doc_process_deferred_accounting" ("company");
CREATE INDEX IF NOT EXISTS "idx_process_deferred_accounting_account" ON "doc_process_deferred_accounting" ("account");
ALTER TABLE "doc_process_deferred_accounting" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_process_deferred_accounting" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_process_deferred_accounting";
CREATE POLICY "company_isolation" ON "doc_process_deferred_accounting"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_deferred_accounting', 'Process Deferred Accounting', 'submittable', 'doc_process_deferred_accounting', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Payment Reconciliation (Proses Pembayaran Rekonsiliasi)
CREATE TABLE IF NOT EXISTS "doc_process_payment_reconciliation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "receivable_payable_account" VARCHAR(140),
    "default_advance_account" VARCHAR(140),
    "from_invoice_date" DATE,
    "to_invoice_date" DATE,
    "from_payment_date" DATE,
    "to_payment_date" DATE,
    "cost_center" VARCHAR(140),
    "bank_cash_account" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'Running', 'Paused', 'Completed', 'Partially Reconciled', 'Failed', 'Cancelled')),
    "error_log" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_amended_from" ON "doc_process_payment_reconciliation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_company" ON "doc_process_payment_reconciliation" ("company");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_party_type" ON "doc_process_payment_reconciliation" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_receivable_payable_account" ON "doc_process_payment_reconciliation" ("receivable_payable_account");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_default_advance_account" ON "doc_process_payment_reconciliation" ("default_advance_account");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_cost_center" ON "doc_process_payment_reconciliation" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_bank_cash_account" ON "doc_process_payment_reconciliation" ("bank_cash_account");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_party_type_party" ON "doc_process_payment_reconciliation" ("party_type", "party");
ALTER TABLE "doc_process_payment_reconciliation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_process_payment_reconciliation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_process_payment_reconciliation";
CREATE POLICY "company_isolation" ON "doc_process_payment_reconciliation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_payment_reconciliation', 'Process Payment Reconciliation', 'submittable', 'doc_process_payment_reconciliation', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Payment Reconciliation Log (Proses Pembayaran Rekonsiliasi Log)
CREATE TABLE IF NOT EXISTS "doc_process_payment_reconciliation_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "process_pr" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Running', 'Paused', 'Reconciled', 'Partially Reconciled', 'Failed', 'Cancelled')),
    "allocated" BOOLEAN NOT NULL DEFAULT FALSE,
    "reconciled" BOOLEAN NOT NULL DEFAULT FALSE,
    "total_allocations" BIGINT NOT NULL DEFAULT 0,
    "reconciled_entries" BIGINT NOT NULL DEFAULT 0,
    "error_log" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_process_pr" ON "doc_process_payment_reconciliation_log" ("process_pr");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_payment_reconciliation_log', 'Process Payment Reconciliation Log', 'document', 'doc_process_payment_reconciliation_log', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Payment Reconciliation Log Allocations (Proses Pembayaran Rekonsiliasi Log Allocations)
CREATE TABLE IF NOT EXISTS "doc_process_payment_reconciliation_log_allocations" (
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
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "reference_row" VARCHAR(255),
    "invoice_type" VARCHAR(140),
    "invoice_number" VARCHAR(140),
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "unreconciled_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_advance" VARCHAR(255),
    "difference_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gain_loss_posting_date" DATE,
    "difference_account" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "currency" VARCHAR(140),
    "reconciled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_par_ab721ee2" ON "doc_process_payment_reconciliation_log_allocations" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_ref_4f7099b1" ON "doc_process_payment_reconciliation_log_allocations" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_invoice_type" ON "doc_process_payment_reconciliation_log_allocations" ("invoice_type");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_dif_14cc2bb7" ON "doc_process_payment_reconciliation_log_allocations" ("difference_account");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_currency" ON "doc_process_payment_reconciliation_log_allocations" ("currency");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_ref_f4815cc0" ON "doc_process_payment_reconciliation_log_allocations" ("reference_type", "reference_name");
CREATE INDEX IF NOT EXISTS "idx_process_payment_reconciliation_log_allocations_inv_5aa1ad56" ON "doc_process_payment_reconciliation_log_allocations" ("invoice_type", "invoice_number");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_payment_reconciliation_log_allocations', 'Process Payment Reconciliation Log Allocations', 'child_table', 'doc_process_payment_reconciliation_log_allocations', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Period Closing Voucher (Proses Periode Penutupan Voucher)
CREATE TABLE IF NOT EXISTS "doc_process_period_closing_voucher" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "parent_pcv" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'Running', 'Paused', 'Completed', 'Cancelled')),
    "p_l_closing_balance" JSONB,
    "bs_closing_balance" JSONB,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_process_period_closing_voucher_amended_from" ON "doc_process_period_closing_voucher" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_process_period_closing_voucher_parent_pcv" ON "doc_process_period_closing_voucher" ("parent_pcv");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_period_closing_voucher', 'Process Period Closing Voucher', 'submittable', 'doc_process_period_closing_voucher', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Period Closing Voucher Detail (Proses Periode Penutupan Voucher Rincian)
CREATE TABLE IF NOT EXISTS "doc_process_period_closing_voucher_detail" (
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
    "processing_date" DATE,
    "report_type" VARCHAR(140) CHECK ("report_type" IS NULL OR "report_type" = '' OR "report_type" IN ('Profit and Loss', 'Balance Sheet')),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'Running', 'Paused', 'Completed', 'Cancelled')),
    "closing_balance" JSONB
);
CREATE INDEX IF NOT EXISTS "idx_process_period_closing_voucher_detail_parent_lookup" ON "doc_process_period_closing_voucher_detail" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_period_closing_voucher_detail', 'Process Period Closing Voucher Detail', 'child_table', 'doc_process_period_closing_voucher_detail', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Statement Of Accounts (Proses Laporan dari Akuntansi)
CREATE TABLE IF NOT EXISTS "doc_process_statement_of_accounts" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "report" VARCHAR(140) CHECK ("report" IS NULL OR "report" = '' OR "report" IN ('General Ledger', 'Accounts Receivable')),
    "from_date" DATE,
    "posting_date" DATE,
    "company" VARCHAR(140),
    "account" VARCHAR(140),
    "categorize_by" VARCHAR(140) CHECK ("categorize_by" IS NULL OR "categorize_by" = '' OR "categorize_by" IN ('Categorize by Voucher', 'Categorize by Voucher (Consolidated)')),
    "territory" VARCHAR(140),
    "show_opening_entries" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_exchange_rate_revaluation_journals" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_cr_dr_notes" BOOLEAN NOT NULL DEFAULT FALSE,
    "to_date" DATE,
    "finance_book" VARCHAR(140),
    "currency" VARCHAR(140),
    "payment_terms_template" VARCHAR(140),
    "sales_partner" VARCHAR(140),
    "sales_person" VARCHAR(140),
    "show_remarks" BOOLEAN NOT NULL DEFAULT FALSE,
    "based_on_payment_terms" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_future_payments" BOOLEAN NOT NULL DEFAULT FALSE,
    "customer_collection" VARCHAR(140) CHECK ("customer_collection" IS NULL OR "customer_collection" = '' OR "customer_collection" IN ('Customer Group', 'Territory', 'Sales Partner', 'Sales Person')),
    "collection_name" VARCHAR(140),
    "primary_mandatory" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_net_values_in_party_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_format" VARCHAR(140),
    "orientation" VARCHAR(140) CHECK ("orientation" IS NULL OR "orientation" = '' OR "orientation" IN ('Landscape', 'Portrait')),
    "include_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_ageing" BOOLEAN NOT NULL DEFAULT FALSE,
    "ageing_based_on" VARCHAR(140) CHECK ("ageing_based_on" IS NULL OR "ageing_based_on" = '' OR "ageing_based_on" IN ('Due Date', 'Posting Date')),
    "letter_head" VARCHAR(140),
    "terms_and_conditions" VARCHAR(140),
    "enable_auto_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "sender" VARCHAR(140),
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('Daily', 'Weekly', 'Biweekly', 'Monthly', 'Quarterly')),
    "filter_duration" BIGINT NOT NULL DEFAULT 0,
    "start_date" DATE,
    "pdf_name" VARCHAR(255),
    "subject" VARCHAR(255),
    "body" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_company" ON "doc_process_statement_of_accounts" ("company");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_account" ON "doc_process_statement_of_accounts" ("account");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_territory" ON "doc_process_statement_of_accounts" ("territory");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_finance_book" ON "doc_process_statement_of_accounts" ("finance_book");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_currency" ON "doc_process_statement_of_accounts" ("currency");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_payment_terms_template" ON "doc_process_statement_of_accounts" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_sales_partner" ON "doc_process_statement_of_accounts" ("sales_partner");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_sales_person" ON "doc_process_statement_of_accounts" ("sales_person");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_print_format" ON "doc_process_statement_of_accounts" ("print_format");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_letter_head" ON "doc_process_statement_of_accounts" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_terms_and_conditions" ON "doc_process_statement_of_accounts" ("terms_and_conditions");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_sender" ON "doc_process_statement_of_accounts" ("sender");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_customer_collection__9cfce5ca" ON "doc_process_statement_of_accounts" ("customer_collection", "collection_name");
ALTER TABLE "doc_process_statement_of_accounts" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_process_statement_of_accounts" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_process_statement_of_accounts";
CREATE POLICY "company_isolation" ON "doc_process_statement_of_accounts"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_statement_of_accounts', 'Process Statement Of Accounts', 'document', 'doc_process_statement_of_accounts', 58)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Statement Of Accounts CC (Proses Laporan dari Akuntansi CC)
CREATE TABLE IF NOT EXISTS "doc_process_statement_of_accounts_cc" (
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
    "cc" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_cc_parent_lookup" ON "doc_process_statement_of_accounts_cc" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_cc_cc" ON "doc_process_statement_of_accounts_cc" ("cc");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_statement_of_accounts_cc', 'Process Statement Of Accounts CC', 'child_table', 'doc_process_statement_of_accounts_cc', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Statement Of Accounts Customer (Proses Laporan dari Akuntansi Pelanggan)
CREATE TABLE IF NOT EXISTS "doc_process_statement_of_accounts_customer" (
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
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "billing_email" VARCHAR(255),
    "primary_email" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_customer_parent_lookup" ON "doc_process_statement_of_accounts_customer" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_process_statement_of_accounts_customer_customer" ON "doc_process_statement_of_accounts_customer" ("customer");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_statement_of_accounts_customer', 'Process Statement Of Accounts Customer', 'child_table', 'doc_process_statement_of_accounts_customer', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Process Subscription (Proses Langganan)
CREATE TABLE IF NOT EXISTS "doc_process_subscription" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "posting_date" DATE,
    "subscription" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_process_subscription_amended_from" ON "doc_process_subscription" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_process_subscription_subscription" ON "doc_process_subscription" ("subscription");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('process_subscription', 'Process Subscription', 'submittable', 'doc_process_subscription', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Promotional Scheme (Promosi Scheme)
CREATE TABLE IF NOT EXISTS "doc_promotional_scheme" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "apply_on" VARCHAR(140) CHECK ("apply_on" IS NULL OR "apply_on" = '' OR "apply_on" IN ('Item Code', 'Item Group', 'Brand', 'Transaction')),
    "disable" BOOLEAN NOT NULL DEFAULT FALSE,
    "mixed_conditions" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_cumulative" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_rule_on_other" VARCHAR(140) CHECK ("apply_rule_on_other" IS NULL OR "apply_rule_on_other" = '' OR "apply_rule_on_other" IN ('Item Code', 'Item Group', 'Brand')),
    "other_item_code" VARCHAR(140),
    "other_item_group" VARCHAR(140),
    "other_brand" VARCHAR(140),
    "selling" BOOLEAN NOT NULL DEFAULT FALSE,
    "buying" BOOLEAN NOT NULL DEFAULT FALSE,
    "applicable_for" VARCHAR(140) CHECK ("applicable_for" IS NULL OR "applicable_for" = '' OR "applicable_for" IN ('Customer', 'Customer Group', 'Territory', 'Sales Partner', 'Campaign', 'Supplier', 'Supplier Group')),
    "valid_from" DATE,
    "valid_upto" DATE,
    "company" VARCHAR(140),
    "currency" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_other_item_code" ON "doc_promotional_scheme" ("other_item_code");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_other_item_group" ON "doc_promotional_scheme" ("other_item_group");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_other_brand" ON "doc_promotional_scheme" ("other_brand");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_company" ON "doc_promotional_scheme" ("company");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_currency" ON "doc_promotional_scheme" ("currency");
ALTER TABLE "doc_promotional_scheme" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_promotional_scheme" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_promotional_scheme";
CREATE POLICY "company_isolation" ON "doc_promotional_scheme"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('promotional_scheme', 'Promotional Scheme', 'document', 'doc_promotional_scheme', 37)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Promotional Scheme Price Discount (Promosi Scheme Harga Diskon)
CREATE TABLE IF NOT EXISTS "doc_promotional_scheme_price_discount" (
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
    "disable" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_multiple_pricing_rules" BOOLEAN NOT NULL DEFAULT FALSE,
    "rule_description" TEXT,
    "min_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "min_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_or_discount" VARCHAR(140) CHECK ("rate_or_discount" IS NULL OR "rate_or_discount" = '' OR "rate_or_discount" IN ('Rate', 'Discount Percentage', 'Discount Amount')),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "for_price_list" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "threshold_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "validate_applied_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "priority" VARCHAR(140) CHECK ("priority" IS NULL OR "priority" = '' OR "priority" IN ('1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17', '18', '19', '20')),
    "apply_discount_on_rate" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_price_discount_parent_lookup" ON "doc_promotional_scheme_price_discount" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_price_discount_for_price_list" ON "doc_promotional_scheme_price_discount" ("for_price_list");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_price_discount_warehouse" ON "doc_promotional_scheme_price_discount" ("warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('promotional_scheme_price_discount', 'Promotional Scheme Price Discount', 'child_table', 'doc_promotional_scheme_price_discount', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Promotional Scheme Product Discount (Promosi Scheme Produk Diskon)
CREATE TABLE IF NOT EXISTS "doc_promotional_scheme_product_discount" (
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
    "disable" BOOLEAN NOT NULL DEFAULT FALSE,
    "apply_multiple_pricing_rules" BOOLEAN NOT NULL DEFAULT FALSE,
    "rule_description" TEXT,
    "min_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "min_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "same_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "free_item" VARCHAR(140),
    "free_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "free_item_uom" VARCHAR(140),
    "free_item_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "round_free_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "warehouse" VARCHAR(140),
    "threshold_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "priority" VARCHAR(140) CHECK ("priority" IS NULL OR "priority" = '' OR "priority" IN ('1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12', '13', '14', '15', '16', '17', '18', '19', '20')),
    "is_recursive" BOOLEAN NOT NULL DEFAULT FALSE,
    "recurse_for" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "apply_recursion_over" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_product_discount_parent_lookup" ON "doc_promotional_scheme_product_discount" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_product_discount_free_item" ON "doc_promotional_scheme_product_discount" ("free_item");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_product_discount_free_item_uom" ON "doc_promotional_scheme_product_discount" ("free_item_uom");
CREATE INDEX IF NOT EXISTS "idx_promotional_scheme_product_discount_warehouse" ON "doc_promotional_scheme_product_discount" ("warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('promotional_scheme_product_discount', 'Promotional Scheme Product Discount', 'child_table', 'doc_promotional_scheme_product_discount', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: PSOA Cost Center (PSOA Biaya Pusat)
CREATE TABLE IF NOT EXISTS "doc_psoa_cost_center" (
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
    "cost_center_name" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_psoa_cost_center_parent_lookup" ON "doc_psoa_cost_center" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_psoa_cost_center_cost_center_name" ON "doc_psoa_cost_center" ("cost_center_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('psoa_cost_center', 'PSOA Cost Center', 'child_table', 'doc_psoa_cost_center', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: PSOA Project (PSOA Proyek)
CREATE TABLE IF NOT EXISTS "doc_psoa_project" (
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
    "project_name" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_psoa_project_parent_lookup" ON "doc_psoa_project" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_psoa_project_project_name" ON "doc_psoa_project" ("project_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('psoa_project', 'PSOA Project', 'child_table', 'doc_psoa_project', 1)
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
ALTER TABLE "doc_purchase_invoice" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_purchase_invoice" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_purchase_invoice";
CREATE POLICY "company_isolation" ON "doc_purchase_invoice"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_invoice', 'Purchase Invoice', 'submittable', 'doc_purchase_invoice', 205)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Invoice Advance (Pembelian Faktur Uang Muka)
CREATE TABLE IF NOT EXISTS "doc_purchase_invoice_advance" (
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
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "remarks" TEXT,
    "reference_row" VARCHAR(255),
    "advance_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "exchange_gain_loss" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ref_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference_posting_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_advance_parent_lookup" ON "doc_purchase_invoice_advance" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_advance_reference_type" ON "doc_purchase_invoice_advance" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_purchase_invoice_advance_reference_type_reference_name" ON "doc_purchase_invoice_advance" ("reference_type", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_invoice_advance', 'Purchase Invoice Advance', 'child_table', 'doc_purchase_invoice_advance', 10)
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

-- DocType: Purchase Taxes and Charges (Pembelian Pajak & Biaya)
CREATE TABLE IF NOT EXISTS "doc_purchase_taxes_and_charges" (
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
    "category" VARCHAR(140) CHECK ("category" IS NULL OR "category" = '' OR "category" IN ('Valuation and Total', 'Valuation', 'Total')),
    "add_deduct_tax" VARCHAR(140) CHECK ("add_deduct_tax" IS NULL OR "add_deduct_tax" = '' OR "add_deduct_tax" IN ('Add', 'Deduct')),
    "charge_type" VARCHAR(140) CHECK ("charge_type" IS NULL OR "charge_type" = '' OR "charge_type" IN ('Actual', 'On Net Total', 'On Previous Row Amount', 'On Previous Row Total', 'On Item Quantity')),
    "row_id" VARCHAR(255),
    "account_head" VARCHAR(140),
    "description" TEXT,
    "is_tax_withholding_account" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_by_item_tax_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "allocate_full_amount_to_stock_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "included_in_print_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "included_in_paid_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "account_currency" VARCHAR(140),
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_amount_after_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_tax_amount_after_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "dont_recompute_tax" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_parent_lookup" ON "doc_purchase_taxes_and_charges" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_account_head" ON "doc_purchase_taxes_and_charges" ("account_head");
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_cost_center" ON "doc_purchase_taxes_and_charges" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_project" ON "doc_purchase_taxes_and_charges" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_account_currency" ON "doc_purchase_taxes_and_charges" ("account_currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_taxes_and_charges', 'Purchase Taxes and Charges', 'child_table', 'doc_purchase_taxes_and_charges', 32)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Taxes and Charges Template (Templat Pajak Pembelian)
CREATE TABLE IF NOT EXISTS "doc_purchase_taxes_and_charges_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "tax_category" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_template_company" ON "doc_purchase_taxes_and_charges_template" ("company");
CREATE INDEX IF NOT EXISTS "idx_purchase_taxes_and_charges_template_tax_category" ON "doc_purchase_taxes_and_charges_template" ("tax_category");
ALTER TABLE "doc_purchase_taxes_and_charges_template" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_purchase_taxes_and_charges_template" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_purchase_taxes_and_charges_template";
CREATE POLICY "company_isolation" ON "doc_purchase_taxes_and_charges_template"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_taxes_and_charges_template', 'Purchase Taxes and Charges Template', 'document', 'doc_purchase_taxes_and_charges_template', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Repost Accounting Ledger (Hitung Ulang Akuntansi Buku Besar)
CREATE TABLE IF NOT EXISTS "doc_repost_accounting_ledger" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "delete_cancelled_entries" BOOLEAN NOT NULL DEFAULT FALSE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'In Progress', 'Partially Reposted', 'Completed', 'Failed', 'Cancelled')),
    "error_log" TEXT,
    "scheduled_job" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_repost_accounting_ledger_amended_from" ON "doc_repost_accounting_ledger" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_repost_accounting_ledger_company" ON "doc_repost_accounting_ledger" ("company");
CREATE INDEX IF NOT EXISTS "idx_repost_accounting_ledger_scheduled_job" ON "doc_repost_accounting_ledger" ("scheduled_job");
ALTER TABLE "doc_repost_accounting_ledger" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_repost_accounting_ledger" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_repost_accounting_ledger";
CREATE POLICY "company_isolation" ON "doc_repost_accounting_ledger"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('repost_accounting_ledger', 'Repost Accounting Ledger', 'submittable', 'doc_repost_accounting_ledger', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Repost Accounting Ledger Items (Hitung Ulang Akuntansi Buku Besar Barang)
CREATE TABLE IF NOT EXISTS "doc_repost_accounting_ledger_items" (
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
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Reposted', 'Skipped', 'Failed')),
    "traceback" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_repost_accounting_ledger_items_parent_lookup" ON "doc_repost_accounting_ledger_items" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_repost_accounting_ledger_items_voucher_type" ON "doc_repost_accounting_ledger_items" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_repost_accounting_ledger_items_voucher_type_voucher_no" ON "doc_repost_accounting_ledger_items" ("voucher_type", "voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('repost_accounting_ledger_items', 'Repost Accounting Ledger Items', 'child_table', 'doc_repost_accounting_ledger_items', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Repost Allowed Types (Hitung Ulang Diizinkan Tipe)
CREATE TABLE IF NOT EXISTS "doc_repost_allowed_types" (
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
    "document_type" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_repost_allowed_types_parent_lookup" ON "doc_repost_allowed_types" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_repost_allowed_types_document_type" ON "doc_repost_allowed_types" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('repost_allowed_types', 'Repost Allowed Types', 'child_table', 'doc_repost_allowed_types', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Repost Payment Ledger (Hitung Ulang Pembayaran Buku Besar)
CREATE TABLE IF NOT EXISTS "doc_repost_payment_ledger" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "posting_date" DATE,
    "voucher_type" VARCHAR(140),
    "add_manually" BOOLEAN NOT NULL DEFAULT FALSE,
    "repost_status" VARCHAR(140) CHECK ("repost_status" IS NULL OR "repost_status" = '' OR "repost_status" IN ('Queued', 'Failed', 'Completed')),
    "repost_error_log" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_repost_payment_ledger_amended_from" ON "doc_repost_payment_ledger" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_repost_payment_ledger_company" ON "doc_repost_payment_ledger" ("company");
CREATE INDEX IF NOT EXISTS "idx_repost_payment_ledger_voucher_type" ON "doc_repost_payment_ledger" ("voucher_type");
ALTER TABLE "doc_repost_payment_ledger" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_repost_payment_ledger" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_repost_payment_ledger";
CREATE POLICY "company_isolation" ON "doc_repost_payment_ledger"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('repost_payment_ledger', 'Repost Payment Ledger', 'submittable', 'doc_repost_payment_ledger', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Repost Payment Ledger Items (Hitung Ulang Pembayaran Buku Besar Barang)
CREATE TABLE IF NOT EXISTS "doc_repost_payment_ledger_items" (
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
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_repost_payment_ledger_items_parent_lookup" ON "doc_repost_payment_ledger_items" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_repost_payment_ledger_items_voucher_type" ON "doc_repost_payment_ledger_items" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_repost_payment_ledger_items_voucher_type_voucher_no" ON "doc_repost_payment_ledger_items" ("voucher_type", "voucher_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('repost_payment_ledger_items', 'Repost Payment Ledger Items', 'child_table', 'doc_repost_payment_ledger_items', 2)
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
ALTER TABLE "doc_sales_invoice" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_sales_invoice" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_sales_invoice";
CREATE POLICY "company_isolation" ON "doc_sales_invoice"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice', 'Sales Invoice', 'submittable', 'doc_sales_invoice', 255)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Invoice Advance (Penjualan Faktur Uang Muka)
CREATE TABLE IF NOT EXISTS "doc_sales_invoice_advance" (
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
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "remarks" TEXT,
    "reference_row" VARCHAR(255),
    "advance_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "exchange_gain_loss" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ref_exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "difference_posting_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_advance_parent_lookup" ON "doc_sales_invoice_advance" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_advance_reference_type" ON "doc_sales_invoice_advance" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_advance_reference_type_reference_name" ON "doc_sales_invoice_advance" ("reference_type", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice_advance', 'Sales Invoice Advance', 'child_table', 'doc_sales_invoice_advance', 10)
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

-- DocType: Sales Invoice Payment (Penjualan Faktur Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_sales_invoice_payment" (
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
    "default" BOOLEAN NOT NULL DEFAULT FALSE,
    "mode_of_payment" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reference_no" VARCHAR(255),
    "account" VARCHAR(140),
    "type" VARCHAR(255),
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "clearance_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_payment_parent_lookup" ON "doc_sales_invoice_payment" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_payment_mode_of_payment" ON "doc_sales_invoice_payment" ("mode_of_payment");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_payment_account" ON "doc_sales_invoice_payment" ("account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice_payment', 'Sales Invoice Payment', 'child_table', 'doc_sales_invoice_payment', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Invoice Reference (Penjualan Faktur Referensi)
CREATE TABLE IF NOT EXISTS "doc_sales_invoice_reference" (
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
    "sales_invoice" VARCHAR(140),
    "posting_date" DATE,
    "customer" VARCHAR(140),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_reference_parent_lookup" ON "doc_sales_invoice_reference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_reference_sales_invoice" ON "doc_sales_invoice_reference" ("sales_invoice");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_reference_customer" ON "doc_sales_invoice_reference" ("customer");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_reference_return_against" ON "doc_sales_invoice_reference" ("return_against");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice_reference', 'Sales Invoice Reference', 'child_table', 'doc_sales_invoice_reference', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Invoice Timesheet (Penjualan Faktur Catatan Jam Kerja)
CREATE TABLE IF NOT EXISTS "doc_sales_invoice_timesheet" (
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
    "description" TEXT,
    "from_time" TIMESTAMPTZ,
    "to_time" TIMESTAMPTZ,
    "billing_hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billing_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "time_sheet" VARCHAR(140),
    "timesheet_detail" VARCHAR(255),
    "project_name" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_timesheet_parent_lookup" ON "doc_sales_invoice_timesheet" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_timesheet_activity_type" ON "doc_sales_invoice_timesheet" ("activity_type");
CREATE INDEX IF NOT EXISTS "idx_sales_invoice_timesheet_time_sheet" ON "doc_sales_invoice_timesheet" ("time_sheet");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_invoice_timesheet', 'Sales Invoice Timesheet', 'child_table', 'doc_sales_invoice_timesheet', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Partner Item (Penjualan Mitra Barang)
CREATE TABLE IF NOT EXISTS "doc_sales_partner_item" (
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
    "sales_partner" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sales_partner_item_parent_lookup" ON "doc_sales_partner_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_partner_item_sales_partner" ON "doc_sales_partner_item" ("sales_partner");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_partner_item', 'Sales Partner Item', 'child_table', 'doc_sales_partner_item', 1)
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

-- DocType: Sales Taxes and Charges Template (Templat Pajak Penjualan)
CREATE TABLE IF NOT EXISTS "doc_sales_taxes_and_charges_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "company" VARCHAR(140),
    "tax_category" VARCHAR(140),
    "tax_additional_info" VARCHAR(140),
    "tax_facility_stamp" VARCHAR(140),
    "transaction_code" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_template_company" ON "doc_sales_taxes_and_charges_template" ("company");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_template_tax_category" ON "doc_sales_taxes_and_charges_template" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_template_tax_additional_info" ON "doc_sales_taxes_and_charges_template" ("tax_additional_info");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_template_tax_facility_stamp" ON "doc_sales_taxes_and_charges_template" ("tax_facility_stamp");
CREATE INDEX IF NOT EXISTS "idx_sales_taxes_and_charges_template_transaction_code" ON "doc_sales_taxes_and_charges_template" ("transaction_code");
ALTER TABLE "doc_sales_taxes_and_charges_template" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_sales_taxes_and_charges_template" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_sales_taxes_and_charges_template";
CREATE POLICY "company_isolation" ON "doc_sales_taxes_and_charges_template"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_taxes_and_charges_template', 'Sales Taxes and Charges Template', 'document', 'doc_sales_taxes_and_charges_template', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Share Balance (Bagikan Saldo)
CREATE TABLE IF NOT EXISTS "doc_share_balance" (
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
    "share_type" VARCHAR(140),
    "from_no" BIGINT NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "no_of_shares" BIGINT NOT NULL DEFAULT 0,
    "to_no" BIGINT NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_company" BOOLEAN NOT NULL DEFAULT FALSE,
    "current_state" VARCHAR(140) CHECK ("current_state" IS NULL OR "current_state" = '' OR "current_state" IN ('Issued', 'Purchased'))
);
CREATE INDEX IF NOT EXISTS "idx_share_balance_parent_lookup" ON "doc_share_balance" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_share_balance_share_type" ON "doc_share_balance" ("share_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('share_balance', 'Share Balance', 'child_table', 'doc_share_balance', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Share Transfer (Bagikan Transfer)
CREATE TABLE IF NOT EXISTS "doc_share_transfer" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "transfer_type" VARCHAR(140) CHECK ("transfer_type" IS NULL OR "transfer_type" = '' OR "transfer_type" IN ('Issue', 'Purchase', 'Transfer')),
    "date" DATE,
    "from_shareholder" VARCHAR(140),
    "from_folio_no" VARCHAR(255),
    "to_shareholder" VARCHAR(140),
    "to_folio_no" VARCHAR(255),
    "equity_or_liability_account" VARCHAR(140),
    "asset_account" VARCHAR(140),
    "share_type" VARCHAR(140),
    "from_no" BIGINT NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "no_of_shares" BIGINT NOT NULL DEFAULT 0,
    "to_no" BIGINT NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "remarks" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_share_transfer_amended_from" ON "doc_share_transfer" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_share_transfer_from_shareholder" ON "doc_share_transfer" ("from_shareholder");
CREATE INDEX IF NOT EXISTS "idx_share_transfer_to_shareholder" ON "doc_share_transfer" ("to_shareholder");
CREATE INDEX IF NOT EXISTS "idx_share_transfer_equity_or_liability_account" ON "doc_share_transfer" ("equity_or_liability_account");
CREATE INDEX IF NOT EXISTS "idx_share_transfer_asset_account" ON "doc_share_transfer" ("asset_account");
CREATE INDEX IF NOT EXISTS "idx_share_transfer_share_type" ON "doc_share_transfer" ("share_type");
CREATE INDEX IF NOT EXISTS "idx_share_transfer_company" ON "doc_share_transfer" ("company");
ALTER TABLE "doc_share_transfer" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_share_transfer" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_share_transfer";
CREATE POLICY "company_isolation" ON "doc_share_transfer"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('share_transfer', 'Share Transfer', 'submittable', 'doc_share_transfer', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Share Type (Bagikan Tipe)
CREATE TABLE IF NOT EXISTS "doc_share_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_share_type_title" ON "doc_share_type" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('share_type', 'Share Type', 'document', 'doc_share_type', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shareholder (Pemegang Saham)
CREATE TABLE IF NOT EXISTS "doc_shareholder" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "naming_series" VARCHAR(140),
    "folio_no" VARCHAR(255),
    "company" VARCHAR(140),
    "is_company" BOOLEAN NOT NULL DEFAULT FALSE,
    "contact_list" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_shareholder_folio_no" ON "doc_shareholder" ("folio_no") WHERE "folio_no" IS NOT NULL AND "folio_no" <> '';
CREATE INDEX IF NOT EXISTS "idx_shareholder_company" ON "doc_shareholder" ("company");
ALTER TABLE "doc_shareholder" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_shareholder" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_shareholder";
CREATE POLICY "company_isolation" ON "doc_shareholder"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shareholder', 'Shareholder', 'document', 'doc_shareholder', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipping Rule (Aturan Pengiriman)
CREATE TABLE IF NOT EXISTS "doc_shipping_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "label" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "shipping_rule_type" VARCHAR(140) CHECK ("shipping_rule_type" IS NULL OR "shipping_rule_type" = '' OR "shipping_rule_type" IN ('Selling', 'Buying')),
    "company" VARCHAR(140),
    "account" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "calculate_based_on" VARCHAR(140) CHECK ("calculate_based_on" IS NULL OR "calculate_based_on" = '' OR "calculate_based_on" IN ('Fixed', 'Net Total', 'Net Weight')),
    "shipping_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_shipping_rule_label" ON "doc_shipping_rule" ("label") WHERE "label" IS NOT NULL AND "label" <> '';
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_company" ON "doc_shipping_rule" ("company");
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_account" ON "doc_shipping_rule" ("account");
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_cost_center" ON "doc_shipping_rule" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_project" ON "doc_shipping_rule" ("project");
ALTER TABLE "doc_shipping_rule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_shipping_rule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_shipping_rule";
CREATE POLICY "company_isolation" ON "doc_shipping_rule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipping_rule', 'Shipping Rule', 'document', 'doc_shipping_rule', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipping Rule Condition (Pengiriman Aturan Syarat)
CREATE TABLE IF NOT EXISTS "doc_shipping_rule_condition" (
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
    "from_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "to_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "shipping_amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_condition_parent_lookup" ON "doc_shipping_rule_condition" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipping_rule_condition', 'Shipping Rule Condition', 'child_table', 'doc_shipping_rule_condition', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipping Rule Country (Pengiriman Aturan Negara)
CREATE TABLE IF NOT EXISTS "doc_shipping_rule_country" (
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
    "country" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_country_parent_lookup" ON "doc_shipping_rule_country" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_shipping_rule_country_country" ON "doc_shipping_rule_country" ("country");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipping_rule_country', 'Shipping Rule Country', 'child_table', 'doc_shipping_rule_country', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: South Africa VAT Account (South Africa PPN Akun)
CREATE TABLE IF NOT EXISTS "doc_south_africa_vat_account" (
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
CREATE INDEX IF NOT EXISTS "idx_south_africa_vat_account_parent_lookup" ON "doc_south_africa_vat_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_south_africa_vat_account_account" ON "doc_south_africa_vat_account" ("account");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('south_africa_vat_account', 'South Africa VAT Account', 'child_table', 'doc_south_africa_vat_account', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subscription (Langganan Berkala)
CREATE TABLE IF NOT EXISTS "doc_subscription" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "company" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Trialing', 'Active', 'Grace Period', 'Cancelled', 'Unpaid', 'Completed')),
    "start_date" DATE,
    "end_date" DATE,
    "cancelation_date" DATE,
    "trial_period_start" DATE,
    "trial_period_end" DATE,
    "follow_calendar_months" BOOLEAN NOT NULL DEFAULT FALSE,
    "generate_new_invoices_past_due_date" BOOLEAN NOT NULL DEFAULT FALSE,
    "submit_invoice" BOOLEAN NOT NULL DEFAULT FALSE,
    "current_invoice_start" DATE,
    "current_invoice_end" DATE,
    "days_until_due" BIGINT NOT NULL DEFAULT 0,
    "generate_invoice_at" VARCHAR(140) CHECK ("generate_invoice_at" IS NULL OR "generate_invoice_at" = '' OR "generate_invoice_at" IN ('End of the current subscription period', 'Beginning of the current subscription period', 'Days before the current subscription period')),
    "number_of_days" BIGINT NOT NULL DEFAULT 0,
    "cancel_at_period_end" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_tax_template" VARCHAR(140),
    "purchase_tax_template" VARCHAR(140),
    "apply_additional_discount" VARCHAR(140) CHECK ("apply_additional_discount" IS NULL OR "apply_additional_discount" = '' OR "apply_additional_discount" IN ('Grand Total', 'Net Total')),
    "additional_discount_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "additional_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_subscription_party_type" ON "doc_subscription" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_subscription_company" ON "doc_subscription" ("company");
CREATE INDEX IF NOT EXISTS "idx_subscription_sales_tax_template" ON "doc_subscription" ("sales_tax_template");
CREATE INDEX IF NOT EXISTS "idx_subscription_purchase_tax_template" ON "doc_subscription" ("purchase_tax_template");
CREATE INDEX IF NOT EXISTS "idx_subscription_cost_center" ON "doc_subscription" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_subscription_party_type_party" ON "doc_subscription" ("party_type", "party");
ALTER TABLE "doc_subscription" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_subscription" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_subscription";
CREATE POLICY "company_isolation" ON "doc_subscription"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subscription', 'Subscription', 'document', 'doc_subscription', 33)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subscription Invoice (Langganan Faktur)
CREATE TABLE IF NOT EXISTS "doc_subscription_invoice" (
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
    "document_type" VARCHAR(140),
    "invoice" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_subscription_invoice_parent_lookup" ON "doc_subscription_invoice" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subscription_invoice_document_type" ON "doc_subscription_invoice" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_subscription_invoice_document_type_invoice" ON "doc_subscription_invoice" ("document_type", "invoice");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subscription_invoice', 'Subscription Invoice', 'child_table', 'doc_subscription_invoice', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subscription Plan (Langganan Rencana)
CREATE TABLE IF NOT EXISTS "doc_subscription_plan" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "plan_name" VARCHAR(255),
    "currency" VARCHAR(140),
    "item" VARCHAR(140),
    "price_determination" VARCHAR(140) CHECK ("price_determination" IS NULL OR "price_determination" = '' OR "price_determination" IN ('Fixed Rate', 'Based On Price List', 'Monthly Rate')),
    "cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list" VARCHAR(140),
    "billing_interval" VARCHAR(140) CHECK ("billing_interval" IS NULL OR "billing_interval" = '' OR "billing_interval" IN ('Day', 'Week', 'Month', 'Year')),
    "billing_interval_count" BIGINT NOT NULL DEFAULT 0,
    "product_price_id" VARCHAR(255),
    "payment_gateway" VARCHAR(140),
    "cost_center" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_subscription_plan_plan_name" ON "doc_subscription_plan" ("plan_name") WHERE "plan_name" IS NOT NULL AND "plan_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_currency" ON "doc_subscription_plan" ("currency");
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_item" ON "doc_subscription_plan" ("item");
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_price_list" ON "doc_subscription_plan" ("price_list");
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_payment_gateway" ON "doc_subscription_plan" ("payment_gateway");
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_cost_center" ON "doc_subscription_plan" ("cost_center");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subscription_plan', 'Subscription Plan', 'document', 'doc_subscription_plan', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subscription Plan Detail (Langganan Rencana Rincian)
CREATE TABLE IF NOT EXISTS "doc_subscription_plan_detail" (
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
    "plan" VARCHAR(140),
    "qty" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_detail_parent_lookup" ON "doc_subscription_plan_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subscription_plan_detail_plan" ON "doc_subscription_plan_detail" ("plan");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subscription_plan_detail', 'Subscription Plan Detail', 'child_table', 'doc_subscription_plan_detail', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Subscription Settings (subscription_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subscription_settings', 'Subscription Settings', 'single', NULL, 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Group Item (Pemasok Grup Barang)
CREATE TABLE IF NOT EXISTS "doc_supplier_group_item" (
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
    "supplier_group" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_group_item_parent_lookup" ON "doc_supplier_group_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_group_item_supplier_group" ON "doc_supplier_group_item" ("supplier_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_group_item', 'Supplier Group Item', 'child_table', 'doc_supplier_group_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Item (Pemasok Barang)
CREATE TABLE IF NOT EXISTS "doc_supplier_item" (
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
    "supplier" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_item_parent_lookup" ON "doc_supplier_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_item_supplier" ON "doc_supplier_item" ("supplier");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_item', 'Supplier Item', 'child_table', 'doc_supplier_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Category (Kategori Pajak)
CREATE TABLE IF NOT EXISTS "doc_tax_category" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_tax_category_title" ON "doc_tax_category" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_category', 'Tax Category', 'document', 'doc_tax_category', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Rule (Aturan Pajak)
CREATE TABLE IF NOT EXISTS "doc_tax_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "tax_type" VARCHAR(140) CHECK ("tax_type" IS NULL OR "tax_type" = '' OR "tax_type" IN ('Sales', 'Purchase')),
    "use_for_shopping_cart" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_tax_template" VARCHAR(140),
    "purchase_tax_template" VARCHAR(140),
    "customer" VARCHAR(140),
    "supplier" VARCHAR(140),
    "item" VARCHAR(140),
    "billing_city" VARCHAR(255),
    "billing_county" VARCHAR(255),
    "billing_state" VARCHAR(255),
    "billing_zipcode" VARCHAR(255),
    "billing_country" VARCHAR(140),
    "tax_category" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "supplier_group" VARCHAR(140),
    "item_group" VARCHAR(140),
    "shipping_city" VARCHAR(255),
    "shipping_county" VARCHAR(255),
    "shipping_state" VARCHAR(255),
    "shipping_zipcode" VARCHAR(255),
    "shipping_country" VARCHAR(140),
    "from_date" DATE,
    "to_date" DATE,
    "priority" BIGINT NOT NULL DEFAULT 0,
    "company" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_tax_rule_sales_tax_template" ON "doc_tax_rule" ("sales_tax_template");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_purchase_tax_template" ON "doc_tax_rule" ("purchase_tax_template");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_customer" ON "doc_tax_rule" ("customer");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_supplier" ON "doc_tax_rule" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_item" ON "doc_tax_rule" ("item");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_billing_country" ON "doc_tax_rule" ("billing_country");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_tax_category" ON "doc_tax_rule" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_customer_group" ON "doc_tax_rule" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_supplier_group" ON "doc_tax_rule" ("supplier_group");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_item_group" ON "doc_tax_rule" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_shipping_country" ON "doc_tax_rule" ("shipping_country");
CREATE INDEX IF NOT EXISTS "idx_tax_rule_company" ON "doc_tax_rule" ("company");
ALTER TABLE "doc_tax_rule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_tax_rule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_tax_rule";
CREATE POLICY "company_isolation" ON "doc_tax_rule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_rule', 'Tax Rule', 'document', 'doc_tax_rule', 32)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Withholding Account (Pajak Potong/Pungut Akun)
CREATE TABLE IF NOT EXISTS "doc_tax_withholding_account" (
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
    "account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_account_parent_lookup" ON "doc_tax_withholding_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_account_company" ON "doc_tax_withholding_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_account_account" ON "doc_tax_withholding_account" ("account");
ALTER TABLE "doc_tax_withholding_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_tax_withholding_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_tax_withholding_account";
CREATE POLICY "company_isolation" ON "doc_tax_withholding_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_withholding_account', 'Tax Withholding Account', 'child_table', 'doc_tax_withholding_account', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Withholding Category (Kategori Potong/Pungut Pajak (PPh))
CREATE TABLE IF NOT EXISTS "doc_tax_withholding_category" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "category_name" VARCHAR(255),
    "tax_deduction_basis" VARCHAR(140) CHECK ("tax_deduction_basis" IS NULL OR "tax_deduction_basis" = '' OR "tax_deduction_basis" IN ('Gross Total', 'Net Total')),
    "round_off_tax_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "tax_on_excess_amount" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_cumulative_threshold" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_transaction_threshold" BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_withholding_category', 'Tax Withholding Category', 'document', 'doc_tax_withholding_category', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Withholding Entry (Pajak Potong/Pungut Entri)
CREATE TABLE IF NOT EXISTS "doc_tax_withholding_entry" (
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
    "party_type" VARCHAR(140),
    "party" VARCHAR(140),
    "tax_id" VARCHAR(255),
    "tax_withholding_category" VARCHAR(140),
    "tax_withholding_group" VARCHAR(140),
    "taxable_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tax_rate" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "withholding_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "taxable_doctype" VARCHAR(140),
    "taxable_name" VARCHAR(140),
    "taxable_date" DATE,
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "under_withheld_reason" VARCHAR(140) CHECK ("under_withheld_reason" IS NULL OR "under_withheld_reason" = '' OR "under_withheld_reason" IN ('Threshold Exemption', 'Lower Deduction Certificate')),
    "lower_deduction_certificate" VARCHAR(140),
    "withholding_doctype" VARCHAR(140),
    "withholding_name" VARCHAR(140),
    "withholding_date" DATE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Settled', 'Under Withheld', 'Over Withheld', 'Duplicate', 'Cancelled')),
    "created_by_migration" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_parent_lookup" ON "doc_tax_withholding_entry" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_company" ON "doc_tax_withholding_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_party_type" ON "doc_tax_withholding_entry" ("party_type");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_tax_withholding_category" ON "doc_tax_withholding_entry" ("tax_withholding_category");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_tax_withholding_group" ON "doc_tax_withholding_entry" ("tax_withholding_group");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_taxable_doctype" ON "doc_tax_withholding_entry" ("taxable_doctype");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_currency" ON "doc_tax_withholding_entry" ("currency");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_lower_deduction_certificate" ON "doc_tax_withholding_entry" ("lower_deduction_certificate");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_withholding_doctype" ON "doc_tax_withholding_entry" ("withholding_doctype");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_party_type_party" ON "doc_tax_withholding_entry" ("party_type", "party");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_taxable_doctype_taxable_name" ON "doc_tax_withholding_entry" ("taxable_doctype", "taxable_name");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_entry_withholding_doctype_withholding_name" ON "doc_tax_withholding_entry" ("withholding_doctype", "withholding_name");
ALTER TABLE "doc_tax_withholding_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_tax_withholding_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_tax_withholding_entry";
CREATE POLICY "company_isolation" ON "doc_tax_withholding_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_withholding_entry', 'Tax Withholding Entry', 'child_table', 'doc_tax_withholding_entry', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Withholding Group (Pajak Potong/Pungut Grup)
CREATE TABLE IF NOT EXISTS "doc_tax_withholding_group" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "group_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_tax_withholding_group_group_name" ON "doc_tax_withholding_group" ("group_name") WHERE "group_name" IS NOT NULL AND "group_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_withholding_group', 'Tax Withholding Group', 'document', 'doc_tax_withholding_group', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Withholding Rate (Pajak Potong/Pungut Tarif)
CREATE TABLE IF NOT EXISTS "doc_tax_withholding_rate" (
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
    "from_date" DATE,
    "to_date" DATE,
    "tax_withholding_group" VARCHAR(140),
    "tax_withholding_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cumulative_threshold" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "single_threshold" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_rate_parent_lookup" ON "doc_tax_withholding_rate" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_tax_withholding_rate_tax_withholding_group" ON "doc_tax_withholding_rate" ("tax_withholding_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_withholding_rate', 'Tax Withholding Rate', 'child_table', 'doc_tax_withholding_rate', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Territory Item (Wilayah Barang)
CREATE TABLE IF NOT EXISTS "doc_territory_item" (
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
    "territory" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_territory_item_parent_lookup" ON "doc_territory_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_territory_item_territory" ON "doc_territory_item" ("territory");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('territory_item', 'Territory Item', 'child_table', 'doc_territory_item', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Transaction Deletion Record Details (Transaksi Deletion Rekaman Rincian)
CREATE TABLE IF NOT EXISTS "doc_transaction_deletion_record_details" (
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
    "docfield_name" VARCHAR(255),
    "no_of_docs" BIGINT NOT NULL DEFAULT 0,
    "done" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_details_parent_lookup" ON "doc_transaction_deletion_record_details" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_transaction_deletion_record_details_doctype_name" ON "doc_transaction_deletion_record_details" ("doctype_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('transaction_deletion_record_details', 'Transaction Deletion Record Details', 'child_table', 'doc_transaction_deletion_record_details', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Unreconcile Payment (Unreconcile Pembayaran)
CREATE TABLE IF NOT EXISTS "doc_unreconcile_payment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "company" VARCHAR(140),
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_amended_from" ON "doc_unreconcile_payment" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_company" ON "doc_unreconcile_payment" ("company");
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_voucher_type" ON "doc_unreconcile_payment" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_voucher_type_voucher_no" ON "doc_unreconcile_payment" ("voucher_type", "voucher_no");
ALTER TABLE "doc_unreconcile_payment" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_unreconcile_payment" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_unreconcile_payment";
CREATE POLICY "company_isolation" ON "doc_unreconcile_payment"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('unreconcile_payment', 'Unreconcile Payment', 'submittable', 'doc_unreconcile_payment', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Unreconcile Payment Entries (Unreconcile Pembayaran Entries)
CREATE TABLE IF NOT EXISTS "doc_unreconcile_payment_entries" (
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
    "account" VARCHAR(255),
    "party_type" VARCHAR(255),
    "party" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "account_currency" VARCHAR(140),
    "unlinked" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_entries_parent_lookup" ON "doc_unreconcile_payment_entries" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_entries_reference_doctype" ON "doc_unreconcile_payment_entries" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_entries_account_currency" ON "doc_unreconcile_payment_entries" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_unreconcile_payment_entries_reference_doctype_refe_fc25508c" ON "doc_unreconcile_payment_entries" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('unreconcile_payment_entries', 'Unreconcile Payment Entries', 'child_table', 'doc_unreconcile_payment_entries', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_account", "doc_account_category", "doc_account_closing_balance", "doc_accounting_dimension", "doc_accounting_dimension_detail", "doc_accounting_dimension_filter", "doc_accounting_period", "doc_advance_payment_ledger_entry", "doc_advance_taxes_and_charges", "doc_allowed_dimension", "doc_allowed_to_transact_with", "doc_applicable_on_account", "doc_bank", "doc_bank_account", "doc_bank_account_balance", "doc_bank_account_subtype", "doc_bank_account_type", "doc_bank_clearance_detail", "doc_bank_guarantee", "doc_bank_statement_import", "doc_bank_statement_import_log", "doc_bank_statement_import_log_column_map", "doc_bank_transaction", "doc_bank_transaction_mapping", "doc_bank_transaction_payments", "doc_bank_transaction_rule", "doc_bank_transaction_rule_accounts", "doc_bank_transaction_rule_description_conditions", "doc_bisect_nodes", "doc_budget", "doc_budget_account", "doc_budget_distribution", "doc_campaign_item", "doc_cashier_closing", "doc_cashier_closing_payments", "doc_cheque_print_template", "doc_closed_document", "doc_cost_center", "doc_cost_center_allocation", "doc_cost_center_allocation_percentage", "doc_coupon_code", "doc_currency_exchange_settings_details", "doc_currency_exchange_settings_result", "doc_customer_group_item", "doc_customer_item", "doc_discounted_invoice", "doc_dunning", "doc_dunning_letter_text", "doc_dunning_type", "doc_exchange_rate_revaluation", "doc_exchange_rate_revaluation_account", "doc_finance_book", "doc_financial_report_row", "doc_financial_report_template", "doc_fiscal_year", "doc_fiscal_year_company", "doc_gl_entry", "doc_invoice_discounting", "doc_item_tax_template", "doc_item_tax_template_detail", "doc_item_wise_tax_detail", "doc_journal_entry", "doc_journal_entry_account", "doc_journal_entry_template", "doc_journal_entry_template_account", "doc_ledger_health", "doc_ledger_health_monitor_company", "doc_ledger_merge", "doc_ledger_merge_accounts", "doc_loyalty_point_entry", "doc_loyalty_point_entry_redemption", "doc_loyalty_program", "doc_loyalty_program_collection", "doc_mode_of_payment", "doc_mode_of_payment_account", "doc_monthly_distribution", "doc_monthly_distribution_percentage", "doc_opening_invoice_creation_tool_item", "doc_overdue_payment", "doc_party_account", "doc_party_link", "doc_payment_entry", "doc_payment_entry_deduction", "doc_payment_entry_reference", "doc_payment_gateway_account", "doc_payment_ledger_entry", "doc_payment_order", "doc_payment_order_reference", "doc_payment_reconciliation_allocation", "doc_payment_reconciliation_invoice", "doc_payment_reconciliation_payment", "doc_payment_reference", "doc_payment_request", "doc_payment_schedule", "doc_payment_term", "doc_payment_terms_template", "doc_payment_terms_template_detail", "doc_pegged_currency_details", "doc_period_closing_voucher", "doc_pos_closing_entry", "doc_pos_closing_entry_detail", "doc_pos_closing_entry_taxes", "doc_pos_customer_group", "doc_pos_field", "doc_pos_invoice", "doc_pos_invoice_item", "doc_pos_invoice_merge_log", "doc_pos_invoice_reference", "doc_pos_item_group", "doc_pos_opening_entry", "doc_pos_opening_entry_detail", "doc_pos_payment_method", "doc_pos_profile", "doc_pos_profile_user", "doc_pos_search_fields", "doc_pricing_rule", "doc_pricing_rule_brand", "doc_pricing_rule_detail", "doc_pricing_rule_item_code", "doc_pricing_rule_item_group", "doc_process_deferred_accounting", "doc_process_payment_reconciliation", "doc_process_payment_reconciliation_log", "doc_process_payment_reconciliation_log_allocations", "doc_process_period_closing_voucher", "doc_process_period_closing_voucher_detail", "doc_process_statement_of_accounts", "doc_process_statement_of_accounts_cc", "doc_process_statement_of_accounts_customer", "doc_process_subscription", "doc_promotional_scheme", "doc_promotional_scheme_price_discount", "doc_promotional_scheme_product_discount", "doc_psoa_cost_center", "doc_psoa_project", "doc_purchase_invoice", "doc_purchase_invoice_advance", "doc_purchase_invoice_item", "doc_purchase_taxes_and_charges", "doc_purchase_taxes_and_charges_template", "doc_repost_accounting_ledger", "doc_repost_accounting_ledger_items", "doc_repost_allowed_types", "doc_repost_payment_ledger", "doc_repost_payment_ledger_items", "doc_sales_invoice", "doc_sales_invoice_advance", "doc_sales_invoice_item", "doc_sales_invoice_payment", "doc_sales_invoice_reference", "doc_sales_invoice_timesheet", "doc_sales_partner_item", "doc_sales_taxes_and_charges", "doc_sales_taxes_and_charges_template", "doc_share_balance", "doc_share_transfer", "doc_share_type", "doc_shareholder", "doc_shipping_rule", "doc_shipping_rule_condition", "doc_shipping_rule_country", "doc_south_africa_vat_account", "doc_subscription", "doc_subscription_invoice", "doc_subscription_plan", "doc_subscription_plan_detail", "doc_supplier_group_item", "doc_supplier_item", "doc_tax_category", "doc_tax_rule", "doc_tax_withholding_account", "doc_tax_withholding_category", "doc_tax_withholding_entry", "doc_tax_withholding_group", "doc_tax_withholding_rate", "doc_territory_item", "doc_transaction_deletion_record_details", "doc_unreconcile_payment", "doc_unreconcile_payment_entries" TO "countimo_app";
    END IF;
END $$;
