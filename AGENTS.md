# AGENTS.md — Nomia Engineering Guide

Clean-room ERP Software for Your Business (**Rust / Axum / PostgreSQL 16 / Tauri v2 + React 19 / Tailwind v4**).

## Layout
- `crates/` — Rust workspace: `countimo-types`, `countimo-metadata`, `countimo-rbac`, `countimo-ledger`, `countimo-stock`, `countimo-manufacturing`, `countimo-coretax`, `countimo-print`, `countimo-agent-core`, `countimo-codegen`, `countimo-server`.
- `apps/desktop/` — Tauri v2 + React 19 desktop app (`Outfit` font, **TailAdmin React v2** UI shell via `AppSidebar` + `AppHeader`, `recharts` dashboard in `BerandaDashboard.tsx`).
- `specs/` — 826 active DocType schemas, RBAC presets, navigation, i18n glossary (generated/verified by `countimo-codegen`).
- `migrations/` — PostgreSQL 16 migrations (`0001..0043`).
- `docs/` — SDLC docs (`01..18`), `docs/12` documents the TailAdmin v2 design system.

## Key Commands
- Start dev DB: `podman start countimo-pg16` (or `podman compose -f compose.dev.yaml up -d`, port `127.0.0.1:5433`).
- Start backend: `cargo run -p countimo-server -- serve` (binds `127.0.0.1:8443`).
- Start frontend: `npm --prefix apps/desktop run dev` (`http://localhost:1420`).
- Rust checks: `cargo fmt --all -- --check`, `cargo clippy --offline --workspace --all-targets -- -D warnings`, `cargo test --offline -p countimo-rbac`.
- Frontend checks: `npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop test && npm --prefix apps/desktop run build`.
- Release gate (fails on skipped A5 unless `--allow-skip`): `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev NO_PROXY=127.0.0.1,localhost scripts/release-readiness.sh`.

## Rules & Conventions
- **Clean-room**: never track or commit `erpnext-harvest/`, `.secrets/`, or `backups/`.
- **Auth & Device Keys**:
  - Tier 0 Admin Server generates quota-limited `CT-XXXX-XXXX` registration codes (`POST /api/v1/admin/registration-codes`).
  - Client PCs register via `POST /api/v1/auth/register` with a mandatory Ed25519 Device Key signature (atomic transaction in `PgAuthStore::complete_registration_with_code`, rate-limited per IP, password >= 8 chars).
  - Daily login is Username + Password only; TOTP is prompted only when `account.totp_enabled == true`.
  - Browser dev mode (`import.meta.env.DEV`) uses Web Crypto Ed25519 in `DeviceKeyBridge.ts`; production requires Tauri OS Keyring.
- **UI**: keep semantic `data-countimo-route` / `data-countimo-action` attributes intact; keep Tailwind v4 `dark:` synced with `data-theme="dark"` and `.dark`.
- **Security**: follow mandatory rules in `.agents/rules/security.md` (`AuthorizedTx`, `net_guard`, AEAD `SecretCipher`, immutable ledger/audit, server-side totals, strict CSP, no raw SQL/error leaks, no `curl | sh`).
- **Graphify**: run `graphify update .` after code edits; query `graphify-out/graph.json` before broad grep.
