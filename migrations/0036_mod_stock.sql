-- Countimo Clean-Room Migration 0036: Module Stock (71 physical, 5 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Batch (Nomor Batch)
CREATE TABLE IF NOT EXISTS "doc_batch" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "batch_id" VARCHAR(255),
    "item" VARCHAR(140),
    "item_name" VARCHAR(255),
    "image" TEXT,
    "parent_batch" VARCHAR(140),
    "manufacturing_date" DATE,
    "batch_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "expiry_date" DATE,
    "use_batchwise_valuation" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_negative_stock_for_batch" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "supplier" VARCHAR(140),
    "description" TEXT,
    "qty_to_produce" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_batch_batch_id" ON "doc_batch" ("batch_id") WHERE "batch_id" IS NOT NULL AND "batch_id" <> '';
CREATE INDEX IF NOT EXISTS "idx_batch_item" ON "doc_batch" ("item");
CREATE INDEX IF NOT EXISTS "idx_batch_parent_batch" ON "doc_batch" ("parent_batch");
CREATE INDEX IF NOT EXISTS "idx_batch_stock_uom" ON "doc_batch" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_batch_reference_doctype" ON "doc_batch" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_batch_supplier" ON "doc_batch" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_batch_reference_doctype_reference_name" ON "doc_batch" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('batch', 'Batch', 'document', 'doc_batch', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bin (Lokasi Rak)
CREATE TABLE IF NOT EXISTS "doc_bin" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "planned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "indented_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_qty_for_production" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_qty_for_sub_contract" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_qty_for_production_plan" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "company" VARCHAR(140),
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_value" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_bin_item_code" ON "doc_bin" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bin_warehouse" ON "doc_bin" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_bin_stock_uom" ON "doc_bin" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_bin_company" ON "doc_bin" ("company");
ALTER TABLE "doc_bin" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bin" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bin";
CREATE POLICY "company_isolation" ON "doc_bin"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bin', 'Bin', 'document', 'doc_bin', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Company Restriction (Perusahaan Restriction)
CREATE TABLE IF NOT EXISTS "doc_company_restriction" (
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
CREATE INDEX IF NOT EXISTS "idx_company_restriction_parent_lookup" ON "doc_company_restriction" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_company_restriction_company" ON "doc_company_restriction" ("company");
ALTER TABLE "doc_company_restriction" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_company_restriction" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_company_restriction";
CREATE POLICY "company_isolation" ON "doc_company_restriction"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('company_restriction', 'Company Restriction', 'child_table', 'doc_company_restriction', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customs Tariff Number (Customs Tariff Nomor)
CREATE TABLE IF NOT EXISTS "doc_customs_tariff_number" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "tariff_number" VARCHAR(255),
    "description" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_customs_tariff_number_tariff_number" ON "doc_customs_tariff_number" ("tariff_number") WHERE "tariff_number" IS NOT NULL AND "tariff_number" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customs_tariff_number', 'Customs Tariff Number', 'document', 'doc_customs_tariff_number', 2)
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
ALTER TABLE "doc_delivery_note" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_delivery_note" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_delivery_note";
CREATE POLICY "company_isolation" ON "doc_delivery_note"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_note', 'Delivery Note', 'submittable', 'doc_delivery_note', 164)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Delivery Note Item (Pengiriman Catatan Barang)
CREATE TABLE IF NOT EXISTS "doc_delivery_note_item" (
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
    "brand" VARCHAR(140),
    "item_group" VARCHAR(140),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_type" VARCHAR(140) CHECK ("margin_type" IS NULL OR "margin_type" = '' OR "margin_type" IN ('Percentage', 'Amount')),
    "margin_rate_or_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_percentage" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distributed_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "mapped_additional_discount_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate_with_margin" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "stock_uom_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "grant_commission" BOOLEAN NOT NULL DEFAULT FALSE,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billed_amt" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "target_warehouse" VARCHAR(140),
    "quality_inspection" VARCHAR(140),
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "against_sales_order" VARCHAR(140),
    "so_detail" VARCHAR(255),
    "against_sales_invoice" VARCHAR(140),
    "si_detail" VARCHAR(255),
    "dn_detail" VARCHAR(255),
    "against_pick_list" VARCHAR(140),
    "pick_list_item" VARCHAR(255),
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_batch_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company_total_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "installed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "packed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expense_account" VARCHAR(140),
    "item_tax_rate" TEXT,
    "material_request" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "purchase_order_item" VARCHAR(255),
    "material_request_item" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_parent_lookup" ON "doc_delivery_note_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_item_code" ON "doc_delivery_note_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_brand" ON "doc_delivery_note_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_item_group" ON "doc_delivery_note_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_stock_uom" ON "doc_delivery_note_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_uom" ON "doc_delivery_note_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_item_tax_template" ON "doc_delivery_note_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_weight_uom" ON "doc_delivery_note_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_warehouse" ON "doc_delivery_note_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_target_warehouse" ON "doc_delivery_note_item" ("target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_quality_inspection" ON "doc_delivery_note_item" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_against_sales_order" ON "doc_delivery_note_item" ("against_sales_order");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_against_sales_invoice" ON "doc_delivery_note_item" ("against_sales_invoice");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_against_pick_list" ON "doc_delivery_note_item" ("against_pick_list");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_serial_and_batch_bundle" ON "doc_delivery_note_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_batch_no" ON "doc_delivery_note_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_expense_account" ON "doc_delivery_note_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_material_request" ON "doc_delivery_note_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_purchase_order" ON "doc_delivery_note_item" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_cost_center" ON "doc_delivery_note_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_delivery_note_item_project" ON "doc_delivery_note_item" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_note_item', 'Delivery Note Item', 'child_table', 'doc_delivery_note_item', 108)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Delivery Settings (delivery_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_settings', 'Delivery Settings', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Delivery Stop (Pengiriman Stop)
CREATE TABLE IF NOT EXISTS "doc_delivery_stop" (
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
    "address" VARCHAR(140),
    "locked" BOOLEAN NOT NULL DEFAULT FALSE,
    "customer_address" TEXT,
    "visited" BOOLEAN NOT NULL DEFAULT FALSE,
    "delivery_note" VARCHAR(140),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "contact" VARCHAR(140),
    "email_sent_to" VARCHAR(255),
    "customer_contact" TEXT,
    "distance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "estimated_arrival" TIMESTAMPTZ,
    "lat" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "lng" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "details" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_delivery_stop_parent_lookup" ON "doc_delivery_stop" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_delivery_stop_customer" ON "doc_delivery_stop" ("customer");
CREATE INDEX IF NOT EXISTS "idx_delivery_stop_address" ON "doc_delivery_stop" ("address");
CREATE INDEX IF NOT EXISTS "idx_delivery_stop_delivery_note" ON "doc_delivery_stop" ("delivery_note");
CREATE INDEX IF NOT EXISTS "idx_delivery_stop_contact" ON "doc_delivery_stop" ("contact");
CREATE INDEX IF NOT EXISTS "idx_delivery_stop_uom" ON "doc_delivery_stop" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_stop', 'Delivery Stop', 'child_table', 'doc_delivery_stop', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Delivery Trip (Pengiriman Trip)
CREATE TABLE IF NOT EXISTS "doc_delivery_trip" (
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
    "email_notification_sent" BOOLEAN NOT NULL DEFAULT FALSE,
    "driver" VARCHAR(140),
    "driver_name" VARCHAR(255),
    "driver_email" VARCHAR(255),
    "driver_address" VARCHAR(140),
    "total_distance" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "vehicle" VARCHAR(140),
    "departure_time" TIMESTAMPTZ,
    "employee" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Scheduled', 'In Transit', 'Completed', 'Cancelled')),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_amended_from" ON "doc_delivery_trip" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_company" ON "doc_delivery_trip" ("company");
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_driver" ON "doc_delivery_trip" ("driver");
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_driver_address" ON "doc_delivery_trip" ("driver_address");
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_uom" ON "doc_delivery_trip" ("uom");
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_vehicle" ON "doc_delivery_trip" ("vehicle");
CREATE INDEX IF NOT EXISTS "idx_delivery_trip_employee" ON "doc_delivery_trip" ("employee");
ALTER TABLE "doc_delivery_trip" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_delivery_trip" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_delivery_trip";
CREATE POLICY "company_isolation" ON "doc_delivery_trip"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('delivery_trip', 'Delivery Trip', 'submittable', 'doc_delivery_trip', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Inventory Dimension (Persediaan Dimensi)
CREATE TABLE IF NOT EXISTS "doc_inventory_dimension" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "dimension_name" VARCHAR(255),
    "reference_document" VARCHAR(140),
    "source_fieldname" VARCHAR(255),
    "target_fieldname" VARCHAR(255),
    "apply_to_all_doctypes" BOOLEAN NOT NULL DEFAULT FALSE,
    "validate_negative_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "document_type" VARCHAR(140),
    "type_of_transaction" VARCHAR(140) CHECK ("type_of_transaction" IS NULL OR "type_of_transaction" = '' OR "type_of_transaction" IN ('Inward', 'Outward', 'Both')),
    "fetch_from_parent" VARCHAR(140),
    "istable" BOOLEAN NOT NULL DEFAULT FALSE,
    "condition" TEXT,
    "reqd" BOOLEAN NOT NULL DEFAULT FALSE,
    "mandatory_depends_on_backend" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_inventory_dimension_dimension_name" ON "doc_inventory_dimension" ("dimension_name") WHERE "dimension_name" IS NOT NULL AND "dimension_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_inventory_dimension_reference_document" ON "doc_inventory_dimension" ("reference_document");
CREATE INDEX IF NOT EXISTS "idx_inventory_dimension_document_type" ON "doc_inventory_dimension" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('inventory_dimension', 'Inventory Dimension', 'document', 'doc_inventory_dimension', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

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

-- DocType: Item Alternative (Barang Alternative)
CREATE TABLE IF NOT EXISTS "doc_item_alternative" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "alternative_item_code" VARCHAR(140),
    "two_way" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_name" VARCHAR(255),
    "alternative_item_name" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_item_alternative_item_code" ON "doc_item_alternative" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_item_alternative_alternative_item_code" ON "doc_item_alternative" ("alternative_item_code");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_alternative', 'Item Alternative', 'document', 'doc_item_alternative', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Attribute (Barang Atribut)
CREATE TABLE IF NOT EXISTS "doc_item_attribute" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "attribute_name" VARCHAR(255),
    "numeric_values" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "from_range" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "increment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "to_range" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_item_attribute_attribute_name" ON "doc_item_attribute" ("attribute_name") WHERE "attribute_name" IS NOT NULL AND "attribute_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_attribute', 'Item Attribute', 'document', 'doc_item_attribute', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Attribute Value (Barang Atribut Nilai)
CREATE TABLE IF NOT EXISTS "doc_item_attribute_value" (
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
    "attribute_value" VARCHAR(255),
    "abbr" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_item_attribute_value_parent_lookup" ON "doc_item_attribute_value" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_attribute_value', 'Item Attribute Value', 'child_table', 'doc_item_attribute_value', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Barcode (Barang Barcode)
CREATE TABLE IF NOT EXISTS "doc_item_barcode" (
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
    "barcode_type" VARCHAR(140) CHECK ("barcode_type" IS NULL OR "barcode_type" = '' OR "barcode_type" IN ('EAN', 'UPC-A', 'CODE-39', 'EAN-13', 'EAN-8', 'GS1', 'GTIN', 'GTIN-14', 'ISBN', 'ISBN-10', 'ISBN-13', 'ISSN', 'JAN', 'PZN', 'UPC')),
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_item_barcode_parent_lookup" ON "doc_item_barcode" ("parenttype", "parent", "parentfield", "idx");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_item_barcode_barcode" ON "doc_item_barcode" ("barcode") WHERE "barcode" IS NOT NULL AND "barcode" <> '';
CREATE INDEX IF NOT EXISTS "idx_item_barcode_uom" ON "doc_item_barcode" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_barcode', 'Item Barcode', 'child_table', 'doc_item_barcode', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Customer Detail (Barang Pelanggan Rincian)
CREATE TABLE IF NOT EXISTS "doc_item_customer_detail" (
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
    "customer_name" VARCHAR(140),
    "customer_group" VARCHAR(140),
    "ref_code" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_item_customer_detail_parent_lookup" ON "doc_item_customer_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_customer_detail_customer_name" ON "doc_item_customer_detail" ("customer_name");
CREATE INDEX IF NOT EXISTS "idx_item_customer_detail_customer_group" ON "doc_item_customer_detail" ("customer_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_customer_detail', 'Item Customer Detail', 'child_table', 'doc_item_customer_detail', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Default (Barang Bawaan)
CREATE TABLE IF NOT EXISTS "doc_item_default" (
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
    "default_warehouse" VARCHAR(140),
    "default_price_list" VARCHAR(140),
    "default_discount_account" VARCHAR(140),
    "default_inventory_account" VARCHAR(140),
    "inventory_account_currency" VARCHAR(140),
    "buying_cost_center" VARCHAR(140),
    "default_supplier" VARCHAR(140),
    "expense_account" VARCHAR(140),
    "default_provisional_account" VARCHAR(140),
    "purchase_expense_account" VARCHAR(140),
    "purchase_expense_contra_account" VARCHAR(140),
    "expenses_added_to_stock_account" VARCHAR(140),
    "expenses_added_to_stock_contra_account" VARCHAR(140),
    "selling_cost_center" VARCHAR(140),
    "income_account" VARCHAR(140),
    "default_cogs_account" VARCHAR(140),
    "deferred_expense_account" VARCHAR(140),
    "deferred_revenue_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_item_default_parent_lookup" ON "doc_item_default" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_default_company" ON "doc_item_default" ("company");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_warehouse" ON "doc_item_default" ("default_warehouse");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_price_list" ON "doc_item_default" ("default_price_list");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_discount_account" ON "doc_item_default" ("default_discount_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_inventory_account" ON "doc_item_default" ("default_inventory_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_inventory_account_currency" ON "doc_item_default" ("inventory_account_currency");
CREATE INDEX IF NOT EXISTS "idx_item_default_buying_cost_center" ON "doc_item_default" ("buying_cost_center");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_supplier" ON "doc_item_default" ("default_supplier");
CREATE INDEX IF NOT EXISTS "idx_item_default_expense_account" ON "doc_item_default" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_provisional_account" ON "doc_item_default" ("default_provisional_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_purchase_expense_account" ON "doc_item_default" ("purchase_expense_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_purchase_expense_contra_account" ON "doc_item_default" ("purchase_expense_contra_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_expenses_added_to_stock_account" ON "doc_item_default" ("expenses_added_to_stock_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_expenses_added_to_stock_contra_account" ON "doc_item_default" ("expenses_added_to_stock_contra_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_selling_cost_center" ON "doc_item_default" ("selling_cost_center");
CREATE INDEX IF NOT EXISTS "idx_item_default_income_account" ON "doc_item_default" ("income_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_default_cogs_account" ON "doc_item_default" ("default_cogs_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_deferred_expense_account" ON "doc_item_default" ("deferred_expense_account");
CREATE INDEX IF NOT EXISTS "idx_item_default_deferred_revenue_account" ON "doc_item_default" ("deferred_revenue_account");
ALTER TABLE "doc_item_default" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_item_default" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_item_default";
CREATE POLICY "company_isolation" ON "doc_item_default"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_default', 'Item Default', 'child_table', 'doc_item_default', 28)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Lead Time (Barang Prospek Waktu)
CREATE TABLE IF NOT EXISTS "doc_item_lead_time" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "shift_time_in_hours" BIGINT NOT NULL DEFAULT 0,
    "no_of_workstations" BIGINT NOT NULL DEFAULT 0,
    "no_of_shift" BIGINT NOT NULL DEFAULT 0,
    "total_workstation_time" BIGINT NOT NULL DEFAULT 0,
    "manufacturing_time_in_mins" BIGINT NOT NULL DEFAULT 0,
    "no_of_units_produced" BIGINT NOT NULL DEFAULT 0,
    "daily_yield" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "capacity_per_day" BIGINT NOT NULL DEFAULT 0,
    "purchase_time" BIGINT NOT NULL DEFAULT 0,
    "buffer_time" BIGINT NOT NULL DEFAULT 0,
    "item_name" VARCHAR(255),
    "stock_uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_item_lead_time_item_code" ON "doc_item_lead_time" ("item_code");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_item_lead_time_item_code" ON "doc_item_lead_time" ("item_code") WHERE "item_code" IS NOT NULL AND "item_code" <> '';
CREATE INDEX IF NOT EXISTS "idx_item_lead_time_stock_uom" ON "doc_item_lead_time" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_lead_time', 'Item Lead Time', 'document', 'doc_item_lead_time', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Manufacturer (Barang Pabrikan)
CREATE TABLE IF NOT EXISTS "doc_item_manufacturer" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_item_manufacturer_item_code" ON "doc_item_manufacturer" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_item_manufacturer_manufacturer" ON "doc_item_manufacturer" ("manufacturer");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_manufacturer', 'Item Manufacturer', 'document', 'doc_item_manufacturer', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Price (Harga Barang)
CREATE TABLE IF NOT EXISTS "doc_item_price" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "uom" VARCHAR(140),
    "packing_unit" BIGINT NOT NULL DEFAULT 0,
    "item_name" VARCHAR(255),
    "brand" VARCHAR(140),
    "item_description" TEXT,
    "price_list" VARCHAR(140),
    "customer" VARCHAR(140),
    "supplier" VARCHAR(140),
    "batch_no" VARCHAR(140),
    "buying" BOOLEAN NOT NULL DEFAULT FALSE,
    "selling" BOOLEAN NOT NULL DEFAULT FALSE,
    "currency" VARCHAR(140),
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valid_from" DATE,
    "lead_time_days" BIGINT NOT NULL DEFAULT 0,
    "valid_upto" DATE,
    "note" TEXT,
    "reference" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_item_price_item_code" ON "doc_item_price" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_item_price_uom" ON "doc_item_price" ("uom");
CREATE INDEX IF NOT EXISTS "idx_item_price_brand" ON "doc_item_price" ("brand");
CREATE INDEX IF NOT EXISTS "idx_item_price_price_list" ON "doc_item_price" ("price_list");
CREATE INDEX IF NOT EXISTS "idx_item_price_customer" ON "doc_item_price" ("customer");
CREATE INDEX IF NOT EXISTS "idx_item_price_supplier" ON "doc_item_price" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_item_price_batch_no" ON "doc_item_price" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_item_price_currency" ON "doc_item_price" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_price', 'Item Price', 'document', 'doc_item_price', 27)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Quality Inspection Parameter (Barang Mutu Inspeksi Parameter)
CREATE TABLE IF NOT EXISTS "doc_item_quality_inspection_parameter" (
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
    "specification" VARCHAR(140),
    "parameter_group" VARCHAR(140),
    "value" VARCHAR(255),
    "numeric" BOOLEAN NOT NULL DEFAULT FALSE,
    "min_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "formula_based_criteria" BOOLEAN NOT NULL DEFAULT FALSE,
    "acceptance_formula" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_item_quality_inspection_parameter_parent_lookup" ON "doc_item_quality_inspection_parameter" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_quality_inspection_parameter_specification" ON "doc_item_quality_inspection_parameter" ("specification");
CREATE INDEX IF NOT EXISTS "idx_item_quality_inspection_parameter_parameter_group" ON "doc_item_quality_inspection_parameter" ("parameter_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_quality_inspection_parameter', 'Item Quality Inspection Parameter', 'child_table', 'doc_item_quality_inspection_parameter', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Reorder (Barang Reorder)
CREATE TABLE IF NOT EXISTS "doc_item_reorder" (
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
    "warehouse" VARCHAR(140),
    "warehouse_group" VARCHAR(140),
    "warehouse_reorder_level" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse_reorder_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "material_request_type" VARCHAR(140) CHECK ("material_request_type" IS NULL OR "material_request_type" = '' OR "material_request_type" IN ('Purchase', 'Transfer', 'Material Issue', 'Manufacture'))
);
CREATE INDEX IF NOT EXISTS "idx_item_reorder_parent_lookup" ON "doc_item_reorder" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_reorder_warehouse" ON "doc_item_reorder" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_item_reorder_warehouse_group" ON "doc_item_reorder" ("warehouse_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_reorder', 'Item Reorder', 'child_table', 'doc_item_reorder', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Supplier (Barang Pemasok)
CREATE TABLE IF NOT EXISTS "doc_item_supplier" (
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
    "supplier" VARCHAR(140),
    "supplier_part_no" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_item_supplier_parent_lookup" ON "doc_item_supplier" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_supplier_supplier" ON "doc_item_supplier" ("supplier");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_supplier', 'Item Supplier', 'child_table', 'doc_item_supplier', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Tax (Barang Pajak)
CREATE TABLE IF NOT EXISTS "doc_item_tax" (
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
    "item_tax_template" VARCHAR(140),
    "tax_category" VARCHAR(140),
    "valid_from" DATE,
    "minimum_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "maximum_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_item_tax_parent_lookup" ON "doc_item_tax" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_tax_item_tax_template" ON "doc_item_tax" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_item_tax_tax_category" ON "doc_item_tax" ("tax_category");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_tax', 'Item Tax', 'child_table', 'doc_item_tax', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Variant (Barang Varian)
CREATE TABLE IF NOT EXISTS "doc_item_variant" (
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
    "item_attribute" VARCHAR(140),
    "item_attribute_value" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_item_variant_parent_lookup" ON "doc_item_variant" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_variant_item_attribute" ON "doc_item_variant" ("item_attribute");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_variant', 'Item Variant', 'child_table', 'doc_item_variant', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Variant Attribute (Barang Varian Atribut)
CREATE TABLE IF NOT EXISTS "doc_item_variant_attribute" (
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
    "variant_of" VARCHAR(140),
    "attribute" VARCHAR(140),
    "attribute_value" VARCHAR(255),
    "numeric_values" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "from_range" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "increment" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "to_range" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_item_variant_attribute_parent_lookup" ON "doc_item_variant_attribute" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_item_variant_attribute_variant_of" ON "doc_item_variant_attribute" ("variant_of");
CREATE INDEX IF NOT EXISTS "idx_item_variant_attribute_attribute" ON "doc_item_variant_attribute" ("attribute");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_variant_attribute', 'Item Variant Attribute', 'child_table', 'doc_item_variant_attribute', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Item Variant Settings (item_variant_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_variant_settings', 'Item Variant Settings', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Item Website Specification (Barang Website Spesifikasi)
CREATE TABLE IF NOT EXISTS "doc_item_website_specification" (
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
    "label" VARCHAR(255),
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_item_website_specification_parent_lookup" ON "doc_item_website_specification" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('item_website_specification', 'Item Website Specification', 'child_table', 'doc_item_website_specification', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Landed Cost Item (Biaya Tambahan Biaya Barang)
CREATE TABLE IF NOT EXISTS "doc_landed_cost_item" (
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
    "description" TEXT,
    "receipt_document_type" VARCHAR(140) CHECK ("receipt_document_type" IS NULL OR "receipt_document_type" = '' OR "receipt_document_type" IN ('Purchase Invoice', 'Purchase Receipt', 'Stock Entry', 'Subcontracting Receipt')),
    "receipt_document" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "applicable_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "purchase_receipt_item" VARCHAR(255),
    "stock_entry_item" VARCHAR(255),
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_landed_cost_item_parent_lookup" ON "doc_landed_cost_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_item_item_code" ON "doc_landed_cost_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_item_cost_center" ON "doc_landed_cost_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_item_receipt_document_type_receipt_document" ON "doc_landed_cost_item" ("receipt_document_type", "receipt_document");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('landed_cost_item', 'Landed Cost Item', 'child_table', 'doc_landed_cost_item', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Landed Cost Purchase Receipt (Biaya Tambahan Biaya Pembelian Penerimaan)
CREATE TABLE IF NOT EXISTS "doc_landed_cost_purchase_receipt" (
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
    "receipt_document_type" VARCHAR(140) CHECK ("receipt_document_type" IS NULL OR "receipt_document_type" = '' OR "receipt_document_type" IN ('Purchase Invoice', 'Purchase Receipt', 'Stock Entry', 'Subcontracting Receipt')),
    "receipt_document" VARCHAR(140),
    "supplier" VARCHAR(140),
    "posting_date" DATE,
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_landed_cost_purchase_receipt_parent_lookup" ON "doc_landed_cost_purchase_receipt" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_purchase_receipt_supplier" ON "doc_landed_cost_purchase_receipt" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_purchase_receipt_receipt_document_type_a1ec47df" ON "doc_landed_cost_purchase_receipt" ("receipt_document_type", "receipt_document");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('landed_cost_purchase_receipt', 'Landed Cost Purchase Receipt', 'child_table', 'doc_landed_cost_purchase_receipt', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Landed Cost Taxes and Charges (Biaya Tambahan Biaya Pajak & Biaya)
CREATE TABLE IF NOT EXISTS "doc_landed_cost_taxes_and_charges" (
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
    "expense_account" VARCHAR(140),
    "account_currency" VARCHAR(140),
    "exchange_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "has_corrective_cost" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_operating_cost" BOOLEAN NOT NULL DEFAULT FALSE,
    "operation_id" VARCHAR(255),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "operating_component" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_landed_cost_taxes_and_charges_parent_lookup" ON "doc_landed_cost_taxes_and_charges" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_taxes_and_charges_expense_account" ON "doc_landed_cost_taxes_and_charges" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_taxes_and_charges_account_currency" ON "doc_landed_cost_taxes_and_charges" ("account_currency");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_taxes_and_charges_cost_center" ON "doc_landed_cost_taxes_and_charges" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_taxes_and_charges_project" ON "doc_landed_cost_taxes_and_charges" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('landed_cost_taxes_and_charges', 'Landed Cost Taxes and Charges', 'child_table', 'doc_landed_cost_taxes_and_charges', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Landed Cost Vendor Invoice (Biaya Tambahan Biaya Vendor Faktur)
CREATE TABLE IF NOT EXISTS "doc_landed_cost_vendor_invoice" (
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
    "vendor_invoice" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_landed_cost_vendor_invoice_parent_lookup" ON "doc_landed_cost_vendor_invoice" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_vendor_invoice_vendor_invoice" ON "doc_landed_cost_vendor_invoice" ("vendor_invoice");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('landed_cost_vendor_invoice', 'Landed Cost Vendor Invoice', 'child_table', 'doc_landed_cost_vendor_invoice', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Landed Cost Voucher (Biaya Tambahan Pembelian)
CREATE TABLE IF NOT EXISTS "doc_landed_cost_voucher" (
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
    "posting_date" DATE,
    "total_vendor_invoices_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_taxes_and_charges" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "distribute_charges_based_on" VARCHAR(140) CHECK ("distribute_charges_based_on" IS NULL OR "distribute_charges_based_on" = '' OR "distribute_charges_based_on" IN ('Qty', 'Amount', 'Distribute Manually')),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_landed_cost_voucher_amended_from" ON "doc_landed_cost_voucher" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_landed_cost_voucher_company" ON "doc_landed_cost_voucher" ("company");
ALTER TABLE "doc_landed_cost_voucher" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_landed_cost_voucher" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_landed_cost_voucher";
CREATE POLICY "company_isolation" ON "doc_landed_cost_voucher"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('landed_cost_voucher', 'Landed Cost Voucher', 'submittable', 'doc_landed_cost_voucher', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Manufacturer (Pabrikan)
CREATE TABLE IF NOT EXISTS "doc_manufacturer" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "short_name" VARCHAR(255),
    "full_name" VARCHAR(255),
    "website" VARCHAR(255),
    "country" VARCHAR(140),
    "logo" TEXT,
    "notes" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_manufacturer_short_name" ON "doc_manufacturer" ("short_name") WHERE "short_name" IS NOT NULL AND "short_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_manufacturer_country" ON "doc_manufacturer" ("country");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('manufacturer', 'Manufacturer', 'document', 'doc_manufacturer', 11)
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
ALTER TABLE "doc_material_request" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_material_request" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_material_request";
CREATE POLICY "company_isolation" ON "doc_material_request"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('material_request', 'Material Request', 'submittable', 'doc_material_request', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Material Request Item (Material Permintaan Barang)
CREATE TABLE IF NOT EXISTS "doc_material_request_item" (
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
    "schedule_date" DATE,
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(140),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "from_warehouse" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "min_order_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "picked_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expense_account" VARCHAR(140),
    "wip_composite_asset" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "bom_no" VARCHAR(140),
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "lead_time_date" DATE,
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "packed_item" VARCHAR(255),
    "production_plan" VARCHAR(140),
    "material_request_plan_item" VARCHAR(255),
    "job_card_item" VARCHAR(255),
    "projected_on_hand" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reorder_level" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reorder_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_material_request_item_parent_lookup" ON "doc_material_request_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_item_code" ON "doc_material_request_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_item_group" ON "doc_material_request_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_brand" ON "doc_material_request_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_stock_uom" ON "doc_material_request_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_from_warehouse" ON "doc_material_request_item" ("from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_warehouse" ON "doc_material_request_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_uom" ON "doc_material_request_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_expense_account" ON "doc_material_request_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_wip_composite_asset" ON "doc_material_request_item" ("wip_composite_asset");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_manufacturer" ON "doc_material_request_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_bom_no" ON "doc_material_request_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_project" ON "doc_material_request_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_cost_center" ON "doc_material_request_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_sales_order" ON "doc_material_request_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_material_request_item_production_plan" ON "doc_material_request_item" ("production_plan");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('material_request_item', 'Material Request Item', 'child_table', 'doc_material_request_item', 61)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Packed Item (Packed Barang)
CREATE TABLE IF NOT EXISTS "doc_packed_item" (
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
    "parent_item" VARCHAR(140),
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "reserve_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "warehouse" VARCHAR(140),
    "target_warehouse" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "actual_batch_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "packed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "requested_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "picked_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevdoc_doctype" VARCHAR(255),
    "parent_detail_docname" VARCHAR(255),
    "sales_order_packed_item" VARCHAR(255),
    "return_against_packed_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_packed_item_parent_lookup" ON "doc_packed_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_packed_item_parent_item" ON "doc_packed_item" ("parent_item");
CREATE INDEX IF NOT EXISTS "idx_packed_item_item_code" ON "doc_packed_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_packed_item_warehouse" ON "doc_packed_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_packed_item_target_warehouse" ON "doc_packed_item" ("target_warehouse");
CREATE INDEX IF NOT EXISTS "idx_packed_item_uom" ON "doc_packed_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_packed_item_serial_and_batch_bundle" ON "doc_packed_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_packed_item_batch_no" ON "doc_packed_item" ("batch_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('packed_item', 'Packed Item', 'child_table', 'doc_packed_item', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Packing Slip (Daftar Kemasan)
CREATE TABLE IF NOT EXISTS "doc_packing_slip" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "delivery_note" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "from_case_no" BIGINT NOT NULL DEFAULT 0,
    "to_case_no" BIGINT NOT NULL DEFAULT 0,
    "net_weight_pkg" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_weight_uom" VARCHAR(140),
    "gross_weight_pkg" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "gross_weight_uom" VARCHAR(140),
    "letter_head" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_packing_slip_amended_from" ON "doc_packing_slip" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_delivery_note" ON "doc_packing_slip" ("delivery_note");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_net_weight_uom" ON "doc_packing_slip" ("net_weight_uom");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_gross_weight_uom" ON "doc_packing_slip" ("gross_weight_uom");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_letter_head" ON "doc_packing_slip" ("letter_head");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('packing_slip', 'Packing Slip', 'submittable', 'doc_packing_slip', 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Packing Slip Item (Pengemasan Slip Barang)
CREATE TABLE IF NOT EXISTS "doc_packing_slip_item" (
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
    "batch_no" VARCHAR(140),
    "description" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "weight_uom" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "dn_detail" VARCHAR(255),
    "pi_detail" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_packing_slip_item_parent_lookup" ON "doc_packing_slip_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_item_item_code" ON "doc_packing_slip_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_item_batch_no" ON "doc_packing_slip_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_item_stock_uom" ON "doc_packing_slip_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_packing_slip_item_weight_uom" ON "doc_packing_slip_item" ("weight_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('packing_slip_item', 'Packing Slip Item', 'child_table', 'doc_packing_slip_item', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pick List (Daftar Pengambilan Barang)
CREATE TABLE IF NOT EXISTS "doc_pick_list" (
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
    "purpose" VARCHAR(140) CHECK ("purpose" IS NULL OR "purpose" = '' OR "purpose" IN ('Material Transfer for Manufacture', 'Material Transfer', 'Delivery')),
    "customer" VARCHAR(140),
    "for_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "parent_warehouse" VARCHAR(140),
    "consider_rejected_warehouses" BOOLEAN NOT NULL DEFAULT FALSE,
    "pick_manually" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
    "scan_barcode" VARCHAR(255),
    "scan_mode" BOOLEAN NOT NULL DEFAULT FALSE,
    "prompt_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "per_delivered" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "delivery_status" VARCHAR(140) CHECK ("delivery_status" IS NULL OR "delivery_status" = '' OR "delivery_status" IN ('Not Delivered', 'Fully Delivered', 'Partly Delivered')),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Open', 'Partly Delivered', 'Partially Transferred', 'Completed', 'Cancelled')),
    "work_order" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "material_request" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_pick_list_amended_from" ON "doc_pick_list" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_pick_list_company" ON "doc_pick_list" ("company");
CREATE INDEX IF NOT EXISTS "idx_pick_list_customer" ON "doc_pick_list" ("customer");
CREATE INDEX IF NOT EXISTS "idx_pick_list_parent_warehouse" ON "doc_pick_list" ("parent_warehouse");
CREATE INDEX IF NOT EXISTS "idx_pick_list_work_order" ON "doc_pick_list" ("work_order");
CREATE INDEX IF NOT EXISTS "idx_pick_list_material_request" ON "doc_pick_list" ("material_request");
ALTER TABLE "doc_pick_list" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_pick_list" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_pick_list";
CREATE POLICY "company_isolation" ON "doc_pick_list"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pick_list', 'Pick List', 'submittable', 'doc_pick_list', 35)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Pick List Item (Ambil Daftar Barang)
CREATE TABLE IF NOT EXISTS "doc_pick_list_item" (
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
    "item_group" VARCHAR(255),
    "warehouse" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "picked_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company_total_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "product_bundle_item" VARCHAR(255),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_parent_lookup" ON "doc_pick_list_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_item_code" ON "doc_pick_list_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_warehouse" ON "doc_pick_list_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_uom" ON "doc_pick_list_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_stock_uom" ON "doc_pick_list_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_serial_and_batch_bundle" ON "doc_pick_list_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_batch_no" ON "doc_pick_list_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_sales_order" ON "doc_pick_list_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_pick_list_item_material_request" ON "doc_pick_list_item" ("material_request");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('pick_list_item', 'Pick List Item', 'child_table', 'doc_pick_list_item', 37)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Price List (Daftar Harga)
CREATE TABLE IF NOT EXISTS "doc_price_list" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "price_list_name" VARCHAR(255),
    "currency" VARCHAR(140),
    "buying" BOOLEAN NOT NULL DEFAULT FALSE,
    "selling" BOOLEAN NOT NULL DEFAULT FALSE,
    "price_not_uom_dependent" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_price_list_price_list_name" ON "doc_price_list" ("price_list_name") WHERE "price_list_name" IS NOT NULL AND "price_list_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_price_list_currency" ON "doc_price_list" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('price_list', 'Price List', 'document', 'doc_price_list', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Price List Country (Harga Daftar Negara)
CREATE TABLE IF NOT EXISTS "doc_price_list_country" (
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
CREATE INDEX IF NOT EXISTS "idx_price_list_country_parent_lookup" ON "doc_price_list_country" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_price_list_country_country" ON "doc_price_list_country" ("country");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('price_list_country', 'Price List Country', 'child_table', 'doc_price_list_country', 1)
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
ALTER TABLE "doc_purchase_receipt" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_purchase_receipt" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_purchase_receipt";
CREATE POLICY "company_isolation" ON "doc_purchase_receipt"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_receipt', 'Purchase Receipt', 'submittable', 'doc_purchase_receipt', 149)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Receipt Item (Pembelian Penerimaan Barang)
CREATE TABLE IF NOT EXISTS "doc_purchase_receipt_item" (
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
    "product_bundle" VARCHAR(140),
    "supplier_part_no" VARCHAR(255),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "brand" VARCHAR(140),
    "item_group" VARCHAR(140),
    "image" TEXT,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rejected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "retain_sample" BOOLEAN NOT NULL DEFAULT FALSE,
    "sample_quantity" BIGINT NOT NULL DEFAULT 0,
    "received_stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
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
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "stock_uom_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_supp_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "landed_cost_voucher_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount_difference_with_purchase_invoice" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billed_amt" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "rejected_warehouse" VARCHAR(140),
    "from_warehouse" VARCHAR(140),
    "material_request" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "purchase_invoice" VARCHAR(140),
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_qty_from_rejected_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "asset_location" VARCHAR(140),
    "asset_category" VARCHAR(140),
    "schedule_date" DATE,
    "quality_inspection" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "purchase_order_item" VARCHAR(255),
    "purchase_invoice_item" VARCHAR(255),
    "purchase_receipt_item" VARCHAR(255),
    "delivery_note_item" VARCHAR(255),
    "delivery_note_packed_item" VARCHAR(255),
    "putaway_rule" VARCHAR(140),
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "rejected_serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "rejected_serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom" VARCHAR(140),
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "expense_account" VARCHAR(140),
    "item_tax_rate" TEXT,
    "wip_composite_asset" VARCHAR(140),
    "provisional_expense_account" VARCHAR(140),
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "subcontracting_receipt_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_parent_lookup" ON "doc_purchase_receipt_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_item_code" ON "doc_purchase_receipt_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_product_bundle" ON "doc_purchase_receipt_item" ("product_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_brand" ON "doc_purchase_receipt_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_item_group" ON "doc_purchase_receipt_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_uom" ON "doc_purchase_receipt_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_stock_uom" ON "doc_purchase_receipt_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_item_tax_template" ON "doc_purchase_receipt_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_warehouse" ON "doc_purchase_receipt_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_rejected_warehouse" ON "doc_purchase_receipt_item" ("rejected_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_from_warehouse" ON "doc_purchase_receipt_item" ("from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_material_request" ON "doc_purchase_receipt_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_purchase_order" ON "doc_purchase_receipt_item" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_purchase_invoice" ON "doc_purchase_receipt_item" ("purchase_invoice");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_asset_location" ON "doc_purchase_receipt_item" ("asset_location");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_asset_category" ON "doc_purchase_receipt_item" ("asset_category");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_quality_inspection" ON "doc_purchase_receipt_item" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_putaway_rule" ON "doc_purchase_receipt_item" ("putaway_rule");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_serial_and_batch_bundle" ON "doc_purchase_receipt_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_rejected_serial_and_batch_bundle" ON "doc_purchase_receipt_item" ("rejected_serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_batch_no" ON "doc_purchase_receipt_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_bom" ON "doc_purchase_receipt_item" ("bom");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_weight_uom" ON "doc_purchase_receipt_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_manufacturer" ON "doc_purchase_receipt_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_expense_account" ON "doc_purchase_receipt_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_wip_composite_asset" ON "doc_purchase_receipt_item" ("wip_composite_asset");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_provisional_expense_account" ON "doc_purchase_receipt_item" ("provisional_expense_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_project" ON "doc_purchase_receipt_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_cost_center" ON "doc_purchase_receipt_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_sales_order" ON "doc_purchase_receipt_item" ("sales_order");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_receipt_item', 'Purchase Receipt Item', 'child_table', 'doc_purchase_receipt_item', 128)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Putaway Rule (Putaway Aturan)
CREATE TABLE IF NOT EXISTS "doc_putaway_rule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "disable" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "warehouse" VARCHAR(140),
    "priority" BIGINT NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "capacity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "stock_capacity" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_putaway_rule_item_code" ON "doc_putaway_rule" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_putaway_rule_warehouse" ON "doc_putaway_rule" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_putaway_rule_company" ON "doc_putaway_rule" ("company");
CREATE INDEX IF NOT EXISTS "idx_putaway_rule_uom" ON "doc_putaway_rule" ("uom");
CREATE INDEX IF NOT EXISTS "idx_putaway_rule_stock_uom" ON "doc_putaway_rule" ("stock_uom");
ALTER TABLE "doc_putaway_rule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_putaway_rule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_putaway_rule";
CREATE POLICY "company_isolation" ON "doc_putaway_rule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('putaway_rule', 'Putaway Rule', 'document', 'doc_putaway_rule', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Inspection (Inspeksi Mutu)
CREATE TABLE IF NOT EXISTS "doc_quality_inspection" (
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
    "report_date" DATE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Accepted', 'Rejected', 'Cancelled')),
    "child_row_reference" VARCHAR(255),
    "inspection_type" VARCHAR(140) CHECK ("inspection_type" IS NULL OR "inspection_type" = '' OR "inspection_type" IN ('Incoming', 'Outgoing', 'In Process')),
    "reference_type" VARCHAR(140) CHECK ("reference_type" IS NULL OR "reference_type" = '' OR "reference_type" IN ('Purchase Receipt', 'Purchase Invoice', 'Subcontracting Receipt', 'Delivery Note', 'Sales Invoice', 'Stock Entry', 'Job Card')),
    "reference_name" VARCHAR(140),
    "item_code" VARCHAR(140),
    "item_serial_no" VARCHAR(140),
    "batch_no" VARCHAR(140),
    "sample_size" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_name" VARCHAR(255),
    "description" TEXT,
    "bom_no" VARCHAR(140),
    "quality_inspection_template" VARCHAR(140),
    "manual_inspection" BOOLEAN NOT NULL DEFAULT FALSE,
    "inspected_by" VARCHAR(140),
    "verified_by" VARCHAR(255),
    "remarks" TEXT,
    "letter_head" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_amended_from" ON "doc_quality_inspection" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_company" ON "doc_quality_inspection" ("company");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_item_code" ON "doc_quality_inspection" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_item_serial_no" ON "doc_quality_inspection" ("item_serial_no");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_batch_no" ON "doc_quality_inspection" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_bom_no" ON "doc_quality_inspection" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_quality_inspection_template" ON "doc_quality_inspection" ("quality_inspection_template");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_inspected_by" ON "doc_quality_inspection" ("inspected_by");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_letter_head" ON "doc_quality_inspection" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_reference_type_reference_name" ON "doc_quality_inspection" ("reference_type", "reference_name");
ALTER TABLE "doc_quality_inspection" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_quality_inspection" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_quality_inspection";
CREATE POLICY "company_isolation" ON "doc_quality_inspection"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_inspection', 'Quality Inspection', 'submittable', 'doc_quality_inspection', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Inspection Parameter (Mutu Inspeksi Parameter)
CREATE TABLE IF NOT EXISTS "doc_quality_inspection_parameter" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parameter" VARCHAR(255),
    "parameter_group" VARCHAR(140),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quality_inspection_parameter_parameter" ON "doc_quality_inspection_parameter" ("parameter") WHERE "parameter" IS NOT NULL AND "parameter" <> '';
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_parameter_parameter_group" ON "doc_quality_inspection_parameter" ("parameter_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_inspection_parameter', 'Quality Inspection Parameter', 'document', 'doc_quality_inspection_parameter', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Inspection Parameter Group (Mutu Inspeksi Parameter Grup)
CREATE TABLE IF NOT EXISTS "doc_quality_inspection_parameter_group" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "group_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quality_inspection_parameter_group_group_name" ON "doc_quality_inspection_parameter_group" ("group_name") WHERE "group_name" IS NOT NULL AND "group_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_inspection_parameter_group', 'Quality Inspection Parameter Group', 'document', 'doc_quality_inspection_parameter_group', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Inspection Reading (Mutu Inspeksi Reading)
CREATE TABLE IF NOT EXISTS "doc_quality_inspection_reading" (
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
    "specification" VARCHAR(140),
    "parameter_group" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Accepted', 'Rejected')),
    "value" VARCHAR(255),
    "numeric" BOOLEAN NOT NULL DEFAULT FALSE,
    "manual_inspection" BOOLEAN NOT NULL DEFAULT FALSE,
    "min_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "max_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "formula_based_criteria" BOOLEAN NOT NULL DEFAULT FALSE,
    "acceptance_formula" TEXT,
    "reading_value" VARCHAR(255),
    "reading_1" VARCHAR(255),
    "reading_2" VARCHAR(255),
    "reading_3" VARCHAR(255),
    "reading_4" VARCHAR(255),
    "reading_5" VARCHAR(255),
    "reading_6" VARCHAR(255),
    "reading_7" VARCHAR(255),
    "reading_8" VARCHAR(255),
    "reading_9" VARCHAR(255),
    "reading_10" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_reading_parent_lookup" ON "doc_quality_inspection_reading" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_reading_specification" ON "doc_quality_inspection_reading" ("specification");
CREATE INDEX IF NOT EXISTS "idx_quality_inspection_reading_parameter_group" ON "doc_quality_inspection_reading" ("parameter_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_inspection_reading', 'Quality Inspection Reading', 'child_table', 'doc_quality_inspection_reading', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Quality Inspection Template (Mutu Inspeksi Templat)
CREATE TABLE IF NOT EXISTS "doc_quality_inspection_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "quality_inspection_template_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_quality_inspection_template_quality_inspection_template_name" ON "doc_quality_inspection_template" ("quality_inspection_template_name") WHERE "quality_inspection_template_name" IS NOT NULL AND "quality_inspection_template_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quality_inspection_template', 'Quality Inspection Template', 'document', 'doc_quality_inspection_template', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Quick Stock Balance (quick_stock_balance) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('quick_stock_balance', 'Quick Stock Balance', 'single', NULL, 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Repost Item Valuation (Hitung Ulang Barang Valuasi)
CREATE TABLE IF NOT EXISTS "doc_repost_item_valuation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "based_on" VARCHAR(140) CHECK ("based_on" IS NULL OR "based_on" = '' OR "based_on" IN ('Transaction', 'Item and Warehouse')),
    "voucher_type" VARCHAR(140),
    "voucher_no" VARCHAR(140),
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'In Progress', 'Completed', 'Skipped', 'Failed', 'Cancelled')),
    "company" VARCHAR(140),
    "reposting_reference" VARCHAR(255),
    "repost_only_accounting_ledgers" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_negative_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "via_landed_cost_voucher" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_zero_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "recreate_stock_ledgers" BOOLEAN NOT NULL DEFAULT FALSE,
    "recalculate_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "error_log" TEXT,
    "items_to_be_repost" TEXT,
    "total_reposting_count" BIGINT NOT NULL DEFAULT 0,
    "current_index" BIGINT NOT NULL DEFAULT 0,
    "gl_reposting_index" BIGINT NOT NULL DEFAULT 0,
    "reposting_data_file" TEXT,
    "total_vouchers" BIGINT NOT NULL DEFAULT 0,
    "vouchers_posted" BIGINT NOT NULL DEFAULT 0,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_repost_item_valuation_amended_from" ON "doc_repost_item_valuation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_repost_item_valuation_voucher_type" ON "doc_repost_item_valuation" ("voucher_type");
CREATE INDEX IF NOT EXISTS "idx_repost_item_valuation_item_code" ON "doc_repost_item_valuation" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_repost_item_valuation_warehouse" ON "doc_repost_item_valuation" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_repost_item_valuation_company" ON "doc_repost_item_valuation" ("company");
CREATE INDEX IF NOT EXISTS "idx_repost_item_valuation_voucher_type_voucher_no" ON "doc_repost_item_valuation" ("voucher_type", "voucher_no");
ALTER TABLE "doc_repost_item_valuation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_repost_item_valuation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_repost_item_valuation";
CREATE POLICY "company_isolation" ON "doc_repost_item_valuation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('repost_item_valuation', 'Repost Item Valuation', 'submittable', 'doc_repost_item_valuation', 31)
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
ALTER TABLE "doc_serial_and_batch_bundle" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_serial_and_batch_bundle" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_serial_and_batch_bundle";
CREATE POLICY "company_isolation" ON "doc_serial_and_batch_bundle"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('serial_and_batch_bundle', 'Serial and Batch Bundle', 'submittable', 'doc_serial_and_batch_bundle', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Serial and Batch Entry (Nomor Seri & Batch Entri)
CREATE TABLE IF NOT EXISTS "doc_serial_and_batch_entry" (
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
    "serial_no" VARCHAR(140),
    "batch_no" VARCHAR(140),
    "item_code" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "fg_serial_no" VARCHAR(140),
    "fg_batch_no" VARCHAR(140),
    "incoming_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "outgoing_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_value_difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_outward" BOOLEAN NOT NULL DEFAULT FALSE,
    "stock_queue" TEXT,
    "reference_for_reservation" VARCHAR(255),
    "voucher_type" VARCHAR(255),
    "voucher_no" VARCHAR(255),
    "is_cancelled" BOOLEAN NOT NULL DEFAULT FALSE,
    "posting_datetime" TIMESTAMPTZ,
    "type_of_transaction" VARCHAR(255),
    "voucher_detail_no" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_parent_lookup" ON "doc_serial_and_batch_entry" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_serial_no" ON "doc_serial_and_batch_entry" ("serial_no");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_batch_no" ON "doc_serial_and_batch_entry" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_item_code" ON "doc_serial_and_batch_entry" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_warehouse" ON "doc_serial_and_batch_entry" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_fg_serial_no" ON "doc_serial_and_batch_entry" ("fg_serial_no");
CREATE INDEX IF NOT EXISTS "idx_serial_and_batch_entry_fg_batch_no" ON "doc_serial_and_batch_entry" ("fg_batch_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('serial_and_batch_entry', 'Serial and Batch Entry', 'child_table', 'doc_serial_and_batch_entry', 27)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Serial No (Nomor Seri)
CREATE TABLE IF NOT EXISTS "doc_serial_no" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "serial_no" VARCHAR(255),
    "item_code" VARCHAR(140),
    "batch_no" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "purchase_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "customer" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Inactive', 'Consumed', 'Delivered', 'Expired')),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(140),
    "asset" VARCHAR(140),
    "asset_status" VARCHAR(140) CHECK ("asset_status" IS NULL OR "asset_status" = '' OR "asset_status" IN ('Issue', 'Receipt', 'Transfer')),
    "location" VARCHAR(140),
    "employee" VARCHAR(140),
    "warranty_expiry_date" DATE,
    "amc_expiry_date" DATE,
    "maintenance_status" VARCHAR(140) CHECK ("maintenance_status" IS NULL OR "maintenance_status" = '' OR "maintenance_status" IN ('Under Warranty', 'Out of Warranty', 'Under AMC', 'Out of AMC')),
    "warranty_period" BIGINT NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "work_order" VARCHAR(140),
    "reference_doctype" VARCHAR(140),
    "posting_date" DATE,
    "reference_name" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_serial_no_serial_no" ON "doc_serial_no" ("serial_no") WHERE "serial_no" IS NOT NULL AND "serial_no" <> '';
CREATE INDEX IF NOT EXISTS "idx_serial_no_item_code" ON "doc_serial_no" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_serial_no_batch_no" ON "doc_serial_no" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_serial_no_warehouse" ON "doc_serial_no" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_serial_no_customer" ON "doc_serial_no" ("customer");
CREATE INDEX IF NOT EXISTS "idx_serial_no_item_group" ON "doc_serial_no" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_serial_no_brand" ON "doc_serial_no" ("brand");
CREATE INDEX IF NOT EXISTS "idx_serial_no_asset" ON "doc_serial_no" ("asset");
CREATE INDEX IF NOT EXISTS "idx_serial_no_location" ON "doc_serial_no" ("location");
CREATE INDEX IF NOT EXISTS "idx_serial_no_employee" ON "doc_serial_no" ("employee");
CREATE INDEX IF NOT EXISTS "idx_serial_no_company" ON "doc_serial_no" ("company");
CREATE INDEX IF NOT EXISTS "idx_serial_no_work_order" ON "doc_serial_no" ("work_order");
CREATE INDEX IF NOT EXISTS "idx_serial_no_reference_doctype" ON "doc_serial_no" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_serial_no_reference_doctype_reference_name" ON "doc_serial_no" ("reference_doctype", "reference_name");
ALTER TABLE "doc_serial_no" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_serial_no" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_serial_no";
CREATE POLICY "company_isolation" ON "doc_serial_no"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('serial_no', 'Serial No', 'document', 'doc_serial_no', 36)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipment (Shipment)
CREATE TABLE IF NOT EXISTS "doc_shipment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "pickup_from_type" VARCHAR(140) CHECK ("pickup_from_type" IS NULL OR "pickup_from_type" = '' OR "pickup_from_type" IN ('Company', 'Customer', 'Supplier')),
    "pickup_company" VARCHAR(140),
    "pickup_customer" VARCHAR(140),
    "pickup_supplier" VARCHAR(140),
    "pickup" VARCHAR(255),
    "pickup_address_name" VARCHAR(140),
    "pickup_address" TEXT,
    "pickup_contact_person" VARCHAR(140),
    "pickup_contact_name" VARCHAR(140),
    "pickup_contact_email" VARCHAR(255),
    "pickup_contact" TEXT,
    "delivery_to_type" VARCHAR(140) CHECK ("delivery_to_type" IS NULL OR "delivery_to_type" = '' OR "delivery_to_type" IN ('Company', 'Customer', 'Supplier')),
    "delivery_company" VARCHAR(140),
    "delivery_customer" VARCHAR(140),
    "delivery_supplier" VARCHAR(140),
    "delivery_to" VARCHAR(255),
    "delivery_address_name" VARCHAR(140),
    "delivery_address" TEXT,
    "delivery_contact_name" VARCHAR(140),
    "delivery_contact_email" VARCHAR(255),
    "delivery_contact" TEXT,
    "parcel_template" VARCHAR(140),
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pallets" VARCHAR(140) CHECK ("pallets" IS NULL OR "pallets" = '' OR "pallets" IN ('No', 'Yes')),
    "value_of_goods" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pickup_date" DATE,
    "pickup_from" TIME,
    "pickup_to" TIME,
    "shipment_type" VARCHAR(140) CHECK ("shipment_type" IS NULL OR "shipment_type" = '' OR "shipment_type" IN ('Goods', 'Documents')),
    "pickup_type" VARCHAR(140) CHECK ("pickup_type" IS NULL OR "pickup_type" = '' OR "pickup_type" IN ('Pickup', 'Self delivery')),
    "incoterm" VARCHAR(140),
    "description_of_content" TEXT,
    "service_provider" VARCHAR(255),
    "shipment_id" VARCHAR(255),
    "shipment_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Booked', 'Cancelled', 'Completed')),
    "tracking_url" TEXT,
    "carrier" VARCHAR(255),
    "carrier_service" VARCHAR(255),
    "awb_number" VARCHAR(255),
    "tracking_status" VARCHAR(140) CHECK ("tracking_status" IS NULL OR "tracking_status" = '' OR "tracking_status" IN ('In Progress', 'Delivered', 'Returned', 'Lost')),
    "tracking_status_info" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_shipment_amended_from" ON "doc_shipment" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_shipment_pickup_company" ON "doc_shipment" ("pickup_company");
CREATE INDEX IF NOT EXISTS "idx_shipment_pickup_customer" ON "doc_shipment" ("pickup_customer");
CREATE INDEX IF NOT EXISTS "idx_shipment_pickup_supplier" ON "doc_shipment" ("pickup_supplier");
CREATE INDEX IF NOT EXISTS "idx_shipment_pickup_address_name" ON "doc_shipment" ("pickup_address_name");
CREATE INDEX IF NOT EXISTS "idx_shipment_pickup_contact_person" ON "doc_shipment" ("pickup_contact_person");
CREATE INDEX IF NOT EXISTS "idx_shipment_pickup_contact_name" ON "doc_shipment" ("pickup_contact_name");
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_company" ON "doc_shipment" ("delivery_company");
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_customer" ON "doc_shipment" ("delivery_customer");
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_supplier" ON "doc_shipment" ("delivery_supplier");
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_address_name" ON "doc_shipment" ("delivery_address_name");
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_contact_name" ON "doc_shipment" ("delivery_contact_name");
CREATE INDEX IF NOT EXISTS "idx_shipment_parcel_template" ON "doc_shipment" ("parcel_template");
CREATE INDEX IF NOT EXISTS "idx_shipment_incoterm" ON "doc_shipment" ("incoterm");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipment', 'Shipment', 'submittable', 'doc_shipment', 56)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipment Delivery Note (Shipment Pengiriman Catatan)
CREATE TABLE IF NOT EXISTS "doc_shipment_delivery_note" (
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
    "delivery_note" VARCHAR(140),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_note_parent_lookup" ON "doc_shipment_delivery_note" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_shipment_delivery_note_delivery_note" ON "doc_shipment_delivery_note" ("delivery_note");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipment_delivery_note', 'Shipment Delivery Note', 'child_table', 'doc_shipment_delivery_note', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipment Parcel (Shipment Parcel)
CREATE TABLE IF NOT EXISTS "doc_shipment_parcel" (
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
    "length" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "width" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "height" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "count" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_shipment_parcel_parent_lookup" ON "doc_shipment_parcel" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipment_parcel', 'Shipment Parcel', 'child_table', 'doc_shipment_parcel', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Shipment Parcel Template (Shipment Parcel Templat)
CREATE TABLE IF NOT EXISTS "doc_shipment_parcel_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parcel_template_name" VARCHAR(255),
    "length" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "width" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "height" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_shipment_parcel_template_parcel_template_name" ON "doc_shipment_parcel_template" ("parcel_template_name") WHERE "parcel_template_name" IS NOT NULL AND "parcel_template_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('shipment_parcel_template', 'Shipment Parcel Template', 'document', 'doc_shipment_parcel_template', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Closing Balance (Stok Penutupan Saldo)
CREATE TABLE IF NOT EXISTS "doc_stock_closing_balance" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "batch_no" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "posting_datetime" TIMESTAMPTZ,
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_value_difference" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "stock_closing_entry" VARCHAR(140),
    "item_name" VARCHAR(255),
    "item_group" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "inventory_dimension_key" TEXT,
    "fifo_queue" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_item_code" ON "doc_stock_closing_balance" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_warehouse" ON "doc_stock_closing_balance" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_batch_no" ON "doc_stock_closing_balance" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_company" ON "doc_stock_closing_balance" ("company");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_stock_closing_entry" ON "doc_stock_closing_balance" ("stock_closing_entry");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_item_group" ON "doc_stock_closing_balance" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_balance_stock_uom" ON "doc_stock_closing_balance" ("stock_uom");
ALTER TABLE "doc_stock_closing_balance" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_stock_closing_balance" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_stock_closing_balance";
CREATE POLICY "company_isolation" ON "doc_stock_closing_balance"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_closing_balance', 'Stock Closing Balance', 'document', 'doc_stock_closing_balance', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Closing Entry (Stok Penutupan Entri)
CREATE TABLE IF NOT EXISTS "doc_stock_closing_entry" (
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
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Queued', 'In Progress', 'Completed', 'Outdated', 'Failed', 'Cancelled')),
    "from_date" DATE,
    "to_date" DATE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_stock_closing_entry_amended_from" ON "doc_stock_closing_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_stock_closing_entry_company" ON "doc_stock_closing_entry" ("company");
ALTER TABLE "doc_stock_closing_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_stock_closing_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_stock_closing_entry";
CREATE POLICY "company_isolation" ON "doc_stock_closing_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_closing_entry', 'Stock Closing Entry', 'submittable', 'doc_stock_closing_entry', 7)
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
ALTER TABLE "doc_stock_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_stock_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_stock_entry";
CREATE POLICY "company_isolation" ON "doc_stock_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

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

-- DocType: Stock Entry Type (Stok Entri Tipe)
CREATE TABLE IF NOT EXISTS "doc_stock_entry_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "purpose" VARCHAR(140) CHECK ("purpose" IS NULL OR "purpose" = '' OR "purpose" IN ('Material Issue', 'Material Receipt', 'Material Transfer', 'Material Transfer for Manufacture', 'Material Consumption for Manufacture', 'Manufacture', 'Repack', 'Send to Subcontractor', 'Disassemble', 'Receive from Customer', 'Return Raw Material to Customer', 'Subcontracting Delivery', 'Subcontracting Return')),
    "add_to_transit" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_entry_type', 'Stock Entry Type', 'document', 'doc_stock_entry_type', 3)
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
ALTER TABLE "doc_stock_ledger_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_stock_ledger_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_stock_ledger_entry";
CREATE POLICY "company_isolation" ON "doc_stock_ledger_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_ledger_entry', 'Stock Ledger Entry', 'document', 'doc_stock_ledger_entry', 36)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Reconciliation (Opname Stok)
CREATE TABLE IF NOT EXISTS "doc_stock_reconciliation" (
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
    "purpose" VARCHAR(140) CHECK ("purpose" IS NULL OR "purpose" = '' OR "purpose" IN ('Opening Stock', 'Stock Reconciliation', 'Adjustment Entry')),
    "is_made_from_valuation_comparison" BOOLEAN NOT NULL DEFAULT FALSE,
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_warehouse" VARCHAR(140),
    "scan_barcode" VARCHAR(255),
    "scan_mode" BOOLEAN NOT NULL DEFAULT FALSE,
    "expense_account" VARCHAR(140),
    "difference_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_center" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_amended_from" ON "doc_stock_reconciliation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_company" ON "doc_stock_reconciliation" ("company");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_set_warehouse" ON "doc_stock_reconciliation" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_expense_account" ON "doc_stock_reconciliation" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_cost_center" ON "doc_stock_reconciliation" ("cost_center");
ALTER TABLE "doc_stock_reconciliation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_stock_reconciliation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_stock_reconciliation";
CREATE POLICY "company_isolation" ON "doc_stock_reconciliation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_reconciliation', 'Stock Reconciliation', 'submittable', 'doc_stock_reconciliation', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Reconciliation Item (Stok Rekonsiliasi Barang)
CREATE TABLE IF NOT EXISTS "doc_stock_reconciliation_item" (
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
    "has_item_scanned" VARCHAR(255),
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "item_group" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allow_zero_valuation_rate" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "reconcile_all_serial_batch" BOOLEAN NOT NULL DEFAULT FALSE,
    "serial_and_batch_bundle" VARCHAR(140),
    "current_serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "current_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "current_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "current_valuation_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "current_serial_no" TEXT,
    "quantity_difference" VARCHAR(255),
    "amount_difference" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_parent_lookup" ON "doc_stock_reconciliation_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_item_code" ON "doc_stock_reconciliation_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_item_group" ON "doc_stock_reconciliation_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_warehouse" ON "doc_stock_reconciliation_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_stock_uom" ON "doc_stock_reconciliation_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_serial_and_batch_bundle" ON "doc_stock_reconciliation_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_current_serial_and_batch_bundle" ON "doc_stock_reconciliation_item" ("current_serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_stock_reconciliation_item_batch_no" ON "doc_stock_reconciliation_item" ("batch_no");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_reconciliation_item', 'Stock Reconciliation Item', 'child_table', 'doc_stock_reconciliation_item', 33)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Stock Reposting Settings (stock_reposting_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_reposting_settings', 'Stock Reposting Settings', 'single', NULL, 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Stock Reservation Entry (Stok Reservasi Entri)
CREATE TABLE IF NOT EXISTS "doc_stock_reservation_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "voucher_type" VARCHAR(140) CHECK ("voucher_type" IS NULL OR "voucher_type" = '' OR "voucher_type" IN ('Sales Order', 'Work Order', 'Subcontracting Inward Order', 'Production Plan', 'Subcontracting Order')),
    "voucher_no" VARCHAR(140),
    "voucher_detail_no" VARCHAR(255),
    "voucher_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "available_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "has_serial_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "has_batch_no" BOOLEAN NOT NULL DEFAULT FALSE,
    "from_voucher_type" VARCHAR(140) CHECK ("from_voucher_type" IS NULL OR "from_voucher_type" = '' OR "from_voucher_type" IN ('Pick List', 'Purchase Receipt', 'Stock Entry', 'Work Order', 'Production Plan', 'Subcontracting Inward Order')),
    "from_voucher_no" VARCHAR(140),
    "from_voucher_detail_no" VARCHAR(255),
    "transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reservation_based_on" VARCHAR(140) CHECK ("reservation_based_on" IS NULL OR "reservation_based_on" = '' OR "reservation_based_on" IN ('Qty', 'Serial and Batch')),
    "company" VARCHAR(140),
    "project" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Partially Reserved', 'Reserved', 'Partially Delivered', 'Partially Used', 'Delivered', 'Cancelled', 'Closed')),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_amended_from" ON "doc_stock_reservation_entry" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_item_code" ON "doc_stock_reservation_entry" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_warehouse" ON "doc_stock_reservation_entry" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_stock_uom" ON "doc_stock_reservation_entry" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_company" ON "doc_stock_reservation_entry" ("company");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_project" ON "doc_stock_reservation_entry" ("project");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_voucher_type_voucher_no" ON "doc_stock_reservation_entry" ("voucher_type", "voucher_no");
CREATE INDEX IF NOT EXISTS "idx_stock_reservation_entry_from_voucher_type_from_voucher_no" ON "doc_stock_reservation_entry" ("from_voucher_type", "from_voucher_no");
ALTER TABLE "doc_stock_reservation_entry" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_stock_reservation_entry" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_stock_reservation_entry";
CREATE POLICY "company_isolation" ON "doc_stock_reservation_entry"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_reservation_entry', 'Stock Reservation Entry', 'submittable', 'doc_stock_reservation_entry', 34)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Stock Settings (stock_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('stock_settings', 'Stock Settings', 'single', NULL, 80)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: UOM Category (Satuan (UOM) Kategori)
CREATE TABLE IF NOT EXISTS "doc_uom_category" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "category_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_uom_category_category_name" ON "doc_uom_category" ("category_name") WHERE "category_name" IS NOT NULL AND "category_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('uom_category', 'UOM Category', 'document', 'doc_uom_category', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: UOM Conversion Detail (Satuan (UOM) Konversi Rincian)
CREATE TABLE IF NOT EXISTS "doc_uom_conversion_detail" (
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
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_uom_conversion_detail_parent_lookup" ON "doc_uom_conversion_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_uom_conversion_detail_uom" ON "doc_uom_conversion_detail" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('uom_conversion_detail', 'UOM Conversion Detail', 'child_table', 'doc_uom_conversion_detail', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Variant Field (Varian Kolom)
CREATE TABLE IF NOT EXISTS "doc_variant_field" (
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
    "field_name" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_variant_field_parent_lookup" ON "doc_variant_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('variant_field', 'Variant Field', 'child_table', 'doc_variant_field', 1)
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
ALTER TABLE "doc_warehouse" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_warehouse" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_warehouse";
CREATE POLICY "company_isolation" ON "doc_warehouse"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('warehouse', 'Warehouse', 'tree', 'doc_warehouse', 35)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Warehouse Type (Tipe Gudang)
CREATE TABLE IF NOT EXISTS "doc_warehouse_type" (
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
VALUES ('warehouse_type', 'Warehouse Type', 'document', 'doc_warehouse_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_batch", "doc_bin", "doc_company_restriction", "doc_customs_tariff_number", "doc_delivery_note", "doc_delivery_note_item", "doc_delivery_stop", "doc_delivery_trip", "doc_inventory_dimension", "doc_item", "doc_item_alternative", "doc_item_attribute", "doc_item_attribute_value", "doc_item_barcode", "doc_item_customer_detail", "doc_item_default", "doc_item_lead_time", "doc_item_manufacturer", "doc_item_price", "doc_item_quality_inspection_parameter", "doc_item_reorder", "doc_item_supplier", "doc_item_tax", "doc_item_variant", "doc_item_variant_attribute", "doc_item_website_specification", "doc_landed_cost_item", "doc_landed_cost_purchase_receipt", "doc_landed_cost_taxes_and_charges", "doc_landed_cost_vendor_invoice", "doc_landed_cost_voucher", "doc_manufacturer", "doc_material_request", "doc_material_request_item", "doc_packed_item", "doc_packing_slip", "doc_packing_slip_item", "doc_pick_list", "doc_pick_list_item", "doc_price_list", "doc_price_list_country", "doc_purchase_receipt", "doc_purchase_receipt_item", "doc_putaway_rule", "doc_quality_inspection", "doc_quality_inspection_parameter", "doc_quality_inspection_parameter_group", "doc_quality_inspection_reading", "doc_quality_inspection_template", "doc_repost_item_valuation", "doc_serial_and_batch_bundle", "doc_serial_and_batch_entry", "doc_serial_no", "doc_shipment", "doc_shipment_delivery_note", "doc_shipment_parcel", "doc_shipment_parcel_template", "doc_stock_closing_balance", "doc_stock_closing_entry", "doc_stock_entry", "doc_stock_entry_detail", "doc_stock_entry_type", "doc_stock_ledger_entry", "doc_stock_reconciliation", "doc_stock_reconciliation_item", "doc_stock_reservation_entry", "doc_uom_category", "doc_uom_conversion_detail", "doc_variant_field", "doc_warehouse", "doc_warehouse_type" TO "countimo_app";
    END IF;
END $$;
