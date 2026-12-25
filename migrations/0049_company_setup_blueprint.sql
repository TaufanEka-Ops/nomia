-- Nomia Migration 0049: Company Setup Studio Blueprint & Snapshot Rollback
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).
-- Single source of truth for company profile, enabled modules/dashboard tabs, custom document
-- numbering, form field configuration, workflow rules, and production stages, synced to every
-- client PC through GET /api/v1/boot.

CREATE TABLE IF NOT EXISTS "sys_company_blueprint" (
    "company" TEXT PRIMARY KEY,
    "preset_id" TEXT NOT NULL DEFAULT 'dagang_distribusi',
    "company_profile_json" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "enabled_areas_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "enabled_dashboard_tabs_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "numbering_rules_json" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "form_config_json" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "workflow_rules_json" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "version" BIGINT NOT NULL DEFAULT 1,
    "setup_completed" BOOLEAN NOT NULL DEFAULT FALSE,
    "updated_by" TEXT NOT NULL DEFAULT 'Administrator',
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_company_blueprint_snapshot" (
    "id" UUID PRIMARY KEY,
    "company" TEXT NOT NULL,
    "version" BIGINT NOT NULL,
    "summary" TEXT NOT NULL DEFAULT '',
    "payload_json" JSONB NOT NULL,
    "created_by" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_blueprint_snapshot_company_created"
    ON "sys_company_blueprint_snapshot" ("company", "created_at" DESC);

GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "sys_company_blueprint", "sys_company_blueprint_snapshot" TO "countimo_app";
