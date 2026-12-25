# Prompt OpenCode — Eksekusi Studio Setup Perusahaan, Penomoran Dokumen Kustom, & Live Sync PC Klien

Salin dan tempel seluruh isi blok di bawah ini ke sesi **OpenCode** di root repository `/home/cyclone/Documents/Antigravity/Countimo Project`.

---

```markdown
Kamu adalah Senior Full-Stack Engineer (Rust / Axum / PostgreSQL 16 / Tauri v2 + React 19 / TypeScript / Tailwind v4) yang bertugas mengeksekusi milestone **Studio Setup Perusahaan, Penomoran Dokumen Kustom, & Live Sync PC Klien** pada aplikasi **Nomia**.

## 1. Sumber Kebenaran (Wajib Baca Sebelum Mengedit)
Baca dua file berikut secara penuh terlebih dahulu:
1. `AGENTS.md` (konvensi repo, clean-room rules, perintah build & test).
2. `docs/superpowers/plans/2026-12-25-nomia-company-setup-studio-and-client-sync.md` (rancangan lengkap Wave 1–4, skema tabel, kontrak API, aturan keamanan, dan kriteria verifikasi).

## 2. Aturan Keras & Batasan
- **Kerjakan berurutan Wave 1 → Wave 2 → Wave 3 → Wave 4.** Jangan lanjut ke Wave berikutnya sebelum Wave aktif lulus kompilasi & tes.
- **Migrasi baru**: buat `migrations/0049_company_setup_blueprint.sql` (JANGAN edit `0001..0048`) dan **WAJIB daftarkan** di `NON_CODEGEN_MIGRATIONS` pada `crates/countimo-codegen/src/lib.rs`, serta sertakan `GRANT SELECT, INSERT, UPDATE, DELETE ... TO countimo_app;`.
- **Pertahankan kompatibilitas penuh**:
  - Jika `sys_company_blueprint` masih kosong, `autoname.rs` dan `boot.rs` harus fallback mulus ke perilaku existing agar tidak ada tes lama yang rusak.
  - JANGAN ubah identifier internal (`countimo-*`, `COUNTIMO_*`, `X-Countimo-*`, `countimo_app`, `id.countimo.desktop`, `data-countimo-*`).
- **OUT OF SCOPE (JANGAN dikerjakan di sesi ini)**:
  - Jangan bangun integrasi AI Vision / wawancara AI di Setup Studio (AI tetap opsional & masuk setelah setup perusahaan selesai).
  - Jangan bangun editor node graph bebas ala n8n (pakai kartu alur kerja visual terstruktur yang aman dan ramah non-IT).
  - Jangan membuat manual book PDF.
  - Jangan menambah dependensi npm/cargo baru kecuali benar-benar tak terhindarkan.
- **Clean-room**: jangan pernah membaca/melacak `erpnext-harvest/`, `.secrets/`, `backups/`, atau file Excel privat.
- **Light & Dark Mode**: seluruh UI baru di `CompanySetupStudio.tsx` dan overlay sinkronisasi klien wajib memakai CSS variables (`var(--bg-surface)`, `var(--text-primary)`, dst.) dan Tailwind v4 `dark:` secara konsisten.

## 3. Ringkasan Eksekusi per Wave

### Wave 1 — Backend Blueprint, Penomoran Kustom, & Boot Sync
1. Buat `migrations/0049_company_setup_blueprint.sql` (`sys_company_blueprint` + `sys_company_blueprint_snapshot`) dan daftarkan di `crates/countimo-codegen/src/lib.rs`.
2. Perluas `crates/countimo-server/src/autoname.rs`:
   - Tambah `preview_numbering_pattern` dengan dukungan token `{YYYY}`, `{YY}`, `{MM}`, `{DD}`, `{ROMAN_MM}`, `{###}`..`{######}` sambil tetap mempertahankan gaya legacy `.YYYY.-.#####`.
   - Baca `sys_company_blueprint.numbering_rules_json` per perusahaan di `generate_doc_name()` dan dukung `allow_manual: true` untuk input nomor dokumen manual.
   - Tambah unit test di `autoname.rs`.
3. Buat `crates/countimo-server/src/blueprint_routes.rs` dan mount di `crates/countimo-server/src/lib.rs`:
   - `GET /api/v1/setup/blueprint/presets` (5 Quick Preset: `percetakan_kemasan`, `dagang_distribusi`, `manufaktur`, `jasa`, `kustom`).
   - `GET /api/v1/setup/blueprint`
   - `PUT /api/v1/setup/blueprint` (Tier 0/1 only, validasi field wajib sistem, auto-snapshot, increment `version`, sinkron opsional `sys_production_stage`).
   - `POST /api/v1/setup/blueprint/preview-numbering`
   - `GET /api/v1/setup/blueprint/snapshots` & `POST /api/v1/setup/blueprint/rollback/{id}` (Tier 0/1 only).
4. Perluas `crates/countimo-server/src/boot.rs`: sertakan `company_blueprint` pada payload `GET /api/v1/boot`.

### Wave 2 — UI "Studio Setup Perusahaan"
1. Tambah kontrak tipe & metode `apiClient.setupBlueprint.*` di `apps/desktop/src/engine/contracts.ts` dan `apps/desktop/src/engine/apiClient.ts`.
2. Buat `apps/desktop/src/components/CompanySetupStudio.tsx`:
   - Bar **Quick Preset** (5 preset klik-instan).
   - 5 Langkah terpandu: (1) Profil, Modul & Tab Dashboard, (2) Penomoran Surat & Kode Dokumen dengan sisip token & live preview + toggle nomor manual, (3) Checklist Kolom Form & Aturan per dokumen (dengan badge *Wajib Sistem* terkunci), (4) Alur Kerja Visual & Tahapan Produksi + Tenor Pembayaran & Batas ACC, (5) Format Cetak, Simpan & Riwayat Rollback.
   - Read-only ringkas untuk Tier 2–4; edit penuh untuk Tier 0–1.
3. Pasang tab `Setup Perusahaan` (`targetType: "company_setup"`) pada `apps/desktop/src/shell/navConfig.ts` dan hubungkan di `apps/desktop/src/App.tsx`.

### Wave 3 — Penerapan Dinamis ke UI & Live Sync PC Klien
1. Perluas `apps/desktop/src/engine/formProfiles.ts` & `apps/desktop/src/engine/MetadataFormView.tsx`:
   - Gabungkan `companyBlueprint` ke profil form aktif (`visible_header_fields`, `hide_prices` Surat Jalan, `require_supplier_delivery_note` Penerimaan Barang, `enable_roll_calculator`).
   - Tampilkan lencana pola nomor aktif + input opsional **Nomor Dokumen Manual** saat `allow_manual: true`.
2. Hubungkan `company_blueprint` dari `GET /api/v1/boot` di `App.tsx` untuk memfilter area di `AppSidebar.tsx` (selalu pertahankan `beranda` & `setelan`) dan tab di `BerandaDashboard.tsx` (selalu pertahankan `ringkasan`), serta auto-refresh saat blueprint disimpan/di-rollback.
3. Tambah layar/overlay sinkronisasi 3 langkah setelah PC Klien registrasi dengan kode unik `CT-XXXX-XXXX` (`LoginView.tsx` / `App.tsx`) hingga `GET /api/v1/boot` selesai memetakan konfigurasi server.

### Wave 4 — Tes & Verifikasi Akhir
1. Tambah tes PG16 `crates/countimo-server/tests/m4c_company_blueprint_pg16.rs`.
2. Tambah tes frontend `apps/desktop/src/__tests__/companySetupStudio.test.tsx`.
3. Jalankan dan pastikan **semua lulus dengan exit code 0**:
   - `npm --prefix apps/desktop run typecheck`
   - `npm --prefix apps/desktop test`
   - `npm --prefix apps/desktop run build`
   - `cargo fmt --all -- --check`
   - `cargo clippy --offline --workspace --all-targets -- -D warnings`
   - `cargo test --offline -p countimo-codegen -p countimo-rbac -p countimo-print`
   - `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo test --offline -p countimo-server --test m4c_company_blueprint_pg16`
   - `npm --prefix apps/desktop exec -- tauri build --no-bundle -- --offline`
   - `graphify update .`

## 4. Format Laporan Akhir (Untuk Diaudit)
Jangan lakukan `git commit` dulu — akhiri dengan laporan ringkas yang memuat:
1. Daftar file baru & berubah per Wave (dengan path & nomor baris kunci).
2. Tabel hasil aktual seluruh perintah verifikasi di Wave 4 (termasuk warning non-fatal bila ada, jujur apa adanya).
3. Catatan migrasi DB (`0049`) dan skenario uji manual Server → Kode Unik → Klien.
```
