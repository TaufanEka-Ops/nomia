-- Countimo Clean-Room Migration 0021: Module EDI (2 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Code List (Kode Daftar)
CREATE TABLE IF NOT EXISTS "doc_code_list" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "canonical_uri" VARCHAR(255),
    "url" VARCHAR(255),
    "default_common_code" VARCHAR(140),
    "version" VARCHAR(255),
    "publisher" VARCHAR(255),
    "publisher_id" VARCHAR(255),
    "description" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_code_list_default_common_code" ON "doc_code_list" ("default_common_code");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('code_list', 'Code List', 'document', 'doc_code_list', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Common Code (Umum Kode)
CREATE TABLE IF NOT EXISTS "doc_common_code" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "code_list" VARCHAR(140),
    "canonical_uri" VARCHAR(255),
    "title" VARCHAR(255),
    "common_code" VARCHAR(255),
    "description" TEXT,
    "additional_data" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_common_code_code_list" ON "doc_common_code" ("code_list");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('common_code', 'Common Code', 'document', 'doc_common_code', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_code_list", "doc_common_code" TO "countimo_app";
    END IF;
END $$;
