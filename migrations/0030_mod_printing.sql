-- Countimo Clean-Room Migration 0030: Module Printing (7 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Letter Head (Kop Surat)
CREATE TABLE IF NOT EXISTS "doc_letter_head" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "letter_head_name" VARCHAR(255),
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('Image', 'HTML')),
    "footer_source" VARCHAR(140) CHECK ("footer_source" IS NULL OR "footer_source" = '' OR "footer_source" IN ('Image', 'HTML')),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "image" TEXT,
    "image_height" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "image_width" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "align" VARCHAR(140) CHECK ("align" IS NULL OR "align" = '' OR "align" IN ('Left', 'Right', 'Center')),
    "content" TEXT,
    "custom_css" TEXT,
    "footer" TEXT,
    "footer_image" TEXT,
    "footer_image_height" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "footer_image_width" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "footer_align" VARCHAR(140) CHECK ("footer_align" IS NULL OR "footer_align" = '' OR "footer_align" IN ('Left', 'Right', 'Center')),
    "header_script" TEXT,
    "footer_script" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_letter_head_letter_head_name" ON "doc_letter_head" ("letter_head_name") WHERE "letter_head_name" IS NOT NULL AND "letter_head_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('letter_head', 'Letter Head', 'document', 'doc_letter_head', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Network Printer Settings (Network Printer Pengaturan)
CREATE TABLE IF NOT EXISTS "doc_network_printer_settings" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "server_ip" VARCHAR(255),
    "port" BIGINT NOT NULL DEFAULT 0,
    "printer_name" VARCHAR(140)
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('network_printer_settings', 'Network Printer Settings', 'document', 'doc_network_printer_settings', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Print Format (Format Cetak)
CREATE TABLE IF NOT EXISTS "doc_print_format" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "print_format_for" VARCHAR(140) CHECK ("print_format_for" IS NULL OR "print_format_for" = '' OR "print_format_for" IN ('DocType', 'Report')),
    "doc_type" VARCHAR(140),
    "report" VARCHAR(140),
    "module" VARCHAR(140),
    "default_print_language" VARCHAR(140),
    "preview_image" TEXT,
    "standard" VARCHAR(140) CHECK ("standard" IS NULL OR "standard" = '' OR "standard" IN ('No', 'Yes')),
    "custom_format" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "pdf_generator" VARCHAR(140) CHECK ("pdf_generator" IS NULL OR "pdf_generator" = '' OR "pdf_generator" IN ('wkhtmltopdf', 'chrome', 'PlutoPrint', 'Typst', 'WeasyPrint')),
    "paper_size" VARCHAR(140) CHECK ("paper_size" IS NULL OR "paper_size" = '' OR "paper_size" IN ('A4', 'A5', 'A3', 'Letter', 'Legal', 'Receipt 80 mm', 'Receipt 58 mm')),
    "print_format_type" VARCHAR(140) CHECK ("print_format_type" IS NULL OR "print_format_type" = '' OR "print_format_type" IN ('Jinja', 'JS')),
    "raw_printing" BOOLEAN NOT NULL DEFAULT FALSE,
    "html" TEXT,
    "raw_commands" TEXT,
    "margin_top" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_bottom" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_left" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "margin_right" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "align_labels_right" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_section_headings" BOOLEAN NOT NULL DEFAULT FALSE,
    "line_breaks" BOOLEAN NOT NULL DEFAULT FALSE,
    "absolute_value" BOOLEAN NOT NULL DEFAULT FALSE,
    "font_size" BIGINT NOT NULL DEFAULT 0,
    "font" VARCHAR(255),
    "label_color" VARCHAR(16),
    "value_color" VARCHAR(16),
    "page_number" VARCHAR(140) CHECK ("page_number" IS NULL OR "page_number" = '' OR "page_number" IN ('Hide', 'Top Left', 'Top Center', 'Top Right', 'Bottom Left', 'Bottom Center', 'Bottom Right')),
    "show_label_colon" BOOLEAN NOT NULL DEFAULT FALSE,
    "css" TEXT,
    "format_data" TEXT,
    "draft_data" TEXT,
    "classic_format_data" TEXT,
    "print_format_builder" BOOLEAN NOT NULL DEFAULT FALSE,
    "print_format_builder_beta" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_print_format_doc_type" ON "doc_print_format" ("doc_type");
CREATE INDEX IF NOT EXISTS "idx_print_format_report" ON "doc_print_format" ("report");
CREATE INDEX IF NOT EXISTS "idx_print_format_module" ON "doc_print_format" ("module");
CREATE INDEX IF NOT EXISTS "idx_print_format_default_print_language" ON "doc_print_format" ("default_print_language");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('print_format', 'Print Format', 'document', 'doc_print_format', 45)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Print Format Field Template (Cetak Format Kolom Templat)
CREATE TABLE IF NOT EXISTS "doc_print_format_field_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "field" VARCHAR(255),
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "template_file" VARCHAR(255),
    "template" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_print_format_field_template_document_type" ON "doc_print_format_field_template" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_print_format_field_template_module" ON "doc_print_format_field_template" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('print_format_field_template', 'Print Format Field Template', 'document', 'doc_print_format_field_template', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Print Format Snippet (Cetak Format Snippet)
CREATE TABLE IF NOT EXISTS "doc_print_format_snippet" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "snippet_type" VARCHAR(140) CHECK ("snippet_type" IS NULL OR "snippet_type" = '' OR "snippet_type" IN ('Section', 'Field')),
    "document_type" VARCHAR(140),
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "content" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_print_format_snippet_document_type" ON "doc_print_format_snippet" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_print_format_snippet_module" ON "doc_print_format_snippet" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('print_format_snippet', 'Print Format Snippet', 'document', 'doc_print_format_snippet', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Print Heading (Cetak Heading)
CREATE TABLE IF NOT EXISTS "doc_print_heading" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "print_heading" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_print_heading_print_heading" ON "doc_print_heading" ("print_heading") WHERE "print_heading" IS NOT NULL AND "print_heading" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('print_heading', 'Print Heading', 'document', 'doc_print_heading', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Print Settings (print_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('print_settings', 'Print Settings', 'single', NULL, 31)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Print Style (Cetak Style)
CREATE TABLE IF NOT EXISTS "doc_print_style" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "print_style_name" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "css" TEXT,
    "preview" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_print_style_print_style_name" ON "doc_print_style" ("print_style_name") WHERE "print_style_name" IS NOT NULL AND "print_style_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('print_style', 'Print Style', 'document', 'doc_print_style', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_letter_head", "doc_network_printer_settings", "doc_print_format", "doc_print_format_field_template", "doc_print_format_snippet", "doc_print_heading", "doc_print_style" TO "countimo_app";
    END IF;
END $$;
