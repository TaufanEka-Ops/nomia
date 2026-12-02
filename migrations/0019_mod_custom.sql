-- Countimo Clean-Room Migration 0019: Module Custom (6 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Client Script (Skrip Antarmuka)
CREATE TABLE IF NOT EXISTS "doc_client_script" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "dt" VARCHAR(140),
    "view" VARCHAR(140) CHECK ("view" IS NULL OR "view" = '' OR "view" IN ('List', 'Form')),
    "module" VARCHAR(140),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "script" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_client_script_dt" ON "doc_client_script" ("dt");
CREATE INDEX IF NOT EXISTS "idx_client_script_module" ON "doc_client_script" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('client_script', 'Client Script', 'document', 'doc_client_script', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Custom Field (Field Kustom)
CREATE TABLE IF NOT EXISTS "doc_custom_field" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "dt" VARCHAR(140),
    "module" VARCHAR(140),
    "label" VARCHAR(255),
    "placeholder" VARCHAR(255),
    "fieldname" VARCHAR(255),
    "insert_after" VARCHAR(140),
    "length" BIGINT NOT NULL DEFAULT 0,
    "link_filters" JSONB,
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Autocomplete', 'Attach', 'Attach Image', 'Attachment Gallery', 'Barcode', 'Button', 'Check', 'Code', 'Color', 'Column Break', 'Currency', 'Data', 'Date', 'Datetime', 'Duration', 'Dynamic Link', 'Float', 'Fold', 'Geolocation', 'Heading', 'HTML', 'HTML Editor', 'Icon', 'Image', 'Int', 'JSON', 'Link', 'Long Text', 'Markdown Editor', 'Password', 'Percent', 'Phone', 'Read Only', 'Rating', 'Section Break', 'Select', 'Signature', 'Small Text', 'Tab Break', 'Table', 'Table MultiSelect', 'Text', 'Text Editor', 'Time', 'Vue Component')),
    "button_color" VARCHAR(140) CHECK ("button_color" IS NULL OR "button_color" = '' OR "button_color" IN ('Default', 'Primary', 'Info', 'Success', 'Warning', 'Danger')),
    "precision" VARCHAR(140) CHECK ("precision" IS NULL OR "precision" = '' OR "precision" IN ('0', '1', '2', '3', '4', '5', '6', '7', '8', '9')),
    "hide_seconds" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_days" BOOLEAN NOT NULL DEFAULT FALSE,
    "options" TEXT,
    "sort_options" BOOLEAN NOT NULL DEFAULT FALSE,
    "fetch_from" TEXT,
    "fetch_if_empty" BOOLEAN NOT NULL DEFAULT FALSE,
    "collapsible" BOOLEAN NOT NULL DEFAULT FALSE,
    "collapsible_depends_on" TEXT,
    "default" TEXT,
    "depends_on" TEXT,
    "mandatory_depends_on" TEXT,
    "read_only_depends_on" TEXT,
    "non_negative" BOOLEAN NOT NULL DEFAULT FALSE,
    "reqd" BOOLEAN NOT NULL DEFAULT FALSE,
    "unique" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_virtual" BOOLEAN NOT NULL DEFAULT FALSE,
    "read_only" BOOLEAN NOT NULL DEFAULT FALSE,
    "mask" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_user_permissions" BOOLEAN NOT NULL DEFAULT FALSE,
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_hide" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_hide_if_no_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_width" VARCHAR(255),
    "alignment" VARCHAR(140) CHECK ("alignment" IS NULL OR "alignment" = '' OR "alignment" IN ('Left', 'Center', 'Right')),
    "no_copy" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_only_once" BOOLEAN NOT NULL DEFAULT FALSE,
    "remember_last_selected_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_on_submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_list_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_standard_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_global_search" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_preview" BOOLEAN NOT NULL DEFAULT FALSE,
    "bold" BOOLEAN NOT NULL DEFAULT FALSE,
    "report_hide" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_import_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "search_index" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_in_quick_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_bulk_edit" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_xss_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "translatable" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_border" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_dashboard" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "permlevel" BIGINT NOT NULL DEFAULT 0,
    "width" VARCHAR(255),
    "columns" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_custom_field_dt" ON "doc_custom_field" ("dt");
CREATE INDEX IF NOT EXISTS "idx_custom_field_module" ON "doc_custom_field" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('custom_field', 'Custom Field', 'document', 'doc_custom_field', 63)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Customize Form (customize_form) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customize_form', 'Customize Form', 'single', NULL, 65)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Customize Form Field (Customize Formulir Kolom)
CREATE TABLE IF NOT EXISTS "doc_customize_form_field" (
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
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "label" VARCHAR(255),
    "fieldtype" VARCHAR(140) CHECK ("fieldtype" IS NULL OR "fieldtype" = '' OR "fieldtype" IN ('Autocomplete', 'Attach', 'Attach Image', 'Attachment Gallery', 'Barcode', 'Button', 'Check', 'Code', 'Color', 'Column Break', 'Currency', 'Data', 'Date', 'Datetime', 'Duration', 'Dynamic Link', 'Float', 'Fold', 'Geolocation', 'Heading', 'HTML', 'HTML Editor', 'Icon', 'Image', 'Int', 'JSON', 'Link', 'Long Text', 'Markdown Editor', 'Password', 'Percent', 'Phone', 'Rating', 'Read Only', 'Section Break', 'Select', 'Signature', 'Small Text', 'Tab Break', 'Table', 'Table MultiSelect', 'Text', 'Text Editor', 'Time', 'Vue Component')),
    "fieldname" VARCHAR(255),
    "non_negative" BOOLEAN NOT NULL DEFAULT FALSE,
    "reqd" BOOLEAN NOT NULL DEFAULT FALSE,
    "unique" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_virtual" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_list_view" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_standard_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_global_search" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_preview" BOOLEAN NOT NULL DEFAULT FALSE,
    "bold" BOOLEAN NOT NULL DEFAULT FALSE,
    "no_copy" BOOLEAN NOT NULL DEFAULT FALSE,
    "set_only_once" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_in_quick_entry" BOOLEAN NOT NULL DEFAULT FALSE,
    "translatable" BOOLEAN NOT NULL DEFAULT FALSE,
    "mask" BOOLEAN NOT NULL DEFAULT FALSE,
    "link_filters" JSONB,
    "default" TEXT,
    "precision" VARCHAR(140) CHECK ("precision" IS NULL OR "precision" = '' OR "precision" IN ('0', '1', '2', '3', '4', '5', '6', '7', '8', '9')),
    "length" BIGINT NOT NULL DEFAULT 0,
    "options" TEXT,
    "sort_options" BOOLEAN NOT NULL DEFAULT FALSE,
    "fetch_from" TEXT,
    "fetch_if_empty" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_dashboard" BOOLEAN NOT NULL DEFAULT FALSE,
    "depends_on" TEXT,
    "permlevel" BIGINT NOT NULL DEFAULT 0,
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "read_only" BOOLEAN NOT NULL DEFAULT FALSE,
    "collapsible" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_bulk_edit" BOOLEAN NOT NULL DEFAULT FALSE,
    "collapsible_depends_on" TEXT,
    "ignore_user_permissions" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_on_submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "report_hide" BOOLEAN NOT NULL DEFAULT FALSE,
    "in_import_template" BOOLEAN NOT NULL DEFAULT FALSE,
    "remember_last_selected_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_border" BOOLEAN NOT NULL DEFAULT FALSE,
    "ignore_xss_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "mandatory_depends_on" TEXT,
    "read_only_depends_on" TEXT,
    "button_color" VARCHAR(140) CHECK ("button_color" IS NULL OR "button_color" = '' OR "button_color" IN ('Default', 'Primary', 'Info', 'Success', 'Warning', 'Danger')),
    "in_filter" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_seconds" BOOLEAN NOT NULL DEFAULT FALSE,
    "hide_days" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "placeholder" VARCHAR(255),
    "print_hide" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_hide_if_no_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_width" VARCHAR(255),
    "alignment" VARCHAR(140) CHECK ("alignment" IS NULL OR "alignment" = '' OR "alignment" IN ('Left', 'Center', 'Right')),
    "columns" BIGINT NOT NULL DEFAULT 0,
    "width" VARCHAR(255),
    "is_custom_field" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_customize_form_field_parent_lookup" ON "doc_customize_form_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('customize_form_field', 'Customize Form Field', 'child_table', 'doc_customize_form_field', 64)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType Layout (Tata Letak DocType)
CREATE TABLE IF NOT EXISTS "doc_doctype_layout" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "route" VARCHAR(255),
    "client_script" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_doctype_layout_document_type" ON "doc_doctype_layout" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_layout', 'DocType Layout', 'document', 'doc_doctype_layout', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: DocType Layout Field (DocType Tata Letak Kolom)
CREATE TABLE IF NOT EXISTS "doc_doctype_layout_field" (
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
    "fieldname" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_doctype_layout_field_parent_lookup" ON "doc_doctype_layout_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('doctype_layout_field', 'DocType Layout Field', 'child_table', 'doc_doctype_layout_field', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Property Setter (Pengaturan Properti Field)
CREATE TABLE IF NOT EXISTS "doc_property_setter" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "doctype_or_field" VARCHAR(140) CHECK ("doctype_or_field" IS NULL OR "doctype_or_field" = '' OR "doctype_or_field" IN ('DocField', 'DocType', 'DocType Link', 'DocType Action', 'DocType State')),
    "doc_type" VARCHAR(140),
    "field_name" VARCHAR(255),
    "row_name" VARCHAR(255),
    "module" VARCHAR(140),
    "property" VARCHAR(255),
    "property_type" VARCHAR(255),
    "value" TEXT,
    "default_value" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_property_setter_doc_type" ON "doc_property_setter" ("doc_type");
CREATE INDEX IF NOT EXISTS "idx_property_setter_module" ON "doc_property_setter" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('property_setter', 'Property Setter', 'document', 'doc_property_setter', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_client_script", "doc_custom_field", "doc_customize_form_field", "doc_doctype_layout", "doc_doctype_layout_field", "doc_property_setter" TO "countimo_app";
    END IF;
END $$;
