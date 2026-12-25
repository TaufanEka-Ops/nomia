# Nomia — Rancangan & Execution Plan: Studio Setup Perusahaan, Penomoran Dokumen Kustom, & Live Sync PC Klien

- **Tanggal**: 2026-12-25
- **Target Eksekutor**: Agent Coding di OpenCode (verifikasi akhir oleh Antigravity)
- **Target Repository**: `/home/cyclone/Documents/Antigravity/Countimo Project`
- **Prinsip Utama**:
  1. **Setup Manual Terpandu + Quick Preset di PC Server (Tanpa Ketergantungan AI)**: Perusahaan yang belum punya format cukup memilih **Quick Preset** (*Percetakan & Kemasan*, *Dagang & Distribusi*, *Manufaktur Umum*, *Jasa & Proyek*, atau *Kustom*), lalu bebas menyesuaikan modul, penomoran surat, kolom form, alur kerja, dan format cetak kapan saja.
  2. **Single Source of Truth + Live Sync via Kode Unik (`CT-XXXX-XXXX`)**: Seluruh konfigurasi perusahaan tersimpan terpusat di PostgreSQL PC Server (`sys_company_blueprint`). Saat PC Klien mendaftar dengan kode unik dari Server, klien menampilkan layar sinkronisasi dan langsung memuat seluruh konfigurasi dari `GET /api/v1/boot` (dan tetap ikut terbarui otomatis setiap kali Owner mengubah setelan di Server).
  3. **Immutable Accounting & Stock Core**: User bebas menyembunyikan/menampilkan field opsional, mengatur pola nomor, dan urutan alur — tetapi field wajib inti pembukuan/stok (*Tanggal, Pihak, Barang, Qty, Satuan, Gudang*) terkunci sebagai **Wajib Sistem** agar HPP dan Buku Besar tidak pernah rusak.
  4. **AI Masuk Setelah Setup Selesai**: Integrasi AI Vision / wawancara AI **eksplisit OUT OF SCOPE** pada milestone ini.
  5. **Clean-Room & Internal Identifiers**: JANGAN ubah nama crate `countimo-*`, env var `COUNTIMO_*`, header `X-Countimo-*`, DB role `countimo_app`, bundle ID `id.countimo.desktop`, maupun atribut DOM semantik `data-countimo-*`. Jangan baca/lacak `erpnext-harvest/`, `.secrets/`, `backups/`, atau file Excel privat.

---

## Ringkasan 4 Wave Eksekusi

| Wave | Fokus | Deliverable Utama |
|---|---|---|
| **Wave 1** | Backend Blueprint, Penomoran Kustom, & Snapshot Rollback | `migrations/0049_company_setup_blueprint.sql`, perluasan `autoname.rs`, `blueprint_routes.rs` (5 Quick Preset + CRUD + Live Preview + Rollback), integrasi `company_blueprint` ke `GET /api/v1/boot` |
| **Wave 2** | UI "Studio Setup Perusahaan" (5 Langkah + Quick Preset) | `CompanySetupStudio.tsx` di `Setelan → Setup Perusahaan` (khusus Tier 0/1) mencakup: Modul & Dashboard, Penomoran Dokumen (PO/LPB/SO/SJ/INV/SPK/Pelanggan/Pemasok), Checklist Kolom Form, Alur Kerja Visual & Tahapan Produksi, Format Cetak & Snapshot Rollback |
| **Wave 3** | Penerapan Dinamis ke UI & Live Sync Registrasi PC Klien | Penggabungan `company_blueprint` ke `formProfiles.ts`, `MetadataFormView.tsx` (preview nomor, nomor manual opsional, toggle harga Surat Jalan, wajib No. SJ Pemasok), `AppSidebar.tsx`, `BerandaDashboard.tsx`, dan layar loading sinkronisasi saat registrasi kode unik di `LoginView.tsx` / `App.tsx` |
| **Wave 4** | Pengujian Otomatis & Gerbang Verifikasi | Tes PG16 `m4c_company_blueprint_pg16.rs`, tes Vitest `companySetupStudio.test.tsx`, `typecheck`, `vitest`, `vite build`, `cargo fmt/clippy/test`, `tauri build --no-bundle -- --offline`, `graphify update .` |

---

## WAVE 1 — Backend Blueprint, Penomoran Dokumen Kustom, & Boot Sync

### Task 1.1 — Migrasi `migrations/0049_company_setup_blueprint.sql`
- Buat migrasi baru (JANGAN ubah `0001..0048`) dan **wajib daftarkan** `"0049_company_setup_blueprint.sql"` di `NON_CODEGEN_MIGRATIONS` pada `crates/countimo-codegen/src/lib.rs` (agar `cargo test -p countimo-codegen` tetap lulus!).
- Skema tabel:
  ```sql
  CREATE TABLE IF NOT EXISTS sys_company_blueprint (
      company TEXT PRIMARY KEY,
      preset_id TEXT NOT NULL DEFAULT 'dagang_distribusi',
      company_profile_json JSONB NOT NULL DEFAULT '{}'::jsonb,
      enabled_areas_json JSONB NOT NULL DEFAULT '[]'::jsonb,
      enabled_dashboard_tabs_json JSONB NOT NULL DEFAULT '[]'::jsonb,
      numbering_rules_json JSONB NOT NULL DEFAULT '{}'::jsonb,
      form_config_json JSONB NOT NULL DEFAULT '{}'::jsonb,
      workflow_rules_json JSONB NOT NULL DEFAULT '{}'::jsonb,
      version BIGINT NOT NULL DEFAULT 1,
      setup_completed BOOLEAN NOT NULL DEFAULT FALSE,
      updated_by TEXT NOT NULL DEFAULT 'Administrator',
      created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
      updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

  CREATE TABLE IF NOT EXISTS sys_company_blueprint_snapshot (
      id UUID PRIMARY KEY,
      company TEXT NOT NULL,
      version BIGINT NOT NULL,
      summary TEXT NOT NULL DEFAULT '',
      payload_json JSONB NOT NULL,
      created_by TEXT NOT NULL,
      created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

  CREATE INDEX IF NOT EXISTS idx_blueprint_snapshot_company_created
      ON sys_company_blueprint_snapshot (company, created_at DESC);
  ```
- Berikan `GRANT SELECT, INSERT, UPDATE, DELETE ON sys_company_blueprint, sys_company_blueprint_snapshot TO countimo_app;` (ikuti pola migrasi `0045`/`0046` agar role RLS non-superuser bisa mengakses).

### Task 1.2 — Perluas Engine Penomoran di `crates/countimo-server/src/autoname.rs`
- Masalah saat ini: `generate_doc_name()` hanya memakai pola ERPNext mentah (`SAL-ORD-.YYYY.-`, `MAT-DN-.YYYY.-`, dll.) dan menolak `name` manual ketika `mode == AutonameMode::NamingSeries`.
- Perubahan terukur:
  1. Tambah helper `format_roman_month(month: u32) -> &'static str` (`1 => "I"` .. `12 => "XII"`).
  2. Tambah fungsi `pub fn preview_numbering_pattern(pattern: &str, counter: i64, now: DateTime<Utc>) -> String` yang mendukung **kedua gaya sintaks**:
     - Gaya kurung kurawal ramah pengguna Indonesia: `{YYYY}`, `{YY}`, `{MM}`, `{DD}`, `{ROMAN_MM}`, `{###}`..`{######}` (contoh: `PO/CV/{YYYY}/{ROMAN_MM}/{####}` → `PO/CV/2026/XII/0001`, `SJ/{YYYY}/{####}` → `SJ/2026/0001`).
     - Gaya ERPNext lama tetap kompatibel 100%: `SAL-ORD-.YYYY.-`, `ACC-SINV-.YYYY.-.#####`.
  3. Di `generate_doc_name()`:
     - Cek apakah `sys_company_blueprint` memiliki `numbering_rules_json[spec.slug]` untuk `payload["company"]` (atau blueprint aktif pertama jika `company` tidak ada di payload seperti `customer`/`supplier`).
     - Jika rule memiliki `"allow_manual": true` DAN `payload["name"]` (atau `payload["manual_doc_no"]`) diisi non-kosong oleh user, pakai nomor manual tersebut (setelah validasi panjang 1..120 dan karakter aman).
     - Jika tidak diisi manual dan `rule["pattern"]` tersedia, gunakan `rule["pattern"]` + counter atomik di `sys_series` (kunci counter scoped per perusahaan + pola + periode agar tidak bentrok antar perusahaan).
     - Jika belum ada blueprint di DB, perilaku 100% fallback ke logika lama (zero breaking change untuk semua tes PG16 yang ada!).
  4. Tambah unit test di `autoname.rs` untuk `{YYYY}`, `{MM}`, `{ROMAN_MM}`, `{####}`, counter reset per bulan/tahun, dan fallback legacy.

### Task 1.3 — Buat `crates/countimo-server/src/blueprint_routes.rs`
- Daftarkan router di `crates/countimo-server/src/lib.rs`.
- Endpoint:
  1. `GET /api/v1/setup/blueprint/presets` (authenticated): mengembalikan 5 **Quick Preset** siap pakai:
     - `percetakan_kemasan` (*Percetakan & Kemasan*): modul `beranda, penjualan, pembelian, persediaan, manufaktur, kas_bank, buku_besar, laporan_pajak, setelan`; tab Beranda `ringkasan, penjualan, pembelian, persediaan`; penomoran `PO/{YYYY}/{MM}/{####}`, `LPB/{YYYY}/{MM}/{####}`, `SO/{YYYY}/{MM}/{####}`, `SJ/{YYYY}/{MM}/{####}`, `INV/{YYYY}/{ROMAN_MM}/{####}`, `SPK/{YYYY}/{####}`, `CUST-{####}`, `SUP-{####}`; `require_supplier_delivery_note: true`, `delivery_note_hide_prices: true`, `enable_roll_calculator: true`; tahapan produksi default `Pracetak (Desain & Plat, Mesin Potong)` → `Cetak (SM 74, Mesin Cetak Flexo)` → `Finishing (Plong, Hotprint, Mesin Lem)` → `Packing`.
     - `dagang_distribusi` (*Dagang & Distribusi*): fokus Penjualan, Pembelian, Persediaan, Kas & Bank, Akuntansi, Pajak; `manufaktur` nonaktif default; penomoran standar Indonesia (`PO/...`, `LPB/...`, `SO/...`, `SJ/...`, `INV/...`); `delivery_note_hide_prices: true`, `require_supplier_delivery_note: true`.
     - `manufaktur` (*Manufaktur Umum*): mencakup Manufaktur + Tracking Produksi + BOM; tahapan `Persiapan Bahan` → `Produksi` → `QC` → `Packing`.
     - `jasa` (*Perusahaan Jasa & Proyek*): fokus Penjualan, Pembelian, Kas & Bank, Buku Besar, CRM & Proyek, Pajak; `persediaan` & `manufaktur` nonaktif default; penomoran `INV/{YYYY}/{ROMAN_MM}/{####}`, `QTN/{YYYY}/{####}`.
     - `kustom` (*Mulai Kustom*): standar minimal Indonesia siap edit penuh dari nol.
  2. `GET /api/v1/setup/blueprint?company=...` (authenticated): ambil blueprint perusahaan aktif (atau fallback preset `dagang_distribusi` bila belum disimpan).
  3. `PUT /api/v1/setup/blueprint` (khusus Tier 0 & Tier 1 — tolak `403` untuk Tier 2–4):
     - Validasi payload: pastikan area `"beranda"` dan `"setelan"` selalu aktif; pastikan setiap pola penomoran tidak kosong dan valid; pastikan field inti pembukuan (`company`, `customer`/`supplier`, `posting_date`/`transaction_date`, `items`) tidak bisa dihapus dari daftar wajib.
     - Jika sebelumnya sudah ada blueprint, simpan versi lama ke `sys_company_blueprint_snapshot`.
     - Upsert `sys_company_blueprint` dengan `version = version + 1`.
     - Opsional (`apply_production_stages: true`): sinkronkan daftar tahapan produksi dari `workflow_rules_json.production_stages` ke `sys_production_stage` (idempoten, tidak menimpa order berjalan).
  4. `POST /api/v1/setup/blueprint/preview-numbering` (authenticated): terima `{ pattern, sample_counter }` → kembalikan `{ preview }`.
  5. `GET /api/v1/setup/blueprint/snapshots?company=...` & `POST /api/v1/setup/blueprint/rollback/{id}` (khusus Tier 0 & Tier 1): mengembalikan blueprint ke versi snapshot pilihan (dan menyimpan keadaan sebelum rollback sebagai snapshot baru).

### Task 1.4 — Integrasikan Blueprint ke `GET /api/v1/boot`
- Di `crates/countimo-server/src/boot.rs` (`BootService::build_boot_payload`):
  - Ambil blueprint aktif untuk perusahaan pertama pada `principal.allowed_companies` (atau blueprint terbaru di `sys_company_blueprint` jika `allowed_companies` kosong).
  - Tambahkan field `"company_blueprint": blueprint_value` ke JSON `GET /api/v1/boot`.
  - Pastikan tidak mematahkan kompatibilitas jika `sys_company_blueprint` masih kosong (kembalikan `null`).

---

## WAVE 2 — UI "Studio Setup Perusahaan" (5 Langkah + Quick Preset)

### Task 2.1 — Kontrak API Frontend (`apiClient.ts` & `contracts.ts`)
- Definisikan tipe TypeScript di `apps/desktop/src/engine/contracts.ts`:
  - `DocumentNumberingRule` (`{ pattern: string; allow_manual: boolean; reset_period?: "yearly" | "monthly" | "never"; example?: string }`)
  - `DocFormBlueprintConfig` (`{ visible_header_fields?: string[]; optional_fields?: string[]; required_fields?: string[]; hide_prices?: boolean; require_supplier_delivery_note?: boolean; enable_roll_calculator?: boolean }`)
  - `WorkflowBlueprintRules` (`{ sales_flow: string[]; purchase_flow: string[]; default_payment_terms_days: number; approval_threshold_amount: string; require_delivery_note_before_invoice: boolean; production_stages: Array<{ name: string; sub_processes: string[] }> }`)
  - `CompanyBlueprint` & `CompanyBlueprintPreset` & `BlueprintSnapshotItem`
  - Tambahkan `company_blueprint?: CompanyBlueprint | null` pada `BootPayload`.
- Tambahkan method di `apps/desktop/src/engine/apiClient.ts`:
  - `setupBlueprint.getPresets()`, `setupBlueprint.get(company?)`, `setupBlueprint.save(payload)`, `setupBlueprint.previewNumbering(pattern, counter?)`, `setupBlueprint.listSnapshots(company?)`, `setupBlueprint.rollback(snapshotId)`.

### Task 2.2 — Komponen `apps/desktop/src/components/CompanySetupStudio.tsx`
- Tambahkan menu baru di `apps/desktop/src/shell/navConfig.ts` pada area `setelan` (posisi paling atas):
  - `{ id: "setup_perusahaan", label: "Setup Perusahaan", targetType: "company_setup" }`
  - Tambahkan `"company_setup"` ke `NavSubTab["targetType"]` & `ShellViewKind` di `App.tsx`.
  - Tampilkan akses edit penuh hanya untuk Tier 0 & Tier 1 (untuk Tier 2–4 tampilkan ringkasan *read-only* SOP & penomoran perusahaan!).
- Tata letak bersih (TailAdmin v2 + light/dark mode synced):
  - **Bar Quick Preset di atas**: 5 kartu klik-instan (*Percetakan & Kemasan*, *Dagang & Distribusi*, *Manufaktur Umum*, *Jasa & Proyek*, *Mulai Kustom*). Klik 1 preset langsung mengisi seluruh 5 langkah (user tinggal ubah detail yang berbeda!).
  - **5 Tab/Langkah Terpandu**:
    1. **Profil, Modul & Dashboard**: Nama perusahaan, NPWP, status PKP/PPN 11%, checklist area sidebar aktif (*Penjualan, Pembelian, Persediaan, Manufaktur, Kas & Bank, Buku Besar, Aset Tetap, Pajak & CoreTax, CRM & Proyek*), checklist tab Beranda (*Ringkasan, Penjualan, Pembelian, Persediaan*).
    2. **Penomoran Surat & Kode Dokumen**: Tabel editor pola nomor untuk 8 dokumen inti (`purchase_order`, `purchase_receipt`, `sales_order`, `delivery_note`, `sales_invoice`, `work_order`, `customer`, `supplier`). Setiap baris memiliki:
       - Input pola (mis. `PO/{YYYY}/{MM}/{####}`),
       - Tombol chip sisip token cepat (`+ {YYYY}`, `+ {MM}`, `+ {ROMAN_MM}`, `+ {####}`),
       - **Live Preview** real-time (contoh `PO/2026/12/0001`),
       - Toggle *"Izinkan nomor manual"*.
    3. **Kolom Form & Aturan Dokumen**: Pilih dokumen di kiri (*Pesanan Beli, Penerimaan Barang, Pesanan Jual, Surat Jalan, Faktur Penjualan, Mutasi Stok*), lalu di kanan tampil checklist field:
       - Field inti pembukuan/stok diberi badge **"Wajib Sistem (Terkunci)"** (tidak bisa dimatikan).
       - Field opsional (mis. *No. Surat Jalan Pemasok*, *No. PO Pelanggan*, *Gudang*, *Ekspedisi & No. Resi*, *Tanggal Kirim*, *Kode Pelanggan*, *Kalkulator Roll*) punya toggle **Tampil** & **Wajib**.
       - Khusus *Surat Jalan*: toggle **"Sembunyikan Harga & Pajak di Layar Operasional"** (aktif default).
       - Khusus *Penerimaan Barang*: toggle **"Wajibkan No. Surat Jalan Pemasok"**.
    4. **Alur Kerja Visual & Tahapan Produksi**:
       - Visual flow strip (kartu berpanah dengan tombol geser urutan & toggle aktif/nonaktif) untuk alur **Penjualan** (`Pesanan Penjualan → SPK/Produksi → Surat Jalan → Faktur → Pembayaran`) dan **Pembelian** (`Pesanan Beli → Penerimaan Barang → Faktur Beli → Pembayaran`).
       - Pengaturan **Tenor Pembayaran Default** (Tunai / NET 7 / NET 14 / NET 30 / kustom hari) & **Batas Nominal Persetujuan Atasan** (Rp).
       - Editor **Tahapan & Mesin Produksi** (tambah/hapus/geser urutan tahap & daftar mesin sub-proses, terhubung ke `sys_production_stage`).
    5. **Format Cetak, Simpan & Riwayat Rollback**:
       - Daftar cepat format cetak utama (*Faktur Penjualan, Surat Jalan, Pesanan Pembelian, SPK*) dengan tombol **"Buka di Print Designer"**.
       - Ringkasan konfigurasi siap pakai + tombol utama **"Simpan & Terapkan ke Server & Semua Klien"** (memanggil `PUT /api/v1/setup/blueprint`, lalu memicu refresh `boot` di `App.tsx`).
       - Daftar **Snapshot Riwayat** dengan tombol **"Kembalikan (Rollback)"**.

---

## WAVE 3 — Penerapan Blueprint Dinamis ke UI & Live Sync PC Klien

### Task 3.1 — Terapkan Blueprint ke `formProfiles.ts` & `MetadataFormView.tsx`
- Di `apps/desktop/src/engine/formProfiles.ts`:
  - Tambah helper `mergeBlueprintIntoProfile(slug, baseProfile, blueprint)` yang menerapkan:
    - `headerFields` & `summaryFields` sesuai pilihan checklist user di `blueprint.form_config_json[slug]`.
    - `delivery_note` menyembunyikan/menampilkan kolom `rate`/`amount` & `summaryFields` sesuai `hide_prices`.
    - `enableRollCalculator` mengikuti `blueprint.form_config_json[slug].enable_roll_calculator`.
    - Menambahkan flag `requiredOverrides` (mis. `supplier_delivery_note` jadi wajib diisi bila `require_supplier_delivery_note: true`!).
- Di `apps/desktop/src/engine/MetadataFormView.tsx`:
  - Terima prop opsional `companyBlueprint?: CompanyBlueprint | null`.
  - Tampilkan lencana **Format Nomor Aktif** di header form baru (mis. `Nomor otomatis: SJ/2026/12/0001`), dan jika `numbering_rules_json[slug].allow_manual === true`, tampilkan input opsional **"Nomor Dokumen Manual (opsional)"** yang mengisi `formDoc.name`!
  - Validasi ringan di frontend sebelum `onSave` jika ada field wajib dari blueprint (seperti `supplier_delivery_note`) yang masih kosong.

### Task 3.2 — Filter Sidebar & Tab Beranda Dinamis
- Di `apps/desktop/src/App.tsx`:
  - Simpan `companyBlueprint` dari hasil `apiClient.getBoot()` dan sediakan callback `refreshBoot()` saat `CompanySetupStudio` selesai menyimpan/rollback.
  - Teruskan `enabledAreas={companyBlueprint?.enabled_areas_json}` ke `AppSidebar.tsx` (selalu pastikan `beranda` & `setelan` tetap tampil agar user tidak pernah terkunci).
  - Teruskan `enabledTabs={companyBlueprint?.enabled_dashboard_tabs_json}` ke `BerandaDashboard.tsx` (selalu pastikan minimal tab `ringkasan` tampil).

### Task 3.3 — Layar Sinkronisasi PC Klien Saat Registrasi Kode Unik (`CT-XXXX-XXXX`)
- Di `apps/desktop/src/auth/LoginView.tsx` & `apps/desktop/src/App.tsx`:
  - Ketika PC Klien menyelesaikan registrasi menggunakan kode unik `CT-XXXX-XXXX` (dan berhasil login pertama kali), tampilkan overlay/panel transisi singkat (**Client Config Sync Overlay**, ~1–1.5 detik atau hingga `apiClient.getBoot()` selesai):
    - Menampilkan progres 3 langkah terverifikasi:
      1. *"Perangkat & hak akses jabatan terverifikasi"*
      2. *"Memetakan modul, pola penomoran surat, kolom form, & alur kerja dari server (`<company_name>`)"*
      3. *"Ruang kerja siap digunakan"*
    - Begitu selesai, PC Klien langsung masuk ke Nomia dengan seluruh konfigurasi Server sudah aktif (dan setiap kali login berikutnya, `GET /api/v1/boot` tetap menyinkronkan versi blueprint terbaru secara otomatis).

---

## WAVE 4 — Tes Regresi & Gerbang Verifikasi Wajib

1. **Tes Integrasi Rust PG16** (`crates/countimo-server/tests/m4c_company_blueprint_pg16.rs`):
   - Verifikasi `GET /api/v1/setup/blueprint/presets` mengembalikan 5 preset lengkap.
   - Verifikasi `PUT /api/v1/setup/blueprint` (Tier 0/1 berhasil, Tier 3 ditolak `403`).
   - Verifikasi penomoran dokumen aktual: setelah menyimpan pola `PO/{YYYY}/{ROMAN_MM}/{####}` dan `SJ/{YYYY}/{####}` + `allow_manual: true`, buat `purchase_order` → nomor otomatis cocok pola; buat `delivery_note` dengan nomor manual `"SJ-KHUSUS-001"` → tersimpan persis `"SJ-KHUSUS-001"`.
   - Verifikasi snapshot & rollback mengembalikan versi sebelumnya.
   - Verifikasi `GET /api/v1/boot` menyertakan `company_blueprint` aktif.
2. **Tes Frontend Vitest** (`apps/desktop/src/__tests__/companySetupStudio.test.tsx`):
   - Render `CompanySetupStudio`, pilih Quick Preset *Percetakan & Kemasan*, ubah pola nomor, cek *live preview*, cek field *Wajib Sistem* tidak bisa dimatikan, klik simpan → verifikasi payload `PUT /api/v1/setup/blueprint`.
   - Verifikasi `MetadataFormView` menampilkan preview nomor aktif, input nomor manual saat `allow_manual: true`, dan mematuhi `hide_prices` / `require_supplier_delivery_note`.
   - Verifikasi `AppSidebar` memfilter modul sesuai `enabled_areas_json` dan tetap mempertahankan `beranda` & `setelan`.
3. **Gerbang Perintah Wajib (semua exit code 0)**:
   - `npm --prefix apps/desktop run typecheck`
   - `npm --prefix apps/desktop test`
   - `npm --prefix apps/desktop run build`
   - `cargo fmt --all -- --check`
   - `cargo clippy --offline --workspace --all-targets -- -D warnings`
   - `cargo test --offline -p countimo-codegen -p countimo-rbac -p countimo-print`
   - `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo test --offline -p countimo-server --test m4c_company_blueprint_pg16`
   - `npm --prefix apps/desktop exec -- tauri build --no-bundle -- --offline`
   - `graphify update .`
