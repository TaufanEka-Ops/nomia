-- Countimo Clean-Room Migration 0025: Module Flow (18 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Flow Agent (Alur Agent)
CREATE TABLE IF NOT EXISTS "doc_flow_agent" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "description" TEXT,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "app" VARCHAR(255),
    "model" VARCHAR(140),
    "max_iterations" BIGINT NOT NULL DEFAULT 0,
    "token_budget" BIGINT NOT NULL DEFAULT 0,
    "instructions" TEXT,
    "public" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_agent_title" ON "doc_flow_agent" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_flow_agent_model" ON "doc_flow_agent" ("model");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_agent', 'Flow Agent', 'document', 'doc_flow_agent', 22)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Agent Knowledge Base (Alur Agent Pengetahuan Dasar)
CREATE TABLE IF NOT EXISTS "doc_flow_agent_knowledge_base" (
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
    "knowledge_base" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_flow_agent_knowledge_base_parent_lookup" ON "doc_flow_agent_knowledge_base" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_flow_agent_knowledge_base_knowledge_base" ON "doc_flow_agent_knowledge_base" ("knowledge_base");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_agent_knowledge_base', 'Flow Agent Knowledge Base', 'child_table', 'doc_flow_agent_knowledge_base', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Agent Memory (Alur Agent Memori)
CREATE TABLE IF NOT EXISTS "doc_flow_agent_memory" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "agent" VARCHAR(140),
    "scope" VARCHAR(140) CHECK ("scope" IS NULL OR "scope" = '' OR "scope" IN ('Agent', 'User')),
    "user" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Archived')),
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('Agent', 'Feedback', 'Manual')),
    "source_run" VARCHAR(140),
    "content" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_flow_agent_memory_agent" ON "doc_flow_agent_memory" ("agent");
CREATE INDEX IF NOT EXISTS "idx_flow_agent_memory_user" ON "doc_flow_agent_memory" ("user");
CREATE INDEX IF NOT EXISTS "idx_flow_agent_memory_source_run" ON "doc_flow_agent_memory" ("source_run");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_agent_memory', 'Flow Agent Memory', 'document', 'doc_flow_agent_memory', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Agent Skill (Alur Agent Keterampilan)
CREATE TABLE IF NOT EXISTS "doc_flow_agent_skill" (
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
    "skill" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_flow_agent_skill_parent_lookup" ON "doc_flow_agent_skill" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_flow_agent_skill_skill" ON "doc_flow_agent_skill" ("skill");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_agent_skill', 'Flow Agent Skill', 'child_table', 'doc_flow_agent_skill', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Agent Sub Agent (Alur Agent Sub Agent)
CREATE TABLE IF NOT EXISTS "doc_flow_agent_sub_agent" (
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
    "agent" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_flow_agent_sub_agent_parent_lookup" ON "doc_flow_agent_sub_agent" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_flow_agent_sub_agent_agent" ON "doc_flow_agent_sub_agent" ("agent");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_agent_sub_agent', 'Flow Agent Sub Agent', 'child_table', 'doc_flow_agent_sub_agent', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Agent Tool (Alur Agent Alat)
CREATE TABLE IF NOT EXISTS "doc_flow_agent_tool" (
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
    "tool" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_flow_agent_tool_parent_lookup" ON "doc_flow_agent_tool" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_flow_agent_tool_tool" ON "doc_flow_agent_tool" ("tool");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_agent_tool', 'Flow Agent Tool', 'child_table', 'doc_flow_agent_tool', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Knowledge Base (Alur Pengetahuan Dasar)
CREATE TABLE IF NOT EXISTS "doc_flow_knowledge_base" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_knowledge_base_title" ON "doc_flow_knowledge_base" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_knowledge_base', 'Flow Knowledge Base', 'document', 'doc_flow_knowledge_base', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Knowledge Chunk (Alur Pengetahuan Chunk)
CREATE TABLE IF NOT EXISTS "doc_flow_knowledge_chunk" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "knowledge_base" VARCHAR(140),
    "source" VARCHAR(140),
    "chunk_index" BIGINT NOT NULL DEFAULT 0,
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "content" TEXT,
    "content_hash" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_flow_knowledge_chunk_knowledge_base" ON "doc_flow_knowledge_chunk" ("knowledge_base");
CREATE INDEX IF NOT EXISTS "idx_flow_knowledge_chunk_source" ON "doc_flow_knowledge_chunk" ("source");
CREATE INDEX IF NOT EXISTS "idx_flow_knowledge_chunk_reference_doctype" ON "doc_flow_knowledge_chunk" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_flow_knowledge_chunk_reference_doctype_reference_name" ON "doc_flow_knowledge_chunk" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_knowledge_chunk', 'Flow Knowledge Chunk', 'document', 'doc_flow_knowledge_chunk', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Flow Knowledge Settings (flow_knowledge_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_knowledge_settings', 'Flow Knowledge Settings', 'single', NULL, 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Knowledge Source (Alur Pengetahuan Sumber)
CREATE TABLE IF NOT EXISTS "doc_flow_knowledge_source" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "knowledge_base" VARCHAR(140),
    "source_type" VARCHAR(140) CHECK ("source_type" IS NULL OR "source_type" = '' OR "source_type" IN ('Text', 'File', 'URL', 'DocType')),
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "content" TEXT,
    "file" TEXT,
    "url" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "filters" JSONB,
    "content_fields" TEXT,
    "auto_sync" BOOLEAN NOT NULL DEFAULT FALSE,
    "chunk_size" BIGINT NOT NULL DEFAULT 0,
    "chunk_overlap" BIGINT NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Pending', 'Processing', 'Completed', 'Failed')),
    "chunk_count" BIGINT NOT NULL DEFAULT 0,
    "last_synced_at" TIMESTAMPTZ,
    "error_log" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_flow_knowledge_source_knowledge_base" ON "doc_flow_knowledge_source" ("knowledge_base");
CREATE INDEX IF NOT EXISTS "idx_flow_knowledge_source_reference_doctype" ON "doc_flow_knowledge_source" ("reference_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_knowledge_source', 'Flow Knowledge Source', 'document', 'doc_flow_knowledge_source', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Model (Alur Model)
CREATE TABLE IF NOT EXISTS "doc_flow_model" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "embedding" BOOLEAN NOT NULL DEFAULT FALSE,
    "provider" VARCHAR(140),
    "model_id" VARCHAR(255),
    "context_window" BIGINT NOT NULL DEFAULT 0,
    "api_key" BYTEA,
    "base_url" VARCHAR(255),
    "extra_params" JSONB
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_model_title" ON "doc_flow_model" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_flow_model_provider" ON "doc_flow_model" ("provider");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_model', 'Flow Model', 'document', 'doc_flow_model', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Provider (Alur Penyedia)
CREATE TABLE IF NOT EXISTS "doc_flow_provider" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "provider" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "api_key" BYTEA,
    "base_url" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_provider_provider" ON "doc_flow_provider" ("provider") WHERE "provider" IS NOT NULL AND "provider" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_provider', 'Flow Provider', 'document', 'doc_flow_provider', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Run (Log Eksekusi Alat AI (Flow Run))
CREATE TABLE IF NOT EXISTS "doc_flow_run" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "session" VARCHAR(140),
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('Manual', 'Trigger')),
    "trigger" VARCHAR(140),
    "reference_doctype" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Running', 'Paused', 'Completed', 'Denied', 'Failed')),
    "iterations" BIGINT NOT NULL DEFAULT 0,
    "daemon_run_id" VARCHAR(255),
    "on_complete" VARCHAR(255),
    "input" TEXT,
    "output" TEXT,
    "tool_calls" JSONB,
    "questions" JSONB,
    "approval_seq" BIGINT NOT NULL DEFAULT 0,
    "usage" JSONB,
    "error" TEXT,
    "feedback_rating" VARCHAR(140) CHECK ("feedback_rating" IS NULL OR "feedback_rating" = '' OR "feedback_rating" IN ('Up', 'Down')),
    "feedback_comment" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_flow_run_session" ON "doc_flow_run" ("session");
CREATE INDEX IF NOT EXISTS "idx_flow_run_trigger" ON "doc_flow_run" ("trigger");
CREATE INDEX IF NOT EXISTS "idx_flow_run_reference_doctype" ON "doc_flow_run" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_flow_run_reference_doctype_reference_name" ON "doc_flow_run" ("reference_doctype", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_run', 'Flow Run', 'document', 'doc_flow_run', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Session (Sesi Percakapan AI)
CREATE TABLE IF NOT EXISTS "doc_flow_session" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "agent" VARCHAR(140),
    "model" VARCHAR(140),
    "source" VARCHAR(140) CHECK ("source" IS NULL OR "source" = '' OR "source" IN ('Manual', 'Trigger')),
    "personal_trigger" BOOLEAN NOT NULL DEFAULT FALSE,
    "approval_mode" VARCHAR(140) CHECK ("approval_mode" IS NULL OR "approval_mode" = '' OR "approval_mode" IN ('Ask', 'Auto', 'Auto-approve')),
    "general_access" VARCHAR(140) CHECK ("general_access" IS NULL OR "general_access" = '' OR "general_access" IN ('Restricted', 'Everyone')),
    "last_synced_seq" BIGINT NOT NULL DEFAULT 0,
    "guest_token" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_flow_session_agent" ON "doc_flow_session" ("agent");
CREATE INDEX IF NOT EXISTS "idx_flow_session_model" ON "doc_flow_session" ("model");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_session', 'Flow Session', 'document', 'doc_flow_session', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Session Attachment (Alur Sesi Lampiran)
CREATE TABLE IF NOT EXISTS "doc_flow_session_attachment" (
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
    "file" VARCHAR(140),
    "file_name" VARCHAR(255),
    "file_size" BIGINT NOT NULL DEFAULT 0,
    "run" VARCHAR(140),
    "mode" VARCHAR(140) CHECK ("mode" IS NULL OR "mode" = '' OR "mode" IN ('Inline', 'Retrieval', 'Image')),
    "extracted_text" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_flow_session_attachment_parent_lookup" ON "doc_flow_session_attachment" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_flow_session_attachment_file" ON "doc_flow_session_attachment" ("file");
CREATE INDEX IF NOT EXISTS "idx_flow_session_attachment_run" ON "doc_flow_session_attachment" ("run");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_session_attachment', 'Flow Session Attachment', 'child_table', 'doc_flow_session_attachment', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Session Message (Alur Sesi Pesan)
CREATE TABLE IF NOT EXISTS "doc_flow_session_message" (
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
    "role" VARCHAR(255),
    "content" TEXT,
    "tool_call_id" TEXT,
    "tool_calls" JSONB,
    "run" VARCHAR(140),
    "seq" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_flow_session_message_parent_lookup" ON "doc_flow_session_message" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_flow_session_message_run" ON "doc_flow_session_message" ("run");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_session_message', 'Flow Session Message', 'child_table', 'doc_flow_session_message', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Flow Settings (flow_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_settings', 'Flow Settings', 'single', NULL, 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Skill (Alur Keterampilan)
CREATE TABLE IF NOT EXISTS "doc_flow_skill" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_global" BOOLEAN NOT NULL DEFAULT FALSE,
    "user_invocable" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "app" VARCHAR(255),
    "description" TEXT,
    "instructions" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_skill_title" ON "doc_flow_skill" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_skill', 'Flow Skill', 'document', 'doc_flow_skill', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Tool (Katalog Alat AI (Flow Tool))
CREATE TABLE IF NOT EXISTS "doc_flow_tool" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "slug" VARCHAR(255),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Script', 'Imported', 'Server')),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "requires_confirmation" BOOLEAN NOT NULL DEFAULT FALSE,
    "background" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "summary" TEXT,
    "import_path" VARCHAR(255),
    "code" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_tool_slug" ON "doc_flow_tool" ("slug") WHERE "slug" IS NOT NULL AND "slug" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_tool', 'Flow Tool', 'document', 'doc_flow_tool', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Flow Trigger (Alur Pemicu)
CREATE TABLE IF NOT EXISTS "doc_flow_trigger" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_system_generated" BOOLEAN NOT NULL DEFAULT FALSE,
    "app" VARCHAR(255),
    "agent" VARCHAR(140),
    "event" VARCHAR(140) CHECK ("event" IS NULL OR "event" = '' OR "event" IN ('DocType Event', 'Scheduled')),
    "run_as" VARCHAR(140),
    "target_doctype" VARCHAR(140),
    "doc_event" VARCHAR(140) CHECK ("doc_event" IS NULL OR "doc_event" = '' OR "doc_event" IN ('after_insert', 'on_update', 'on_submit', 'on_cancel', 'on_trash')),
    "cron_expression" VARCHAR(255),
    "last_fired_at" TIMESTAMPTZ,
    "condition" TEXT,
    "prompt_template" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_flow_trigger_title" ON "doc_flow_trigger" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_flow_trigger_agent" ON "doc_flow_trigger" ("agent");
CREATE INDEX IF NOT EXISTS "idx_flow_trigger_run_as" ON "doc_flow_trigger" ("run_as");
CREATE INDEX IF NOT EXISTS "idx_flow_trigger_target_doctype" ON "doc_flow_trigger" ("target_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('flow_trigger', 'Flow Trigger', 'document', 'doc_flow_trigger', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_flow_agent", "doc_flow_agent_knowledge_base", "doc_flow_agent_memory", "doc_flow_agent_skill", "doc_flow_agent_sub_agent", "doc_flow_agent_tool", "doc_flow_knowledge_base", "doc_flow_knowledge_chunk", "doc_flow_knowledge_source", "doc_flow_model", "doc_flow_provider", "doc_flow_run", "doc_flow_session", "doc_flow_session_attachment", "doc_flow_session_message", "doc_flow_skill", "doc_flow_tool", "doc_flow_trigger" TO "countimo_app";
    END IF;
END $$;
