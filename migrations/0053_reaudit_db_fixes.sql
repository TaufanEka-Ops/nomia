-- Nomia Migration 0053: Post-Hardening Re-Audit DB Fixes
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).
-- Fixes:
--   1. Revoke missed sys_rbac_* tables + cancel ALTER DEFAULT PRIVILEGES from 0003 for countimo_app.
--   2. Add tenant `company` + ENABLE/FORCE RLS on sys_agent_memory_link, doc_flow_knowledge_*,
--      doc_webhook, doc_webhook_request_log, and doc_notification.
--   3. Scope UNIQUE constraints in 0045/0046 per (company, name/slug) for multi-company tenants.

-- 1. Least-privilege countimo_app revokes (fixes typo `sys_rbac_default_perm` from 0052).
DO $$
DECLARE
    tbl TEXT;
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        FOREACH tbl IN ARRAY ARRAY[
            'sys_rbac_module_profile',
            'sys_rbac_user_permission',
            'sys_rbac_authorization_rule',
            'sys_rbac_tier_preset'
        ] LOOP
            IF EXISTS (
                SELECT 1 FROM information_schema.tables
                WHERE table_schema = 'public' AND table_name = tbl
            ) THEN
                EXECUTE format('REVOKE ALL ON TABLE %I FROM "countimo_app"', tbl);
            END IF;
        END LOOP;

        ALTER DEFAULT PRIVILEGES IN SCHEMA public
            REVOKE SELECT, INSERT, UPDATE, DELETE ON TABLES FROM "countimo_app";
    END IF;
END $$;

-- 2. Add `company` + FORCE RLS to sys_agent_memory_link and tenant-sensitive doc_* tables.
DO $$
DECLARE
    tbl TEXT;
BEGIN
    FOREACH tbl IN ARRAY ARRAY[
        'sys_agent_memory_link',
        'doc_flow_knowledge_base',
        'doc_flow_knowledge_source',
        'doc_flow_knowledge_chunk',
        'doc_webhook',
        'doc_webhook_request_log',
        'doc_notification'
    ] LOOP
        IF EXISTS (
            SELECT 1 FROM information_schema.tables
            WHERE table_schema = 'public' AND table_name = tbl
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I ADD COLUMN IF NOT EXISTS "company" TEXT NOT NULL DEFAULT COALESCE(NULLIF(current_setting(''countimo.default_company'', true), ''''), '''')',
                tbl
            );
            EXECUTE format(
                'ALTER TABLE %I ALTER COLUMN "company" SET DEFAULT COALESCE(NULLIF(current_setting(''countimo.default_company'', true), ''''), '''')',
                tbl
            );
            EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', tbl);
            EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', tbl);
        END IF;
    END LOOP;
END $$;

-- Mark built-in 0046 seeded memory links as read-only global catalog rows.
UPDATE "sys_agent_memory_link"
   SET "company" = '__global__'
 WHERE "id" IN ('lnk-1', 'lnk-2', 'lnk-3', 'lnk-4', 'lnk-5', 'lnk-6')
   AND "company" = '';

DROP POLICY IF EXISTS "company_isolation_select" ON "sys_agent_memory_link";
DROP POLICY IF EXISTS "company_isolation_write" ON "sys_agent_memory_link";
CREATE POLICY "company_isolation_select" ON "sys_agent_memory_link" FOR SELECT
    USING ("company" = '__global__' OR countimo_company_allowed("company"));
CREATE POLICY "company_isolation_write" ON "sys_agent_memory_link" FOR ALL
    USING (current_setting('countimo.bypass_rls', true) = 'on' OR ("company" <> '__global__' AND countimo_company_allowed("company")))
    WITH CHECK (current_setting('countimo.bypass_rls', true) = 'on' OR ("company" <> '__global__' AND countimo_company_allowed("company")));

DO $$
DECLARE
    tbl TEXT;
BEGIN
    FOREACH tbl IN ARRAY ARRAY[
        'doc_flow_knowledge_base',
        'doc_flow_knowledge_source',
        'doc_flow_knowledge_chunk',
        'doc_webhook',
        'doc_webhook_request_log',
        'doc_notification'
    ] LOOP
        IF EXISTS (
            SELECT 1 FROM information_schema.tables
            WHERE table_schema = 'public' AND table_name = tbl
        ) THEN
            EXECUTE format('DROP POLICY IF EXISTS "company_isolation" ON %I', tbl);
            EXECUTE format(
                'CREATE POLICY "company_isolation" ON %I '
                'USING (countimo_company_allowed("company")) '
                'WITH CHECK (countimo_company_allowed("company"))',
                tbl
            );
        END IF;
    END LOOP;
END $$;

-- 3. Scope UNIQUE constraints in 0045/0046 per company so multiple tenants can share stage/skill names.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_production_stage_name_key') THEN
        ALTER TABLE "sys_production_stage" DROP CONSTRAINT "sys_production_stage_name_key";
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_production_stage_company_name_key') THEN
        ALTER TABLE "sys_production_stage" ADD CONSTRAINT "sys_production_stage_company_name_key" UNIQUE ("company", "name");
    END IF;

    IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_production_template_name_key') THEN
        ALTER TABLE "sys_production_template" DROP CONSTRAINT "sys_production_template_name_key";
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_production_template_company_name_key') THEN
        ALTER TABLE "sys_production_template" ADD CONSTRAINT "sys_production_template_company_name_key" UNIQUE ("company", "name");
    END IF;

    IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_agent_skill_slug_key') THEN
        ALTER TABLE "sys_agent_skill" DROP CONSTRAINT "sys_agent_skill_slug_key";
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_agent_skill_company_slug_key') THEN
        ALTER TABLE "sys_agent_skill" ADD CONSTRAINT "sys_agent_skill_company_slug_key" UNIQUE ("company", "slug");
    END IF;

    IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_agent_mcp_server_name_key') THEN
        ALTER TABLE "sys_agent_mcp_server" DROP CONSTRAINT "sys_agent_mcp_server_name_key";
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'sys_agent_mcp_server_company_name_key') THEN
        ALTER TABLE "sys_agent_mcp_server" ADD CONSTRAINT "sys_agent_mcp_server_company_name_key" UNIQUE ("company", "name");
    END IF;
END $$;
