-- Countimo Migration 0044: Optional 6-digit Security PIN (Argon2id hash) for Server Admin sensitive actions
-- Enables UMKM-friendly Server Setup (Username + Password + 6-digit PIN) without forcing TOTP on daily login.

ALTER TABLE "sys_auth_account"
    ADD COLUMN IF NOT EXISTS "security_pin_hash" TEXT;
