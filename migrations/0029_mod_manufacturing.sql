-- Countimo Clean-Room Migration 0029: Module Manufacturing (48 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Blanket Order (Kontrak Induk Pesanan)
CREATE TABLE IF NOT EXISTS "doc_blanket_order" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "naming_series" VARCHAR(140),
    "blanket_order_type" VARCHAR(140) CHECK ("blanket_order_type" IS NULL OR "blanket_order_type" = '' OR "blanket_order_type" IN ('Selling', 'Purchasing')),
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "supplier" VARCHAR(140),
    "supplier_name" VARCHAR(255),
    "order_no" VARCHAR(255),
    "order_date" DATE,
    "from_date" DATE,
    "to_date" DATE,
    "company" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "selling_price_list" VARCHAR(140),
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "tc_name" VARCHAR(140),
    "terms" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_blanket_order_amended_from" ON "doc_blanket_order" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_customer" ON "doc_blanket_order" ("customer");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_supplier" ON "doc_blanket_order" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_company" ON "doc_blanket_order" ("company");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_currency" ON "doc_blanket_order" ("currency");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_selling_price_list" ON "doc_blanket_order" ("selling_price_list");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_buying_price_list" ON "doc_blanket_order" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_price_list_currency" ON "doc_blanket_order" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_tc_name" ON "doc_blanket_order" ("tc_name");
ALTER TABLE "doc_blanket_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_blanket_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_blanket_order";
CREATE POLICY "company_isolation" ON "doc_blanket_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('blanket_order', 'Blanket Order', 'submittable', 'doc_blanket_order', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Blanket Order Item (Kontrak Induk Pesanan Barang)
CREATE TABLE IF NOT EXISTS "doc_blanket_order_item" (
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
    "party_item_code" VARCHAR(255),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_price_list_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "terms_and_conditions" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_blanket_order_item_parent_lookup" ON "doc_blanket_order_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_blanket_order_item_item_code" ON "doc_blanket_order_item" ("item_code");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('blanket_order_item', 'Blanket Order Item', 'child_table', 'doc_blanket_order_item', 12)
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
ALTER TABLE "doc_bom" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bom" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bom";
CREATE POLICY "company_isolation" ON "doc_bom"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom', 'BOM', 'submittable', 'doc_bom', 96)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Creator (BOM Creator)
CREATE TABLE IF NOT EXISTS "doc_bom_creator" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "design_name" VARCHAR(255),
    "item_code" VARCHAR(140),
    "company" VARCHAR(140),
    "design_file" TEXT,
    "track_semi_finished_goods" BOOLEAN NOT NULL DEFAULT FALSE,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rm_cost_as_per" VARCHAR(140) CHECK ("rm_cost_as_per" IS NULL OR "rm_cost_as_per" = '' OR "rm_cost_as_per" IN ('Valuation Rate', 'Last Purchase Rate', 'Price List')),
    "buying_price_list" VARCHAR(140),
    "price_list_currency" VARCHAR(140),
    "plc_conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "set_rate_based_on_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "default_warehouse" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "raw_material_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "item_group" VARCHAR(140),
    "project" VARCHAR(140),
    "routing" VARCHAR(140),
    "part_number" VARCHAR(255),
    "is_phantom" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_name" VARCHAR(255),
    "uom" VARCHAR(140),
    "remarks" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Draft', 'Submitted', 'In Progress', 'Completed', 'Failed', 'Superseded', 'Cancelled')),
    "previous_revision" VARCHAR(140),
    "error_log" TEXT,
    "revision" BIGINT NOT NULL DEFAULT 0,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_bom_creator_amended_from" ON "doc_bom_creator" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_code" ON "doc_bom_creator" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_company" ON "doc_bom_creator" ("company");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_buying_price_list" ON "doc_bom_creator" ("buying_price_list");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_price_list_currency" ON "doc_bom_creator" ("price_list_currency");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_default_warehouse" ON "doc_bom_creator" ("default_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_currency" ON "doc_bom_creator" ("currency");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_group" ON "doc_bom_creator" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_project" ON "doc_bom_creator" ("project");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_routing" ON "doc_bom_creator" ("routing");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_uom" ON "doc_bom_creator" ("uom");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_previous_revision" ON "doc_bom_creator" ("previous_revision");
ALTER TABLE "doc_bom_creator" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_bom_creator" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_bom_creator";
CREATE POLICY "company_isolation" ON "doc_bom_creator"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_creator', 'BOM Creator', 'submittable', 'doc_bom_creator', 44)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Creator Item (BOM Creator Barang)
CREATE TABLE IF NOT EXISTS "doc_bom_creator_item" (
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
    "part_number" VARCHAR(255),
    "part_name" VARCHAR(255),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "design_quantity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "node_id" BIGINT NOT NULL DEFAULT 0,
    "parent_node_id" BIGINT NOT NULL DEFAULT 0,
    "is_expandable" BOOLEAN NOT NULL DEFAULT FALSE,
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('CAD File', 'Manual')),
    "change_type" VARCHAR(140) CHECK ("change_type" IS NULL OR "change_type" = '' OR "change_type" IN ('Added', 'Quantity Changed')),
    "exclude_from_bom" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "item_group" VARCHAR(140),
    "is_phantom_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "sourced_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom_created" BOOLEAN NOT NULL DEFAULT FALSE,
    "uom" VARCHAR(140),
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "do_not_explode" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom_no" VARCHAR(140),
    "operation" VARCHAR(140),
    "instruction" TEXT,
    "model_file" TEXT,
    "placements" JSONB
);
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_parent_lookup" ON "doc_bom_creator_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_item_code" ON "doc_bom_creator_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_item_group" ON "doc_bom_creator_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_uom" ON "doc_bom_creator_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_stock_uom" ON "doc_bom_creator_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_bom_no" ON "doc_bom_creator_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_item_operation" ON "doc_bom_creator_item" ("operation");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_creator_item', 'BOM Creator Item', 'child_table', 'doc_bom_creator_item', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Creator Material (BOM Creator Material)
CREATE TABLE IF NOT EXISTS "doc_bom_creator_material" (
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
    "bom_node_id" BIGINT NOT NULL DEFAULT 0,
    "operation_id" BIGINT NOT NULL DEFAULT 0,
    "from_operation_id" BIGINT NOT NULL DEFAULT 0,
    "part_node_id" BIGINT NOT NULL DEFAULT 0,
    "item_code" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_bom_creator_material_parent_lookup" ON "doc_bom_creator_material" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_material_item_code" ON "doc_bom_creator_material" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_material_uom" ON "doc_bom_creator_material" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_creator_material', 'BOM Creator Material', 'child_table', 'doc_bom_creator_material', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Creator Operation (BOM Creator Operasi)
CREATE TABLE IF NOT EXISTS "doc_bom_creator_operation" (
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
    "operation_id" BIGINT NOT NULL DEFAULT 0,
    "bom_node_id" BIGINT NOT NULL DEFAULT 0,
    "operation" VARCHAR(140),
    "workstation_type" VARCHAR(140),
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "output_node_id" BIGINT NOT NULL DEFAULT 0,
    "output_item" VARCHAR(140),
    "output_quantity" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_bom_creator_operation_parent_lookup" ON "doc_bom_creator_operation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_operation_operation" ON "doc_bom_creator_operation" ("operation");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_operation_workstation_type" ON "doc_bom_creator_operation" ("workstation_type");
CREATE INDEX IF NOT EXISTS "idx_bom_creator_operation_output_item" ON "doc_bom_creator_operation" ("output_item");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_creator_operation', 'BOM Creator Operation', 'child_table', 'doc_bom_creator_operation', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Explosion Item (BOM Explosion Barang)
CREATE TABLE IF NOT EXISTS "doc_bom_explosion_item" (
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
    "source_warehouse" VARCHAR(140),
    "operation" VARCHAR(140),
    "description" TEXT,
    "image" TEXT,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty_consumed_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "include_item_in_manufacturing" BOOLEAN NOT NULL DEFAULT FALSE,
    "sourced_by_supplier" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_sub_assembly_item" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_bom_explosion_item_parent_lookup" ON "doc_bom_explosion_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_explosion_item_item_code" ON "doc_bom_explosion_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bom_explosion_item_source_warehouse" ON "doc_bom_explosion_item" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_explosion_item_operation" ON "doc_bom_explosion_item" ("operation");
CREATE INDEX IF NOT EXISTS "idx_bom_explosion_item_stock_uom" ON "doc_bom_explosion_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_explosion_item', 'BOM Explosion Item', 'child_table', 'doc_bom_explosion_item', 20)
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

-- DocType: BOM Operation (BOM Operasi)
CREATE TABLE IF NOT EXISTS "doc_bom_operation" (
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
    "operation" VARCHAR(140),
    "sequence_id" BIGINT NOT NULL DEFAULT 0,
    "finished_good" VARCHAR(140),
    "finished_good_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bom_no" VARCHAR(140),
    "workstation_type" VARCHAR(140),
    "workstation" VARCHAR(140),
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "fixed_time" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_final_finished_good" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_cost_based_on_bom_qty" BOOLEAN NOT NULL DEFAULT FALSE,
    "quality_inspection_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "skip_material_transfer" BOOLEAN NOT NULL DEFAULT FALSE,
    "backflush_from_wip_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "source_warehouse" VARCHAR(140),
    "wip_warehouse" VARCHAR(140),
    "fg_warehouse" VARCHAR(140),
    "hour_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_hour_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "batch_size" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "cost_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_cost_per_unit" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "image" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_bom_operation_parent_lookup" ON "doc_bom_operation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_operation" ON "doc_bom_operation" ("operation");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_finished_good" ON "doc_bom_operation" ("finished_good");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_bom_no" ON "doc_bom_operation" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_workstation_type" ON "doc_bom_operation" ("workstation_type");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_workstation" ON "doc_bom_operation" ("workstation");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_source_warehouse" ON "doc_bom_operation" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_wip_warehouse" ON "doc_bom_operation" ("wip_warehouse");
CREATE INDEX IF NOT EXISTS "idx_bom_operation_fg_warehouse" ON "doc_bom_operation" ("fg_warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_operation', 'BOM Operation', 'child_table', 'doc_bom_operation', 35)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Secondary Item (BOM Secondary Barang)
CREATE TABLE IF NOT EXISTS "doc_bom_secondary_item" (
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
    "secondary_item_type" VARCHAR(140) CHECK ("secondary_item_type" IS NULL OR "secondary_item_type" = '' OR "secondary_item_type" IN ('Co-Product', 'By-Product', 'Scrap', 'Additional Finished Good')),
    "uom" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "image" TEXT,
    "description" TEXT,
    "valuation_type" VARCHAR(140) CHECK ("valuation_type" IS NULL OR "valuation_type" = '' OR "valuation_type" IN ('Valuation Rate', '% of Component Cost', 'Manual')),
    "cost_allocation_per" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "process_loss_per" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_bom_secondary_item_parent_lookup" ON "doc_bom_secondary_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_secondary_item_item_code" ON "doc_bom_secondary_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_bom_secondary_item_uom" ON "doc_bom_secondary_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_bom_secondary_item_stock_uom" ON "doc_bom_secondary_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_secondary_item', 'BOM Secondary Item', 'child_table', 'doc_bom_secondary_item', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Update Batch (BOM Pembaruan Batch)
CREATE TABLE IF NOT EXISTS "doc_bom_update_batch" (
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
    "level" BIGINT NOT NULL DEFAULT 0,
    "batch_no" BIGINT NOT NULL DEFAULT 0,
    "boms_updated" TEXT,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Completed'))
);
CREATE INDEX IF NOT EXISTS "idx_bom_update_batch_parent_lookup" ON "doc_bom_update_batch" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_update_batch', 'BOM Update Batch', 'child_table', 'doc_bom_update_batch', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Update Log (BOM Pembaruan Log)
CREATE TABLE IF NOT EXISTS "doc_bom_update_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "update_type" VARCHAR(140) CHECK ("update_type" IS NULL OR "update_type" = '' OR "update_type" IN ('Replace BOM', 'Update Cost')),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'In Progress', 'Completed', 'Failed', 'Cancelled')),
    "current_bom" VARCHAR(140),
    "new_bom" VARCHAR(140),
    "error_log" VARCHAR(140),
    "current_level" BIGINT NOT NULL DEFAULT 0,
    "processed_boms" TEXT,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_bom_update_log_amended_from" ON "doc_bom_update_log" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_bom_update_log_current_bom" ON "doc_bom_update_log" ("current_bom");
CREATE INDEX IF NOT EXISTS "idx_bom_update_log_new_bom" ON "doc_bom_update_log" ("new_bom");
CREATE INDEX IF NOT EXISTS "idx_bom_update_log_error_log" ON "doc_bom_update_log" ("error_log");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_update_log', 'BOM Update Log', 'submittable', 'doc_bom_update_log', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] BOM Update Tool (bom_update_tool) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_update_tool', 'BOM Update Tool', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Website Item (BOM Website Barang)
CREATE TABLE IF NOT EXISTS "doc_bom_website_item" (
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
    "website_image" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_bom_website_item_parent_lookup" ON "doc_bom_website_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_website_item_item_code" ON "doc_bom_website_item" ("item_code");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_website_item', 'BOM Website Item', 'child_table', 'doc_bom_website_item', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: BOM Website Operation (BOM Website Operasi)
CREATE TABLE IF NOT EXISTS "doc_bom_website_operation" (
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
    "operation" VARCHAR(140),
    "workstation" VARCHAR(140),
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "website_image" TEXT,
    "thumbnail" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_bom_website_operation_parent_lookup" ON "doc_bom_website_operation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_bom_website_operation_operation" ON "doc_bom_website_operation" ("operation");
CREATE INDEX IF NOT EXISTS "idx_bom_website_operation_workstation" ON "doc_bom_website_operation" ("workstation");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bom_website_operation', 'BOM Website Operation', 'child_table', 'doc_bom_website_operation', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Downtime Entry (Waktu Henti Entri)
CREATE TABLE IF NOT EXISTS "doc_downtime_entry" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "workstation" VARCHAR(140),
    "operator" VARCHAR(140),
    "from_time" TIMESTAMPTZ,
    "to_time" TIMESTAMPTZ,
    "downtime" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stop_reason" VARCHAR(140) CHECK ("stop_reason" IS NULL OR "stop_reason" = '' OR "stop_reason" IN ('Excessive machine set up time', 'Unplanned machine maintenance', 'On-machine press checks', 'Machine operator errors', 'Machine malfunction', 'Electricity down', 'Other')),
    "remarks" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_downtime_entry_workstation" ON "doc_downtime_entry" ("workstation");
CREATE INDEX IF NOT EXISTS "idx_downtime_entry_operator" ON "doc_downtime_entry" ("operator");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('downtime_entry', 'Downtime Entry', 'document', 'doc_downtime_entry', 11)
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
ALTER TABLE "doc_job_card" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_job_card" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_job_card";
CREATE POLICY "company_isolation" ON "doc_job_card"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card', 'Job Card', 'submittable', 'doc_job_card', 90)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Job Card Item (Pekerjaan Kartu Barang)
CREATE TABLE IF NOT EXISTS "doc_job_card_item" (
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
    "source_warehouse" VARCHAR(140),
    "uom" VARCHAR(140),
    "item_group" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "item_name" VARCHAR(255),
    "description" TEXT,
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_job_card_item_parent_lookup" ON "doc_job_card_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_job_card_item_item_code" ON "doc_job_card_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_job_card_item_source_warehouse" ON "doc_job_card_item" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_job_card_item_uom" ON "doc_job_card_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_job_card_item_item_group" ON "doc_job_card_item" ("item_group");
CREATE INDEX IF NOT EXISTS "idx_job_card_item_stock_uom" ON "doc_job_card_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card_item', 'Job Card Item', 'child_table', 'doc_job_card_item', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Job Card Operation (Pekerjaan Kartu Operasi)
CREATE TABLE IF NOT EXISTS "doc_job_card_operation" (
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
    "sub_operation" VARCHAR(140),
    "completed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "completed_time" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Complete', 'Pause', 'Pending', 'Work In Progress'))
);
CREATE INDEX IF NOT EXISTS "idx_job_card_operation_parent_lookup" ON "doc_job_card_operation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_job_card_operation_sub_operation" ON "doc_job_card_operation" ("sub_operation");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card_operation', 'Job Card Operation', 'child_table', 'doc_job_card_operation', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Job Card Scheduled Time (Pekerjaan Kartu Scheduled Waktu)
CREATE TABLE IF NOT EXISTS "doc_job_card_scheduled_time" (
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
    "from_time" TIMESTAMPTZ,
    "to_time" TIMESTAMPTZ,
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_job_card_scheduled_time_parent_lookup" ON "doc_job_card_scheduled_time" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card_scheduled_time', 'Job Card Scheduled Time', 'child_table', 'doc_job_card_scheduled_time', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Job Card Secondary Item (Pekerjaan Kartu Secondary Barang)
CREATE TABLE IF NOT EXISTS "doc_job_card_secondary_item" (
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
    "description" TEXT,
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "bom_secondary_item" VARCHAR(255),
    "stock_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_job_card_secondary_item_parent_lookup" ON "doc_job_card_secondary_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_job_card_secondary_item_item_code" ON "doc_job_card_secondary_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_job_card_secondary_item_stock_uom" ON "doc_job_card_secondary_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card_secondary_item', 'Job Card Secondary Item', 'child_table', 'doc_job_card_secondary_item', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Job Card Time Log (Pekerjaan Kartu Waktu Log)
CREATE TABLE IF NOT EXISTS "doc_job_card_time_log" (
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
    "from_time" TIMESTAMPTZ,
    "to_time" TIMESTAMPTZ,
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "completed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "operation" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_job_card_time_log_parent_lookup" ON "doc_job_card_time_log" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_job_card_time_log_employee" ON "doc_job_card_time_log" ("employee");
CREATE INDEX IF NOT EXISTS "idx_job_card_time_log_operation" ON "doc_job_card_time_log" ("operation");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('job_card_time_log', 'Job Card Time Log', 'child_table', 'doc_job_card_time_log', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Manufacturing Settings (manufacturing_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('manufacturing_settings', 'Manufacturing Settings', 'single', NULL, 34)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Master Production Schedule (Induk Produksi Jadwal)
CREATE TABLE IF NOT EXISTS "doc_master_production_schedule" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "company" VARCHAR(140),
    "posting_date" DATE,
    "from_date" DATE,
    "to_date" DATE,
    "parent_warehouse" VARCHAR(140),
    "sales_forecast" VARCHAR(140),
    "amended_from" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_company" ON "doc_master_production_schedule" ("company");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_parent_warehouse" ON "doc_master_production_schedule" ("parent_warehouse");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_sales_forecast" ON "doc_master_production_schedule" ("sales_forecast");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_amended_from" ON "doc_master_production_schedule" ("amended_from");
ALTER TABLE "doc_master_production_schedule" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_master_production_schedule" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_master_production_schedule";
CREATE POLICY "company_isolation" ON "doc_master_production_schedule"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('master_production_schedule', 'Master Production Schedule', 'document', 'doc_master_production_schedule', 27)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Master Production Schedule Item (Induk Produksi Jadwal Barang)
CREATE TABLE IF NOT EXISTS "doc_master_production_schedule_item" (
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
    "delivery_date" DATE,
    "cumulative_lead_time" BIGINT NOT NULL DEFAULT 0,
    "order_release_date" DATE,
    "planned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140),
    "item_name" VARCHAR(255),
    "bom_no" VARCHAR(140),
    "uom" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_item_parent_lookup" ON "doc_master_production_schedule_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_item_item_code" ON "doc_master_production_schedule_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_item_warehouse" ON "doc_master_production_schedule_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_item_bom_no" ON "doc_master_production_schedule_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_master_production_schedule_item_uom" ON "doc_master_production_schedule_item" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('master_production_schedule_item', 'Master Production Schedule Item', 'child_table', 'doc_master_production_schedule_item', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Material Request Plan Item (Material Permintaan Rencana Barang)
CREATE TABLE IF NOT EXISTS "doc_material_request_plan_item" (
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
    "from_warehouse" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "material_request_type" VARCHAR(140) CHECK ("material_request_type" IS NULL OR "material_request_type" = '' OR "material_request_type" IN ('Purchase', 'Material Transfer', 'Material Issue', 'Manufacture', 'Subcontracting', 'Customer Provided')),
    "item_name" VARCHAR(255),
    "uom" VARCHAR(140),
    "conversion_factor" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "from_bom" VARCHAR(140),
    "main_item_code" VARCHAR(140),
    "required_bom_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "quantity" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "schedule_date" DATE,
    "description" TEXT,
    "min_order_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_order" VARCHAR(140),
    "sub_assembly_item_reference" VARCHAR(255),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "requested_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "reserved_qty_for_production" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "safety_stock" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_parent_lookup" ON "doc_material_request_plan_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_item_code" ON "doc_material_request_plan_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_from_warehouse" ON "doc_material_request_plan_item" ("from_warehouse");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_warehouse" ON "doc_material_request_plan_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_uom" ON "doc_material_request_plan_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_from_bom" ON "doc_material_request_plan_item" ("from_bom");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_main_item_code" ON "doc_material_request_plan_item" ("main_item_code");
CREATE INDEX IF NOT EXISTS "idx_material_request_plan_item_sales_order" ON "doc_material_request_plan_item" ("sales_order");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('material_request_plan_item', 'Material Request Plan Item', 'child_table', 'doc_material_request_plan_item', 32)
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

-- DocType: Plant Floor (Plant Floor)
CREATE TABLE IF NOT EXISTS "doc_plant_floor" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "floor_name" VARCHAR(255),
    "company" VARCHAR(140),
    "warehouse" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_plant_floor_floor_name" ON "doc_plant_floor" ("floor_name") WHERE "floor_name" IS NOT NULL AND "floor_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_plant_floor_company" ON "doc_plant_floor" ("company");
CREATE INDEX IF NOT EXISTS "idx_plant_floor_warehouse" ON "doc_plant_floor" ("warehouse");
ALTER TABLE "doc_plant_floor" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_plant_floor" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_plant_floor";
CREATE POLICY "company_isolation" ON "doc_plant_floor"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('plant_floor', 'Plant Floor', 'document', 'doc_plant_floor', 9)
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
ALTER TABLE "doc_production_plan" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_production_plan" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_production_plan";
CREATE POLICY "company_isolation" ON "doc_production_plan"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan', 'Production Plan', 'submittable', 'doc_production_plan', 60)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan Item (Produksi Rencana Barang)
CREATE TABLE IF NOT EXISTS "doc_production_plan_item" (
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
    "include_exploded_items" BOOLEAN NOT NULL DEFAULT FALSE,
    "item_code" VARCHAR(140),
    "bom_no" VARCHAR(140),
    "planned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "warehouse" VARCHAR(140),
    "planned_start_date" TIMESTAMPTZ,
    "pending_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "material_request" VARCHAR(140),
    "material_request_item" VARCHAR(255),
    "product_bundle_item" VARCHAR(140),
    "item_reference" VARCHAR(255),
    "temporary_name" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_parent_lookup" ON "doc_production_plan_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_item_code" ON "doc_production_plan_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_bom_no" ON "doc_production_plan_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_stock_uom" ON "doc_production_plan_item" ("stock_uom");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_warehouse" ON "doc_production_plan_item" ("warehouse");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_sales_order" ON "doc_production_plan_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_material_request" ON "doc_production_plan_item" ("material_request");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_product_bundle_item" ON "doc_production_plan_item" ("product_bundle_item");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan_item', 'Production Plan Item', 'child_table', 'doc_production_plan_item', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan Item Reference (Produksi Rencana Barang Referensi)
CREATE TABLE IF NOT EXISTS "doc_production_plan_item_reference" (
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
    "item_reference" VARCHAR(255),
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_reference_parent_lookup" ON "doc_production_plan_item_reference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_production_plan_item_reference_sales_order" ON "doc_production_plan_item_reference" ("sales_order");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan_item_reference', 'Production Plan Item Reference', 'child_table', 'doc_production_plan_item_reference', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan Material Request (Produksi Rencana Material Permintaan)
CREATE TABLE IF NOT EXISTS "doc_production_plan_material_request" (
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
    "material_request" VARCHAR(140),
    "material_request_date" DATE
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_material_request_parent_lookup" ON "doc_production_plan_material_request" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_production_plan_material_request_material_request" ON "doc_production_plan_material_request" ("material_request");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan_material_request', 'Production Plan Material Request', 'child_table', 'doc_production_plan_material_request', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan Material Request Warehouse (Produksi Rencana Material Permintaan Gudang)
CREATE TABLE IF NOT EXISTS "doc_production_plan_material_request_warehouse" (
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
    "warehouse" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_material_request_warehouse_parent_lookup" ON "doc_production_plan_material_request_warehouse" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_production_plan_material_request_warehouse_warehouse" ON "doc_production_plan_material_request_warehouse" ("warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan_material_request_warehouse', 'Production Plan Material Request Warehouse', 'child_table', 'doc_production_plan_material_request_warehouse', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan Sales Order (Produksi Rencana Penjualan Pesanan)
CREATE TABLE IF NOT EXISTS "doc_production_plan_sales_order" (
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
    "sales_order" VARCHAR(140),
    "sales_order_date" DATE,
    "customer" VARCHAR(140),
    "grand_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "status" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_sales_order_parent_lookup" ON "doc_production_plan_sales_order" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sales_order_sales_order" ON "doc_production_plan_sales_order" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sales_order_customer" ON "doc_production_plan_sales_order" ("customer");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan_sales_order', 'Production Plan Sales Order', 'child_table', 'doc_production_plan_sales_order', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Production Plan Sub Assembly Item (Produksi Rencana Sub Assembly Barang)
CREATE TABLE IF NOT EXISTS "doc_production_plan_sub_assembly_item" (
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
    "production_item" VARCHAR(140),
    "item_name" VARCHAR(255),
    "fg_warehouse" VARCHAR(140),
    "parent_item_code" VARCHAR(140),
    "bom_no" VARCHAR(140),
    "bom_level" BIGINT NOT NULL DEFAULT 0,
    "type_of_manufacturing" VARCHAR(140) CHECK ("type_of_manufacturing" IS NULL OR "type_of_manufacturing" = '' OR "type_of_manufacturing" IN ('In House', 'Subcontract', 'Material Request')),
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_percentage" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "projected_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "supplier" VARCHAR(140),
    "purchase_order" VARCHAR(140),
    "sales_order" VARCHAR(140),
    "sales_order_item" VARCHAR(255),
    "production_plan_item" VARCHAR(255),
    "wo_produced_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "ordered_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "received_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "indent" BIGINT NOT NULL DEFAULT 0,
    "schedule_date" TIMESTAMPTZ,
    "uom" VARCHAR(140),
    "stock_uom" VARCHAR(140),
    "actual_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_parent_lookup" ON "doc_production_plan_sub_assembly_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_production_item" ON "doc_production_plan_sub_assembly_item" ("production_item");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_fg_warehouse" ON "doc_production_plan_sub_assembly_item" ("fg_warehouse");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_parent_item_code" ON "doc_production_plan_sub_assembly_item" ("parent_item_code");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_bom_no" ON "doc_production_plan_sub_assembly_item" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_supplier" ON "doc_production_plan_sub_assembly_item" ("supplier");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_purchase_order" ON "doc_production_plan_sub_assembly_item" ("purchase_order");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_sales_order" ON "doc_production_plan_sub_assembly_item" ("sales_order");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_uom" ON "doc_production_plan_sub_assembly_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_production_plan_sub_assembly_item_stock_uom" ON "doc_production_plan_sub_assembly_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('production_plan_sub_assembly_item', 'Production Plan Sub Assembly Item', 'child_table', 'doc_production_plan_sub_assembly_item', 35)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Routing (Alur Proses (Routing))
CREATE TABLE IF NOT EXISTS "doc_routing" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "routing_name" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_routing_routing_name" ON "doc_routing" ("routing_name") WHERE "routing_name" IS NOT NULL AND "routing_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('routing', 'Routing', 'document', 'doc_routing', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Forecast (Penjualan Forecast)
CREATE TABLE IF NOT EXISTS "doc_sales_forecast" (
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
    "from_date" DATE,
    "frequency" VARCHAR(140) CHECK ("frequency" IS NULL OR "frequency" = '' OR "frequency" IN ('Weekly', 'Monthly')),
    "demand_number" BIGINT NOT NULL DEFAULT 0,
    "parent_warehouse" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Planned', 'MPS Generated', 'Cancelled')),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_amended_from" ON "doc_sales_forecast" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_company" ON "doc_sales_forecast" ("company");
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_parent_warehouse" ON "doc_sales_forecast" ("parent_warehouse");
ALTER TABLE "doc_sales_forecast" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_sales_forecast" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_sales_forecast";
CREATE POLICY "company_isolation" ON "doc_sales_forecast"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_forecast', 'Sales Forecast', 'submittable', 'doc_sales_forecast', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Forecast Item (Penjualan Forecast Barang)
CREATE TABLE IF NOT EXISTS "doc_sales_forecast_item" (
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
    "uom" VARCHAR(140),
    "delivery_date" DATE,
    "demand_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "warehouse" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_item_parent_lookup" ON "doc_sales_forecast_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_item_item_code" ON "doc_sales_forecast_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_item_uom" ON "doc_sales_forecast_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_sales_forecast_item_warehouse" ON "doc_sales_forecast_item" ("warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_forecast_item', 'Sales Forecast Item', 'child_table', 'doc_sales_forecast_item', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sub Operation (Sub Operasi)
CREATE TABLE IF NOT EXISTS "doc_sub_operation" (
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
    "operation" VARCHAR(140),
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_sub_operation_parent_lookup" ON "doc_sub_operation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sub_operation_operation" ON "doc_sub_operation" ("operation");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sub_operation', 'Sub Operation', 'child_table', 'doc_sub_operation', 4)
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
ALTER TABLE "doc_work_order" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_work_order" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_work_order";
CREATE POLICY "company_isolation" ON "doc_work_order"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('work_order', 'Work Order', 'submittable', 'doc_work_order', 90)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Work Order Additional Item (Kerja Pesanan Tambahan Barang)
CREATE TABLE IF NOT EXISTS "doc_work_order_additional_item" (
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
    "type" VARCHAR(255),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "uom" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_work_order_additional_item_parent_lookup" ON "doc_work_order_additional_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_work_order_additional_item_item_code" ON "doc_work_order_additional_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_work_order_additional_item_uom" ON "doc_work_order_additional_item" ("uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('work_order_additional_item', 'Work Order Additional Item', 'child_table', 'doc_work_order_additional_item', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Work Order Item (Kerja Pesanan Barang)
CREATE TABLE IF NOT EXISTS "doc_work_order_item" (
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
    "operation" VARCHAR(140),
    "item_code" VARCHAR(140),
    "source_warehouse" VARCHAR(140),
    "operation_row_id" BIGINT NOT NULL DEFAULT 0,
    "item_name" VARCHAR(255),
    "description" TEXT,
    "allow_alternative_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_item_in_manufacturing" BOOLEAN NOT NULL DEFAULT FALSE,
    "required_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_uom" VARCHAR(140),
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "transferred_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "requested_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "picked_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "consumed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "returned_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "subcontracted_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "available_qty_at_source_warehouse" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "available_qty_at_wip_warehouse" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stock_reserved_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_additional_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_customer_provided_item" BOOLEAN NOT NULL DEFAULT FALSE,
    "voucher_detail_reference" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_work_order_item_parent_lookup" ON "doc_work_order_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_work_order_item_operation" ON "doc_work_order_item" ("operation");
CREATE INDEX IF NOT EXISTS "idx_work_order_item_item_code" ON "doc_work_order_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_work_order_item_source_warehouse" ON "doc_work_order_item" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_item_stock_uom" ON "doc_work_order_item" ("stock_uom");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('work_order_item', 'Work Order Item', 'child_table', 'doc_work_order_item', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Work Order Operation (Kerja Pesanan Operasi)
CREATE TABLE IF NOT EXISTS "doc_work_order_operation" (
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
    "operation" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Work in Progress', 'Completed')),
    "completed_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "process_loss_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "pending_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "bom" VARCHAR(140),
    "bom_operation" VARCHAR(255),
    "workstation_type" VARCHAR(140),
    "workstation" VARCHAR(140),
    "sequence_id" BIGINT NOT NULL DEFAULT 0,
    "quality_inspection_required" BOOLEAN NOT NULL DEFAULT FALSE,
    "bom_no" VARCHAR(140),
    "finished_good" VARCHAR(140),
    "output_qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_subcontracted" BOOLEAN NOT NULL DEFAULT FALSE,
    "skip_material_transfer" BOOLEAN NOT NULL DEFAULT FALSE,
    "backflush_from_wip_warehouse" BOOLEAN NOT NULL DEFAULT FALSE,
    "source_warehouse" VARCHAR(140),
    "wip_warehouse" VARCHAR(140),
    "fg_warehouse" VARCHAR(140),
    "description" TEXT,
    "planned_start_time" TIMESTAMPTZ,
    "hour_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "time_in_mins" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "planned_end_time" TIMESTAMPTZ,
    "batch_size" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "planned_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_start_time" TIMESTAMPTZ,
    "actual_operation_time" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "actual_end_time" TIMESTAMPTZ,
    "actual_operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_parent_lookup" ON "doc_work_order_operation" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_operation" ON "doc_work_order_operation" ("operation");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_bom" ON "doc_work_order_operation" ("bom");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_workstation_type" ON "doc_work_order_operation" ("workstation_type");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_workstation" ON "doc_work_order_operation" ("workstation");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_bom_no" ON "doc_work_order_operation" ("bom_no");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_finished_good" ON "doc_work_order_operation" ("finished_good");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_source_warehouse" ON "doc_work_order_operation" ("source_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_wip_warehouse" ON "doc_work_order_operation" ("wip_warehouse");
CREATE INDEX IF NOT EXISTS "idx_work_order_operation_fg_warehouse" ON "doc_work_order_operation" ("fg_warehouse");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('work_order_operation', 'Work Order Operation', 'child_table', 'doc_work_order_operation', 40)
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

-- DocType: Workstation Cost (Stasiun Kerja Biaya)
CREATE TABLE IF NOT EXISTS "doc_workstation_cost" (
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
    "operating_component" VARCHAR(140),
    "operating_cost" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_workstation_cost_parent_lookup" ON "doc_workstation_cost" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workstation_cost_operating_component" ON "doc_workstation_cost" ("operating_component");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workstation_cost', 'Workstation Cost', 'child_table', 'doc_workstation_cost', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workstation Operating Component (Stasiun Kerja Operating Component)
CREATE TABLE IF NOT EXISTS "doc_workstation_operating_component" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "component_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workstation_operating_component_component_name" ON "doc_workstation_operating_component" ("component_name") WHERE "component_name" IS NOT NULL AND "component_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workstation_operating_component', 'Workstation Operating Component', 'document', 'doc_workstation_operating_component', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workstation Operating Component Account (Stasiun Kerja Operating Component Akun)
CREATE TABLE IF NOT EXISTS "doc_workstation_operating_component_account" (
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
    "expense_account" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_workstation_operating_component_account_parent_lookup" ON "doc_workstation_operating_component_account" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workstation_operating_component_account_company" ON "doc_workstation_operating_component_account" ("company");
CREATE INDEX IF NOT EXISTS "idx_workstation_operating_component_account_expense_account" ON "doc_workstation_operating_component_account" ("expense_account");
ALTER TABLE "doc_workstation_operating_component_account" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_workstation_operating_component_account" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_workstation_operating_component_account";
CREATE POLICY "company_isolation" ON "doc_workstation_operating_component_account"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workstation_operating_component_account', 'Workstation Operating Component Account', 'child_table', 'doc_workstation_operating_component_account', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workstation Type (Stasiun Kerja Tipe)
CREATE TABLE IF NOT EXISTS "doc_workstation_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workstation_type" VARCHAR(255),
    "hour_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workstation_type_workstation_type" ON "doc_workstation_type" ("workstation_type") WHERE "workstation_type" IS NOT NULL AND "workstation_type" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workstation_type', 'Workstation Type', 'document', 'doc_workstation_type', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workstation Working Hour (Stasiun Kerja Working Jam)
CREATE TABLE IF NOT EXISTS "doc_workstation_working_hour" (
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
    "start_time" TIME,
    "hours" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "end_time" TIME,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_workstation_working_hour_parent_lookup" ON "doc_workstation_working_hour" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workstation_working_hour', 'Workstation Working Hour', 'child_table', 'doc_workstation_working_hour', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_blanket_order", "doc_blanket_order_item", "doc_bom", "doc_bom_creator", "doc_bom_creator_item", "doc_bom_creator_material", "doc_bom_creator_operation", "doc_bom_explosion_item", "doc_bom_item", "doc_bom_operation", "doc_bom_secondary_item", "doc_bom_update_batch", "doc_bom_update_log", "doc_bom_website_item", "doc_bom_website_operation", "doc_downtime_entry", "doc_job_card", "doc_job_card_item", "doc_job_card_operation", "doc_job_card_scheduled_time", "doc_job_card_secondary_item", "doc_job_card_time_log", "doc_master_production_schedule", "doc_master_production_schedule_item", "doc_material_request_plan_item", "doc_operation", "doc_plant_floor", "doc_production_plan", "doc_production_plan_item", "doc_production_plan_item_reference", "doc_production_plan_material_request", "doc_production_plan_material_request_warehouse", "doc_production_plan_sales_order", "doc_production_plan_sub_assembly_item", "doc_routing", "doc_sales_forecast", "doc_sales_forecast_item", "doc_sub_operation", "doc_work_order", "doc_work_order_additional_item", "doc_work_order_item", "doc_work_order_operation", "doc_workstation", "doc_workstation_cost", "doc_workstation_operating_component", "doc_workstation_operating_component_account", "doc_workstation_type", "doc_workstation_working_hour" TO "countimo_app";
    END IF;
END $$;
