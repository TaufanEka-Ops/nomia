-- Nomia Migration 0051: Phase 1 Auth Security Hardening
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).
-- Adds persistent token_generation for SessionGate hydration across server restarts.

ALTER TABLE "sys_auth_account"
    ADD COLUMN IF NOT EXISTS "token_generation" BIGINT NOT NULL DEFAULT 0;
