-- Countimo Clean-Room Migration 0039: Module Utilities (2 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Portal User (Portal Pengguna)
CREATE TABLE IF NOT EXISTS "doc_portal_user" (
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
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_portal_user_parent_lookup" ON "doc_portal_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_portal_user_user" ON "doc_portal_user" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('portal_user', 'Portal User', 'child_table', 'doc_portal_user', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Rename Tool (rename_tool) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('rename_tool', 'Rename Tool', 'single', NULL, 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Video (Video)
CREATE TABLE IF NOT EXISTS "doc_video" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "provider" VARCHAR(140) CHECK ("provider" IS NULL OR "provider" = '' OR "provider" IN ('YouTube', 'Vimeo')),
    "url" VARCHAR(255),
    "youtube_video_id" VARCHAR(255),
    "publish_date" DATE,
    "duration" BIGINT NOT NULL DEFAULT 0,
    "like_count" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "view_count" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "dislike_count" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "comment_count" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "description" TEXT,
    "image" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_video_title" ON "doc_video" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('video', 'Video', 'document', 'doc_video', 16)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Video Settings (video_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('video_settings', 'Video Settings', 'single', NULL, 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_portal_user", "doc_video" TO "countimo_app";
    END IF;
END $$;
