-- Countimo Clean-Room Migration 0001: System Core Tables
-- Generated deterministically by countimo-codegen (do not edit by hand).

CREATE TABLE IF NOT EXISTS "sys_singles" (
    "doctype" VARCHAR(140) NOT NULL,
    "field" VARCHAR(140) NOT NULL,
    "value" TEXT,
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    PRIMARY KEY ("doctype", "field")
);

CREATE TABLE IF NOT EXISTS "sys_series" (
    "name" VARCHAR(140) PRIMARY KEY,
    "current" BIGINT NOT NULL DEFAULT 0,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "meta_custom_field" (
    "name" VARCHAR(140) PRIMARY KEY,
    "dt" VARCHAR(140) NOT NULL,
    "fieldname" VARCHAR(140) NOT NULL,
    "fieldtype" VARCHAR(64) NOT NULL,
    "label_id" VARCHAR(255) NOT NULL,
    "options" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "meta_property_setter" (
    "name" VARCHAR(140) PRIMARY KEY,
    "doc_type" VARCHAR(140) NOT NULL,
    "field_name" VARCHAR(140),
    "property" VARCHAR(140) NOT NULL,
    "value" TEXT,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "meta_doctype_manifest" (
    "slug" VARCHAR(55) PRIMARY KEY,
    "name" VARCHAR(140) NOT NULL UNIQUE,
    "kind" VARCHAR(32) NOT NULL,
    "table_name" VARCHAR(140),
    "field_count" INTEGER NOT NULL,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE
            "sys_singles",
            "sys_series",
            "meta_custom_field",
            "meta_property_setter",
            "meta_doctype_manifest"
        TO "countimo_app";
    END IF;
END $$;
