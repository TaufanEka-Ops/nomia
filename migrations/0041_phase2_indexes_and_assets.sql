-- Countimo Phase 2 Migration 0041: Performance Indexes, RLS Company Assets, Knowledge FTS & Print Paper Sizes
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).

-- 1. Unique Bin lookup & deterministic stock locking (`TC-STK-02`)
CREATE UNIQUE INDEX IF NOT EXISTS "uq_bin_company_item_warehouse"
    ON "doc_bin" ("company", "item_code", "warehouse");

-- 2. Chronological Stock Ledger replay index (`TC-STK-01`)
CREATE INDEX IF NOT EXISTS "idx_sle_replay_order"
    ON "doc_stock_ledger_entry" ("company", "item_code", "warehouse", "posting_date", "posting_time", "creation")
    WHERE "is_cancelled" = FALSE;

-- 3. Active General Ledger reporting index (`TC-ACC-01`, `TC-ACC-02`)
CREATE INDEX IF NOT EXISTS "idx_gl_company_date_active"
    ON "doc_gl_entry" ("company", "posting_date", "account")
    WHERE "is_cancelled" = FALSE;

-- 4. Active Payment Ledger outstanding allocation index (`TC-ACC-02`)
CREATE INDEX IF NOT EXISTS "idx_ple_outstanding_active"
    ON "doc_payment_ledger_entry" ("company", "party_type", "party", "against_voucher_type", "against_voucher_no")
    WHERE "delinked" = FALSE;

-- 5. Pending Repost Item Valuation worker queue index (`TC-STK-01`)
CREATE INDEX IF NOT EXISTS "idx_repost_queue_pending"
    ON "doc_repost_item_valuation" ("company", "posting_date", "creation")
    WHERE "status" IN ('Queued', 'In Progress');

-- 6. Active Stock Reservation Entry lookup index (`TC-STK-02`)
CREATE INDEX IF NOT EXISTS "idx_sre_active_item_wh"
    ON "doc_stock_reservation_entry" ("company", "item_code", "warehouse")
    WHERE "docstatus" = 1 AND "status" NOT IN ('Cancelled', 'Closed', 'Delivered');

-- 7. Company-scoped binary assets (Letter Head logos PNG/JPEG <= 2 MB, referenced via `asset:<uuid>`)
CREATE TABLE IF NOT EXISTS "sys_company_asset" (
    "asset_id" UUID PRIMARY KEY,
    "company" VARCHAR(140) NOT NULL,
    "kind" VARCHAR(64) NOT NULL DEFAULT 'logo',
    "filename" VARCHAR(255) NOT NULL,
    "mime_type" VARCHAR(128) NOT NULL,
    "sha256_hex" VARCHAR(64) NOT NULL,
    "byte_size" INTEGER NOT NULL CHECK ("byte_size" > 0),
    "data" BYTEA NOT NULL,
    "created_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_company_asset_company"
    ON "sys_company_asset" ("company", "kind");

ALTER TABLE "sys_company_asset" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "sys_company_asset" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "sys_company_asset";
CREATE POLICY "company_isolation" ON "sys_company_asset"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

-- 8. Indexed Full-Text Search knowledge base for AI tool `cari_basis_pengetahuan`
CREATE TABLE IF NOT EXISTS "sys_knowledge_entry" (
    "entry_id" VARCHAR(140) PRIMARY KEY,
    "category" VARCHAR(64) NOT NULL,
    "title" VARCHAR(255) NOT NULL,
    "body" TEXT NOT NULL,
    "tags" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "source_ref" VARCHAR(255),
    "search_tsv" TSVECTOR GENERATED ALWAYS AS (
        to_tsvector('simple', coalesce("title", '') || ' ' || coalesce("body", ''))
    ) STORED,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_knowledge_entry_fts"
    ON "sys_knowledge_entry" USING GIN ("search_tsv");

CREATE INDEX IF NOT EXISTS "idx_sys_knowledge_entry_category"
    ON "sys_knowledge_entry" ("category");

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE
            "sys_company_asset",
            "sys_knowledge_entry"
        TO "countimo_app";
    END IF;
END $$;

-- 9. Expand `doc_print_format.paper_size` CHECK constraint to include 'F4' and 'Custom'
DO $$
DECLARE
    r RECORD;
BEGIN
    FOR r IN
        SELECT conname
        FROM pg_constraint
        WHERE conrelid = 'doc_print_format'::regclass
          AND contype = 'c'
          AND pg_get_constraintdef(oid) LIKE '%paper_size%'
    LOOP
        EXECUTE format('ALTER TABLE "doc_print_format" DROP CONSTRAINT IF EXISTS %I', r.conname);
    END LOOP;

    ALTER TABLE "doc_print_format"
        ADD CONSTRAINT "doc_print_format_paper_size_check"
        CHECK (
            "paper_size" IS NULL
            OR "paper_size" = ''
            OR "paper_size" IN (
                'A4',
                'A5',
                'A3',
                'F4',
                'Letter',
                'Legal',
                'Receipt 80 mm',
                'Receipt 58 mm',
                'Custom'
            )
        );
END $$;
