-- Countimo Clean-Room Migration 0002: AuthAccount, RBAC, AI Confirmation Challenges & Immutable Audit Log
-- Owned by Sub-Milestone 1A (countimo-rbac).

CREATE TABLE IF NOT EXISTS "sys_auth_account" (
    "auth_account_id" UUID PRIMARY KEY,
    "user_id" VARCHAR(140) NOT NULL UNIQUE,
    "username" VARCHAR(140) NOT NULL UNIQUE,
    "password_hash" TEXT NOT NULL,
    "tier" SMALLINT NOT NULL CHECK ("tier" BETWEEN 0 AND 4),
    "totp_secret_enc" TEXT,
    "totp_enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "recovery_code_hashes" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "failed_attempts" INTEGER NOT NULL DEFAULT 0,
    "locked_until" TIMESTAMPTZ,
    "is_active" BOOLEAN NOT NULL DEFAULT TRUE,
    "roles" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "module_profile" VARCHAR(140),
    "allowed_companies" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "last_login_at" TIMESTAMPTZ,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_auth_account_tier" ON "sys_auth_account" ("tier");
CREATE INDEX IF NOT EXISTS "idx_sys_auth_account_user_id" ON "sys_auth_account" ("user_id");

CREATE TABLE IF NOT EXISTS "sys_device_session" (
    "session_id" UUID PRIMARY KEY,
    "auth_account_id" UUID NOT NULL REFERENCES "sys_auth_account"("auth_account_id") ON DELETE CASCADE,
    "device_id" VARCHAR(140) NOT NULL,
    "device_name" VARCHAR(255) NOT NULL,
    "public_key_ed25519_b64" TEXT NOT NULL,
    "fingerprint_sha256" VARCHAR(64) NOT NULL,
    "is_server_device" BOOLEAN NOT NULL DEFAULT FALSE,
    "revoked" BOOLEAN NOT NULL DEFAULT FALSE,
    "revoked_at" TIMESTAMPTZ,
    "last_ip" TEXT,
    "last_seen_at" TIMESTAMPTZ,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE ("auth_account_id", "device_id")
);

CREATE INDEX IF NOT EXISTS "idx_sys_device_session_account" ON "sys_device_session" ("auth_account_id", "revoked");

CREATE TABLE IF NOT EXISTS "sys_refresh_token" (
    "token_id" UUID PRIMARY KEY,
    "family_id" UUID NOT NULL,
    "session_id" UUID NOT NULL REFERENCES "sys_device_session"("session_id") ON DELETE CASCADE,
    "auth_account_id" UUID NOT NULL REFERENCES "sys_auth_account"("auth_account_id") ON DELETE CASCADE,
    "token_hash_hex" VARCHAR(64) NOT NULL UNIQUE,
    "expires_at" TIMESTAMPTZ NOT NULL,
    "revoked_at" TIMESTAMPTZ,
    "replaced_by" UUID,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_refresh_token_family" ON "sys_refresh_token" ("family_id");
CREATE INDEX IF NOT EXISTS "idx_sys_refresh_token_session" ON "sys_refresh_token" ("session_id");

CREATE TABLE IF NOT EXISTS "sys_ai_account_policy" (
    "auth_account_id" UUID PRIMARY KEY REFERENCES "sys_auth_account"("auth_account_id") ON DELETE CASCADE,
    "ai_enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "ai_mode" VARCHAR(32) NOT NULL DEFAULT 'disabled' CHECK ("ai_mode" IN ('disabled', 'read_only', 'draft_only', 'full_with_confirmation')),
    "allowed_llm_providers" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "max_transaction_amount_ai" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "blocked_tools" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "require_pin_above_amount" NUMERIC(21,9),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_kill_switch" (
    "id" SMALLINT PRIMARY KEY DEFAULT 1 CHECK ("id" = 1),
    "global_disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled_accounts" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "reason" TEXT,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_by" VARCHAR(140)
);

CREATE TABLE IF NOT EXISTS "sys_ai_confirmation_challenge" (
    "challenge_id" UUID PRIMARY KEY,
    "auth_account_id" UUID NOT NULL REFERENCES "sys_auth_account"("auth_account_id") ON DELETE CASCADE,
    "session_id" TEXT,
    "tool_name" TEXT NOT NULL,
    "payload_hash_hex" TEXT NOT NULL,
    "canonical_payload" JSONB NOT NULL,
    "tainted_by_untrusted_data" BOOLEAN NOT NULL DEFAULT FALSE,
    "expires_at" TIMESTAMPTZ NOT NULL,
    "consumed_at" TIMESTAMPTZ,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_ai_challenge_account" ON "sys_ai_confirmation_challenge" ("auth_account_id", "expires_at");

CREATE TABLE IF NOT EXISTS "sys_bootstrap_lock" (
    "id" SMALLINT PRIMARY KEY DEFAULT 1 CHECK ("id" = 1),
    "is_locked" BOOLEAN NOT NULL DEFAULT FALSE,
    "setup_token_hash_hex" VARCHAR(64),
    "bootstrapped_account_id" UUID,
    "locked_at" TIMESTAMPTZ,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "security_audit_log" (
    "audit_id" UUID PRIMARY KEY,
    "event_time" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "event_type" VARCHAR(64) NOT NULL,
    "actor_account_id" UUID,
    "actor_username" VARCHAR(140),
    "actor_tier" SMALLINT,
    "target_doctype" VARCHAR(140),
    "target_name" VARCHAR(140),
    "remote_addr" TEXT,
    "success" BOOLEAN NOT NULL,
    "reason" TEXT,
    "metadata" JSONB NOT NULL DEFAULT '{}'::jsonb
);

CREATE INDEX IF NOT EXISTS "idx_security_audit_log_time" ON "security_audit_log" ("event_time" DESC);
CREATE INDEX IF NOT EXISTS "idx_security_audit_log_actor" ON "security_audit_log" ("actor_account_id", "event_time" DESC);

CREATE TABLE IF NOT EXISTS "sys_rbac_role" (
    "role_name" VARCHAR(140) PRIMARY KEY,
    "desk_access" BOOLEAN NOT NULL DEFAULT TRUE,
    "tier_category" VARCHAR(32) NOT NULL,
    "default_tier" SMALLINT,
    "is_active_desktop" BOOLEAN NOT NULL DEFAULT TRUE,
    "note_id" TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS "sys_rbac_role_profile" (
    "name" VARCHAR(140) PRIMARY KEY,
    "label_id" VARCHAR(255) NOT NULL,
    "default_tier" SMALLINT NOT NULL,
    "focus_modules" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "roles" JSONB NOT NULL DEFAULT '[]'::jsonb
);

CREATE TABLE IF NOT EXISTS "sys_rbac_custom_docperm" (
    "id" VARCHAR(140) PRIMARY KEY,
    "parent" VARCHAR(140) NOT NULL,
    "role" VARCHAR(140) NOT NULL,
    "permlevel" INTEGER NOT NULL DEFAULT 0,
    "if_owner" BOOLEAN NOT NULL DEFAULT FALSE,
    "read" BOOLEAN NOT NULL DEFAULT FALSE,
    "write" BOOLEAN NOT NULL DEFAULT FALSE,
    "create" BOOLEAN NOT NULL DEFAULT FALSE,
    "delete" BOOLEAN NOT NULL DEFAULT FALSE,
    "submit" BOOLEAN NOT NULL DEFAULT FALSE,
    "cancel" BOOLEAN NOT NULL DEFAULT FALSE,
    "amend" BOOLEAN NOT NULL DEFAULT FALSE,
    "report" BOOLEAN NOT NULL DEFAULT FALSE,
    "export" BOOLEAN NOT NULL DEFAULT FALSE,
    "import" BOOLEAN NOT NULL DEFAULT FALSE,
    "print" BOOLEAN NOT NULL DEFAULT FALSE,
    "email" BOOLEAN NOT NULL DEFAULT FALSE,
    "select" BOOLEAN NOT NULL DEFAULT FALSE,
    "share" BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS "idx_sys_rbac_custom_docperm_parent" ON "sys_rbac_custom_docperm" ("parent");

CREATE TABLE IF NOT EXISTS "sys_rbac_module_profile" (
    "module_profile_name" VARCHAR(140) PRIMARY KEY,
    "blocked_modules" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_rbac_user_permission" (
    "id" UUID PRIMARY KEY,
    "user_id" VARCHAR(140) NOT NULL,
    "allow_doctype" VARCHAR(140) NOT NULL,
    "for_value" VARCHAR(255) NOT NULL,
    "applicable_for" VARCHAR(140),
    "hide_descendants" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_rbac_user_perm_user" ON "sys_rbac_user_permission" ("user_id", "allow_doctype");

CREATE TABLE IF NOT EXISTS "sys_rbac_authorization_rule" (
    "id" UUID PRIMARY KEY,
    "transaction" VARCHAR(140) NOT NULL,
    "based_on" VARCHAR(64) NOT NULL,
    "company" VARCHAR(140),
    "value" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "system_role" VARCHAR(140),
    "system_user" VARCHAR(140),
    "approving_role" VARCHAR(140),
    "approving_user" VARCHAR(140),
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_rbac_tier_preset" (
    "tier" SMALLINT PRIMARY KEY CHECK ("tier" BETWEEN 0 AND 4),
    "tier_key" VARCHAR(64) NOT NULL UNIQUE,
    "label_id" VARCHAR(140) NOT NULL,
    "default_roles" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "default_ai_policy" JSONB NOT NULL DEFAULT '{}'::jsonb
);

CREATE TABLE IF NOT EXISTS "sys_network_profile" (
    "profile_id" VARCHAR(64) PRIMARY KEY,
    "mode" VARCHAR(32) NOT NULL,
    "bind_host" VARCHAR(140) NOT NULL,
    "bind_port" INTEGER NOT NULL,
    "tunnel_provider" VARCHAR(32),
    "public_hostname" VARCHAR(255),
    "tls_enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "config_json" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_backup_history" (
    "backup_id" UUID PRIMARY KEY,
    "file_path" TEXT NOT NULL,
    "sha256_hex" VARCHAR(64) NOT NULL,
    "size_bytes" BIGINT NOT NULL,
    "backend_kind" VARCHAR(64) NOT NULL,
    "created_by" VARCHAR(140) NOT NULL,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
