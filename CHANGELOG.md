# Changelog — Proyek **Countimo**

Seluruh perubahan dicatat secara kronologis sesuai gerbang validasi (*Phase Gates*) pada [docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md](./docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md).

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
