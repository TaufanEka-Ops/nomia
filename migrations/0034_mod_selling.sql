-- Countimo Clean-Room Migration 0034: Module Selling (18 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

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

-- DocType: Customer Credit Limit (Pelanggan Kredit Batas)
CREATE TABLE IF NOT EXISTS "doc_customer_credit_limit" (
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
    "credit_limit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "overdue_billing_threshold" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bypass_credit_limit_check" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_customer_credit_limit_parent_lookup" ON "doc_customer_credit_limit" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_customer_credit_limit_company" ON "doc_customer_credit_limit" ("company");
ALTER TABLE "doc_customer_credit_limit" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_customer_credit_limit" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_customer_credit_limit";
CREATE POLICY "company_isolation" ON "doc_customer_credit_limit"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customer_credit_limit', 'Customer Credit Limit', 'child_table', 'doc_customer_credit_limit', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Delivery Schedule Item (Pengiriman Jadwal Barang)
CREATE TABLE IF NOT EXISTS "doc_delivery_schedule_item" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "delivery_date" DATE,
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_delivery_schedule_item_item_code" ON "doc_delivery_schedule_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_delivery_schedule_item_warehouse" ON "doc_delivery_schedule_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_delivery_schedule_item_sales_order" ON "doc_delivery_schedule_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_delivery_schedule_item_uom" ON "doc_delivery_schedule_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_delivery_schedule_item_stock_uom" ON "doc_delivery_schedule_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_schedule_item', 'Delivery Schedule Item', 'document', 'doc_delivery_schedule_item', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Industry Type (Industri Tipe)
CREATE TABLE IF NOT EXISTS "doc_industry_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "industry" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_industry_type_industry" ON "doc_industry_type" ("industry") WHERE "industry" IS NOT NULL AND "industry" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('industry_type', 'Industry Type', 'document', 'doc_industry_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Installation Note (Installation Catatan)
CREATE TABLE IF NOT EXISTS "doc_installation_note" (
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
    "customer_address" VARCHAR(140),
    "contact_person" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "address_display" TEXT,
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "territory" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "inst_date" DATE,
    "inst_time" TIME,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Cancelled')),
    "company" VARCHAR(140),
    "project" VARCHAR(140),
    "remarks" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_installation_note_amended_from" ON "doc_installation_note" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_installation_note_customer" ON "doc_installation_note" ("customer");
CREATE INDEX IF NOT EXISTS "idx_installation_note_customer_address" ON "doc_installation_note" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_installation_note_contact_person" ON "doc_installation_note" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_installation_note_territory" ON "doc_installation_note" ("territory");
CREATE INDEX IF NOT EXISTS "idx_installation_note_customer_group" ON "doc_installation_note" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_installation_note_company" ON "doc_installation_note" ("company");
CREATE INDEX IF NOT EXISTS "idx_installation_note_project" ON "doc_installation_note" ("project");
ALTER TABLE "doc_installation_note" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_installation_note" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_installation_note";
CREATE POLICY "company_isolation" ON "doc_installation_note"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('installation_note', 'Installation Note', 'submittable', 'doc_installation_note', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Installation Note Item (Installation Catatan Barang)
CREATE TABLE IF NOT EXISTS "doc_installation_note_item" (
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
    "serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "prevdoc_detail_docname" VARCHAR(255),
    "prevdoc_docname" VARCHAR(255),
    "prevdoc_doctype" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_installation_note_item_parent_lookup" ON "doc_installation_note_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_installation_note_item_item_code" ON "doc_installation_note_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_installation_note_item_serial_and_batch_bundle" ON "doc_installation_note_item" ("serial_and_batch_bundle");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('installation_note_item', 'Installation Note Item', 'child_table', 'doc_installation_note_item', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Party Specific Item (Pihak Specific Barang)
CREATE TABLE IF NOT EXISTS "doc_party_specific_item" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "party_type" VARCHAR(140) CHECK ("party_type" IS NULL OR "party_type" = '' OR "party_type" IN ('Customer', 'Customer Group', 'Supplier', 'Supplier Group')),
    "party" VARCHAR(140),
    "restrict_based_on" VARCHAR(140) CHECK ("restrict_based_on" IS NULL OR "restrict_based_on" = '' OR "restrict_based_on" IN ('Item', 'Item Group', 'Brand')),
    "based_on_value" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_party_specific_item_party_type_party" ON "doc_party_specific_item" ("party_type", "party");
CREATE INDEX IF NOT EXISTS "idx_party_specific_item_restrict_based_on_based_on_value" ON "doc_party_specific_item" ("restrict_based_on", "based_on_value");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('party_specific_item', 'Party Specific Item', 'document', 'doc_party_specific_item', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Product Bundle (Produk Paket)
CREATE TABLE IF NOT EXISTS "doc_product_bundle" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "new_item_code" VARCHAR(140),
    "description" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_product_bundle_new_item_code" ON "doc_product_bundle" ("new_item_code");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('product_bundle', 'Product Bundle', 'document', 'doc_product_bundle', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Product Bundle Item (Produk Paket Barang)
CREATE TABLE IF NOT EXISTS "doc_product_bundle_item" (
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
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_product_bundle_item_parent_lookup" ON "doc_product_bundle_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_product_bundle_item_item_code" ON "doc_product_bundle_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_product_bundle_item_uom" ON "doc_product_bundle_item" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('product_bundle_item', 'Product Bundle Item', 'child_table', 'doc_product_bundle_item', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Proforma Invoice (Proforma Faktur)
CREATE TABLE IF NOT EXISTS "doc_proforma_invoice" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "sales_order" VARCHAR(140),
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "company" VARCHAR(140),
    "proforma_date" DATE,
    "currency" VARCHAR(140),
    "based_on" VARCHAR(140) CHECK ("based_on" IS NULL OR "based_on" = '' OR "based_on" IN ('Quantity', 'Amount')),
    "hide_item_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "print_format" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "proforma_pdf" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Issued', 'Cancelled')),
    "sent_on" TIMESTAMPTZ,
    "emailed_to" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_amended_from" ON "doc_proforma_invoice" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_sales_order" ON "doc_proforma_invoice" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_customer" ON "doc_proforma_invoice" ("customer");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_company" ON "doc_proforma_invoice" ("company");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_currency" ON "doc_proforma_invoice" ("currency");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_print_format" ON "doc_proforma_invoice" ("print_format");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_letter_head" ON "doc_proforma_invoice" ("letter_head");
ALTER TABLE "doc_proforma_invoice" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_proforma_invoice" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_proforma_invoice";
CREATE POLICY "company_isolation" ON "doc_proforma_invoice"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('proforma_invoice', 'Proforma Invoice', 'submittable', 'doc_proforma_invoice', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Proforma Invoice Item (Proforma Faktur Barang)
CREATE TABLE IF NOT EXISTS "doc_proforma_invoice_item" (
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
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "so_detail" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_item_parent_lookup" ON "doc_proforma_invoice_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_item_item_code" ON "doc_proforma_invoice_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_proforma_invoice_item_uom" ON "doc_proforma_invoice_item" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('proforma_invoice_item', 'Proforma Invoice Item', 'child_table', 'doc_proforma_invoice_item', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quotation (Penawaran Penjualan)
CREATE TABLE IF NOT EXISTS "doc_quotation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "quotation_to" VARCHAR(140),
    "party_name" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "transaction_date" DATE,
    "valid_till" DATE,
    "order_type" VARCHAR(140) CHECK ("order_type" IS NULL OR "order_type" = '' OR "order_type" IN ('Sales', 'Maintenance', 'Shopping Cart')),
    "company" VARCHAR(140),
    "has_unit_price_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "selling_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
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
    "base_grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_in_words" VARCHAR(255),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounding_adjustment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rounded_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_words" VARCHAR(255),
    "apply_discount_on" VARCHAR(140) CHECK ("apply_discount_on" IS NULL OR "apply_discount_on" = '' OR "apply_discount_on" IN ('Grand Total', 'Net Total')),
    "base_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "coupon_code" VARCHAR(140),
    "additional_discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "referral_sales_partner" VARCHAR(140),
    "other_charges_calculation" TEXT,
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "shipping_address_name" VARCHAR(140),
    "shipping_address" TEXT,
    "company_address" VARCHAR(140),
    "company_address_display" TEXT,
    "company_contact_person" VARCHAR(140),
    "payment_terms_template" VARCHAR(140),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "auto_repeat" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(140),
    "order_lost_reason" TEXT,
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_content" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Open', 'Replied', 'Partially Ordered', 'Ordered', 'Lost', 'Cancelled', 'Expired')),
    "customer_group" VARCHAR(140),
    "territory" VARCHAR(140),
    "title" VARCHAR(255),
    "opportunity" VARCHAR(140),
    "enq_det" TEXT,
    "supplier_quotation" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_quotation_amended_from" ON "doc_quotation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_quotation_quotation_to" ON "doc_quotation" ("quotation_to");
CREATE INDEX IF NOT EXISTS "idx_quotation_company" ON "doc_quotation" ("company");
CREATE INDEX IF NOT EXISTS "idx_quotation_currency" ON "doc_quotation" ("currency");
CREATE INDEX IF NOT EXISTS "idx_quotation_selling_price_list" ON "doc_quotation" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_quotation_price_list_currency" ON "doc_quotation" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_quotation_tax_category" ON "doc_quotation" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_quotation_taxes_and_charges" ON "doc_quotation" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_quotation_shipping_rule" ON "doc_quotation" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_quotation_incoterm" ON "doc_quotation" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_quotation_coupon_code" ON "doc_quotation" ("coupon_code");
CREATE INDEX IF NOT EXISTS "idx_quotation_referral_sales_partner" ON "doc_quotation" ("referral_sales_partner");
CREATE INDEX IF NOT EXISTS "idx_quotation_customer_address" ON "doc_quotation" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_quotation_contact_person" ON "doc_quotation" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_quotation_shipping_address_name" ON "doc_quotation" ("shipping_address_name");
CREATE INDEX IF NOT EXISTS "idx_quotation_company_address" ON "doc_quotation" ("company_address");
CREATE INDEX IF NOT EXISTS "idx_quotation_company_contact_person" ON "doc_quotation" ("company_contact_person");
CREATE INDEX IF NOT EXISTS "idx_quotation_payment_terms_template" ON "doc_quotation" ("payment_terms_template");
CREATE INDEX IF NOT EXISTS "idx_quotation_tc_name" ON "doc_quotation" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_quotation_auto_repeat" ON "doc_quotation" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_quotation_letter_head" ON "doc_quotation" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_quotation_select_print_heading" ON "doc_quotation" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_quotation_language" ON "doc_quotation" ("language");
CREATE INDEX IF NOT EXISTS "idx_quotation_utm_source" ON "doc_quotation" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_quotation_utm_medium" ON "doc_quotation" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_quotation_utm_campaign" ON "doc_quotation" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_quotation_customer_group" ON "doc_quotation" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_quotation_territory" ON "doc_quotation" ("territory");
CREATE INDEX IF NOT EXISTS "idx_quotation_opportunity" ON "doc_quotation" ("opportunity");
CREATE INDEX IF NOT EXISTS "idx_quotation_supplier_quotation" ON "doc_quotation" ("supplier_quotation");
CREATE INDEX IF NOT EXISTS "idx_quotation_quotation_to_party_name" ON "doc_quotation" ("quotation_to", "party_name");
ALTER TABLE "doc_quotation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_quotation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_quotation";
CREATE POLICY "company_isolation" ON "doc_quotation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quotation', 'Quotation', 'submittable', 'doc_quotation', 130)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quotation Item (Penawaran Barang)
CREATE TABLE IF NOT EXISTS "doc_quotation_item" (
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
    "customer_item_code" VARCHAR(255),
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_alternative" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(140),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company_total_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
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
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "stock_uom_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gross_profit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "against_blanket_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "blanket_order" VARCHAR(140),
    "blanket_order_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "prevdoc_doctype" VARCHAR(140),
    "prevdoc_docname" VARCHAR(140),
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_rate" TEXT,
    "additional_notes" TEXT,
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_quotation_item_parent_lookup" ON "doc_quotation_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_item_code" ON "doc_quotation_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_item_group" ON "doc_quotation_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_brand" ON "doc_quotation_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_stock_uom" ON "doc_quotation_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_uom" ON "doc_quotation_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_item_tax_template" ON "doc_quotation_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_weight_uom" ON "doc_quotation_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_warehouse" ON "doc_quotation_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_blanket_order" ON "doc_quotation_item" ("blanket_order");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_prevdoc_doctype" ON "doc_quotation_item" ("prevdoc_doctype");
CREATE INDEX IF NOT EXISTS "idx_quotation_item_prevdoc_doctype_prevdoc_docname" ON "doc_quotation_item" ("prevdoc_doctype", "prevdoc_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quotation_item', 'Quotation Item', 'child_table', 'doc_quotation_item', 78)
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
ALTER TABLE "doc_sales_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_sales_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_sales_order";
CREATE POLICY "company_isolation" ON "doc_sales_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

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

-- DocType: Sales Partner Type (Penjualan Mitra Tipe)
CREATE TABLE IF NOT EXISTS "doc_sales_partner_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "sales_partner_type" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sales_partner_type_sales_partner_type" ON "doc_sales_partner_type" ("sales_partner_type") WHERE "sales_partner_type" IS NOT NULL AND "sales_partner_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_partner_type', 'Sales Partner Type', 'document', 'doc_sales_partner_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Team (Penjualan Tim)
CREATE TABLE IF NOT EXISTS "doc_sales_team" (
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
    "sales_person" VARCHAR(140),
    "contact_no" VARCHAR(255),
    "allocated_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allocated_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "commission_rate" VARCHAR(255),
    "incentives" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_sales_team_parent_lookup" ON "doc_sales_team" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_team_sales_person" ON "doc_sales_team" ("sales_person");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_team', 'Sales Team', 'child_table', 'doc_sales_team', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Selling Settings (selling_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('selling_settings', 'Selling Settings', 'single', NULL, 60)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] SMS Center (sms_center) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sms_center', 'SMS Center', 'single', NULL, 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Number At Customer (Pemasok Nomor At Pelanggan)
CREATE TABLE IF NOT EXISTS "doc_supplier_number_at_customer" (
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
    "supplier_number" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_number_at_customer_parent_lookup" ON "doc_supplier_number_at_customer" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_number_at_customer_company" ON "doc_supplier_number_at_customer" ("company");
ALTER TABLE "doc_supplier_number_at_customer" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_supplier_number_at_customer" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_supplier_number_at_customer";
CREATE POLICY "company_isolation" ON "doc_supplier_number_at_customer"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_number_at_customer', 'Supplier Number At Customer', 'child_table', 'doc_supplier_number_at_customer', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_customer", "doc_customer_credit_limit", "doc_delivery_schedule_item", "doc_industry_type", "doc_installation_note", "doc_installation_note_item", "doc_party_specific_item", "doc_product_bundle", "doc_product_bundle_item", "doc_proforma_invoice", "doc_proforma_invoice_item", "doc_quotation", "doc_quotation_item", "doc_sales_order", "doc_sales_order_item", "doc_sales_partner_type", "doc_sales_team", "doc_supplier_number_at_customer" TO "countimo_app";
    END IF;
END $$;
