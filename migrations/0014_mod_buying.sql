-- Countimo Clean-Room Migration 0014: Module Buying (19 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- [single] Buying Settings (buying_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('buying_settings', 'Buying Settings', 'single', NULL, 47)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customer Number At Supplier (Pelanggan Nomor At Pemasok)
CREATE TABLE IF NOT EXISTS "doc_customer_number_at_supplier" (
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
    "customer_number" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_customer_number_at_supplier_parent_lookup" ON "doc_customer_number_at_supplier" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_customer_number_at_supplier_company" ON "doc_customer_number_at_supplier" ("company");
ALTER TABLE "doc_customer_number_at_supplier" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_customer_number_at_supplier" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_customer_number_at_supplier";
CREATE POLICY "company_isolation" ON "doc_customer_number_at_supplier"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customer_number_at_supplier', 'Customer Number At Supplier', 'child_table', 'doc_customer_number_at_supplier', 2)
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
ALTER TABLE "doc_purchase_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_purchase_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_purchase_order";
CREATE POLICY "company_isolation" ON "doc_purchase_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_order', 'Purchase Order', 'submittable', 'doc_purchase_order', 158)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Order Item (Pembelian Pesanan Barang)
CREATE TABLE IF NOT EXISTS "doc_purchase_order_item" (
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
    "supplier_part_no" VARCHAR(255),
    "item_name" VARCHAR(255),
    "brand" VARCHAR(140),
    "product_bundle" VARCHAR(140),
    "schedule_date" DATE,
    "expected_delivery_date" DATE,
    "item_group" VARCHAR(140),
    "description" TEXT,
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "subcontracted_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "last_purchase_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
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
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "from_warehouse" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company_total_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "sales_order_packed_item" VARCHAR(255),
    "supplier_quotation" VARCHAR(140),
    "supplier_quotation_item" VARCHAR(140),
    "delivered_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "against_blanket_order" BOOLEAN NOT NULL DEFAULT FALSE,
    "blanket_order" VARCHAR(140),
    "blanket_order_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billed_amt" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "expense_account" VARCHAR(140),
    "wip_composite_asset" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "bom" VARCHAR(140),
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "project" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "is_fixed_asset" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_tax_rate" TEXT,
    "production_plan" VARCHAR(140),
    "production_plan_item" VARCHAR(255),
    "production_plan_sub_assembly_item" VARCHAR(255),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "job_card" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_parent_lookup" ON "doc_purchase_order_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_fg_item" ON "doc_purchase_order_item" ("fg_item");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_item_code" ON "doc_purchase_order_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_brand" ON "doc_purchase_order_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_product_bundle" ON "doc_purchase_order_item" ("product_bundle");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_item_group" ON "doc_purchase_order_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_stock_uom" ON "doc_purchase_order_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_uom" ON "doc_purchase_order_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_item_tax_template" ON "doc_purchase_order_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_from_warehouse" ON "doc_purchase_order_item" ("from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_warehouse" ON "doc_purchase_order_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_material_request" ON "doc_purchase_order_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_sales_order" ON "doc_purchase_order_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplier_quotation" ON "doc_purchase_order_item" ("supplier_quotation");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplier_quotation_item" ON "doc_purchase_order_item" ("supplier_quotation_item");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_blanket_order" ON "doc_purchase_order_item" ("blanket_order");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_expense_account" ON "doc_purchase_order_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_wip_composite_asset" ON "doc_purchase_order_item" ("wip_composite_asset");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_manufacturer" ON "doc_purchase_order_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_bom" ON "doc_purchase_order_item" ("bom");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_weight_uom" ON "doc_purchase_order_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_project" ON "doc_purchase_order_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_cost_center" ON "doc_purchase_order_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_production_plan" ON "doc_purchase_order_item" ("production_plan");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_job_card" ON "doc_purchase_order_item" ("job_card");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_order_item', 'Purchase Order Item', 'child_table', 'doc_purchase_order_item', 108)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Order Item Supplied (Pembelian Pesanan Barang Supplied)
CREATE TABLE IF NOT EXISTS "doc_purchase_order_item_supplied" (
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
    "main_item_code" VARCHAR(140),
    "rm_item_code" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "reserve_warehouse" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bom_detail_no" VARCHAR(255),
    "reference_name" VARCHAR(255),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "supplied_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_supplied_qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplied_parent_lookup" ON "doc_purchase_order_item_supplied" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplied_main_item_code" ON "doc_purchase_order_item_supplied" ("main_item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplied_rm_item_code" ON "doc_purchase_order_item_supplied" ("rm_item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplied_stock_uom" ON "doc_purchase_order_item_supplied" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_order_item_supplied_reserve_warehouse" ON "doc_purchase_order_item_supplied" ("reserve_warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_order_item_supplied', 'Purchase Order Item Supplied', 'child_table', 'doc_purchase_order_item_supplied', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Purchase Receipt Item Supplied (Pembelian Penerimaan Barang Supplied)
CREATE TABLE IF NOT EXISTS "doc_purchase_receipt_item_supplied" (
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
    "main_item_code" VARCHAR(140),
    "rm_item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "bom_detail_no" VARCHAR(255),
    "description" TEXT,
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reference_name" VARCHAR(255),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "current_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "batch_no" VARCHAR(140),
    "serial_no" TEXT,
    "purchase_order" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_supplied_parent_lookup" ON "doc_purchase_receipt_item_supplied" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_supplied_main_item_code" ON "doc_purchase_receipt_item_supplied" ("main_item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_supplied_rm_item_code" ON "doc_purchase_receipt_item_supplied" ("rm_item_code");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_supplied_stock_uom" ON "doc_purchase_receipt_item_supplied" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_supplied_batch_no" ON "doc_purchase_receipt_item_supplied" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_purchase_receipt_item_supplied_purchase_order" ON "doc_purchase_receipt_item_supplied" ("purchase_order");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('purchase_receipt_item_supplied', 'Purchase Receipt Item Supplied', 'child_table', 'doc_purchase_receipt_item_supplied', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Request for Quotation (Permintaan Penawaran (RFQ))
CREATE TABLE IF NOT EXISTS "doc_request_for_quotation" (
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
    "vendor" VARCHAR(140),
    "transaction_date" DATE,
    "schedule_date" DATE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Cancelled')),
    "has_unit_price_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_template" VARCHAR(140),
    "send_attached_files" BOOLEAN NOT NULL DEFAULT FALSE,
    "send_document_print" BOOLEAN NOT NULL DEFAULT FALSE,
    "subject" VARCHAR(255),
    "use_html" BOOLEAN NOT NULL DEFAULT FALSE,
    "message_for_supplier" TEXT,
    "mfs_html" TEXT,
    "incoterm" VARCHAR(140),
    "named_place" VARCHAR(255),
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "select_print_heading" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "opportunity" VARCHAR(140),
    "title" VARCHAR(255),
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_amended_from" ON "doc_request_for_quotation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_company" ON "doc_request_for_quotation" ("company");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_vendor" ON "doc_request_for_quotation" ("vendor");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_email_template" ON "doc_request_for_quotation" ("email_template");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_incoterm" ON "doc_request_for_quotation" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_tc_name" ON "doc_request_for_quotation" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_select_print_heading" ON "doc_request_for_quotation" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_letter_head" ON "doc_request_for_quotation" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_opportunity" ON "doc_request_for_quotation" ("opportunity");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_billing_address" ON "doc_request_for_quotation" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_shipping_address" ON "doc_request_for_quotation" ("shipping_address");
ALTER TABLE "doc_request_for_quotation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_request_for_quotation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_request_for_quotation";
CREATE POLICY "company_isolation" ON "doc_request_for_quotation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('request_for_quotation', 'Request for Quotation', 'submittable', 'doc_request_for_quotation', 42)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Request for Quotation Item (Permintaan untuk Penawaran Barang)
CREATE TABLE IF NOT EXISTS "doc_request_for_quotation_item" (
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
    "supplier_part_no" VARCHAR(255),
    "item_name" VARCHAR(255),
    "schedule_date" DATE,
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(140),
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project_name" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_parent_lookup" ON "doc_request_for_quotation_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_item_code" ON "doc_request_for_quotation_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_item_group" ON "doc_request_for_quotation_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_brand" ON "doc_request_for_quotation_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_stock_uom" ON "doc_request_for_quotation_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_uom" ON "doc_request_for_quotation_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_warehouse" ON "doc_request_for_quotation_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_material_request" ON "doc_request_for_quotation_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_cost_center" ON "doc_request_for_quotation_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_item_project_name" ON "doc_request_for_quotation_item" ("project_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('request_for_quotation_item', 'Request for Quotation Item', 'child_table', 'doc_request_for_quotation_item', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Request for Quotation Supplier (Permintaan untuk Penawaran Pemasok)
CREATE TABLE IF NOT EXISTS "doc_request_for_quotation_supplier" (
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
    "contact" VARCHAR(140),
    "quote_status" VARCHAR(140) CHECK ("quote_status" IS NULL OR "quote_status" = '' OR "quote_status" IN ('Pending', 'Received')),
    "supplier_name" VARCHAR(255),
    "email_id" VARCHAR(255),
    "send_email" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_sent" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_supplier_parent_lookup" ON "doc_request_for_quotation_supplier" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_supplier_supplier" ON "doc_request_for_quotation_supplier" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_request_for_quotation_supplier_contact" ON "doc_request_for_quotation_supplier" ("contact");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('request_for_quotation_supplier', 'Request for Quotation Supplier', 'child_table', 'doc_request_for_quotation_supplier', 8)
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

-- DocType: Supplier Quotation (Penawaran Pemasok)
CREATE TABLE IF NOT EXISTS "doc_supplier_quotation" (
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
    "company" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'Partially Ordered', 'Ordered', 'Stopped', 'Cancelled', 'Expired')),
    "transaction_date" DATE,
    "valid_till" DATE,
    "quotation_number" VARCHAR(255),
    "has_unit_price_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ignore_pricing_rule" BOOLEAN NOT NULL DEFAULT FALSE,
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
    "disable_rounded_total" BOOLEAN NOT NULL DEFAULT FALSE,
    "other_charges_calculation" TEXT,
    "supplier_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" VARCHAR(255),
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    "letter_head" VARCHAR(140),
    "group_same_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "select_print_heading" VARCHAR(140),
    "language" VARCHAR(255),
    "auto_repeat" VARCHAR(140),
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "title" VARCHAR(255),
    "opportunity" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_amended_from" ON "doc_supplier_quotation" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_supplier" ON "doc_supplier_quotation" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_company" ON "doc_supplier_quotation" ("company");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_cost_center" ON "doc_supplier_quotation" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_project" ON "doc_supplier_quotation" ("project");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_currency" ON "doc_supplier_quotation" ("currency");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_buying_price_list" ON "doc_supplier_quotation" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_price_list_currency" ON "doc_supplier_quotation" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_tax_category" ON "doc_supplier_quotation" ("tax_category");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_taxes_and_charges" ON "doc_supplier_quotation" ("taxes_and_charges");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_shipping_rule" ON "doc_supplier_quotation" ("shipping_rule");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_incoterm" ON "doc_supplier_quotation" ("incoterm");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_supplier_address" ON "doc_supplier_quotation" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_contact_person" ON "doc_supplier_quotation" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_shipping_address" ON "doc_supplier_quotation" ("shipping_address");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_billing_address" ON "doc_supplier_quotation" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_tc_name" ON "doc_supplier_quotation" ("tc_name");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_letter_head" ON "doc_supplier_quotation" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_select_print_heading" ON "doc_supplier_quotation" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_auto_repeat" ON "doc_supplier_quotation" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_opportunity" ON "doc_supplier_quotation" ("opportunity");
ALTER TABLE "doc_supplier_quotation" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_supplier_quotation" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_supplier_quotation";
CREATE POLICY "company_isolation" ON "doc_supplier_quotation"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_quotation', 'Supplier Quotation', 'submittable', 'doc_supplier_quotation', 111)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Quotation Item (Pemasok Penawaran Barang)
CREATE TABLE IF NOT EXISTS "doc_supplier_quotation_item" (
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
    "supplier_part_no" VARCHAR(255),
    "item_name" VARCHAR(255),
    "lead_time_days" BIGINT NOT NULL DEFAULT 0,
    "expected_delivery_date" DATE,
    "is_free_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "item_group" VARCHAR(140),
    "brand" VARCHAR(140),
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
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "item_tax_template" VARCHAR(140),
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pricing_rules" TEXT,
    "net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_net_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_weight" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "weight_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "prevdoc_doctype" VARCHAR(255),
    "material_request" VARCHAR(140),
    "sales_order" VARCHAR(140),
    "request_for_quotation" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "request_for_quotation_item" VARCHAR(255),
    "item_tax_rate" TEXT,
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_parent_lookup" ON "doc_supplier_quotation_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_item_code" ON "doc_supplier_quotation_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_item_group" ON "doc_supplier_quotation_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_brand" ON "doc_supplier_quotation_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_stock_uom" ON "doc_supplier_quotation_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_uom" ON "doc_supplier_quotation_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_item_tax_template" ON "doc_supplier_quotation_item" ("item_tax_template");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_weight_uom" ON "doc_supplier_quotation_item" ("weight_uom");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_warehouse" ON "doc_supplier_quotation_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_material_request" ON "doc_supplier_quotation_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_sales_order" ON "doc_supplier_quotation_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_request_for_quotation" ON "doc_supplier_quotation_item" ("request_for_quotation");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_manufacturer" ON "doc_supplier_quotation_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_cost_center" ON "doc_supplier_quotation_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_supplier_quotation_item_project" ON "doc_supplier_quotation_item" ("project");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_quotation_item', 'Supplier Quotation Item', 'child_table', 'doc_supplier_quotation_item', 73)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard (Kartu Skor Pemasok)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "supplier" VARCHAR(140),
    "supplier_score" VARCHAR(255),
    "indicator_color" VARCHAR(255),
    "status" VARCHAR(255),
    "period" VARCHAR(140) CHECK ("period" IS NULL OR "period" = '' OR "period" IN ('Per Week', 'Per Month', 'Per Year')),
    "weighting_function" TEXT,
    "warn_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "warn_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_employee" BOOLEAN NOT NULL DEFAULT FALSE,
    "employee" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_supplier" ON "doc_supplier_scorecard" ("supplier");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_scorecard_supplier" ON "doc_supplier_scorecard" ("supplier") WHERE "supplier" IS NOT NULL AND "supplier" <> '';
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_employee" ON "doc_supplier_scorecard" ("employee");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard', 'Supplier Scorecard', 'document', 'doc_supplier_scorecard', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Criteria (Pemasok Kartu Skor Criteria)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_criteria" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "criteria_name" VARCHAR(255),
    "max_score" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "formula" TEXT,
    "weight" NUMERIC(9,4) NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_scorecard_criteria_criteria_name" ON "doc_supplier_scorecard_criteria" ("criteria_name") WHERE "criteria_name" IS NOT NULL AND "criteria_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_criteria', 'Supplier Scorecard Criteria', 'document', 'doc_supplier_scorecard_criteria', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Period (Pemasok Kartu Skor Periode)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_period" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "supplier" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "total_score" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "start_date" DATE,
    "end_date" DATE,
    "scorecard" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_period_amended_from" ON "doc_supplier_scorecard_period" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_period_supplier" ON "doc_supplier_scorecard_period" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_period_scorecard" ON "doc_supplier_scorecard_period" ("scorecard");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_period', 'Supplier Scorecard Period', 'submittable', 'doc_supplier_scorecard_period', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Scoring Criteria (Pemasok Kartu Skor Scoring Criteria)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_scoring_criteria" (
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
    "criteria_name" VARCHAR(140),
    "score" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "weight" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "max_score" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "formula" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_criteria_parent_lookup" ON "doc_supplier_scorecard_scoring_criteria" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_criteria_criteria_name" ON "doc_supplier_scorecard_scoring_criteria" ("criteria_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_scoring_criteria', 'Supplier Scorecard Scoring Criteria', 'child_table', 'doc_supplier_scorecard_scoring_criteria', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Scoring Standing (Pemasok Kartu Skor Scoring Standing)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_scoring_standing" (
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
    "standing_name" VARCHAR(140),
    "standing_color" VARCHAR(140) CHECK ("standing_color" IS NULL OR "standing_color" = '' OR "standing_color" IN ('Blue', 'Purple', 'Green', 'Yellow', 'Orange', 'Red')),
    "min_grade" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "max_grade" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "warn_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "warn_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_employee" BOOLEAN NOT NULL DEFAULT FALSE,
    "employee_link" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_standing_parent_lookup" ON "doc_supplier_scorecard_scoring_standing" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_standing_standing_name" ON "doc_supplier_scorecard_scoring_standing" ("standing_name");
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_standing_employee_link" ON "doc_supplier_scorecard_scoring_standing" ("employee_link");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_scoring_standing', 'Supplier Scorecard Scoring Standing', 'child_table', 'doc_supplier_scorecard_scoring_standing', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Scoring Variable (Pemasok Kartu Skor Scoring Variable)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_scoring_variable" (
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
    "variable_label" VARCHAR(140),
    "description" TEXT,
    "value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "param_name" VARCHAR(255),
    "path" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_variable_parent_lookup" ON "doc_supplier_scorecard_scoring_variable" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_scoring_variable_variable_label" ON "doc_supplier_scorecard_scoring_variable" ("variable_label");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_scoring_variable', 'Supplier Scorecard Scoring Variable', 'child_table', 'doc_supplier_scorecard_scoring_variable', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Standing (Pemasok Kartu Skor Standing)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_standing" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "standing_name" VARCHAR(255),
    "standing_color" VARCHAR(140) CHECK ("standing_color" IS NULL OR "standing_color" = '' OR "standing_color" IN ('Blue', 'Purple', 'Green', 'Yellow', 'Orange', 'Red')),
    "min_grade" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "max_grade" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "warn_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "warn_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_rfqs" BOOLEAN NOT NULL DEFAULT FALSE,
    "prevent_pos" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_employee" BOOLEAN NOT NULL DEFAULT FALSE,
    "employee_link" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_scorecard_standing_standing_name" ON "doc_supplier_scorecard_standing" ("standing_name") WHERE "standing_name" IS NOT NULL AND "standing_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_supplier_scorecard_standing_employee_link" ON "doc_supplier_scorecard_standing" ("employee_link");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_standing', 'Supplier Scorecard Standing', 'document', 'doc_supplier_scorecard_standing', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Supplier Scorecard Variable (Pemasok Kartu Skor Variable)
CREATE TABLE IF NOT EXISTS "doc_supplier_scorecard_variable" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "variable_label" VARCHAR(255),
    "is_custom" BOOLEAN NOT NULL DEFAULT FALSE,
    "param_name" VARCHAR(255),
    "path" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_scorecard_variable_variable_label" ON "doc_supplier_scorecard_variable" ("variable_label") WHERE "variable_label" IS NOT NULL AND "variable_label" <> '';
CREATE UNIQUE INDEX IF NOT EXISTS "uq_supplier_scorecard_variable_param_name" ON "doc_supplier_scorecard_variable" ("param_name") WHERE "param_name" IS NOT NULL AND "param_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('supplier_scorecard_variable', 'Supplier Scorecard Variable', 'document', 'doc_supplier_scorecard_variable', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_customer_number_at_supplier", "doc_purchase_order", "doc_purchase_order_item", "doc_purchase_order_item_supplied", "doc_purchase_receipt_item_supplied", "doc_request_for_quotation", "doc_request_for_quotation_item", "doc_request_for_quotation_supplier", "doc_supplier", "doc_supplier_quotation", "doc_supplier_quotation_item", "doc_supplier_scorecard", "doc_supplier_scorecard_criteria", "doc_supplier_scorecard_period", "doc_supplier_scorecard_scoring_criteria", "doc_supplier_scorecard_scoring_standing", "doc_supplier_scorecard_scoring_variable", "doc_supplier_scorecard_standing", "doc_supplier_scorecard_variable" TO "countimo_app";
    END IF;
END $$;
