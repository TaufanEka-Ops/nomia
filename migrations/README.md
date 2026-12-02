# Countimo PostgreSQL 16 Migration Numbering Convention

All SQLx migrations in `migrations/` follow this locked Phase 1 ownership & numbering contract so parallel workers never collide:

| Range / File | Owner | Purpose |
|---|---|---|
| `0001_sys_core.sql` | `countimo-codegen` (1B) | Core system tables (`sys_singles`, `sys_series`, `meta_custom_field`, `meta_property_setter`, `meta_doctype_manifest`). |
| `0002_sys_auth_rbac.sql` | `countimo-rbac` (1A) | Auth & security tables (`sys_auth_account`, `sys_device_session`, `sys_refresh_token`, `sys_ai_account_policy`, `sys_ai_confirmation_challenge`, `security_audit_log` INSERT-only). |
| `0003_seed_rbac_defaults.sql` | `countimo-rbac` (1A) | Non-superuser RLS role `countimo_app`, `REVOKE UPDATE/DELETE/TRUNCATE` on `security_audit_log`, 52 Roles, 5 Role Profiles, 9 Custom DocPerms, Tier 1–4 defaults. |
| `0010..0040_mod_<module>.sql` | `countimo-codegen` (1B) | Deterministic DDL for all 31 tabled modules (out of 35 active modules; 4 modules have 0 physical tables), including `ENABLE/FORCE ROW LEVEL SECURITY` on `doc_company` and all physical tables carrying a `company` column. |

## Transition Note (`0002_spike_50.sql`)
- `0002_spike_50.sql` is retained temporarily on `main` during the upfront contracts commit so existing Phase 0 `countimo-codegen` and `postgres_spike_e2e` tests remain green.
- Worker 1B removes `0002_spike_50.sql`, generates `0010..0040_mod_<module>.sql` for all 826 DocTypes, and updates `countimo-codegen check` to respect `0002_sys_auth_rbac.sql` and `0003_seed_rbac_defaults.sql` as non-codegen RBAC migrations.
