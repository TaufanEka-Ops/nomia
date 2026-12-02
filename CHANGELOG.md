# Changelog — Proyek **Countimo**

Seluruh perubahan dicatat secara kronologis sesuai gerbang validasi (*Phase Gates*) pada [docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md](./docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md).

---

## `[v0.2.0-phase-1]` — 2026-12-03 (Fase 1: Platform Core, Admin Server RBAC, Ekspansi 826 DocType, & AI Agent Zero-Trust)

### Ditambahkan
- **Domain Modeling & ADR**:
  - [`GLOSSARY.md`](./GLOSSARY.md) serta 3 ADR baru: [`0001-separate-auth-account-and-hybrid-rls.md`](./docs/adr/0001-separate-auth-account-and-hybrid-rls.md), [`0002-dual-ed25519-confirmation-challenge.md`](./docs/adr/0002-dual-ed25519-confirmation-challenge.md), dan [`0003-rust-tauri-agent-loop-and-server-driven-schemas.md`](./docs/adr/0003-rust-tauri-agent-loop-and-server-driven-schemas.md).
  - Sinkronisasi [`docs/04-Keamanan-Hierarki-Akun-dan-RBAC.md`](./docs/04-Keamanan-Hierarki-Akun-dan-RBAC.md) untuk kontrak penuh Tier 0 `Admin Server`.
- **1A — Platform Keamanan & Konsol `Admin Server` (Tier 0)**:
  - `crates/countimo-rbac`: `AuthService` (`Argon2id` + `Ed25519` JWT 15m + rotating Refresh Token dengan deteksi reuse + *Device Binding* Ed25519), `SessionGate` (`DashMap` instant revocation), `PolicyGate` (5-Tier, `52` Role, `5` Role Profile, `1.514` DocPerm aktif + `9` Custom DocPerm, Module Profile, Authorization Rule), Hybrid PG Native RLS (`countimo_app` di `137` tabel ber-`company` + `doc_company` serta `RlsCompiler` berparameter `QueryBuilder::push_bind`), dan `security_audit_log` (`INSERT`-only).
  - Bootstrap loopback + TOTP/recovery codes untuk `Admin Server` Tier 0 pertama, Konsol `Admin Server` di desktop, backup/restore PostgreSQL nyata dengan checksum SHA-256 (`HostPgCliBackend` & `ContainerPgCliBackend`), serta wizard profil koneksi LAN/Tunnel.
- **1B — Ekspansi Metadata Clean-Room (`50 → 826` DocType) & Shell Penuh**:
  - Spesifikasi & generator diperluas ke `826` DocType aktif (`14.145` field: `760` tabel fisik + `62` Single + `4` Virtual) dengan `34` berkas migrasi PostgreSQL deterministik (`0001..0003`, `0010..0040_mod_*.sql`).
  - Mesin Nested-Set Tree (`14` Tree, `pg_advisory_xact_lock`), Server-Authoritative `fetch_from` (`406` aktif / `415` total) + `/api/v1/meta/resolve-fetch`, Server-Driven Boot (`/api/v1/boot`), Lazy Schema (`/api/v1/meta/doctypes/{slug}` dengan ETag 304, proyeksi `permlevel`, dan merge `Custom Field`/`Property Setter`), serta `24` Sidebar aktif & `26` Workspace aktif tersaring izin akun.
  - Jalur spike `/api/v0/docs/*` dan 50 JSON skema statis Fase 0 dihapus setelah migrasi penuh ke skema server-driven.
- **1C — AI Agent Per-Desktop Zero-Trust & Sandboxed In-App Computer Use**:
  - `crates/countimo-agent-core` tertanam di `apps/desktop/src-tauri` dengan penyimpanan API key LLM & Device Keypair di OS Keyring.
  - Katalog `25` Flow Tools (`8` Dual-Ed25519 Signed Confirmation Token dengan RFC 8785 `payload_hash`, TTL 120s, single-use, + TOTP/Argon2id PIN threshold), `8` primitif `UiAction` *Sandboxed In-App Computer Use* (redaksi `Password` -> `"[REDACTED]"`), `UntrustedDataFence` per-sesi + taint warning, `24` ekstraktor lampiran (termasuk `calamine 0.39`), `DomainProvider` seam untuk `5` tool Fase 2/3, SSRF guard pada `web_fetch`, audit `Flow Run`, & Kill-Switch `Admin Server`.

### Verifikasi Gate 1
- Clean-Room `ADR-008`: `git ls-files erpnext-harvest/ | wc -l` = `0`; `cargo deny --offline --target x86_64-unknown-linux-gnu check licenses` (workspace & `apps/desktop/src-tauri`) = `licenses ok`.
- `countimo-codegen check`: `826/826 DocType up-to-date, 0 drift, 0 errors`.
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: `0` warning/error.
- Live PostgreSQL 16 (`cargo test --offline --workspace`): `65 passed, 0 failed` (mencakup `TC-SEC-01/02`, `pg_dump`/`pg_restore` nyata, Nested-Set Tree & `fetch_from`, serta `TC-AI-01..04`).
- Tauri Desktop Rust (`apps/desktop/src-tauri`): `2 passed, 0 failed`.
- Desktop React/TS (`typecheck`, `vitest`, `vite build`): `6 files / 21 tests passed` (`0` warning `act`), `vite build` sukses (`2029 modules`).
- Audit Independen Teamwork: `Evaluator_r2 APPROVE`, `auditor_phase1_r2 CLEAN`, `VICTORY CONFIRMED`.

---

## `[v0.1.0-phase-0]` — 2026-12-02 (Fase 0: Fondasi Monorepo & Spike Generator 50 DocType)

### Ditambahkan
- **Spesifikasi Clean-Room (`specs/`)**:
  - Skema validasi [`specs/schema/doctype.schema.json`](./specs/schema/doctype.schema.json) dan [`specs/i18n/glossary_id.json`](./specs/i18n/glossary_id.json) (`71` istilah ramah orang awam).
  - `50` spesifikasi DocType perwakilan (`3.429` field: `18` Document, `16` Submittable, `7` Tree, `7` Child Table, `2` Single), termasuk `655/663` ekspresi `depends_on*` terkompilasi ke `SafeExpr` AST (tanpa `eval()` JS).
- **Cargo Workspace & Audit Lisensi**:
  - `countimo-types`, `countimo-metadata`, `countimo-codegen`, `countimo-server` (`edition = "2024"`), `deny.toml` (cargo-deny memblokir GPL/AGPL/LGPL), dan `compose.dev.yaml` (PostgreSQL 16).
- **Generator & Migrasi PostgreSQL 16**:
  - `countimo-codegen generate` / `check` menghasilkan `56` berkas deterministik: `0001_sys_core.sql` (`5` tabel sistem), `0002_spike_50.sql` (`48` tabel fisik `doc_*` + registrasi `2` Single), manifest Rust, audit report, dan `50` UI Schema JSON.
- **Server Spike & Desktop Client**:
  - `countimo-server` (Axum + SQLx): migrasi otomatis, `autoname` + `sys_series`, `sys_singles`, child table transaksional ACID, dan imutabilitas `docstatus == 1`.
  - `apps/desktop` (Tauri v2 + React 19 + *Botanical Sage* Light/Dark): **11 Area Floating Left Rail**, **Top Pill `segtrack`**, **Baris 2 Doc Chips**, `CommandPalette (Ctrl+K)`, `AiPanelOverlay` adaptif `< 1360px`, `MetadataListView`, Hybrid Modal/Full-Tab `MetadataFormView`, `EditableChildGrid`, dan **4 Posisi `<TermHint>`**.

### Verifikasi Gate 0
- `countimo-codegen check`: `50/50 DocType up-to-date, 0 drift, 0 errors`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, dan `cargo deny check licenses`: exit `0`.
- `cargo test --workspace` terhadap PostgreSQL 16: seluruh suite Seam 1–4 lulus (`5/5` types, `2/2` metadata, `2/2` codegen, `2/2` PG16 E2E).
- `npm --prefix apps/desktop run typecheck && test && build` & Tauri `cargo check`/`clippy`: exit `0` (`5/5` Vitest).

---

## `[v0.0.1-docs-suite]` — 2026-12-02 (Paket Dokumentasi SDLC & Sistem Desain Visual)
- Menyelesaikan `13` berkas dokumentasi rekayasa desktop di [`docs/`](./docs/README.md) (`docs/01`–`docs/12`), mencakup PRD, SRS, SAD/ADR, keamanan RBAC 5-Tier, spesifikasi AI Agent & In-App Computer Use, model data generator, domain akuntansi/stok/manufaktur/CoreTax, kamus Bahasa Indonesia, matriks paritas, rencana QA, roadmap rilis, dan sistem desain *Botanical Sage* (`Countimo.figcraft`).
