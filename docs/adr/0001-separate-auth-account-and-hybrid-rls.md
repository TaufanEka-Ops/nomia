# 0001 — Separate AuthAccount and Hybrid PostgreSQL + Compiled RLS

Countimo stores authentication credentials, 2FA secrets, lockouts, device sessions, tiers, and AI policies in a private `AuthAccount` boundary (`sys_auth_account` and sibling `sys_*` tables) separated 1:1 from `doc_user`, while enforcing row-level data isolation through a hybrid of PostgreSQL Native RLS (company boundary via non-superuser `countimo_app`) and parameterized `RlsCompiler` predicates (`User Permission`, `lft..rgt` tree expansion, `if_owner`, and `permlevel` field projection).

## Considered Options

- **Option A — Keep credentials/tier inside `doc_user` + application-only `WHERE` filtering**: Rejected because generic metadata CRUD (`docs/user`) could accidentally expose or mutate security columns (`tier`, `totp_secret`, `ai_mode`), and a single missed `WHERE` clause in a query would leak multi-company data.
- **Option B — Full PostgreSQL Native RLS for every `User Permission` + `lft..rgt` tree rule**: Rejected because dynamic `applicable_for`, per-`permlevel` field redaction, and `hide_descendants` recursive subtrees across 760 physical tables would bloat database policies and hurt query plan predictability on lightweight UMKM hardware.
- **Option C — Split `AuthAccount` + Hybrid RLS (`countimo_app` PG RLS for `company` + `RlsCompiler` for `User Permission` & `permlevel`) (Chosen)**: Keeps generic CRUD structurally blind to secrets, guarantees database-enforced company isolation even against handler bugs, and keeps `User Permission` / `permlevel` evaluation testable in pure Rust.

## Consequences

- Generic `/api/v1/docs/user` CRUD never queries or updates `sys_auth_account`, `sys_device_session`, `sys_refresh_token`, or `sys_ai_account_policy`.
- Tier 0 (`Admin Server`) is a full super-user across all 826 DocTypes (`bypass_rls = 'on'`) strictly gated by `SocketAddr` loopback (`127.0.0.1`/`::1`) + TOTP + Server Device Key, with every action recorded in `INSERT`-only `security_audit_log`; Tier 1–4 are hard-blocked (`403`) on Tier 0 governance endpoints regardless of `System Manager` role.
- `countimo-codegen` emits `ENABLE/FORCE ROW LEVEL SECURITY` on `doc_company` and all physical tables carrying a `company` column, and all business transactions run inside `AuthorizedTx` (`SET LOCAL ROLE countimo_app`).
