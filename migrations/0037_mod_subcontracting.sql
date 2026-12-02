-- Countimo Clean-Room Migration 0037: Module Subcontracting (13 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Subcontracting BOM (Maklon BOM)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_bom" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_active" BOOLEAN NOT NULL DEFAULT FALSE,
    "finished_good" VARCHAR(140),
    "finished_good_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "finished_good_uom" VARCHAR(140),
    "finished_good_bom" VARCHAR(140),
    "service_item" VARCHAR(140),
    "service_item_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "service_item_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_bom_finished_good" ON "doc_subcontracting_bom" ("finished_good");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_bom_finished_good_uom" ON "doc_subcontracting_bom" ("finished_good_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_bom_finished_good_bom" ON "doc_subcontracting_bom" ("finished_good_bom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_bom_service_item" ON "doc_subcontracting_bom" ("service_item");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_bom_service_item_uom" ON "doc_subcontracting_bom" ("service_item_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_bom', 'Subcontracting BOM', 'document', 'doc_subcontracting_bom', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Inward Order (Maklon Inward Pesanan)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_inward_order" (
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
    "currency" VARCHAR(140),
    "company" VARCHAR(140),
    "transaction_date" DATE,
    "customer_warehouse" VARCHAR(140),
    "set_delivery_warehouse" VARCHAR(140),
    "title" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Open', 'Ongoing', 'Produced', 'Delivered', 'Returned', 'Cancelled', 'Closed')),
    "per_raw_material_received" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_produced" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_delivered" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_raw_material_returned" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_process_loss" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "per_returned" NUMERIC(9,4) NOT NULL DEFAULT 0,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_amended_from" ON "doc_subcontracting_inward_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_sales_order" ON "doc_subcontracting_inward_order" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_customer" ON "doc_subcontracting_inward_order" ("customer");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_currency" ON "doc_subcontracting_inward_order" ("currency");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_company" ON "doc_subcontracting_inward_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_customer_warehouse" ON "doc_subcontracting_inward_order" ("customer_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_set_delivery_warehouse" ON "doc_subcontracting_inward_order" ("set_delivery_warehouse");
ALTER TABLE "doc_subcontracting_inward_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_subcontracting_inward_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_subcontracting_inward_order";
CREATE POLICY "company_isolation" ON "doc_subcontracting_inward_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_inward_order', 'Subcontracting Inward Order', 'submittable', 'doc_subcontracting_inward_order', 31)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Inward Order Item (Maklon Inward Pesanan Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_inward_order_item" (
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
    "bom" VARCHAR(140),
    "delivery_warehouse" VARCHAR(140),
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_order_item" VARCHAR(255),
    "subcontracting_conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_item_parent_lookup" ON "doc_subcontracting_inward_order_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_item_item_code" ON "doc_subcontracting_inward_order_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_item_bom" ON "doc_subcontracting_inward_order_item" ("bom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_item_delivery_warehouse" ON "doc_subcontracting_inward_order_item" ("delivery_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_item_stock_uom" ON "doc_subcontracting_inward_order_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_inward_order_item', 'Subcontracting Inward Order Item', 'child_table', 'doc_subcontracting_inward_order_item', 17)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Inward Order Received Item (Maklon Inward Pesanan Diterima Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_inward_order_received_item" (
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
    "is_customer_provided_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_additional_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "stock_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "bom_detail_no" VARCHAR(255),
    "reference_name" VARCHAR(255),
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "billed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "work_order_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_received_item_parent_lookup" ON "doc_subcontracting_inward_order_received_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_received_item_main_item_code" ON "doc_subcontracting_inward_order_received_item" ("main_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_received_item_rm_item_code" ON "doc_subcontracting_inward_order_received_item" ("rm_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_received_item_stock_uom" ON "doc_subcontracting_inward_order_received_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_received_item_warehouse" ON "doc_subcontracting_inward_order_received_item" ("warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_inward_order_received_item', 'Subcontracting Inward Order Received Item', 'child_table', 'doc_subcontracting_inward_order_received_item', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Inward Order Secondary Item (Maklon Inward Pesanan Secondary Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_inward_order_secondary_item" (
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
    "secondary_item_type" VARCHAR(140) CHECK ("secondary_item_type" IS NULL OR "secondary_item_type" = '' OR "secondary_item_type" IN ('Co-Product', 'By-Product', 'Scrap', 'Additional Finished Good')),
    "reference_name" VARCHAR(255),
    "item_code" VARCHAR(140),
    "fg_item_code" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "delivered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_secondary_item_parent_lookup" ON "doc_subcontracting_inward_order_secondary_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_secondary_item_item_code" ON "doc_subcontracting_inward_order_secondary_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_secondary_item_fg_item_code" ON "doc_subcontracting_inward_order_secondary_item" ("fg_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_secondary_item_stock_uom" ON "doc_subcontracting_inward_order_secondary_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_secondary_item_warehouse" ON "doc_subcontracting_inward_order_secondary_item" ("warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_inward_order_secondary_item', 'Subcontracting Inward Order Secondary Item', 'child_table', 'doc_subcontracting_inward_order_secondary_item', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Inward Order Service Item (Maklon Inward Pesanan Layanan Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_inward_order_service_item" (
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
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "fg_item" VARCHAR(140),
    "fg_item_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_order_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_service_item_parent_lookup" ON "doc_subcontracting_inward_order_service_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_service_item_item_code" ON "doc_subcontracting_inward_order_service_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_service_item_uom" ON "doc_subcontracting_inward_order_service_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_inward_order_service_item_fg_item" ON "doc_subcontracting_inward_order_service_item" ("fg_item");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_inward_order_service_item', 'Subcontracting Inward Order Service Item', 'child_table', 'doc_subcontracting_inward_order_service_item', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Order (Pesanan Maklon)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_order" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "supplier" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "supplier_warehouse" VARCHAR(140),
    "supplier_currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "company" VARCHAR(140),
    "transaction_date" DATE,
    "schedule_date" DATE,
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "set_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "set_reserve_warehouse" VARCHAR(140),
    "reserve_stock" BOOLEAN NOT NULL DEFAULT FALSE,
    "supplier_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_person" VARCHAR(140),
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" TEXT,
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "distribute_additional_costs_based_on" VARCHAR(140) CHECK ("distribute_additional_costs_based_on" IS NULL OR "distribute_additional_costs_based_on" = '' OR "distribute_additional_costs_based_on" IN ('Qty', 'Amount')),
    "total_additional_costs" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Open', 'Partially Received', 'Completed', 'Material Transferred', 'Partial Material Transferred', 'Cancelled', 'Closed')),
    "per_received" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "select_print_heading" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "production_plan" VARCHAR(255),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_amended_from" ON "doc_subcontracting_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_purchase_order" ON "doc_subcontracting_order" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplier" ON "doc_subcontracting_order" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplier_warehouse" ON "doc_subcontracting_order" ("supplier_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplier_currency" ON "doc_subcontracting_order" ("supplier_currency");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_company" ON "doc_subcontracting_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_cost_center" ON "doc_subcontracting_order" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_project" ON "doc_subcontracting_order" ("project");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_set_warehouse" ON "doc_subcontracting_order" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_set_reserve_warehouse" ON "doc_subcontracting_order" ("set_reserve_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplier_address" ON "doc_subcontracting_order" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_contact_person" ON "doc_subcontracting_order" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_shipping_address" ON "doc_subcontracting_order" ("shipping_address");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_billing_address" ON "doc_subcontracting_order" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_select_print_heading" ON "doc_subcontracting_order" ("select_print_heading");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_letter_head" ON "doc_subcontracting_order" ("letter_head");
ALTER TABLE "doc_subcontracting_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_subcontracting_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_subcontracting_order";
CREATE POLICY "company_isolation" ON "doc_subcontracting_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_order', 'Subcontracting Order', 'submittable', 'doc_subcontracting_order', 58)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Order Item (Maklon Pesanan Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_order_item" (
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
    "bom" VARCHAR(140),
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "schedule_date" DATE,
    "expected_delivery_date" DATE,
    "description" TEXT,
    "image" TEXT,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "service_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "expense_account" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "job_card" VARCHAR(140),
    "purchase_order_item" VARCHAR(255),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "subcontracting_conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "production_plan_sub_assembly_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_parent_lookup" ON "doc_subcontracting_order_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_item_code" ON "doc_subcontracting_order_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_bom" ON "doc_subcontracting_order_item" ("bom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_stock_uom" ON "doc_subcontracting_order_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_warehouse" ON "doc_subcontracting_order_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_expense_account" ON "doc_subcontracting_order_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_manufacturer" ON "doc_subcontracting_order_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_material_request" ON "doc_subcontracting_order_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_cost_center" ON "doc_subcontracting_order_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_project" ON "doc_subcontracting_order_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_item_job_card" ON "doc_subcontracting_order_item" ("job_card");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_order_item', 'Subcontracting Order Item', 'child_table', 'doc_subcontracting_order_item', 50)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Order Service Item (Maklon Pesanan Layanan Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_order_service_item" (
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
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "fg_item" VARCHAR(140),
    "fg_item_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "purchase_order_item" VARCHAR(255),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_service_item_parent_lookup" ON "doc_subcontracting_order_service_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_service_item_item_code" ON "doc_subcontracting_order_service_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_service_item_fg_item" ON "doc_subcontracting_order_service_item" ("fg_item");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_service_item_material_request" ON "doc_subcontracting_order_service_item" ("material_request");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_order_service_item', 'Subcontracting Order Service Item', 'child_table', 'doc_subcontracting_order_service_item', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Order Supplied Item (Maklon Pesanan Supplied Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_order_supplied_item" (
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
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserve_warehouse" VARCHAR(140),
    "bom_detail_no" VARCHAR(255),
    "reference_name" VARCHAR(255),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "supplied_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total_supplied_qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplied_item_parent_lookup" ON "doc_subcontracting_order_supplied_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplied_item_main_item_code" ON "doc_subcontracting_order_supplied_item" ("main_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplied_item_rm_item_code" ON "doc_subcontracting_order_supplied_item" ("rm_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplied_item_stock_uom" ON "doc_subcontracting_order_supplied_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_order_supplied_item_reserve_warehouse" ON "doc_subcontracting_order_supplied_item" ("reserve_warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_order_supplied_item', 'Subcontracting Order Supplied Item', 'child_table', 'doc_subcontracting_order_supplied_item', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Receipt (Penerimaan Maklon)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_receipt" (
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
    "company" VARCHAR(140),
    "posting_date" DATE,
    "posting_time" TIME,
    "set_posting_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_return" BOOLEAN NOT NULL DEFAULT FALSE,
    "return_against" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "set_warehouse" VARCHAR(140),
    "rejected_warehouse" VARCHAR(140),
    "supplier_warehouse" VARCHAR(140),
    "total_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "in_words" VARCHAR(255),
    "bill_no" VARCHAR(255),
    "bill_date" DATE,
    "supplier_address" VARCHAR(140),
    "contact_person" VARCHAR(140),
    "address_display" TEXT,
    "contact_display" TEXT,
    "contact_mobile" TEXT,
    "contact_email" TEXT,
    "shipping_address" VARCHAR(140),
    "shipping_address_display" TEXT,
    "billing_address" VARCHAR(140),
    "billing_address_display" TEXT,
    "distribute_additional_costs_based_on" VARCHAR(140) CHECK ("distribute_additional_costs_based_on" IS NULL OR "distribute_additional_costs_based_on" = '' OR "distribute_additional_costs_based_on" IN ('Qty', 'Amount')),
    "total_additional_costs" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "range" VARCHAR(255),
    "represents_company" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Completed', 'Return', 'Return Issued', 'Cancelled', 'Closed')),
    "per_returned" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "auto_repeat" VARCHAR(140),
    "letter_head" VARCHAR(140),
    "language" VARCHAR(255),
    "instructions" TEXT,
    "select_print_heading" VARCHAR(140),
    "remarks" TEXT,
    "transporter_name" VARCHAR(255),
    "lr_no" VARCHAR(255),
    "lr_date" DATE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_amended_from" ON "doc_subcontracting_receipt" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplier" ON "doc_subcontracting_receipt" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_company" ON "doc_subcontracting_receipt" ("company");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_return_against" ON "doc_subcontracting_receipt" ("return_against");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_cost_center" ON "doc_subcontracting_receipt" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_project" ON "doc_subcontracting_receipt" ("project");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_set_warehouse" ON "doc_subcontracting_receipt" ("set_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_rejected_warehouse" ON "doc_subcontracting_receipt" ("rejected_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplier_warehouse" ON "doc_subcontracting_receipt" ("supplier_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplier_address" ON "doc_subcontracting_receipt" ("supplier_address");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_contact_person" ON "doc_subcontracting_receipt" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_shipping_address" ON "doc_subcontracting_receipt" ("shipping_address");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_billing_address" ON "doc_subcontracting_receipt" ("billing_address");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_represents_company" ON "doc_subcontracting_receipt" ("represents_company");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_auto_repeat" ON "doc_subcontracting_receipt" ("auto_repeat");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_letter_head" ON "doc_subcontracting_receipt" ("letter_head");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_select_print_heading" ON "doc_subcontracting_receipt" ("select_print_heading");
ALTER TABLE "doc_subcontracting_receipt" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_subcontracting_receipt" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_subcontracting_receipt";
CREATE POLICY "company_isolation" ON "doc_subcontracting_receipt"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_receipt', 'Subcontracting Receipt', 'submittable', 'doc_subcontracting_receipt', 80)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Receipt Item (Maklon Penerimaan Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_receipt_item" (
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
    "valuation_type" VARCHAR(140) CHECK ("valuation_type" IS NULL OR "valuation_type" = '' OR "valuation_type" IN ('Valuation Rate', '% of Component Cost', 'Manual')),
    "bom_secondary_item" VARCHAR(255),
    "secondary_item_type" VARCHAR(140) CHECK ("secondary_item_type" IS NULL OR "secondary_item_type" = '' OR "secondary_item_type" IN ('Co-Product', 'By-Product', 'Scrap', 'Additional Finished Good')),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "brand" VARCHAR(140),
    "image" TEXT,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rejected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "landed_cost_voucher_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "service_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "additional_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "secondary_items_cost_per_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_supp_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "subcontracting_order" VARCHAR(140),
    "subcontracting_order_item" VARCHAR(255),
    "subcontracting_receipt_item" VARCHAR(255),
    "job_card" VARCHAR(140),
    "rejected_warehouse" VARCHAR(140),
    "return_qty_from_rejected_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom" VARCHAR(140),
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "quality_inspection" VARCHAR(140),
    "schedule_date" DATE,
    "reference_name" VARCHAR(255),
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "rejected_serial_and_batch_bundle" VARCHAR(140),
    "serial_no" TEXT,
    "rejected_serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "manufacturer" VARCHAR(140),
    "manufacturer_part_no" VARCHAR(255),
    "expense_account" VARCHAR(140),
    "service_expense_account" VARCHAR(140),
    "cost_center" VARCHAR(140),
    "project" VARCHAR(140),
    "page_break" BOOLEAN NOT NULL DEFAULT FALSE,
    "purchase_order" VARCHAR(140),
    "purchase_order_item" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_parent_lookup" ON "doc_subcontracting_receipt_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_item_code" ON "doc_subcontracting_receipt_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_brand" ON "doc_subcontracting_receipt_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_stock_uom" ON "doc_subcontracting_receipt_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_warehouse" ON "doc_subcontracting_receipt_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_subcontracting_order" ON "doc_subcontracting_receipt_item" ("subcontracting_order");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_job_card" ON "doc_subcontracting_receipt_item" ("job_card");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_rejected_warehouse" ON "doc_subcontracting_receipt_item" ("rejected_warehouse");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_bom" ON "doc_subcontracting_receipt_item" ("bom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_quality_inspection" ON "doc_subcontracting_receipt_item" ("quality_inspection");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_serial_and_batch_bundle" ON "doc_subcontracting_receipt_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_rejected_serial_and_ba_29e6db03" ON "doc_subcontracting_receipt_item" ("rejected_serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_batch_no" ON "doc_subcontracting_receipt_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_manufacturer" ON "doc_subcontracting_receipt_item" ("manufacturer");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_expense_account" ON "doc_subcontracting_receipt_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_service_expense_account" ON "doc_subcontracting_receipt_item" ("service_expense_account");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_cost_center" ON "doc_subcontracting_receipt_item" ("cost_center");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_project" ON "doc_subcontracting_receipt_item" ("project");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_item_purchase_order" ON "doc_subcontracting_receipt_item" ("purchase_order");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_receipt_item', 'Subcontracting Receipt Item', 'child_table', 'doc_subcontracting_receipt_item', 73)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Subcontracting Receipt Supplied Item (Maklon Penerimaan Supplied Barang)
CREATE TABLE IF NOT EXISTS "doc_subcontracting_receipt_supplied_item" (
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
    "available_qty_for_consumption" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "current_stock" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "serial_and_batch_bundle" VARCHAR(140),
    "use_serial_batch_fields" BOOLEAN NOT NULL DEFAULT FALSE,
    "subcontracting_order" VARCHAR(140),
    "serial_no" TEXT,
    "batch_no" VARCHAR(140),
    "expense_account" VARCHAR(140),
    "cost_center" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_parent_lookup" ON "doc_subcontracting_receipt_supplied_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_main_item_code" ON "doc_subcontracting_receipt_supplied_item" ("main_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_rm_item_code" ON "doc_subcontracting_receipt_supplied_item" ("rm_item_code");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_stock_uom" ON "doc_subcontracting_receipt_supplied_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_serial_and_ba_ed9ab33c" ON "doc_subcontracting_receipt_supplied_item" ("serial_and_batch_bundle");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_subcontracting_order" ON "doc_subcontracting_receipt_supplied_item" ("subcontracting_order");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_batch_no" ON "doc_subcontracting_receipt_supplied_item" ("batch_no");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_expense_account" ON "doc_subcontracting_receipt_supplied_item" ("expense_account");
CREATE INDEX IF NOT EXISTS "idx_subcontracting_receipt_supplied_item_cost_center" ON "doc_subcontracting_receipt_supplied_item" ("cost_center");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('subcontracting_receipt_supplied_item', 'Subcontracting Receipt Supplied Item', 'child_table', 'doc_subcontracting_receipt_supplied_item', 33)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_subcontracting_bom", "doc_subcontracting_inward_order", "doc_subcontracting_inward_order_item", "doc_subcontracting_inward_order_received_item", "doc_subcontracting_inward_order_secondary_item", "doc_subcontracting_inward_order_service_item", "doc_subcontracting_order", "doc_subcontracting_order_item", "doc_subcontracting_order_service_item", "doc_subcontracting_order_supplied_item", "doc_subcontracting_receipt", "doc_subcontracting_receipt_item", "doc_subcontracting_receipt_supplied_item" TO "countimo_app";
    END IF;
END $$;
