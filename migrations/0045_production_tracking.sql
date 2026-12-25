-- Countimo Migration 0045: Dynamic Production Tracking (Master Divisi/Tahap kustom, Template Alur,
-- Order Tracking, dan log maker-checker Kepala Divisi).
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).
-- Master tahapan & template sengaja KOSONG secara default; user membuat sendiri sesuai perusahaannya.

CREATE TABLE IF NOT EXISTS "sys_production_stage" (
    "id" TEXT PRIMARY KEY,
    "name" VARCHAR(140) NOT NULL UNIQUE,
    "sort_order" INTEGER NOT NULL DEFAULT 0,
    "sub_processes" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "head_user_id" VARCHAR(140),
    "head_role" VARCHAR(140),
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_production_template" (
    "id" TEXT PRIMARY KEY,
    "name" VARCHAR(140) NOT NULL UNIQUE,
    "steps_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "created_by" VARCHAR(140) NOT NULL,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_production_tracker" (
    "id" TEXT PRIMARY KEY,
    "queue_no" INTEGER NOT NULL DEFAULT 1,
    "order_no" VARCHAR(140),
    "spk_no" VARCHAR(140),
    "spk_issued" BOOLEAN NOT NULL DEFAULT FALSE,
    "customer_name" VARCHAR(255) NOT NULL,
    "product_name" VARCHAR(255) NOT NULL,
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 1,
    "uom" VARCHAR(64) NOT NULL DEFAULT 'Pcs',
    "due_date" DATE,
    "steps_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "current_stage_id" TEXT,
    "current_stage_name" VARCHAR(140),
    "current_subprocess" VARCHAR(140),
    "status" VARCHAR(32) NOT NULL DEFAULT 'disiapkan'
        CHECK ("status" IN ('disiapkan', 'berjalan', 'selesai', 'terkendala')),
    "status_note" TEXT NOT NULL DEFAULT '',
    "issue_alert" BOOLEAN NOT NULL DEFAULT FALSE,
    "pending_update_json" JSONB,
    "pending_stage_id" TEXT,
    "pending_by" VARCHAR(140),
    "pending_at" TIMESTAMPTZ,
    "created_by" VARCHAR(140) NOT NULL,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_production_tracker_log" (
    "id" TEXT PRIMARY KEY,
    "tracker_id" TEXT NOT NULL REFERENCES "sys_production_tracker" ("id") ON DELETE CASCADE,
    "action" VARCHAR(32) NOT NULL,
    "stage_name" VARCHAR(140),
    "subprocess" VARCHAR(140),
    "status" VARCHAR(32),
    "note" TEXT NOT NULL DEFAULT '',
    "actor_user_id" VARCHAR(140) NOT NULL,
    "confirmed_by" VARCHAR(140),
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_production_tracker_queue"
    ON "sys_production_tracker" ("queue_no" ASC, "created_at" DESC);

CREATE INDEX IF NOT EXISTS "idx_sys_production_tracker_log_tracker"
    ON "sys_production_tracker_log" ("tracker_id", "created_at" ASC);
