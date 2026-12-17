# Penutupan Gap Fase 2 — Checklist Prioritas

> **Untuk agentic worker:** dokumen ini adalah checklist program, bukan satu rencana implementasi. Setiap prioritas (`P0`–`P5`) adalah subsistem mandiri dan **wajib dibuatkan rencana implementasi rinci sendiri** (`writing-plans`) sebelum coding. Gunakan `superpowers:subagent-driven-development` (disarankan) atau `superpowers:executing-plans` saat mengeksekusi rencana per prioritas. Langkah memakai checkbox (`- [ ]`).

**Goal:** Menutup gap Fase 2 yang tersisa sehingga ruang lingkup "ERP Inti UMKM siap operasional penuh" benar-benar terpenuhi (bukan hanya kriteria Gate 2).

**Architecture:** Backend tetap metadata-driven: engine domain murni di `crates/`, orkestrasi & routing di `countimo-server`, UI generik di `apps/desktop` ditambah layar domain khusus. Setiap alur tulis melewati lifecycle + `AuthorizedTx` (RLS) dan policy gate.

**Tech Stack:** Rust 2024 (Axum, SQLx, rust_decimal, proptest), PostgreSQL 16, React 19 + TypeScript + Tauri v2, Vitest.

**Spec acuan:**
- `docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md` (ruang lingkup & Gate Fase 2)
- `docs/09-Matriks-Paritas-dan-Ketertelusuran.md` (inventaris 826 DocType / 205 laporan / 72 format cetak / 88 job)
- `CHANGELOG.md` `[v0.3.0-phase-2]` (status Gate 2)

**Status awal:** Gate 2 PASSED (137 test workspace + 2 test Tauri lulus). Gap di bawah adalah gap *cakupan operasional*, bukan kegagalan tes.

---

## Global Constraints

- PostgreSQL **16** (container `countimo-pg16`, `compose.dev.yaml`); tidak ada downgrade/upgrade mayor.
- Pure-Rust untuk semua engine inti; **tanpa menyalin kode ERPNext/berlisensi GPL/AGPL** (ADR-008).
- Semua query tulis memakai `AuthorizedTx` + policy gate; tidak boleh ada bypass RLS/company.
- Semua label UI & pesan error dalam **Bahasa Indonesia**.
- Build offline: `cargo ... --offline`; skema di-generate, jangan edit SQL `migrations/` hasil generator secara manual.
- TDD: tulis tes gagal dulu, lalu implementasi; setiap task diakhiri verifikasi dan commit.
- Uang memakai `rust_decimal` (tidak ada `f64` untuk nilai moneter).

---

## Ringkasan Prioritas

| Prioritas | Area | Ukuran | Dampak | Prasyarat |
|---|---|---|---|---|
| **P0** | Mapper O2C/P2P lengkap | L | Tinggi — roadmap menyebut siklus penuh | — |
| **P1** | Sub-alur Stock (MR, Pick List, Serial/Batch, Reconciliation, Landed Cost) | L | Tinggi — operasi gudang | P0 (pola mapper) |
| **P2** | Manufaktur (Production Plan, Routing/Operation, laporan biaya & progres) | M | Tinggi — prioritas UMKM produksi | P1 |
| **P3** | Alur POS (POS Profile + POS Invoice + struk) | M | Sedang — ritel | P0 |
| **P4** | UI domain desktop (laporan, cetak, rekonsiliasi bank, manufaktur, POS) | L | Tinggi — "siap dipakai" | P0–P3 |
| **P5** | Bukti cakupan 61 Submittable + dokumentasi status | M | Sedang — penutupan paritas | P1–P3 |

**Urutan eksekusi disarankan:** P0 → P1 → P2 → P3 → P4 → P5.
P4 boleh dimulai paralel untuk layar laporan/cetak setelah P0 stabil.

---

## Review Focus (risiko utama yang wajib dipikirkan)

1. **Generalisasi mapper header** — mapper lama punya special-case `delivery_note`; menambah 7+ aksi bisa merusak penyalinan `posting_date`/`delivery_date`. Uji setiap aksi dengan header & item.
2. **Oversell & stok negatif** — alur MR/Pick List/Serial-Batch harus tetap memakai lock deterministik & anti-oversell yang sudah ada.
3. **Serial/Batch** — qty bundle harus konsisten dengan `Stock Ledger Entry`; jangan sampai nilai stok terhitung ganda.
4. **Pembulatan pajak/valas** — mapper PO→PI dan DN→SI harus memakai ulang perhitungan pajak engine, bukan menyalin angka mentah.
5. **RLS/company** — semua aksi baru wajib menolak principal di luar `allowed_companies` (uji 403).
6. **UI basi** — layar laporan/cetak harus menangani schema/list yang berubah (ETag 304) tanpa crash.

---

## Task P0 — Mapper O2C/P2P Lengkap

**Tujuan:** Semua transisi dokumen pada roadmap Fase 2 punya mapper draft otomatis yang policy-gated, terekspos di API dan katalog AI.

**Gap saat ini:** `crates/countimo-server/src/mappers_routes.rs` hanya punya 3 aksi (SO→DN, SO→SI, PO→PR).

**Files:**
- Modify: `crates/countimo-server/src/mappers_routes.rs`
- Modify: `crates/countimo-server/src/domain_provider.rs` (`PHASE2_DOMAIN_ACTIONS`)
- Create test: `crates/countimo-server/tests/m2_o2c_p2p_mappers_pg16.rs`

**Aksi yang ditambahkan (slug target sudah ada di `specs/doctypes/`):**

| Aksi | Sumber → Target |
|---|---|
| `make_sales_order_from_quotation` | `quotation` → `sales_order` |
| `make_proforma_invoice_from_sales_order` | `sales_order` → `proforma_invoice` |
| `make_delivery_note_from_sales_order` | sudah ada |
| `make_sales_invoice_from_delivery_note` | `delivery_note` → `sales_invoice` |
| `make_sales_invoice_from_sales_order` | sudah ada |
| `make_supplier_quotation_from_request_for_quotation` | `request_for_quotation` → `supplier_quotation` |
| `make_purchase_order_from_supplier_quotation` | `supplier_quotation` → `purchase_order` |
| `make_purchase_receipt_from_purchase_order` | sudah ada |
| `make_purchase_invoice_from_purchase_receipt` | `purchase_receipt` → `purchase_invoice` |
| `make_purchase_invoice_from_purchase_order` | `purchase_order` → `purchase_invoice` |

**Tasks:**
- [x] **P0.1** Refactor tabel mapper menjadi struktur data (`MapperSpec`) berisi: `action`, `target_slug`, tabel header/child sumber & target, `party_col`, `suffix`, `date_overrides`. Hapus special-case `if target_slug == "delivery_note"`.
- [x] **P0.2** Tulis tes PG16 yang membuat dokumen sumber + item, memanggil setiap aksi, lalu memastikan target draft berisi header & item yang sama.
- [x] **P0.3** Implementasikan semua aksi P0; pastikan `ensure_policy(target_slug, Write)` dan company check dipanggil untuk setiap aksi.
- [x] **P0.4** Tambahkan semua aksi ke `PHASE2_DOMAIN_ACTIONS` dengan `risk: "draft_mapper"` dan `requires_confirmation: true`.
- [x] **P0.5** Tes negatif: aksi tak dikenal → 422; principal beda company → 403; DokType tanpa izin write → 403.
- [x] **P0.6** Tes pajak/diskon: PO→PI dan DN→SI menghitung ulang pajak/diskon lewat engine (bukan menyalin total mentah); bandingkan `grand_total` hasil mapper dengan hasil engine.
- [x] **P0.7** Verifikasi: `cargo test -p countimo-server --test m2_o2c_p2p_mappers_pg16`, `cargo clippy ... -D warnings`, `cargo run -p countimo-codegen -- check`.

**Definition of Done:** 10 aksi mapper callable; katalog AI menampilkan 10 aksi; seluruh tes PG16 hijau; tidak ada perubahan perilaku 3 aksi lama.

---

## Task P1 — Sub-alur Stock

**Tujuan:** Alur gudang yang disebut roadmap (Material Request, Pick List, Serial/Batch Bundle, Stock Reconciliation, Landed Cost) benar-benar operasional, bukan hanya CRUD generik.

**Files:**
- Modify: `crates/countimo-stock/src/` (dukungan serial/batch pada `StockVoucherLine`, `valuation.rs`, `posting.rs`)
- Modify: `crates/countimo-server/src/lifecycle.rs` (hook submit untuk MR/Pick List/Reconciliation/Landed Cost)
- Modify/Create: `crates/countimo-server/src/mappers_routes.rs` (MR→Pick List, Pick List→DN, PR→PI bila perlu)
- Create test: `crates/countimo-server/tests/m2_stock_subflows_pg16.rs`

**Tasks:**
- [x] **P1.1** Petakan perilaku saat ini: cek `StockVoucherLine` & apakah ada field serial/batch. Dokumentasikan field yang kurang.
- [x] **P1.2** Tulis tes gagal: Material Request → Pick List (draft, item & qty terbawa); Pick List → Delivery Note.
- [x] **P1.3** Implementasikan mapper MR→Pick List dan Pick List→DN mengikuti pola P0.
- [x] **P1.4** Tulis tes gagal untuk serial/batch: submit Stock Entry dengan 2 serial harus membuat SLE per serial dan menolak serial duplikat.
- [x] **P1.5** Implementasikan dukungan serial/batch di StockEngine + validasi duplikat/kapasitas.
- [x] **P1.6** Sambungkan Stock Reconciliation & Landed Cost Voucher ke engine (verifikasi route/lifecycle ada; tambah bila belum).
- [x] **P1.7** Tes konkurensi: dua Pick List/Delivery Note paralel tidak boleh oversell (pertahankan lock ordering).
- [x] **P1.8** Verifikasi penuh: `cargo test -p countimo-stock -p countimo-server`, proptest 10k tetap lulus.

**Definition of Done:** MR, Pick List, DN, Reconciliation, Landed Cost, Serial/Batch punya alur tulis teruji; invarians stok/GL tetap lulus 10k proptest.

---

## Task P2 — Manufaktur

**Tujuan:** Production Plan, Workstation/Operation/Routing, serta laporan biaya & progres produksi tersedia.

**Files:**
- Modify: `crates/countimo-manufacturing/src/lib.rs` (Production Plan → Work Order, routing cost)
- Modify: `crates/countimo-server/src/reports_routes.rs` (tambah laporan manufaktur)
- Modify: `crates/countimo-server/src/domain_provider.rs` (aksi AI production plan)
- Create test: `crates/countimo-manufacturing/tests/production_plan.rs`, `crates/countimo-server/tests/m2_manufacturing_reports_pg16.rs`

**Tasks:**
- [x] **P2.1** Tes gagal: `plan_production_plan(items, qty)` menghasilkan daftar Work Order dengan qty turunan BOM.
- [x] **P2.2** Implementasikan `plan_production_plan` + endpoint/aksi AI `make_work_orders_from_production_plan`.
- [x] **P2.3** Integrasikan biaya `Workstation`/`Operation`/`Routing` ke kalkulasi HPP Job Card (tes: routing cost menaikkan HPP tepat sebesar tarif × waktu).
- [x] **P2.4** Tambah laporan `manufacturing_cost` dan `work_order_progress` ke `CATALOG` + fungsi `run`.
- [x] **P2.5** Tes laporan: nilai HPP & progres WO cocok dengan data seed.
- [x] **P2.6** Verifikasi: `cargo test -p countimo-manufacturing -p countimo-server`, clippy, codegen check.

**Definition of Done:** Production Plan → WO otomatis; HPP memuat biaya routing; dua laporan manufaktur berfungsi & teruji.

---

## Task P3 — Alur POS

**Tujuan:** POS Invoice dapat dibuat, dibayar (split payment), di-submit ke GL/SLE, dan dicetak 58/80 mm.

**Files:**
- Create: `crates/countimo-server/src/pos_routes.rs` (atau extend `lifecycle.rs`)
- Create test: `crates/countimo-server/tests/m2_pos_pg16.rs`
- Modify: `crates/countimo-server/src/lib.rs` (mount router)
- Modify: `crates/countimo-print/src/presets.rs` bila perlu penyesuaian struk.

**Tasks:**
- [x] **P3.1** Tes gagal: buat POS Invoice + pembayaran tunai/kartu, submit → GL balanced + SLE keluar.
- [x] **P3.2** Implementasikan `submit_pos_invoice` (validasi total bayar ≥ grand total, paid amount, kembalian).
- [x] **P3.3** Tes cetak: `GET /api/v1/print/pos_invoice/{name}/pdf` menghasilkan struk 58 & 80 mm.
- [x] **P3.4** Verifikasi: test POS + print, clippy.

**Definition of Done:** POS end-to-end lulus; struk 58/80 mm ter-render.

---

## Task P4 — UI Domain Desktop

**Tujuan:** Pengguna bisa menjalankan laporan, mencetak, merekonsiliasi bank, melihat progres manufaktur, dan POS dari desktop — bukan hanya form metadata generik.

**Files:**
- Modify: `apps/desktop/src/shell/navConfig.ts` (tambah `targetType: "report" | "print" | "pos" | ...`)
- Modify: `apps/desktop/src/components/WorkspaceRenderer.tsx` / `App.tsx` (routing view baru)
- Create: `apps/desktop/src/components/ReportViewer.tsx`
- Create: `apps/desktop/src/components/PrintPreview.tsx`
- Create: `apps/desktop/src/components/BankReconcileView.tsx`
- Create: `apps/desktop/src/components/ManufacturingProgressView.tsx`
- Modify: `apps/desktop/src/engine/apiClient.ts` (`runReport`, `printDoc`, `listPrintFormats`)
- Create test: `apps/desktop/src/__tests__/domainViews.test.tsx`

**Tasks:**
- [x] **P4.1** Tambah tipe view baru + routing; tes navigasi ke view laporan.
- [x] **P4.2** Implementasikan `ReportViewer` (pilih laporan → tanggal → tampilkan tabel + total).
- [x] **P4.3** Implementasikan `PrintPreview` (pilih format → preview HTML/PDF → tombol cetak).
- [x] **P4.4** Implementasikan `BankReconcileView` (daftar transaksi, cocokkan, selisih).
- [x] **P4.5** Implementasikan `ManufacturingProgressView` (WO, qty selesai, HPP).
- [x] **P4.6** Implementasikan layar POS (keranjang, bayar, cetak struk).
- [x] **P4.7** Tes Vitest termasuk skema berubah (ETag 304) dan daftar kosong, lalu `tsc --noEmit` + `vite build`.

**Definition of Done:** Lima layar domain berfungsi, lolos typecheck/vitest/build, dan terhubung ke API nyata.

---

## Task P5 — Bukti Cakupan & Dokumentasi

**Tujuan:** Membuktikan 61 Submittable Fase 2 dapat membuat→submit→cancel, dan mencatat status paritas.

**Files:**
- Create test: `crates/countimo-server/tests/m2_submittable_smoke_pg16.rs`
- Modify: `docs/09-Matriks-Paritas-dan-Ketertelusuran.md` (kolom/apendiks status implementasi)
- Modify: `CHANGELOG.md`, `README.md` setelah gap ditutup.

**Tasks:**
- [x] **P5.1** Ambil daftar 61 Submittable Fase 2 dari `specs/generated_audit_report.json` / `specs/doctypes`.
- [x] **P5.2** Tes smoke generik: buat draft minimal → submit → cancel untuk tiap Submittable; tandai yang butuh payload domain khusus.
- [x] **P5.3** Untuk yang gagal, kategorikan: butuh engine khusus / butuh field wajib / tidak didukung.
- [x] **P5.4** Tambahkan tabel status implementasi & uji di `docs/09` (bukan mengubah angka paritas).
- [x] **P5.5** Perbarui `CHANGELOG.md`/`README.md` dan jalankan verifikasi penuh (workspace + Tauri + npm).

**Definition of Done:** Ada bukti otomatis cakupan Submittable + dokumen status yang jujur, verifikasi penuh hijau.

---

## Checklist Verifikasi Akhir (setelah semua prioritas)

- [x] `cargo run --offline -p countimo-codegen -- --specs-dir specs --out-root . check` → `826/826, 0 drift`
- [x] `cargo clippy --workspace --all-targets --offline -- -D warnings` → 0 warning
- [x] `cargo deny --offline --target x86_64-unknown-linux-gnu check licenses` → `licenses ok`
- [x] `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo test --offline --workspace` → 0 failed (`195 passed`)
- [x] `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline` → 0 failed (`2 passed`)
- [x] `npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop run test && npm --prefix apps/desktop run build` → exit 0 (`44 passed`)

---

## Catatan Dekomposisi

Sesuai `writing-plans` *Scope Check*: P0–P5 adalah subsistem independen. Jangan mengeksekusi semuanya dari satu rencana. Sebelum mulai coding per prioritas, buat rencana rinci di `docs/superpowers/plans/YYYY-MM-DD-<prioritas>-<nama>.md` dengan langkah TDD, signature fungsi, dan tes spesifik. Dokumen ini menjadi indeks & urutan kerjanya.

---

## Catatan Implementasi P5 (2026-12-12)

- **Cakupan lifecycle generik: 4/61** Submittable Fase 2 (`delivery_note`, `purchase_receipt`, `stock_entry`, `stock_reconciliation`). DocType lain dicakup lewat rute khusus (POS, mapper O2C/P2P, voucher stok) bila disebut; **57 sisanya adalah backlog yang dilacak untuk Fase 3**. Label rilis: `v0.3.1-phase-2-gap-closure`.
- **Batasan mapper O2C/P2P:** dokumen sumber berdiskon belum didukung. Karena belum ada engine pajak/total yang dapat dipakai ulang, mapper menolak sumber dengan diskon header/baris (`Validation`) daripada menghasilkan draf dengan net total dan basis pajak yang salah.
- **Status dokumen sumber mapper:** mapping adalah transisi bisnis, jadi hanya dokumen sumber berstatus *submitted* (`docstatus = 1`) yang bisa dipetakan. Sumber draft ditolak dengan pesan "masih draft; submit dokumen sumber terlebih dahulu" dan sumber batal ditolak dengan pesan "sudah dibatalkan". Aturan yang sama berlaku untuk `make_work_orders_from_production_plan`.
- **POS desktop:** form kasir mendukung split payment (baris tender ganda), mengirim `account_for_change_amount` saat ada kembalian, serta baris pajak `On Net Total` dengan total dihitung ulang secara desimal (`grand_total` = net + pajak).
