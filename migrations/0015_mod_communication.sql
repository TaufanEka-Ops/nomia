-- Countimo Clean-Room Migration 0015: Module Communication (2 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Communication Medium (Komunikasi Medium)
CREATE TABLE IF NOT EXISTS "doc_communication_medium" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "communication_channel" VARCHAR(140),
    "communication_medium_type" VARCHAR(140) CHECK ("communication_medium_type" IS NULL OR "communication_medium_type" = '' OR "communication_medium_type" IN ('Voice', 'Email', 'Chat')),
    "catch_all" VARCHAR(140),
    "provider" VARCHAR(140),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_communication_medium_catch_all" ON "doc_communication_medium" ("catch_all");
CREATE INDEX IF NOT EXISTS "idx_communication_medium_provider" ON "doc_communication_medium" ("provider");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('communication_medium', 'Communication Medium', 'document', 'doc_communication_medium', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Communication Medium Timeslot (Komunikasi Medium Timeslot)
CREATE TABLE IF NOT EXISTS "doc_communication_medium_timeslot" (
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
    "day_of_week" VARCHAR(140) CHECK ("day_of_week" IS NULL OR "day_of_week" = '' OR "day_of_week" IN ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')),
    "from_time" TIME,
    "to_time" TIME,
    "employee_group" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_communication_medium_timeslot_parent_lookup" ON "doc_communication_medium_timeslot" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_communication_medium_timeslot_employee_group" ON "doc_communication_medium_timeslot" ("employee_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('communication_medium_timeslot', 'Communication Medium Timeslot', 'child_table', 'doc_communication_medium_timeslot', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_communication_medium", "doc_communication_medium_timeslot" TO "countimo_app";
    END IF;
END $$;
