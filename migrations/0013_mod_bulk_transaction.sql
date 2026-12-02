-- Countimo Clean-Room Migration 0013: Module Bulk Transaction (1 physical, 0 single, 1 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- [virtual] Bulk Transaction Log (bulk_transaction_log) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bulk_transaction_log', 'Bulk Transaction Log', 'virtual', NULL, 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Bulk Transaction Log Detail (Massal Transaksi Log Rincian)
CREATE TABLE IF NOT EXISTS "doc_bulk_transaction_log_detail" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "from_doctype" VARCHAR(140),
    "transaction_name" VARCHAR(140),
    "date" DATE,
    "time" TIME,
    "transaction_status" VARCHAR(255),
    "error_description" TEXT,
    "to_doctype" VARCHAR(140),
    "retried" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_bulk_transaction_log_detail_from_doctype" ON "doc_bulk_transaction_log_detail" ("from_doctype");
CREATE INDEX IF NOT EXISTS "idx_bulk_transaction_log_detail_to_doctype" ON "doc_bulk_transaction_log_detail" ("to_doctype");
CREATE INDEX IF NOT EXISTS "idx_bulk_transaction_log_detail_from_doctype_transaction_name" ON "doc_bulk_transaction_log_detail" ("from_doctype", "transaction_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bulk_transaction_log_detail', 'Bulk Transaction Log Detail', 'document', 'doc_bulk_transaction_log_detail', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_bulk_transaction_log_detail" TO "countimo_app";
    END IF;
END $$;
