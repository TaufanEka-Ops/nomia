# 11 — Roadmap Implementasi Bertahap, Packaging & Rilis Desktop **Countimo**

> **Ketertelusuran Sumber**: `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/MODULE_MAP.md`, `erpnext-harvest/index/ARCHITECTURE_AND_REBUILD_ANALYSIS.md`, `erpnext-harvest/index/flow_agent_subsystem.json`.

---

## 1. Strategi Pengiriman Bertahap (Phased Delivery dengan Gerbang Validasi)

Membangun ulang skala **`826` DocType aktif, `14.145` field, `78` Submittable, `205` laporan, `72` format cetak, CoreTax DJP, dan AI Agent** membutuhkan pendekatan bertahap berbasis gerbang verifikasi (*gate*) — khususnya **Spike Generator di Fase 0** agar setiap risiko arsitektur ketahuan di minggu pertama, bukan di bulan kesembilan.

```mermaid
flowchart LR
    P0["Fase 0: Spike Generator & Monorepo (50 DocType)"] --> P1["Fase 1: Core Platform, Admin Server RBAC & AI Agent"]
    P1 --> P2["Fase 2: ERP Inti UMKM Manufaktur, Akuntansi, Stok & CoreTax (7 Modul, 413 DT)"]
    P2 --> P3["Fase 3: Ekspansi Operasional Lengkap (CRM, Aset, Proyek, Subkontrak, Laporan & Cetak)"]
    P3 --> P4["Fase 4: Hardening, Installer UMKM Win/Linux/Mac & Rilis v1.0"]
```

---

## 2. Rincian Setiap Fase & Kriteria Selesai (*Exit Criteria*)

### Fase 0 — Fondasi Monorepo & Spike Generator (`50` DocType Perwakilan)
- **Tujuan**: Membuktikan bahwa pendekatan `countimo-codegen` (Metadata -> DDL PostgreSQL + Rust + React UI Schema) benar-benar mampu menangani seluruh pola kompleks ERPNext (`Submittable`, `Child Table`, `Tree`, `Single`, `Dynamic Link`, `fetch_from`, `Custom Field`).
- **Ruang Lingkup**:
  - Inisialisasi Cargo Workspace (`crates/`) & Tauri v2 + React/TS/Tailwind/TanStack Table (`apps/desktop/`).
  - Membangun `countimo-types` (`Decimal` wrapper, `DocStatus`) dan `countimo-codegen` v0.1.
  - Menjalankan generator terhadap **50 DocType perwakilan** (daftar lengkap di `docs/06`) mencakup `Accounts`, `Stock`, `Manufacturing`, `Selling`, `Buying`, `CoreTax`, `Setup`, `Flow`.
- **Kriteria Selesai (Gate 0)**:
  - 50/50 DocType ter-generate bersih ke PostgreSQL DDL, lulus migrasi `sqlx`, dan dapat dibuka/disimpan pada layar Form & List UI Bahasa Indonesia tanpa kode manual per layar.

### Fase 1 — Platform Core, Tata Kelola `Admin Server` RBAC, & Mesin AI Agent In-App
- **Tujuan**: Menuntaskan seluruh mesin platform lintas modul, keamanan multi-tier, dan fitur unggulan AI Agent sebelum masuk logika transaksi berat.
- **Ruang Lingkup**:
  - **Server Rust (`countimo-server`)**: Auth Argon2id + JWT + Device Binding, Konsol **Admin Server (Tier 0)** di PC server (manajemen akun, 5 tier hierarki, `52` Role, `5` Role Profile, `1.575` DocPerm, `User Permission`, `Module Profile`, Backup/Restore DB, wizard koneksi LAN & Online Tunnel).
  - **Metadata CRUD Engine**: 6 subtipe entitas, `autoname`/seri penomoran, `docstatus` state machine, Nested-Set Tree engine (`14` Tree), `fetch_from` (`415` aturan), `depends_on`, lampiran & audit trail.
  - **Shell Desktop Bahasa Indonesia**: App Switcher, seluruh struktur `24` Sidebar aktif & `26` Workspace aktif tersaring izin akun, Command Palette (`Ctrl+K`), editable grid TanStack Table.
  - **AI Agent In-App (`countimo-agent-core` + Tauri Bridge)**: Pengaturan LLM mandiri per desktop (Cloud API / Ollama lokal + OS Keyring), seluruh katalog `25` Tool (dengan `8` gerbang konfirmasi kriptografis + *Zero-Trust Server RBAC*), **Sandboxed In-App Computer Use** (`ui.baca_layar_aktif`, `ui.navigasi_menu`, `ui.isi_field_formulir`, `ui.isi_baris_tabel_anak`, `ui.sorot_field_butuh_review`), ekstraksi lampiran nota/PDF, audit `Flow Run`, dan Kill-Switch `Admin Server`.
- **Kriteria Selesai (Gate 1)**:
  - Seluruh uji penetrasi RBAC & *prompt injection* (`TC-SEC-01`, `TC-SEC-02`, `TC-AI-01..04`) lulus 100%; AI Agent mampu membaca layar, menavigasi menu, dan mengisi form + tabel anak secara visual dengan konfirmasi manusia.

### Fase 2 — Inti Bisnis UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax (`7` Modul, `413` DocType, `61` Submittable)
- **Tujuan**: Menghadirkan sistem ERP Manufaktur & Dagang Indonesia yang siap dipakai operasional penuh oleh UMKM.
- **Ruang Lingkup**:
  - **`Setup` (`40` DT)**: Multi-perusahaan, cabang, gudang, departemen, karyawan, mata uang, satuan (UOM), Bagan Akun (COA) standar PSAK Indonesia.
  - **`Accounts` (`191` DT, `27` Submittable)**: Double-Entry `GL Entry`, `Payment Ledger Entry`, `Sales Invoice`, `Purchase Invoice`, `POS Invoice`, `Journal Entry`, `Payment Entry`, `Bank Transaction` & rekonsiliasi bank, `Period Closing Voucher`, laporan keuangan inti (Buku Besar, Neraca Saldo, Laba Rugi, Neraca, Arus Kas, Aging AR/AP).
  - **`Stock` (`76` DT, `15` Submittable)**: `Item`, `Warehouse`, `Stock Ledger Entry` (FIFO & Moving Average), `13` `Stock Entry Type`, `Material Request`, `Pick List`, `Delivery Note`, `Purchase Receipt`, `Serial and Batch Bundle`, `Stock Reconciliation`, `Landed Cost Voucher`, `Repost Item Valuation`.
  - **`Manufacturing` (`50` DT, `8` Submittable — Prioritas UMKM Produksi)**: `BOM` multi-level + biaya operasi (`Workstation`, `Operation`, `Routing`), `Production Plan`, `Work Order`, `Job Card`, mutasi bahan baku -> barang jadi & kalkulasi HPP produksi otomatis, laporan biaya & progres produksi.
  - **`Selling` (`20` DT) & `Buying` (`20` DT)**: Siklus O2C & P2P lengkap (`Quotation` -> `Sales Order` -> `Proforma Invoice`/`Delivery Note`/`Sales Invoice`; `RFQ` -> `Supplier Quotation` -> `Purchase Order` -> `Purchase Receipt`/`Purchase Invoice`) dengan mapper otomatis antar dokumen.
  - **`ERPNext Indonesia Localisation / CoreTax` (`16` DT + `80` Custom Field)**: Pengaturan pajak Indonesia, nomor faktur pajak, `VAT Output Metadata`, `Tax Invoice Exporter`, dan `Coretax XML Exporter` tervalidasi skema DJP.
  - **Cetak Dokumen Inti**: Format cetak PDF (Faktur Penjualan, Surat Jalan, PO, Slip Work Order, Faktur Pajak, Struk POS 58/80mm) & ekspor Excel `.xlsx`.
- **Kriteria Selesai (Gate 2)**:
  - Uji `proptest` `10.000` skenario akuntansi (`Debit == Kredit`), uji HPP manufaktur `BOM -> Work Order -> Stock Entry -> GL Entry`, uji validasi XML CoreTax DJP, serta alur operasional dibantu AI Agent lulus 100%.

### Fase 3 — Ekspansi Modul Operasional, Otomasi, & Penutupan Paritas (`28` Modul Tambahan)
- **Tujuan**: Melengkapi seluruh **35 modul aktif (`826` DocType)**, **`205` laporan**, **`72` format cetak**, **`88` scheduled job**, dan **`Flow Knowledge Base` (RAG SOP UMKM)**.
- **Ruang Lingkup**:
  - Modul operasional: `Assets` (`26` DT + penyusutan otomatis), `CRM` (`28` DT), `Projects` (`15` DT), `Subcontracting` (`13` DT — maklon keluar & masuk v16), `Quality Management` (`16` DT), `Support` (`11` DT), `Maintenance` (`5` DT), `Contacts`, `Regional`, `Bulk Transaction`, `EDI`.
  - Modul otomasi & analitik: `Workflow` kustom, `Automation` (`Auto Repeat`, `Assignment Rule`, `Milestone Tracker`), `Notification` & `Webhook`, `Email` SMTP, `Dashboard` (`9`), `Dashboard Chart` (`50`), `Number Card` (`60`), `Module Onboarding` (`9` modul / `69` langkah dalam Bahasa Indonesia), serta `Flow Knowledge Base` (RAG dokumen SOP lokal UMKM).
- **Kriteria Selesai (Gate 3)**:
  - 100% status paritas di `docs/09-Matriks-Paritas-dan-Ketertelusuran.md` berstatus terimplementasi & teruji.

### Fase 4 — Hardening, Packaging Installer Lintas OS, & Rilis Produksi v1.0
- **Tujuan**: Memastikan UMKM dapat memasang, mem-backup, memperbarui, dan mengoperasikan Countimo secara mandiri tanpa keahlian DevOps.
- **Ruang Lingkup**:
  - **Packaging Desktop Client (Tauri v2 Bundler)**:
    - Windows: `.msi` & `.exe` (NSIS) bertanda tangan digital (*code-signed*).
    - Linux: `.deb` & `.AppImage`.
    - macOS: `.dmg` universal (`aarch64` + `x86_64`).
  - **Packaging Server UMKM (`Countimo Server`)**:
    - Installer Windows (memasang Windows Service + PostgreSQL lokal terkonfigurasi otomatis + wizard pembuatan akun `Admin Server` pertama + wizard opsi Tunnel Online).
    - Paket Linux (`.deb` + `systemd` unit & profil Docker Compose opsional).
  - **Auto-Updater & Migrasi Aman**: Pembaruan desktop Tauri bertanda tangan; migrasi skema server otomatis didahului backup PostgreSQL otomatis sebelum upgrade.
  - **UAT Lapangan UMKM**: Uji coba end-to-end dengan skenario usaha manufaktur & dagang riil di PC RAM 4 GB.

---

## 3. Matriks Risiko Teknis & Strategi Mitigasi

| No | Risiko | Dampak | Probabilitas | Mitigasi Terencana |
|---:|---|---:|---:|---|
| **R1** | Generator skema (`countimo-codegen`) gagal menangani edge-case dari `826` DocType / `14.145` field | Tinggi | Sedang | **Spike Fase 0 pada 50 DocType paling kompleks** (`Sales Invoice`, `Work Order`, `BOM`, `Stock Entry`, `Account`, `Coretax XML Exporter`) sebelum skala penuh |
| **R2** | Selisih HPP manufaktur atau valuasi stok saat terjadi transaksi *backdated* / pembatalan parsial | Kritis | Sedang | Pisahkan `countimo-ledger`, `countimo-stock`, `countimo-manufacturing` sebagai crate Rust murni bertipe `Decimal` dengan `proptest` ribuan skenario acak + antrean `Repost Item Valuation` serial per item-gudang |
| **R3** | Perubahan aturan/skema XML DJP CoreTax Indonesia di masa depan | Tinggi | Tinggi | Isolasi seluruh spesifikasi XML CoreTax di crate tersendiri (`countimo-coretax`) berbasis versi skema (`v1`, `v2`) yang bisa diperbarui tanpa menyentuh inti akuntansi |
| **R4** | Halusinasi atau *prompt injection* pada AI Agent saat mengisi transaksi keuangan | Kritis | Tinggi | Penegakan *Zero-Trust RBAC* di server + **Signed Confirmation Token** wajib pada 8 tool sensitif + *untrusted data fence* pada teks OCR/PDF + *Kill-Switch* `Admin Server` |
| **R5** | Koneksi internet UMKM putus-putus saat karyawan akses online | Sedang | Tinggi | Retry idempoten dengan *idempotency key* pada seluruh mutasi API, penyimpanan draf sementara terenkripsi di client (*unsaved draft recovery*), dan koneksi ringan berbasis JSON terkompresi |
| **R6** | Kontaminasi lisensi GPLv3 dari ERPNext | Kritis | Rendah | Gerbang Clean-Room ketat (`ADR-008`), pemisahan folder `erpnext-harvest/` dari build, audit lisensi dependensi Rust/NPM (`cargo-deny`) |
