# Changelog — Proyek **Countimo**

Seluruh perubahan dicatat secara kronologis sesuai gerbang validasi (*Phase Gates*) pada [docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md](./docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md).

---

## `[v0.3.1-phase-2-gap-closure]` — 2026-12-12 (Bukti Cakupan & Dokumentasi Submittable Fase 2)

### Ditambahkan
- **Tes smoke Submittable Fase 2** [`crates/countimo-server/tests/m2_submittable_smoke_pg16.rs`](./crates/countimo-server/tests/m2_submittable_smoke_pg16.rs): menurunkan 61 DocType `submittable` modul Fase 2 langsung dari `specs/doctypes/*.json` (Accounts 27, Buying 4, ERPNext Indonesia Localisation 2, Manufacturing 8, Selling 4, Setup 1, Stock 15), lalu untuk tiap DocType mencoba draf create → submit → cancel lewat router HTTP nyata dan mengklasifikasikan hasilnya secara jujur (`ok`, `needs_payload`, `needs_seed`, `unsupported`). Tes menolak 5xx/panic tak terduga dan mewajibkan core set `delivery_note`, `purchase_receipt`, `stock_entry`, `stock_reconciliation` benar-benar menyelesaikan create → submit → cancel.
- **Apendiks status implementasi** di [`docs/09-Matriks-Paritas-dan-Ketertelusuran.md`](./docs/09-Matriks-Paritas-dan-Ketertelusuran.md): tabel 61 DocType + ringkasan kategori (tanpa mengubah angka paritas yang ada).

### Hasil cakupan (bukti otomatis, bukan klaim)
- Total 61 | `ok` 4 | `needs_payload` 45 | `needs_seed` 0 | `unsupported` 12.
- **Cakupan lifecycle generik: 4/61** (`delivery_note`, `purchase_receipt`, `stock_entry`, `stock_reconciliation`) benar-benar menempuh create → submit → cancel. DocType lain dicakup lewat rute khusus (POS, mapper O2C/P2P, voucher stok) bila disebut di dokumentasinya; **57 sisanya adalah backlog yang dilacak untuk Fase 3**.
- 12 DocType `unsupported` berhasil dibuat sebagai draf tetapi endpoint submit generik belum punya engine selain voucher stok; 45 DocType berhenti di validasi field wajib sehingga butuh payload domain khusus.

### Diperbaiki
- **Mapper O2C/P2P**: dokumen sumber berdiskon (header `discount_amount`/`additional_discount_percentage` atau diskon baris) kini ditolak eksplisit dengan `Validation` "mapper belum mendukung dokumen sumber berdiskon" alih-alih menghasilkan net total menggelembung dan basis pajak basi. Ini batasan yang didokumentasikan sampai ada engine pajak/total yang dapat dipakai ulang.
- **Mapper O2C/P2P**: izin `Read` pada DocType sumber kini diperiksa sebelum header dimuat (sebelumnya hanya `Write` target).
- **Rekonsiliasi stok**: baris ber-serial/batch ditolak dengan `Validation` yang jelas (belum didukung); baris tanpa trace tetap diposting.
- **Serial masuk**: keunikan kini company/item/serial lintas gudang (bukan per gudang); ketersediaan serial keluar tetap per gudang.
- **POS**: kembalian multi-metode wajib `account_for_change_amount`; mode tunai memakai akun pembayaran tunai, bukan sekadar pembayaran pertama.
- **Manufaktur**: beberapa Job Card dengan tarif aktual berbeda untuk operasi yang sama kini ditolak deterministik (bukan first-wins).
- **BOM Operation `hour_rate`**: `NULL` = fallback tarif workstation, `0` eksplisit = operasi gratis (migrasi `0042_bom_operation_rate_presence.sql`).
- **Laporan manufaktur**: biaya operasi memakai aturan engine (hourly + overhead workstation), bukan `hour_rate` workstation saja.
- **`include_item_in_manufacturing`**: diteruskan dari BOM → ekspansi → baris Work Order → posting → laporan; item yang dikecualikan tidak ditransfer/dibiayakan.

### Verifikasi
- `cargo run --offline -p countimo-codegen -- --specs-dir specs --out-root . check`: `826/826 DocType up-to-date, 0 drift, 0 errors`.
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: `0` warning/error.
- `cargo deny --offline --target x86_64-unknown-linux-gnu check licenses`: `licenses ok` (3 peringatan *allowance* tak terpakai, non-blocking).
- `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump COUNTIMO_PG_RESTORE_BIN=/nonexistent/pg_restore cargo test --offline --workspace`: `182 passed, 0 failed` (backend `pg_dump`/`pg_restore` container dipaksa karena klien host 17.x tidak kompatibel dengan PG16).
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline`: `2 passed, 0 failed`.
- `npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop run test && npm --prefix apps/desktop run build`: exit `0` (7 berkas / 37 tes lulus, `vite build` sukses).

---

## `[v0.3.0-phase-2]` — 2026-12-10 (Fase 2: ERP Inti UMKM — Akuntansi, Stok, Manufaktur, O2C/P2P, CoreTax & Cetak)

### Ditambahkan
- **Kontrak & ADR Fase 2**: [`0004-pure-domain-crates-and-unified-lifecycle-engine.md`](./docs/adr/0004-pure-domain-crates-and-unified-lifecycle-engine.md), [`0005-deterministic-stock-locking-and-company-scoped-repost-queue.md`](./docs/adr/0005-deterministic-stock-locking-and-company-scoped-repost-queue.md), [`0006-pure-rust-customizable-print-pipeline-and-coretax-versioning.md`](./docs/adr/0006-pure-rust-customizable-print-pipeline-and-coretax-versioning.md), serta migrasi `0041_phase2_indexes_and_assets.sql`.
- **`countimo-ledger`**: `LedgerEngine` double-entry dengan `Journal Entry`, `Payment Entry`, `Sales/Purchase Invoice` (PPN/PPH23, inclusive/exclusive, SRNB), rekonsiliasi bank, `Period Closing Voucher`, dan enam laporan keuangan (Buku Besar, Neraca Saldo, Laba Rugi, Neraca, Arus Kas, Aging) — proptest `10.000` skenario `Debit == Kredit` (`TC-ACC-01`).
- **`countimo-stock`**: `StockEngine` pure-Rust dengan valuasi FIFO/Moving Average, `13` tipe `Stock Entry`, anti-oversell, cancel + reverse GL, landed cost, rekonsiliasi, dan replay deterministik — proptest `10.000` invarians stok/GL.
- **`countimo-manufacturing`**: BOM DAG multi-level dengan deteksi siklus, `Job Card` costing (actual time menggantikan standar), `process loss`, dan kalkulasi HPP otomatis — proptest `10.000` formula HPP.
- **`countimo-coretax`**: engine pajak `9` kode transaksi (termasuk PMK 131/2024), alokasi NSFP tervalidasi, *export* XML V1, dan validator skema DJP dengan proptest *round-trip*.
- **`countimo-print`**: pipeline cetak pure-Rust (PDF, ESC/POS 58/80 mm, XLSX/CSV, HTML preview), kertas khusus & *landscape*, rasterisasi logo PNG/JPEG, dan aset logo ber-RLS.
- **Integrasi `countimo-server`**: submit/cancel dokumen dengan transisi `docstatus`, lock deterministik & *company-scoped repost queue*, mapper draft O2C/P2P + amend dokumen, seeder COA PSAK & template pajak, endpoint laporan GL/Laba Rugi/Neraca/Arus Kas/Aging, route cetak, serta persistensi batch XML CoreTax.
- **`countimo-agent-core`**: katalog, `describe`, dan tool knowledge domain live dengan label risiko; tool tulis/laporan domain live; *export* XML CoreTax dari AI Agent.

### Verifikasi Gate 2 (2026-12-11)
- `countimo-codegen check`: `826/826` DocType up-to-date, `0` drift, `0` errors.
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: `0` warning/error.
- `cargo deny --offline --target x86_64-unknown-linux-gnu check licenses`: `licenses ok` (3 peringatan *allowance* tak terpakai, non-blocking).
- Clean-Room `ADR-008`: `git ls-files erpnext-harvest/ | wc -l` = `0`.
- Live PostgreSQL 16.16 via Podman (`compose.dev.yaml`, container `countimo-pg16`, backend `container_pg_cli`): `cargo test --offline --workspace` → `137 passed, 0 failed` — mencakup proptest `10.000` akuntansi/stok/HPP, uji alur `BOM -> Work Order -> Stock Entry -> GL Entry`, validasi & *round-trip* XML CoreTax, alur AI zero-trust, serta backup/restore `pg_dump`/`pg_restore` nyata dengan verifikasi SHA-256.
- Desktop Rust (Tauri): `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline` → `2 passed, 0 failed`.
- Desktop React/TS: `tsc --noEmit` exit `0`, Vitest `6` berkas / `21` tes lulus, `vite build` sukses.
- Verifikasi diulang setelah Podman, PostgreSQL 16, dan pustaka GTK dev terpasang; seluruh pemeriksaan lolos. Catatan: klien `pg_dump`/`pg_restore` 17.x di host tidak dipakai — tes backup/restore memakai `podman exec` di container PG16.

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
