# Laporan Evaluasi & Code Review Menyeluruh Fase 2 Countimo

- **Tanggal Review:** 2026-12-15 / 2026-12-16
- **Base (`main`):** `73eb4dd` (`20` commit ahead `origin/main`, working tree memiliki modifikasi uncommitted)
- **Branch Gap-Closure:** `fase-2-gap-closure` @ `ea82f2d` (`16` commit P0–P5)
- **Target Review (`HEAD` Worktree):** `fix/k1-k2-i1` @ `b166b93` (`18` commit di atas `main`, `2` commit K1–I4 di atas `ea82f2d`)
- **Mode Review:** 100% Read-Only terhadap repo kode & mandiri tanpa sub-agent

> [!WARNING]
> **Verdict Eksekutif**
> - **Fase 2 Penuh ([11-Roadmap-Implementasi-dan-Rilis-Desktop.md](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md#L42-L54)):** **BELUM SELESAI OPERASIONAL PENUH.** Kelima crate engine domain murni sudah solid dan lulus `10.000` skenario `proptest`, tetapi integrasi HTTP/UI baru mencakup `4/61` Submittable pada lifecycle generik (`delivery_note`, `purchase_receipt`, `stock_entry`, `stock_reconciliation`), `landed_cost_voucher`, `1` rute khusus `pos_invoice`, `12` mapper draft + `1` aksi `Production Plan`, `8` laporan, dan `5` layar domain Desktop.
> - **Merge Increment `v0.3.1-phase-2-gap-closure` (`fix/k1-k2-i1` @ `b166b93` → `main` @ `73eb4dd`):** **BELUM SIAP MERGE (`Ready to merge: With fixes`).** Seluruh suite tes lulus segar (`187` workspace + `2` Tauri + `44` Vitest), namun ditemukan **2 temuan Critical** (`C1`, `C2`) dan **6 temuan Important** (`I1`–`I6`), `cargo fmt --check` gagal pada `8` berkas Rust, `CHANGELOG.md` belum disinkronkan dengan `0243e94..b166b93`, serta working tree `main` kotor sehingga `git merge` akan gagal sebelum dibersihkan.

---

## Bagian I — Ringkasan Bahasa Sederhana & Relevansi terhadap ERPNext

### 1. Apa Saja yang SUDAH Dikerjakan?
1. **Seluruh Formulir Data & Tampilan Dasar (100% kerangka target desktop)**
   - Semua **826 jenis formulir/tabel** (Barang, Pelanggan, Pemasok, Gudang, Akun Keuangan, Faktur, BOM, dll.) beserta **14.145 kolom** sudah otomatis terbentuk di database PostgreSQL 16 dan dapat dibuka, diisi, dicari, serta disimpan dalam Bahasa Indonesia.
2. **Keamanan Sekelas Perusahaan & Asisten AI**
   - Login aman, pembagian hak akses **52 jabatan (Role)**, pemisahan data antar-cabang/perusahaan (RLS), backup database, serta **AI Agent di dalam aplikasi** (`25` tool) dengan konfirmasi pengguna.
3. **"Mesin Hitung" Inti di Belakang Layar**
   - **Akuntansi (`countimo-ledger`)**: hitung debit-kredit otomatis (diuji `10.000` skenario acak tanpa selisih).
   - **Gudang/Stok (`countimo-stock`)**: hitung nilai barang masuk-keluar (FIFO & Moving Average), cegah stok minus saat transaksi bersamaan, lacak nomor seri & batch, serta hitung ulang otomatis transaksi tanggal mundur (*backdated*).
   - **Pabrik/Manufaktur (`countimo-manufacturing`)**: hitung resep bahan baku bertingkat (BOM), biaya mesin/operator, barang rusak/susut, hingga ketemu **HPP (Harga Pokok Produksi)**.
   - **Pajak Indonesia (`countimo-coretax`)**: kelola nomor seri faktur pajak (NSFP) dan ekspor XML sesuai aturan CoreTax DJP (termasuk PPN DPP Nilai Lain `11/12`).
   - **Mesin Cetak (`countimo-print`)**: buat PDF dokumen, struk kasir thermal `58mm`/`80mm`, dan ekspor Excel/CSV.
4. **Alur yang Sudah Hidup dari Ujung ke Ujung (End-to-End)**
   - **Kasir (POS)**: pilih barang → bayar (bisa split payment tunai + kartu/transfer) → hitung kembalian & pajak → stok berkurang & jurnal tercatat → keluar PDF struk kasir.
   - **Keluar-Masuk Gudang**: Terima Barang, Surat Jalan, Mutasi Stok, dan Stok Opname sudah masuk ke kartu stok & jurnal.
   - **Salin Dokumen Otomatis (`12` alur + `1` Rencana Produksi)**: mis. Penawaran → Pesanan Penjualan → Surat Jalan → draf Faktur, atau Rencana Produksi → draf Perintah Kerja.
   - **`8` Laporan Utama**: Buku Besar, Neraca Saldo, Laba Rugi, Neraca, Arus Kas, Umur Utang/Piutang, Biaya Produksi, dan Progres Produksi.

### 2. Apa Saja yang BELUM Dikerjakan?
1. **Menyambungkan Tombol "Submit" untuk Dokumen Keuangan & Produksi Utama**
   - Mesin hitung sudah ada di belakang layar, tetapi **belum disambungkan ke tombol Submit server/aplikasi** untuk: **Faktur Penjualan biasa (non-POS), Faktur Pembelian, Jurnal Umum, Bukti Pembayaran, Tutup Buku, Perintah Kerja Produksi (Work Order), dan Kartu Kerja (Job Card)**. Baru `5–6` dari `61` dokumen transaksi Fase 2 yang benar-benar memposting pembukuan penuh lewat HTTP.
2. **Memperbaiki Bug Penting pada Fitur yang Baru Dibuat**
   - Tombol *"Simpan & Submit"* di form umum masih menandai dokumen "Sudah Disubmit" tanpa menjalankan mesin pembukuan (`C1`).
   - Salin dokumen otomatis belum mendukung diskon dan masih salah menjumlah jika harga sudah termasuk pajak / PPN inklusif (`C2`).
   - Layar *Cetak Faktur Penjualan* dan tombol *Cocokkan Rekonsiliasi Bank* di Desktop masih gagal `422` terhadap server asli (`I3`).
   - Pembatasan jabatan per Role belum dipasang di route baru laporan, CoreTax, seeder akun, dan upload logo (`I1`).
3. **Kenyamanan Operasional Desktop (Sisa Langkah 6)**
   - Cetak langsung sekali klik ke printer kasir fisik (`print_escpos_raw` di Tauri), editor visual kop surat/faktur, panel ekspor CoreTax di Desktop, tombol aksi lanjutan pada form dokumen, indikator antrean hitung ulang stok, dan tombol ekspor laporan ke Excel (`.xlsx`).
4. **Modul Ekspansi & Installer Siap Pakai (Target Fase 3 & Fase 4)**
   - Modul Aset Tetap (penyusutan), CRM, Proyek, Jasa Maklon/Subkontrak, Servis/Garansi, Notifikasi Email/Otomasi, serta installer `.exe` / `.msi` / `.deb` / `.dmg`.

### 3. Persentase Relevansi & Kesetaraan terhadap ERPNext v16

Berdasarkan inventaris resmi di [09-Matriks-Paritas-dan-Ketertelusuran.md](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/docs/09-Matriks-Paritas-dan-Ketertelusuran.md#L10-L18):

| Dimensi Perbandingan vs ERPNext v16 | Angka Nyata di Countimo | Persentase vs ERPNext | Makna Praktis |
|---|---|---:|---|
| **Kelengkapan Tabel, Kolom & Menu** | `826 / 882` DocType (`56` sengaja di-drop karena CMS Website/Portal) & `14.145 / 14.683` kolom | **~93,7%** *(100% target desktop)* | Struktur penyimpanan datanya hampir seluruhnya setara ERPNext. |
| **Alat Bantu AI & Keamanan Jabatan** | `25 / 25` Flow Tools + `52` Role + kontrol RLS/Ed25519 | **100%** | Setara jumlah tool, dengan arsitektur keamanan desktop yang lebih ketat. |
| **"Otak" / Rumus Hitung Inti UMKM** | Akuntansi, Stok, HPP Pabrik, Kasir, Cetak, + CoreTax DJP | **~65% – 70%** | Rumus inti tersulit sudah selesai di level crate Rust; CoreTax DJP lebih relevan untuk Indonesia. |
| **Transaksi Resmi Hidup End-to-End (Submit → Buku Besar/Stok)** | `6 / 78` Submittable total ERPNext (`6 / 61` target Fase 2) | **~8% – 10%** | Titik gap terbesar saat ini adalah penyambungan tombol *Submit* ke mesin hitung. |
| **Laporan** | `8 / 205` laporan ERPNext | **~3,9% jumlah** *(~60% nilai harian UMKM)* | Secara kuantitas baru sedikit, namun sudah mencakup 8 laporan keuangan & produksi paling pokok. |
| **Format Cetak & Tugas Terjadwal** | `8 / 72` format cetak (`11,1%`) & `1 / 88` scheduled job (`1,1%`) | **~5% – 11%** | Baru mencakup format cetak inti & worker hitung ulang nilai stok mundur. |
| **Kesimpulan Kesiapan Fungsional Keseluruhan** | Terhadap **ERPNext v16 penuh**: **~30% – 35%** | Terhadap **kebutuhan UMKM Indonesia**: fondasi **~55% – 60%**, siap pakai hari ini **~25% – 30%** | Butuh penyambungan endpoint *Submit* faktur/jurnal/produksi dan perbaikan bug review agar melonjak siap operasional. |

---

## Bagian II — Verifikasi Teknis & Code Review Mendalam (`b166b93`)

### 1. Kekuatan Implementasi (*Strengths*) & *Declined to Judge*

**Kekuatan Implementasi:**
- **Pure-Rust Domain Crates (ADR-0004):** `countimo-ledger`, `countimo-stock`, `countimo-manufacturing`, `countimo-coretax`, dan `countimo-print` bebas `sqlx`, memakai `rust_decimal`, dan diuji dengan `proptest` `10.000` skenario.
- **Perbaikan `0243e94..b166b93` (K1/K2/I1/I2):** Rekomputasi `invoice_grand_total` server-side pada POS ([pos_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/pos_routes.rs#L465-L490)), skip item non-stok (`is_stock_item = FALSE`), penghapusan round-trip `f64` lewat `BigInt` scaled decimal di [domainViewUtils.ts](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/domainViewUtils.ts#L18-L156), serta migrasi `0042` (`hour_rate` nullable vs `0` eksplisit) bekerja akurat.
- **Kejujuran Dokumentasi Increment:** [CHANGELOG.md](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/CHANGELOG.md#L7-L29), [README.md](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/README.md#L9-L11), dan apendiks [09-Matriks-Paritas-dan-Ketertelusuran.md](file:///home/cyclone/.local/share/opencode/worktree/f76042/docs/09-Matriks-Paritas-dan-Ketertelusuran.md) jujur menyatakan cakupan `4/61` sebagai *gap-closure increment*, bukan klaim Fase 2 tuntas.

**Dipertimbangkan & Disisihkan (*Declined to Judge*):**
1. `28` modul ekspansi Fase 3 (`Assets`, `CRM`, `Projects`, `Subcontracting`, `Workflow`, RAG SOP) — di luar scope Fase 2 pada `docs/11`.
2. Packaging installer lintas OS (`.msi`, `.deb`, `.AppImage`, `.dmg`, auto-updater) — scope Fase 4 pada `docs/11`.
3. `3` warning `unmatched license allowance` di [deny.toml](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/deny.toml#L10-L19) — non-blocking dan patuh ADR-008.

---

### 2. Tabel Verifikasi Klaim & Gate Nyata (`b166b93`)

| Gate / Klaim | Klaim di `CHANGELOG.md` (`b166b93`) | Hasil Eksekusi Segar (PG 16.16) | Status |
|---|---|---|---|
| Clean-Room `git ls-files erpnext-harvest/ \| wc -l` | `0` | `0` | **LULUS** |
| `countimo-codegen check` | `826/826 DocType up-to-date, 0 drift, 0 errors` | `826/826 DocType up-to-date, 0 drift, 0 errors` (exit `0`) | **LULUS** |
| `cargo clippy --offline --workspace --all-targets -- -D warnings` | `0` warning/error | `0` warning/error (exit `0`) | **LULUS** |
| `cargo fmt --all -- --check` | *(tidak tercantum di entri v0.3.1)* | **Exit `1`** — diff format pada `8` berkas Rust | **GAGAL** |
| `cargo deny --offline --target x86_64-unknown-linux-gnu check licenses` | `licenses ok` (3 warning non-blocking) | `licenses ok` (3 warning non-blocking, exit `0`) | **LULUS** |
| `cargo test --offline --workspace` (`COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump`) | `182 passed, 0 failed` | **`187 passed, 0 failed, 0 ignored`** (`27s`, seluruh 11 crate) | **LULUS (Drift +5)** |
| `s1a_3_backup_manager_real_sha256_verification` | Lulus dgn backend container PG16 | **Lulus**; `git diff 73eb4dd..b166b93` pada `backup.rs` & `s1a_auth_rbac_pg16.rs` = `0` baris (**pre-existing**) | **LULUS** |
| Smoke 61 Submittable (`m2_submittable_smoke_pg16`) | `total 61 \| ok 4 \| needs_payload 45 \| needs_seed 0 \| unsupported 12` | `total 61 \| ok 4 \| needs_payload 45 \| needs_seed 0 \| unsupported 12` (`0` unexpected, `0.84s`) | **LULUS** |
| Schema `doc_bom_operation.hour_rate` pasca-`0042` | Nullable, tanpa `DEFAULT 0` | `is_nullable = YES`, `column_default = NULL` di PostgreSQL `16.16` | **LULUS** |
| Tauri (`apps/desktop/src-tauri`) | `2 passed, 0 failed` | `2 passed, 0 failed` (`0.03s`) | **LULUS** |
| Desktop `npm run typecheck` (`tsc --noEmit`) | exit `0` | exit `0` | **LULUS** |
| Desktop `npm run test` (Vitest) | `7 berkas / 37 tes lulus` | **`7 passed` berkas / `44 passed` tes** (`3.47s`) | **LULUS (Drift +7)** |
| Desktop `npm run build` (`vite build`) | sukses | Sukses (`2035` modul, `1.94s`; warning chunk utama `889.73 kB` > `500 kB`) | **LULUS** |

---

### 3. Evaluasi Diff `ea82f2d..b166b93` (`K1`–`I4`)

| Kode | Commit | Perubahan | Bukti Kode & Tes | Penilaian |
|---|---|---|---|---|
| **K1** | `0243e94` | Server-side `invoice_grand_total` pada `submit_pos_invoice` | [posting.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-ledger/src/posting.rs#L677-L694), [pos_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/pos_routes.rs#L465-L490) | **Efektif dgn celah sisa (`I5`):** manipulasi `grand_total` tertutup, namun diskon baris/`additional_discount_percentage` diabaikan & `net_total`/`total_taxes_and_charges` tidak di-update. |
| **K2** | `0243e94` | Toggle `Kurangi stok` default aktif di `PosView` & skip item jasa | [PosView.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/PosView.tsx#L65), [pos_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/pos_routes.rs#L569-L580) | **Lulus & bersih.** |
| **I1** | `0243e94` | Cek `Read` pada `production_plan` di `make_work_orders_from_production_plan` | [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L740-L741) | **Lulus & bersih.** |
| **I2** | `b166b93` | Pemformatan & penjumlahan desimal `BigInt` tanpa float di Desktop | [domainViewUtils.ts](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/domainViewUtils.ts#L98-L156), [ReportViewer.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/ReportViewer.tsx#L21-L30) | **Lulus & akurat** (teruji `9007199254740993 + 1`). |
| **I3** | `b166b93` | Split payment multi-tender, akun kembalian, & pajak `On Net Total` di `PosView` | [PosView.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/PosView.tsx#L161-L335) | **Berfungsi di jalur normal; cacat saat retry (`I5`):** edit form pasca-gagal submit diabaikan karena `submitExisting` tidak memanggil `updateDoc`. |
| **I4** | `b166b93` | Wajib `docstatus = 1` pada sumber mapper & `Production Plan` | [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L753-L774), [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L1150-L1173) | **Benar secara bisnis, tetapi bertabrakan dgn `C1`:** dokumen sumber non-stok belum didukung `POST /api/v1/docs/{slug}/{name}/submit`. |

---

### 4. Status Sudah vs Belum per Area (Plan P0–P5 & Roadmap `docs/11`)

| Area | Sudah Dikerjakan | Belum Dikerjakan / Gap |
|---|---|---|
| **P0 — Mapper O2C/P2P** | `12` `MapperSpec` deklaratif (`10` O2C/P2P + `2` gudang) di [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L155-L580) + eksposur AI di [domain_provider.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/domain_provider.rs#L95-L210); `11` tes PG16. | Dokumen berdiskon ditolak; pajak belum lewat engine ledger & menggandakan pajak inklusif (**C2**); UI form belum punya tombol *"Buat Lanjutan..."*. |
| **P1 — Sub-alur Stock** | Split serial 1 SLE/unit, stempel `batch_no`/bundle ([posting.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-stock/src/posting.rs#L80-L198)), net-ledger validation, `Stock Reconciliation` & `Landed Cost Voucher`, `RepostItemValuationWorker`; `12` tes PG16. | Validasi serial/batch dilewati pada `MaterialTransfer`/`Manufacture` & belum ada lock serial masuk lintas gudang (**I2**); rekonsiliasi menolak item ber-trace; `doc_item.has_serial_no`/`has_batch_no` belum ditegakkan. |
| **P2 — Manufaktur & HPP** | `plan_production_plan`, aksi idempoten `make_work_orders_from_production_plan`, routing/workstation/overhead cost, migrasi `0042`, `include_item_in_manufacturing`, `2` laporan manufaktur; `6` tes PG16. | Belum ada endpoint HTTP `/submit` untuk `Production Plan`, `BOM`, `Work Order`, `Job Card`; laporan `work_order_progress` menggelembung pada multi-operasi & menghitung WO batal/draf (**I4**). |
| **P3 — Alur POS** | `POST /api/v1/pos/invoices/{name}/submit` dgn split payment, `account_for_change_amount`, `invoice_grand_total`, mutasi stok + COGS, struk 58/80mm; `11` tes PG16. | Belum ada tarik default `POS Profile`, `POS Opening/Closing Entry`, retur POS, diskon baris POS, atau endpoint cancel POS Invoice. |
| **P4 — UI Desktop & Tauri** | `5` layar domain (`ReportViewer`, `PrintPreview`, `BankReconcileView`, `ManufacturingProgressView`, `PosView`) + `23` tes Vitest. | `PrintPreview` gagal 422 pada `sales_invoice` & `BankReconcileView` gagal 422 pada dokumen `Submitted` (**I3**); tombol *Simpan & Submit* di `App.tsx` mem-bypass engine (**C1**); belum ada `print_escpos_raw` Tauri, editor layout cetak, panel CoreTax, `DocumentActionBar`, `RepostQueueIndicator`, ekspor `.xlsx` UI. |
| **P5 — Cakupan & Dokumen** | Crate `countimo-ledger` & `countimo-coretax` lengkap, route CoreTax & seeder PSAK, smoke test 61 Submittable, apendiks jujur `docs/09`. | `56–57/61` Submittable (termasuk `Sales/Purchase Invoice`, `Journal/Payment Entry`, `Period Closing Voucher`) belum tersambung ke HTTP `/submit`; laporan `Saldo/Kartu Stok` belum diekspos; drift `CHANGELOG.md`/plan/`graphify`/dirty `main` (**M2**). |

---

### 5. Daftar Temuan Lengkap (`Critical` / `Important` / `Minor`)

| ID | Severity | Lokasi (`file:line`) | Gejala | Akar Masalah | Dampak | Fix Usulan | Tes Regresi |
|---|---|---|---|---|---|---|---|
| **C1** | **Critical** | [crud.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/crud.rs#L1242-L1260), [App.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/App.tsx#L590-L615), [lifecycle.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/lifecycle.rs#L256-L266) | `PUT /api/v1/docs/{slug}/{name}` dgn `{"docstatus": 1\|2}` (dipakai tombol *Simpan & Submit* Desktop) mengubah `docstatus` tanpa menjalankan engine ledger/stok. | Transisi `docstatus` Fase 1 di `crud.rs` tidak ditutup saat `DocumentLifecycleEngine` dibuat, sedangkan `POST .../submit` hanya mendukung 5 slug stok. | Dokumen keuangan/stok menjadi `Submitted` dgn **0 GL & 0 SLE** (serta terkunci 409 dari `/submit`); `docstatus: 2` meninggalkan jurnal yatim. | Blokir transisi `docstatus` via `PUT` di `crud.rs`; tambahkan generic lifecycle tervalidasi di `lifecycle.rs` untuk Submittable non-posting & tolak eksplisit voucher posting yang belum tersambung; arahkan `App.tsx` ke `POST .../submit`. | `PUT` `delivery_note`/`pos_invoice` `{"docstatus":1}` → `422`; `POST /api/v1/docs/sales_order/{name}/submit` → `docstatus=1` → mapper jalan tanpa SQL mentah. |
| **C2** | **Critical** | [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L639-L649), [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L1419-L1510) | Mapper menyalin `tax_amount` mentah dan menjumlah `grand_total = SUM(qty * rate) + tax_total`, sehingga pajak inklusif (`included_in_print_rate = true`) terhitung **dua kali**. | Tidak memakai jadwal pajak `countimo-ledger` (menyimpang dari Plan P0.6) dan tidak mengecek `included_in_print_rate`. | Total draf faktur/PO hasil mapper menggelembung (+11% pada PPN inklusif) atau basi jika `tax_amount` sumber `0`. | Hitung ulang pajak via `compute_invoice_schedule` `countimo-ledger`, atau minimal tolak eksplisit sumber dengan `included_in_print_rate = true` & hitung ulang `On Net Total`. | Tes PG16 `SO -> SI` & `PO -> PI` dengan PPN 11% inklusif (`grand_total == 111000` atau ditolak eksplisit) dan `On Net Total`. |
| **I1** | **Important** | [reports_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/reports_routes.rs#L64-L92), [coretax_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/coretax_routes.rs#L53-L112), [setup_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/setup_routes.rs#L57-L75), [print_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/print_routes.rs#L92-L140) | User mana pun di company yang sama dapat membaca Laba Rugi/Neraca/HPP, mengalokasikan NSFP, menjalankan seeder PSAK, dan mengganti logo perusahaan. | Hanya mengecek `allowed_companies` + `AuthorizedTx`, tanpa `ensure_policy` (`DocPerm` Role/Tier). | Kebocoran laporan keuangan ke staf kasir/gudang dan mutasi pajak/COA/logo oleh akun Read-Only (Tier 4 Auditor). | Pasang `ensure_policy` sesuai DocType & aksi (`Report`/`Read`/`Write`) pada keempat modul route. | Tes RBAC negatif: Tier 3 `Stock User` (company sama) ditolak `403` pada keempat endpoint. |
| **I2** | **Important** | [lifecycle.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/lifecycle.rs#L804-L815), [lifecycle.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/lifecycle.rs#L949-L998) | `MaterialTransfer`/`Manufacture` lolos memindahkan serial/batch fiktif; penerimaan paralel serial yang sama ke dua gudang berbeda lolos bersamaan. | `ensure_serials_available` mengabaikan `StockEntryPurpose` selain `MaterialReceipt`/`MaterialIssue`; `acquire_locks` tidak mengunci `(company, item, serial_no)`. | Saldo serial/batch negatif pada transfer/produksi & duplikasi nomor seri aktif lintas gudang saat konkurensi. | Validasi berdasarkan `source_warehouse`/`target_warehouse` per baris untuk semua purpose + tambah `pg_advisory_xact_lock` terurut pada `(company, item_code, serial_no)`. | Tes `Material Transfer` dgn serial tak tersedia → `422`; tes `tokio::join!` 2 `Purchase Receipt` serial sama di 2 gudang → 1 sukses, 1 `422`. |
| **I3** | **Important** | [PrintPreview.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/PrintPreview.tsx#L10-L16), [print_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/print_routes.rs#L212-L265), [BankReconcileView.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/BankReconcileView.tsx#L90-L107), [bank_transaction.json](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/specs/doctypes/bank_transaction.json#L209-L230) | Cetak *Faktur Penjualan* di `PrintPreview` gagal `422`; tombol *Cocokkan* di `BankReconcileView` gagal `422` pada `Bank Transaction` `Submitted`. | `load_print_source` belum menangani `sales_invoice`; `bank_transaction.status` ber-`allow_on_submit: false` & UI hanya memanggil `updateDoc` tanpa engine rekonsiliasi. | Dua layar baru Desktop P4 gagal terhadap backend nyata. | Tambah pembacaan `doc_sales_invoice` di `load_print_source`; buat endpoint rekonsiliasi bank terotorisasi dan sambungkan ke `BankReconcileView`. | Tes PG16 `GET /api/v1/print/sales_invoice/{name}/pdf` → `200`; tes PG16 rekonsiliasi `Bank Transaction` `docstatus = 1` → `200`. |
| **I4** | **Important** | [reports_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/reports_routes.rs#L344-L441), [reports.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-manufacturing/src/reports.rs#L11-L45) | WO multi-operasi melipatgandakan `passed_qty` (`3` operasi × `10` unit = `30` selesai / `300%`), serta WO `Cancelled`/`Draft` dan Job Card `Draft` ikut terhitung. | `SUM(jc.total_completed_qty)` tanpa agregasi per operasi, tanpa filter `wo.docstatus = 1`, dan `jc.docstatus < 2`. | Progres dan total biaya produksi salah pada pabrik multi-operasi atau saat ada WO batal. | Ambil `MIN` dari `SUM(completed_qty)` per operasi WO, filter `wo.docstatus = 1`, dan filter `jc.docstatus = 1`. | Tes PG16 WO `qty = 10` dgn 2 operasi selesai 10 + 1 WO batal → `passed_qty == 10`, `progress_percent == 100`. |
| **I5** | **Important** | [mappers_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/mappers_routes.rs#L629-L631), [pos_routes.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/pos_routes.rs#L138-L188), [PosView.tsx](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/apps/desktop/src/components/PosView.tsx#L236-L263) | `ensure_no_discounts` dijalankan sebelum `read_source_header`; POS mengabaikan diskon baris & tidak menyelaraskan `net_total`/`total_taxes_and_charges`; retry `PosView` mengabaikan edit form. | Child table tidak ber-RLS; `load_items` POS menghardcode diskon `0`; `submitExisting` tidak memanggil `updateDoc`. | Oracle `422` vs `404` lintas company; diskon baris POS hilang diam-diam; kasir terjebak me-retry draf lama yang gagal. | Panggil `read_source_header` sebelum `ensure_no_discounts`; dukung/tolak diskon baris POS & update kolom subtotal/pajak; `updateDoc` atau reset draf pada retry `PosView`. | Tes cross-company sumber berdiskon → `404`; tes POS diskon baris; tes Vitest edit form lalu retry memanggil `updateDoc`. |
| **I6** | **Important** | [lifecycle.rs](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/crates/countimo-server/src/lifecycle.rs#L433-L485) | `submit_stored_document` & `cancel_stored_document` terpecah menjadi 3 transaksi (baca → post engine → `set_docstatus`). | `submit_stock` meng-commit transaksi sendiri sebelum `set_docstatus`. | Crash di tengah meninggalkan SLE/GL terposting pada `docstatus = 0`; request paralel menabrak PK 500 alih-alih `409 Conflict`. | Satukan `SELECT ... FOR UPDATE`, posting engine, dan update `docstatus` dalam satu `AuthorizedTx`. | Tes `tokio::join!` 2 submit pada `Purchase Receipt` yang sama → 1 `200`, 1 `409`. |
| **M1** | **Minor** | `8` berkas Rust (`countimo-manufacturing` & `countimo-server`) | `cargo fmt --all -- --check` gagal (exit `1`). | Belum menjalankan `cargo fmt` pasca-commit terakhir. | Gate format gagal. | Jalankan `cargo fmt --all`. | `cargo fmt --all -- --check` exit `0`. |
| **M2** | **Minor** | [CHANGELOG.md](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/CHANGELOG.md#L31-L40), [2026-12-11-fase-2-gap-closure.md](file:///home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure/docs/superpowers/plans/2026-12-11-fase-2-gap-closure.md#L86-L219), repo utama `main` | `CHANGELOG.md` masih menulis `182` & `37` tes (aktual `187` & `44`) dan belum memuat `K1`–`I4`; checkbox plan baru `P2`; `graphify-out/` di `73eb4dd`; working tree `main` kotor. | Dokumen belum diperbarui pasca-`b166b93`; draf awal `b87717c` tertinggal di `main`. | `git merge` gagal di repo utama; catatan rilis tertinggal dari perilaku kode. | Bersihkan duplikat uncommitted di `main`, sinkronkan `CHANGELOG.md` & plan, jalankan `graphify update .` pasca-merge. | `git status` bersih & merge bebas konflik. |
| **M3** | **Minor** | Lintas `countimo-stock`, `countimo-server`, `apps/desktop` | `9` item utang teknis terparkir (penegakan `has_serial_no`/`has_batch_no`, remainder `pro_rata_additional_cost`, skala default 2dp, bundle `889 kB`, dll.). | Ditunda pada gelombang P0–P5. | Risiko operasional tertinggi ada pada item wajib serial yang disubmit tanpa nomor seri. | Jadwalkan penegakan `has_serial_no`/`has_batch_no` di awal backlog berikutnya; sisanya minor. | Tes submit item `has_serial_no = true` tanpa `serial_no` → `422`. |

---

## Bagian III — Prioritas Eksekusi & Rulings Keputusan

> [!IMPORTANT]
> **Urutan Eksekusi Sebelum Merge vs Backlog**
> 1. **Wajib Sebelum Merge `v0.3.1-phase-2-gap-closure` ke `main`:** Tutup **C1**, **C2**, **I1**, **I2**, **I3**, **I4**, **I5a**; jalankan `cargo fmt --all` (**M1**); perbarui `CHANGELOG.md` & checkbox plan serta bersihkan working tree `main` (**M2**); jalankan ulang seluruh gate verifikasi.
> 2. **Backlog Terlacak (Penyelesaian Fase 2 Penuh / Fase 3):** **I6** (satu transaksi `submit_stored_document` bersamaan dengan penyambungan HTTP submit `Sales/Purchase Invoice`, `Journal/Payment Entry`, `Work Order`, `Job Card`, `Period Closing Voucher`), **I5b/I5c**, komponen Desktop Langkah 6 (`print_escpos_raw`, editor layout cetak, panel CoreTax, `DocumentActionBar`, `RepostQueueIndicator`, ekspor `.xlsx`), laporan `Saldo/Kartu Stok`, dan penegakan `doc_item.has_serial_no`/`has_batch_no` (**M3**).

### Rulings yang Membutuhkan Konfirmasi Manusia
1. **Ruling 1 (`C1` + `I4` — Kontrak Submit Non-Posting):** Setujukah menerapkan ADR-0004 Q2 bahwa Submittable non-ledger/non-stok (`Quotation`, `Sales Order`, `Purchase Order`, `Supplier Quotation`, `RFQ`, `Material Request`, `Pick List`, `Production Plan`, `Proforma Invoice`) diizinkan `submit`/`cancel` generik lewat `POST /api/v1/docs/{slug}/{name}/submit`, sementara seluruh voucher ber-dampak buku besar/stok wajib lewat engine (dan ditolak eksplisit di `PUT` maupun `POST .../submit` bila engine HTTP-nya belum tersambung)?
2. **Ruling 2 (`C2` — Pajak pada Mapper O2C/P2P):** Untuk `v0.3.1`, apakah memilih **(Opsi A — Direkomendasikan)** menghitung ulang pajak lewat `compute_invoice_schedule` `countimo-ledger`, atau **(Opsi B — Cepat)** menolak sumber berpajak inklusif (`included_in_print_rate = true`) sebagaimana kebijakan penolakan diskon saat ini?
3. **Ruling 3 (`M2` — Pembersihan Working Tree `main`):** Setujukah perubahan duplikat `CHANGELOG.md`, `README.md`, dan `docs/superpowers/plans/2026-12-11-fase-2-gap-closure.md` yang belum di-commit di `main` di-stash/reset saat sesi merge nanti (karena versi lebih lengkapnya sudah ter-commit di branch worktree)?

---

*Catatan Kepatuhan: Review dikerjakan 100% mandiri, sekuensial, dan read-only terhadap repo kode; tidak ada sub-agent yang digunakan.*
