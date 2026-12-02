-- Countimo Clean-Room Migration 0026: Module Geo (2 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Country (Negara)
CREATE TABLE IF NOT EXISTS "doc_country" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "country_name" VARCHAR(255),
    "code" VARCHAR(255),
    "date_format" VARCHAR(255),
    "time_format" VARCHAR(255),
    "time_zones" TEXT,
    "custom_coretax_countryref" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_country_country_name" ON "doc_country" ("country_name") WHERE "country_name" IS NOT NULL AND "country_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('country', 'Country', 'document', 'doc_country', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Currency (Mata Uang)
CREATE TABLE IF NOT EXISTS "doc_currency" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "currency_name" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "fraction" VARCHAR(255),
    "fraction_units" BIGINT NOT NULL DEFAULT 0,
    "smallest_currency_fraction_value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "symbol" VARCHAR(255),
    "symbol_on_right" BOOLEAN NOT NULL DEFAULT FALSE,
    "number_format" VARCHAR(140) CHECK ("number_format" IS NULL OR "number_format" = '' OR "number_format" IN ('#,###.##', '#.###,##', '# ###.##', '# ###,##', '#''###.##', '#, ###.##', '#,##,###.##', '#,###.###', '#.###', '#,###'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_currency_currency_name" ON "doc_currency" ("currency_name") WHERE "currency_name" IS NOT NULL AND "currency_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('currency', 'Currency', 'document', 'doc_currency', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_country", "doc_currency" TO "countimo_app";
    END IF;
END $$;
