-- Countimo Clean-Room Migration 0023: Module ERPNext Indonesia Localisation (14 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: CoreTax Additional Info Ref (CoreTax Tambahan Informasi Ref)
CREATE TABLE IF NOT EXISTS "doc_coretax_additional_info_ref" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code" VARCHAR(255),
    "group" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_coretax_additional_info_ref_code" ON "doc_coretax_additional_info_ref" ("code") WHERE "code" IS NOT NULL AND "code" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_additional_info_ref', 'CoreTax Additional Info Ref', 'document', 'doc_coretax_additional_info_ref', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: CoreTax Barang Jasa Ref (CoreTax Barang Jasa Ref)
CREATE TABLE IF NOT EXISTS "doc_coretax_barang_jasa_ref" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code" VARCHAR(255),
    "group" VARCHAR(255),
    "description" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_barang_jasa_ref', 'CoreTax Barang Jasa Ref', 'document', 'doc_coretax_barang_jasa_ref', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: CoreTax Facility Stamp Ref (CoreTax Facility Stamp Ref)
CREATE TABLE IF NOT EXISTS "doc_coretax_facility_stamp_ref" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code" VARCHAR(255),
    "group" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_coretax_facility_stamp_ref_code" ON "doc_coretax_facility_stamp_ref" ("code") WHERE "code" IS NOT NULL AND "code" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_facility_stamp_ref', 'CoreTax Facility Stamp Ref', 'document', 'doc_coretax_facility_stamp_ref', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: CoreTax Importer (CoreTax Pengimpor)
CREATE TABLE IF NOT EXISTS "doc_coretax_importer" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "import_file" TEXT,
    "importer_status" VARCHAR(140) CHECK ("importer_status" IS NULL OR "importer_status" = '' OR "importer_status" IN ('Draft', 'Failed', 'In Process', 'Succeed')),
    "html" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_importer', 'CoreTax Importer', 'document', 'doc_coretax_importer', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: CoreTax Transaction Code Ref (CoreTax Transaksi Kode Ref)
CREATE TABLE IF NOT EXISTS "doc_coretax_transaction_code_ref" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code" VARCHAR(255),
    "group" VARCHAR(255),
    "description" TEXT,
    "pajakio" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_coretax_transaction_code_ref_code" ON "doc_coretax_transaction_code_ref" ("code") WHERE "code" IS NOT NULL AND "code" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_transaction_code_ref', 'CoreTax Transaction Code Ref', 'document', 'doc_coretax_transaction_code_ref', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: CoreTax Unit Ref (CoreTax Satuan Ref)
CREATE TABLE IF NOT EXISTS "doc_coretax_unit_ref" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code" VARCHAR(255),
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_coretax_unit_ref_code" ON "doc_coretax_unit_ref" ("code") WHERE "code" IS NOT NULL AND "code" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_unit_ref', 'CoreTax Unit Ref', 'document', 'doc_coretax_unit_ref', 2)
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
ALTER TABLE "doc_coretax_xml_exporter" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_coretax_xml_exporter" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_coretax_xml_exporter";
CREATE POLICY "company_isolation" ON "doc_coretax_xml_exporter"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('coretax_xml_exporter', 'Coretax XML Exporter', 'submittable', 'doc_coretax_xml_exporter', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Indonesia Localisation Settings (indonesia_localisation_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('indonesia_localisation_settings', 'Indonesia Localisation Settings', 'single', NULL, 38)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: List of Sales Invoice (Daftar dari Penjualan Faktur)
CREATE TABLE IF NOT EXISTS "doc_list_of_sales_invoice" (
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
    "sales_invoice_id" VARCHAR(140),
    "is_invoice_cancelled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_list_of_sales_invoice_parent_lookup" ON "doc_list_of_sales_invoice" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_list_of_sales_invoice_sales_invoice_id" ON "doc_list_of_sales_invoice" ("sales_invoice_id");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('list_of_sales_invoice', 'List of Sales Invoice', 'child_table', 'doc_list_of_sales_invoice', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Invoice Exporter (Pajak Faktur Pengekspor)
CREATE TABLE IF NOT EXISTS "doc_tax_invoice_exporter" (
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
    "customer_type" VARCHAR(140) CHECK ("customer_type" IS NULL OR "customer_type" = '' OR "customer_type" IN ('All', 'PKP', 'Non PKP')),
    "assign_tax_invoice_number_to_multiple_invoices" BOOLEAN NOT NULL DEFAULT FALSE,
    "start_sales_invoice_posting_date" DATE,
    "end_sales_invoice_posting_date" DATE,
    "linking_tin_to_si_status" VARCHAR(255),
    "branch" VARCHAR(140),
    "is_loading_filling_si" BOOLEAN NOT NULL DEFAULT FALSE,
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_amended_from" ON "doc_tax_invoice_exporter" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_company" ON "doc_tax_invoice_exporter" ("company");
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_branch" ON "doc_tax_invoice_exporter" ("branch");
ALTER TABLE "doc_tax_invoice_exporter" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_tax_invoice_exporter" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_tax_invoice_exporter";
CREATE POLICY "company_isolation" ON "doc_tax_invoice_exporter"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_invoice_exporter', 'Tax Invoice Exporter', 'submittable', 'doc_tax_invoice_exporter', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Invoice Exporter Item (Pajak Faktur Pengekspor Barang)
CREATE TABLE IF NOT EXISTS "doc_tax_invoice_exporter_item" (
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
    "delivery_note" VARCHAR(255),
    "tax_invoice_number" VARCHAR(140),
    "total_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "is_invoice_cancelled" BOOLEAN NOT NULL DEFAULT FALSE,
    "sales_invoice_date" DATE,
    "customer" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "branch" VARCHAR(140),
    "is_tin_unlinked_from_invoice" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_item_parent_lookup" ON "doc_tax_invoice_exporter_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_item_tax_invoice_number" ON "doc_tax_invoice_exporter_item" ("tax_invoice_number");
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_item_customer" ON "doc_tax_invoice_exporter_item" ("customer");
CREATE INDEX IF NOT EXISTS "idx_tax_invoice_exporter_item_branch" ON "doc_tax_invoice_exporter_item" ("branch");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_invoice_exporter_item', 'Tax Invoice Exporter Item', 'child_table', 'doc_tax_invoice_exporter_item', 11)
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
ALTER TABLE "doc_tax_invoice_number" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_tax_invoice_number" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_tax_invoice_number";
CREATE POLICY "company_isolation" ON "doc_tax_invoice_number"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_invoice_number', 'Tax Invoice Number', 'document', 'doc_tax_invoice_number', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Tax Invoice Number Importer (tax_invoice_number_importer) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_invoice_number_importer', 'Tax Invoice Number Importer', 'single', NULL, 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tax Prefix Code (Pajak Prefix Kode)
CREATE TABLE IF NOT EXISTS "doc_tax_prefix_code" (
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
    "tax_prefix_code" VARCHAR(255),
    "sales_taxes_and_charges_template" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_tax_prefix_code_parent_lookup" ON "doc_tax_prefix_code" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_tax_prefix_code_sales_taxes_and_charges_template" ON "doc_tax_prefix_code" ("sales_taxes_and_charges_template");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tax_prefix_code', 'Tax Prefix Code', 'child_table', 'doc_tax_prefix_code', 3)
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

-- DocType: VOM barangjasa item (VOM barangjasa Barang)
CREATE TABLE IF NOT EXISTS "doc_vom_barangjasa_item" (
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
    "kode" VARCHAR(255),
    "nama" TEXT,
    "jumlah" VARCHAR(255),
    "harga" VARCHAR(255),
    "diskon" VARCHAR(255),
    "dpp" VARCHAR(255),
    "ppn" VARCHAR(255),
    "tarifppnbm" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_vom_barangjasa_item_parent_lookup" ON "doc_vom_barangjasa_item" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('vom_barangjasa_item', 'VOM barangjasa item', 'child_table', 'doc_vom_barangjasa_item', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_coretax_additional_info_ref", "doc_coretax_barang_jasa_ref", "doc_coretax_facility_stamp_ref", "doc_coretax_importer", "doc_coretax_transaction_code_ref", "doc_coretax_unit_ref", "doc_coretax_xml_exporter", "doc_list_of_sales_invoice", "doc_tax_invoice_exporter", "doc_tax_invoice_exporter_item", "doc_tax_invoice_number", "doc_tax_prefix_code", "doc_vat_output_metadata", "doc_vom_barangjasa_item" TO "countimo_app";
    END IF;
END $$;
