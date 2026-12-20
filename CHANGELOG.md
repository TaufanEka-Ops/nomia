# Changelog — Proyek **Countimo**

Seluruh perubahan dicatat secara kronologis sesuai gerbang validasi (*Phase Gates*) pada [docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md](./docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md).

---

## `[v0.4.4-phase-4-uat-readiness]` — 2026-12-20 (Fase 4: Kesiapan UAT & Rilis v1.0)

### Ditambahkan
- **Panduan UAT Lapangan UMKM**: [`docs/17-Panduan-UAT-Lapangan-UMKM.md`](./docs/17-Panduan-UAT-Lapangan-UMKM.md) berisi skenario dagang (A), manufaktur (B), uji wajib (C), uji PC RAM 4 GB, lembar temuan, kriteria lulus, dan lembar pengesahan.
- **Checklist Rilis v1.0**: [`docs/18-Checklist-Rilis-v1.0.md`](./docs/18-Checklist-Rilis-v1.0.md) dengan gerbang otomatis (A1–A7), paket & tanda tangan (B1–B7), UAT (C1–C10), serta langkah rilis v1.0.0. Versi tetap `0.1.0` sampai seluruh gerbang lulus.
- **Skrip cek kesiapan rilis**: [`scripts/release-readiness.sh`](./scripts/release-readiness.sh) memeriksa clean-room, codegen, format, clippy, build desktop, typecheck, tes, dan tes workspace (bila `DATABASE_URL` tersedia).
- **Tombol data contoh**: tombol **“Siapkan Data Contoh (COA PSAK, Pajak, Cetak)”** di Admin Server Console (`AdminServerConsole.tsx`) memanggil `POST /api/v1/setup/seed-indonesia-company` lewat `apiClient.admin.seedIndonesiaCompany`, dengan tes di [`authAdmin.test.tsx`](./apps/desktop/src/__tests__/authAdmin.test.tsx).

### Catatan verifikasi
- Gerbang otomatis dijalankan pada host pengembangan Linux dengan PostgreSQL 17 sementara: `scripts/release-readiness.sh` => **0 gagal, 0 skip** (A1–A7 lulus, termasuk 56 tes desktop dan pembuatan build).
- UAT lapangan, build Windows/macOS asli, code-signing/notarization, hosting `latest.json`, uji update antar-versi, install bersih lintas OS, uji LAN/Tunnel, dan benchmark PC RAM 4 GB masih harus dijalankan manual di luar host ini.
- NFR-002 (installer desktop <35 MB) belum terpenuhi untuk AppImage (~94 MB); keputusan dicatat di `docs/18`.

---

## `[v0.4.3-phase-4-auto-updater]` — 2026-12-20 (Fase 4: Auto-Updater Desktop Bertanda Tangan)

### Ditambahkan
- **Plugin updater resmi**: `tauri-plugin-updater` 2.14.1 di [`Cargo.toml`](./apps/desktop/src-tauri/Cargo.toml) + registrasi di [`lib.rs`](./apps/desktop/src-tauri/src/lib.rs); konfigurasi `plugins.updater` (`pubkey` minisign + endpoint manifest) dan `bundle.createUpdaterArtifacts = true` di [`tauri.conf.json`](./apps/desktop/src-tauri/tauri.conf.json).
- **Perintah Tauri updater**: [`commands/updater.rs`](./apps/desktop/src-tauri/src/commands/updater.rs) menyediakan `check_desktop_update`, `install_desktop_update` (unduh + verifikasi tanda tangan + pasang, emit progress), dan `restart_desktop_app`.
- **Panel UI**: [`UpdaterPanel.tsx`](./apps/desktop/src/components/UpdaterPanel.tsx) di menu Pengaturan → Pengalaman, dengan tes [`updater.test.tsx`](./apps/desktop/src/__tests__/updater.test.tsx).
- **Penandatanganan build**: skrip build Linux/Windows/macOS memakai `TAURI_SIGNING_PRIVATE_KEY` atau `.secrets/countimo-updater.key` (tidak masuk git) dan menyalin artefak updater + `.sig`.
- **Manifest rilis**: [`generate-update-manifest.mjs`](./scripts/generate-update-manifest.mjs) mengumpulkan artefak bertanda tangan + membuat `dist/updates/latest.json`.
- **Panduan**: [`docs/16-Sistem-Auto-Updater.md`](./docs/16-Sistem-Auto-Updater.md); README/docs/13/14/15 diperbarui.

### Catatan verifikasi
- Build desktop Linux berhasil menghasilkan `Countimo_0.1.0_amd64.deb.sig` dan `Countimo_0.1.0_amd64.AppImage.sig`; `generate-update-manifest.mjs` berhasil membuat `latest.json` bertanda tangan nyata. `cargo check --offline --locked` untuk desktop + `npm typecheck/test/build` (56 tes) lulus.
- Endpoint `https://updates.countimo.id/latest.json` masih perlu hosting statis; alur pembaruan lintas-versi belum diuji end-to-end karena membutuhkan dua rilis bertanda tangan + hosting manifest.
- Kunci privat updater lokal dibuat di `.secrets/countimo-updater.key` (gitignored); publiknya tertanam di `tauri.conf.json`.

---

## `[v0.4.2-phase-4-macos-universal]` — 2026-12-20 (Fase 4: Bundel macOS Universal)

### Ditambahkan
- **Konfigurasi bundel desktop macOS**: [`tauri.macos.conf.json`](./apps/desktop/src-tauri/tauri.macos.conf.json) menetapkan target `app` + `dmg` dan `minimumSystemVersion` 10.15.
- **Skrip build macOS**: [`build-desktop-macos.sh`](./scripts/build-desktop-macos.sh) memeriksa macOS + target Rust `aarch64-apple-darwin`/`x86_64-apple-darwin`, menjalankan typecheck/tes, build Tauri `universal-apple-darwin` dengan `CARGO_NET_OFFLINE=true`, menyalin DMG + checksum `.sha256` ke `dist/macos/`, serta mendeteksi variabel code-signing/notarization Apple (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`).
- **Panduan macOS**: [`docs/15-Panduan-Instalasi-macOS.md`](./docs/15-Panduan-Instalasi-macOS.md); README dan [`docs/13-Panduan-Instalasi-Linux-Native.md`](./docs/13-Panduan-Instalasi-Linux-Native.md) diperbarui.

### Catatan verifikasi
- Host pengembangan Linux tidak dapat membangun/menandatangani DMG macOS (membutuhkan Xcode tools, `lipo`, dan sertifikat Apple); artefak belum dibangun/di-uji di sini. Validasi yang dijalankan: parsing JSON konfigurasi Tauri, `cargo fmt/clippy`, unit test Rust, serta typecheck/tes/build desktop Linux.
- Auto-updater bertanda tangan dan UAT UMKM belum termasuk.

---

## `[v0.4.1-phase-4-windows-native]` — 2026-12-20 (Fase 4: Paket Windows Native)

### Ditambahkan
- **Konteks runtime Windows**: [`runtime_config.rs`](./crates/countimo-server/src/runtime_config.rs) membaca konfigurasi default dari `%ProgramData%\Countimo\countimo.env` pada Windows (Linux tetap `/etc/countimo/countimo.env`).
- **Bundel desktop Windows**: [`tauri.windows.conf.json`](./apps/desktop/src-tauri/tauri.windows.conf.json) menetapkan target `msi` + `nsis`, `upgradeCode` MSI tetap, NSIS `perMachine` dwibahasa (English + Indonesian), digest SHA-256, dan timestamp URL; [`build-desktop-windows.ps1`](./scripts/build-desktop-windows.ps1) menjalankan typecheck/tes, build offline, menyalin artefak + `.sha256` ke `dist/windows`, dan mendukung code-signing lewat `COUNTIMO_WINDOWS_CERT_THUMBPRINT`.
- **Installer server Windows**: [`countimo-server.nsi`](./packaging/windows/countimo-server.nsi) (installer NSIS + uninstaller, mempertahankan `ProgramData`), [`package-server-windows.ps1`](./scripts/package-server-windows.ps1), [`setup-wizard.ps1`](./packaging/windows/setup-wizard.ps1) (provisioning PostgreSQL lokal otomatis, pilihan mode Lokal/LAN/cloudflared/Tailscale, registrasi Windows Service, `doctor`/`migrate`/`bootstrap --issue-token`), [`CountimoService.cs`](./packaging/windows/CountimoService.cs) (wrapper Windows Service), dan [`countimo.env.example`](./packaging/windows/countimo.env.example).
- **Panduan Windows**: [`docs/14-Panduan-Instalasi-Windows-Native.md`](./docs/14-Panduan-Instalasi-Windows-Native.md); README dan [`docs/13-Panduan-Instalasi-Linux-Native.md`](./docs/13-Panduan-Instalasi-Linux-Native.md) diperbarui.

### Catatan verifikasi
- Host pengembangan Linux tidak memiliki target Rust Windows, NSIS, .NET Framework `csc.exe`, maupun sertifikat code-signing; artefak `.msi`/`.exe` Windows belum dibangun/di-uji di sini. Validasi yang dijalankan: parsing JSON konfigurasi Tauri, `cargo fmt/check/clippy`, tes Rust, serta typecheck/tes/build desktop Linux.
- Autoupdater bertanda tangan, bundel macOS, dan UAT UMKM belum termasuk.

---

## `[v0.4.0-phase-4-linux-native]` — 2026-12-20 (Fase 4: Hardening Runtime & Paket Linux Native)

### Ditambahkan
- **Konfigurasi runtime server** [`crates/countimo-server/src/runtime_config.rs`](./crates/countimo-server/src/runtime_config.rs): berkas `countimo.env` (`/etc/countimo/countimo.env` atau `COUNTIMO_CONFIG`), override environment, validasi boolean/angka, ringkasan DB tanpa password.
- **CLI operasional** [`crates/countimo-server/src/main.rs`](./crates/countimo-server/src/main.rs): `serve`, `doctor`, `migrate`, `backup`, `restore --yes`, `bootstrap`, `version`, graceful shutdown SIGTERM/Ctrl-C, scheduler interval dari konfigurasi.
- **Migrasi aman** [`crates/countimo-server/src/migration.rs`](./crates/countimo-server/src/migration.rs): deteksi migrasi tertunda, backup PostgreSQL otomatis sebelum migrasi, migrasi dibatalkan bila backup gagal.
- **Paket server Linux native**: [`scripts/package-server-deb.sh`](./scripts/package-server-deb.sh), unit systemd [`packaging/linux/countimo-server.service`](./packaging/linux/countimo-server.service), konfigurasi contoh [`packaging/linux/countimo.env.example`](./packaging/linux/countimo.env.example), panduan [`docs/13-Panduan-Instalasi-Linux-Native.md`](./docs/13-Panduan-Instalasi-Linux-Native.md).
- **Konfigurasi bundel desktop Linux**: target `deb` + `appimage` di [`apps/desktop/src-tauri/tauri.conf.json`](./apps/desktop/src-tauri/tauri.conf.json) dan skrip [`scripts/build-desktop-linux.sh`](./scripts/build-desktop-linux.sh).

### Diperbaiki
- **Validasi item ber-serial/batch**: [`lifecycle.rs`](./crates/countimo-server/src/lifecycle.rs) kini menolak posting item yang ber-flag `has_serial_no`/`has_batch_no` tanpa `serial_no`/`batch_no` (atau `serial_and_batch_bundle`), serta menolak rekonsiliasi stok untuk item ber-trace; tes regresi `tracked_items_require_serial_and_batch_traces` di [`m2_stock_subflows_pg16.rs`](./crates/countimo-server/tests/m2_stock_subflows_pg16.rs).
- **Sisa pembulatan biaya tambahan & `SEQ_STRIDE`**: [`posting.rs`](./crates/countimo-stock/src/posting.rs) mengalokasikan sisa pembagian biaya tambahan ke slice serial terakhir sehingga total alokasi persis sama dengan biaya baris, dan `line_seq` memakai bit-packing `(idx << 32) | offset` tanpa konstanta stride; tes `serial_additional_cost_preserves_total_with_remainder` di [`tests.rs`](./crates/countimo-stock/src/tests.rs).
- **Classifier error basis data 4xx**: [`error.rs`](./crates/countimo-server/src/error.rs) memetakan pelanggaran integritas (`23502`/`23503`/`23514`/`22P02`/`22001`/`22003`) ke `422` dan serialization/deadlock (`40001`/`40P01`) ke `409`; unit test `database_error_codes_classify_to_4xx`.
- **Total laporan memakai Decimal checked**: [`reports_routes.rs`](./crates/countimo-server/src/reports_routes.rs) mengganti seluruh penjumlahan/pengurangan/perkalian/pembagian Decimal pada laporan dengan operasi checked yang mengembalikan error alih-alih overflow.
- **Format cetak kustom**: [`print_routes.rs`](./crates/countimo-server/src/print_routes.rs) memuat override layout JSON dari `doc_print_format.format_data` (dinormalisasi per DocType) dengan fallback preset bawaan; diuji di [`m2_print_routes_pg16.rs`](./crates/countimo-server/tests/m2_print_routes_pg16.rs).
- **Desktop (presisi, aksesibilitas, scaffolding, bundle)**: `compareDecimal` di [`domainViewUtils.ts`](./apps/desktop/src/components/domainViewUtils.ts) sekarang eksak tanpa pembulatan 2 desimal dan `formatNumber` menampilkan hingga 4 desimal; `aria-label` POS diberi nomor baris; `ReportViewer`/`PrintPreview`/`BankReconcileView`/`ManufacturingProgressView`/`PosView` memakai komponen bersama `Phase3Shared`; [`vite.config.ts`](./apps/desktop/vite.config.ts) menambahkan `manualChunks` sehingga seluruh chunk <500 kB.
- **Tes smoke P5 membersihkan data**: [`m2_submittable_smoke_pg16.rs`](./crates/countimo-server/tests/m2_submittable_smoke_pg16.rs) berjalan pada database scratch yang langsung dihapus setelah selesai.
- **Bootstrap Tier 0 memakai jalur migrasi aman**: `countimo-server bootstrap` kini melewati helper migrasi yang sama dengan `serve`/`migrate` sehingga backup pra-migrasi dibuat lebih dulu dan kegagalan backup membatalkan migrasi; ditambah tes integrasi CLI `cli_bootstrap_creates_premigration_backup` di [`crates/countimo-server/tests/m4a_runtime_migration_pg16.rs`](./crates/countimo-server/tests/m4a_runtime_migration_pg16.rs).
- **Paket `.deb` menyiapkan PostgreSQL lokal**: `postinst` kini idempoten membuat role `countimo` + database `countimo_dev` dan mengisi `DATABASE_URL` dengan password acak saat `countimo.env` baru dibuat (bila PostgreSQL lokal tersedia), dengan fallback panduan manual `createuser`/`createdb`; README di dalam paket dan [`docs/13-Panduan-Instalasi-Linux-Native.md`](./docs/13-Panduan-Instalasi-Linux-Native.md) diperbarui.
- **Bundel desktop Linux dapat dibangun offline & terverifikasi**: sumber MIT `version-compare` 0.2.1 di-vendor di [`apps/desktop/src-tauri/vendor/version-compare`](./apps/desktop/src-tauri/vendor/version-compare) dengan `[patch.crates-io]` di [`apps/desktop/src-tauri/Cargo.toml`](./apps/desktop/src-tauri/Cargo.toml); `@tauri-apps/cli` 2.13.1 ditambahkan sebagai devDependency; [`scripts/build-desktop-linux.sh`](./scripts/build-desktop-linux.sh) memakai CLI lokal, menjalankan `CARGO_NET_OFFLINE=true`, serta menyalin artefak + `.sha256` ke `dist/linux/`.

### Verifikasi Fase 4 (Linux native)
- `cargo fmt --all -- --check`, `cargo clippy --offline --workspace --all-targets -- -D warnings`: lulus.
- `cargo test --offline --workspace`: seluruh tes lulus, termasuk `m4a_runtime_migration_pg16` (backup pra-migrasi + blokir migrasi saat backup gagal).
- `countimo-server doctor`: `[OK]` spesifikasi 826 DocType, direktori backup, PostgreSQL terhubung, 0 migrasi tertunda.
- `scripts/package-server-deb.sh`: menghasilkan `dist/linux/countimo-server_0.1.0_amd64.deb` (~6.9 MB) + `.sha256`; isi paket diverifikasi (`/usr/bin/countimo-server`, unit systemd, specs, config contoh).
- Desktop: `npm run typecheck`, `npm test` (54 tes), `npm run build`: lulus.
- `scripts/build-desktop-linux.sh`: menghasilkan `dist/linux/Countimo_0.1.0_amd64.deb` (~7.1 MiB) dan `dist/linux/Countimo_0.1.0_amd64.AppImage` (~93.9 MiB) beserta `.sha256`; `dpkg-deb -I` dan ekstrak isi paket diverifikasi.
- `cargo check --offline --locked --manifest-path apps/desktop/src-tauri/Cargo.toml`: lulus (dengan `version-compare` vendored).
- **Belum diverifikasi**: installer Windows, macOS, auto-updater bertanda tangan, dan UAT lapangan UMKM (di luar increment Linux native ini).

---

## `[v0.3.2-phase-3]` — 2026-12-20 (Fase 3: Ekspansi Operasional Lengkap)

### Ditambahkan
- **Penutupan lifecycle posting (3-0)**: [`ledger_lifecycle_routes.rs`](./crates/countimo-server/src/ledger_lifecycle_routes.rs) dan [`manufacturing_lifecycle_routes.rs`](./crates/countimo-server/src/manufacturing_lifecycle_routes.rs) menyambungkan `journal_entry`, `payment_entry`, `sales_invoice`, `purchase_invoice`, `period_closing_voucher`, `work_order`, dan `job_card` ke `POST /api/v1/docs/{slug}/{name}/submit` dan `/cancel`; tes [`m3_0_posting_lifecycle_pg16.rs`](./crates/countimo-server/tests/m3_0_posting_lifecycle_pg16.rs).
- **Workflow & otomasi terjadwal (3-D)**: [`workflow_transition_routes.rs`](./crates/countimo-server/src/workflow_transition_routes.rs) (transisi state, role, `SafeExpr`) dan [`automation_runner.rs`](./crates/countimo-server/src/automation_runner.rs) (drain job `FOR UPDATE SKIP LOCKED`, log eksekusi, loop scheduler); tes [`m3d_workflow_automation_pg16.rs`](./crates/countimo-server/tests/m3d_workflow_automation_pg16.rs).
- **Aset tetap & penyusutan (3-A)**: [`assets_lifecycle_routes.rs`](./crates/countimo-server/src/assets_lifecycle_routes.rs) dengan jadwal penyusutan Straight Line/Double Declining Balance, lifecycle `asset`/`asset_movement`/`asset_value_adjustment`/`asset_capitalization`/`asset_repair`, dan posting GL; tes [`m3a_assets_depreciation_pg16.rs`](./crates/countimo-server/tests/m3a_assets_depreciation_pg16.rs).
- **Subkontrak/maklon (3-B)**: [`subcontracting_lifecycle_routes.rs`](./crates/countimo-server/src/subcontracting_lifecycle_routes.rs) untuk order maklon, transfer bahan, dan penerimaan barang jadi tervaluasi; tes [`m3b_subcontracting_pg16.rs`](./crates/countimo-server/tests/m3b_subcontracting_pg16.rs).
- **CRM, proyek, pemeliharaan, kualitas**: [`operational_lifecycle_routes.rs`](./crates/countimo-server/src/operational_lifecycle_routes.rs), [`quality_management_routes.rs`](./crates/countimo-server/src/quality_management_routes.rs), serta perluasan `MapperSpec`; tes [`m3c_operational_modules_pg16.rs`](./crates/countimo-server/tests/m3c_operational_modules_pg16.rs) dan [`m3f_quality_management_pg16.rs`](./crates/countimo-server/tests/m3f_quality_management_pg16.rs).
- **Submittable lanjutan (3-E)**: [`extended_accounting_lifecycle_routes.rs`](./crates/countimo-server/src/extended_accounting_lifecycle_routes.rs) menutup Submittable Fase 2 yang tersisa (smoke `61/61 ok`); tes [`m3e_extended_submittables_pg16.rs`](./crates/countimo-server/tests/m3e_extended_submittables_pg16.rs).
- **Messaging, kontak, regional, bulk, EDI**: [`messaging_routes.rs`](./crates/countimo-server/src/messaging_routes.rs) (antrean SMTP, notifikasi, webhook) dan [`operational_extra_routes.rs`](./crates/countimo-server/src/operational_extra_routes.rs); tes [`m3g_messaging_pg16.rs`](./crates/countimo-server/tests/m3g_messaging_pg16.rs) dan [`m3h_contacts_regional_bulk_edi_pg16.rs`](./crates/countimo-server/tests/m3h_contacts_regional_bulk_edi_pg16.rs).
- **Dashboard, onboarding, Knowledge Base**: [`analytics_onboarding_routes.rs`](./crates/countimo-server/src/analytics_onboarding_routes.rs) dan [`knowledge_base_routes.rs`](./crates/countimo-server/src/knowledge_base_routes.rs); tes [`m3i_analytics_onboarding_pg16.rs`](./crates/countimo-server/tests/m3i_analytics_onboarding_pg16.rs) dan [`m3j_knowledge_base_pg16.rs`](./crates/countimo-server/tests/m3j_knowledge_base_pg16.rs).
- **Handler job terjadwal nyata (3-K)**: [`automation_runner.rs`](./crates/countimo-server/src/automation_runner.rs); tes [`m3k_scheduled_jobs_pg16.rs`](./crates/countimo-server/tests/m3k_scheduled_jobs_pg16.rs).
- **Cetak operasional & laporan terkelompok (3-L/3-M)**: preset cetak Fase 3 di [`presets.rs`](./crates/countimo-print/src/presets.rs), rute cetak, dan [`report_engine.rs`](./crates/countimo-server/src/report_engine.rs); tes [`m3l_phase3_print_pg16.rs`](./crates/countimo-server/tests/m3l_phase3_print_pg16.rs) dan [`m3m_reports_engine_pg16.rs`](./crates/countimo-server/tests/m3m_reports_engine_pg16.rs).
- **Desktop Fase 3 (3-N)**: view [`apps/desktop/src/components/phase3/`](./apps/desktop/src/components/phase3/) tersambung ke API nyata lewat [`apiClient.ts`](./apps/desktop/src/engine/apiClient.ts), dengan 54 tes Vitest [`phase3Views.test.tsx`](./apps/desktop/src/__tests__/phase3Views.test.tsx).

### Diperbaiki
- **Backup PG16**: [`backup.rs`](./crates/countimo-server/src/backup.rs) menoleransi `transaction_timeout` dari `pg_dump` 17 saat restore ke PostgreSQL 16.
- **Subkontrak**: fallback akun beban perusahaan untuk biaya jasa subkontrak.

### Verifikasi Gate 3
- Audit paritas [`docs/09-Matriks-Paritas-dan-Ketertelusuran.md`](./docs/09-Matriks-Paritas-dan-Ketertelusuran.md) ditutup dengan **0 Backlog** pada laporan (205), format cetak (72), dan job terjadwal (88).
- Ringkasan audit: Submittable Fase 2 `61/61 ok`; laporan `87` terimplementasi + `87` adaptasi + `31` drop; format cetak `12` terimplementasi + `45` adaptasi + `15` drop; job terjadwal `36` terimplementasi + `26` adaptasi + `26` drop.
- Desktop Fase 3: 54 tes Vitest lulus.

---

## `[v0.3.1-phase-2-gap-closure]` — 2026-12-17 (Penutupan Gap Operasional & Review Fase 2)

### Ditambahkan
- **Tes smoke Submittable Fase 2** [`crates/countimo-server/tests/m2_submittable_smoke_pg16.rs`](./crates/countimo-server/tests/m2_submittable_smoke_pg16.rs): menurunkan 61 DocType `submittable` modul Fase 2 langsung dari `specs/doctypes/*.json` (Accounts 27, Buying 4, ERPNext Indonesia Localisation 2, Manufacturing 8, Selling 4, Setup 1, Stock 15), lalu untuk tiap DocType mencoba draf create → submit → cancel lewat router HTTP nyata dan mengklasifikasikan hasilnya secara jujur (`ok`, `needs_payload`, `needs_seed`, `unsupported`).
- **Apendiks status implementasi** di [`docs/09-Matriks-Paritas-dan-Ketertelusuran.md`](./docs/09-Matriks-Paritas-dan-Ketertelusuran.md): tabel 61 DocType + ringkasan kategori.
- **Endpoint rekonsiliasi bank terotorisasi** `POST /api/v1/bank-transactions/{name}/reconcile`: memperbarui status `Reconciled`/`Unreconciled` beserta `allocated_amount`/`unallocated_amount` pada `Bank Transaction` draf maupun `Submitted` (`docstatus = 1`).
- **Lifecycle generik Submittable non-posting** pada `POST /api/v1/docs/{slug}/{name}/submit` dan `/cancel`: mencakup dokumen kontrak/perencanaan/resep (`sales_order`, `purchase_order`, `quotation`, `supplier_quotation`, `request_for_quotation`, `proforma_invoice`, `material_request`, `pick_list`, `production_plan`, `bom`, `bank_transaction`, dll.) dengan `FOR UPDATE`, RLS, `Authorization Rule`, dan stempel `modified_by`, serta delegasi `pos_invoice` ke engine POS.

### Hasil cakupan (bukti otomatis, bukan klaim)
- Smoke tanpa payload khusus: Total 61 | `ok` 9 | `needs_payload` 45 | `needs_seed` 0 | `unsupported` 7 (`0` `unexpected`).
- Voucher stok (`delivery_note`, `purchase_receipt`, `stock_entry`, `stock_reconciliation`, `landed_cost_voucher`), `pos_invoice`, serta 25 Submittable non-posting berjalan end-to-end lewat endpoint lifecycle; voucher buku besar/manufaktur yang belum tersambung HTTP ditolak eksplisit (`422`) agar tidak pernah berstatus `docstatus = 1` tanpa jurnal.

### Diperbaiki
- **C1 & I6 (Lifecycle Atomik & Penutupan Bypass `docstatus`)**: transisi `docstatus` via `PUT /api/v1/docs/{slug}/{name}` diblokir (`422`); bypass SQL mentah di `ai_gate::transition_doc_status` ditutup; `submit_stored_document` & `cancel_stored_document` disatukan dalam satu `AuthorizedTx` (`SELECT ... FOR UPDATE` → engine → update `docstatus`); `App.tsx` memakai `POST .../submit` dan menyimpan identitas draf saat `createDoc` berhasil untuk mencegah draf ganda ketika retry.
- **C2 & I5a (Jadwal Pajak Mapper & RLS)**: mapper O2C/P2P kini menghitung ulang pajak (`On Net Total`, `Actual`, pajak berantai, PPN inklusif `included_in_print_rate = true`, dan potongan `Deduct`) melalui `countimo_ledger::compute_invoice_schedule` tanpa penghitungan ganda, serta memuat header ber-RLS sebelum `ensure_no_discounts` sehingga dokumen lintas company selalu mengembalikan `404`.
- **K1, K2, I5b, I5c (POS Server-Side Totals, Diskon Baris, & Retry UI)**: `submit_pos_invoice` menghitung ulang `total`, `net_total`, `total_taxes_and_charges`, `discount_amount` (termasuk diskon baris & `additional_discount_percentage`), dan `grand_total` di sisi server, melewati mutasi stok untuk item jasa (`is_stock_item = FALSE`), mendukung split payment + validasi `account_for_change_amount`, serta `PosView` memanggil `updateDoc` sebelum retry submit.
- **I1 (Policy Gate RBAC Route Fase 2)**: `ensure_policy` (`DocPerm`) dipasang pada laporan keuangan (`gl_entry`), laporan HPP/progres manufaktur (`bom`/`work_order`), route CoreTax NSFP & batch XML, seeder perusahaan Indonesia, dan upload logo perusahaan.
- **I2 (Validasi & Advisory Lock Serial Lintas Gudang)**: `ensure_serials_available` memvalidasi ketersediaan serial/batch keluar pada seluruh purpose `StockEntry` (termasuk `MaterialTransfer`/`Manufacture`) dan mengunci `(company, item_code, serial_no)` secara deterministik untuk mencegah duplikasi penerimaan paralel lintas gudang.
- **I3 & I4 (Cetak `Sales Invoice`, Rekonsiliasi Bank, & Progres WO Multi-Operasi)**: `load_print_source` mendukung `sales_invoice` dan `purchase_order`; `BankReconcileView` memakai endpoint rekonsiliasi terotorisasi; `work_order_progress` memakai `MIN` dari penyelesaian per operasi pada `wo.docstatus = 1` dan `jc.docstatus = 1` serta Desktop memakai aritmetika desimal `BigInt` tanpa float.

### Verifikasi
- `cargo fmt --all -- --check`: exit `0` (`0` diff).
- `cargo run --offline -p countimo-codegen -- --specs-dir specs --out-root . check`: `826/826 DocType up-to-date, 0 drift, 0 errors`.
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: `0` warning/error.
- `cargo deny --offline --target x86_64-unknown-linux-gnu check licenses`: `licenses ok` (3 peringatan *allowance* tak terpakai, non-blocking).
- `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump COUNTIMO_PG_RESTORE_BIN=/nonexistent/pg_restore cargo test --offline --workspace`: `195 passed, 0 failed` di seluruh 11 crate workspace.
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline`: `2 passed, 0 failed`.
- `npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop run test && npm --prefix apps/desktop run build`: exit `0` (`7` berkas / `44` tes Vitest lulus, `vite build` sukses).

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
