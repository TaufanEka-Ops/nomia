# Prompt OpenCode (DeepSeek V4.1) — Eksekusi Perbaikan Nomia Pasca-Evaluasi Live Demo

Salin dan tempel seluruh isi blok di bawah ini langsung ke sesi **OpenCode (model DeepSeek V4.1)** di root repository `/home/cyclone/Documents/Antigravity/Countimo Project`.

---

```markdown
Kamu adalah Senior Full-Stack Engineer (Rust / Axum / PostgreSQL 16 / Tauri v2 + React 19 / TypeScript / Tailwind v4) yang bertugas mengeksekusi rencana perbaikan aplikasi **Nomia** secara bertahap, disiplin, dan terverifikasi penuh.

## 1. Sumber Kebenaran (Wajib Baca Sebelum Mengedit)
Baca dua file berikut terlebih dahulu:
1. `AGENTS.md` (konvensi repo, aturan clean-room, perintah build/test).
2. `docs/superpowers/plans/2026-12-25-nomia-live-demo-remediation.md` (rancangan lengkap, root cause terverifikasi, spesifikasi Wave 1–3, dan kriteria terima).

## 2. Aturan Keras & Batasan (Jangan Dilanggar)
- **Ikuti urutan Wave secara ketat**: selesaikan & verifikasi **Wave 1** sampai semua tes lulus sebelum menyentuh **Wave 2**, lalu selesaikan **Wave 2** sebelum masuk **Wave 3**.
- **JANGAN ubah identifier internal**: pertahankan nama crate `countimo-*`, env var `COUNTIMO_*`, header `X-Countimo-*`, DB role `countimo_app`, Tauri identifier `id.countimo.desktop`, URI `countimo://`, dan atribut DOM semantik `data-countimo-route` / `data-countimo-action` / `data-countimo-view`.
- **JANGAN ubah migrasi lama `0001..0047` secara in-place**: buat migrasi baru `migrations/0048_rbac_tier1_operational_roles.sql` dan daftarkan di `NON_CODEGEN_MIGRATIONS` pada `crates/countimo-codegen/src/lib.rs`.
- **OUT OF SCOPE (JANGAN dikerjakan)**:
  - Jangan membuat manual book PDF (ditunda sampai UI final).
  - Jangan membangun modul Payroll / PPh 21 lengkap (cukup rapikan UX `Organisasi → Karyawan` & tampilkan DocType PPh yang sudah ada di `specs/`).
  - Jangan ubah sidebar kiri menjadi free drag-resize (hanya panel Asisten AI kanan yang di-resize).
- **Clean-room**: jangan pernah membaca, melacak, atau menyalin dari `erpnext-harvest/`, `.secrets/`, atau `backups/`.
- **Minimal & Surgical**: jangan menambah dependensi npm/cargo baru kecuali mutlak perlu (semua fitur dapat dibangun dengan React, Lucide icons, Tailwind v4, Recharts, dan crate Rust yang sudah ada).
- **Tetap sinkron light & dark mode**: setiap komponen baru/ubah wajib mendukung Tailwind v4 `dark:` dan token CSS di `apps/desktop/src/theme/tokens.css`.

## 3. Ringkasan Tugas Eksekusi

### WAVE 1 — Stabilisasi & Bug Kritis
1. **Task 1.1 (RBAC `Akses ditolak` pada `Asset`, `Project`, & `child_table`)**:
   - Periksa `crates/countimo-rbac/src/policy_gate.rs`: tangani `DoctypeKind::ChildTable` ketika `effective_perms` kosong agar tidak selalu 403 bagi akun non-Tier 0 yang punya role operasional (sementara Tier 4 Auditor tetap read-only dan `require_tier0` tetap ketat 403 untuk Tier 1–4).
   - Buat `migrations/0048_rbac_tier1_operational_roles.sql` + daftarkan di `NON_CODEGEN_MIGRATIONS` (`crates/countimo-codegen/src/lib.rs`) agar `tier1_admin_ops` (preset & akun Tier 1 existing) mencakup role manajer operasional (`Accounts Manager`, `Stock Manager`, `Sales Manager`, `Purchase Manager`, `Manufacturing Manager`, `Projects Manager`, `Pajak Admin`, `HR Manager`, `Quality Manager`).
   - Bersihkan dropdown child-table mentah (`journal_entry_account`, `sales_invoice_item`, `sales_order_item`, `purchase_invoice_item`, `stock_entry_detail`, `bom_item`) dari `apps/desktop/src/shell/navConfig.ts`, dan pastikan badge Tier di `AppHeader.tsx` tampil jelas.
   - Tambah unit test RBAC di `crates/countimo-rbac/tests/s1a_unit_tests.rs`.
2. **Task 1.2 (Fix Glitch Drag & Drop `PrintFormatDesigner.tsx`)**:
   - Hilangkan layout shift kanvas saat klik blok (jangan mount/unmount `core-block-inspector` / `canvas-el-inline-inspector` di atas area scroll kanvas yang menggeser posisi Y kanvas).
   - Pisahkan state draft selama drag (`activeDragBox` + `isDraggingRef` + `setPointerCapture` + `requestAnimationFrame`): JANGAN memanggil `setLayout` atau `apiClient.previewPrintLayout` selama `pointermove`; commit ke `layout` hanya 1× saat `pointerup` dengan clamping batas kertas.
   - Selaraskan posisi default `defaultCoreBlockBoxes` dengan hasil render `crates/countimo-print/src/html.rs` agar drag pertama tidak membuat blok lain melompat/hilang.
   - Tambah regression test di `apps/desktop/src/__tests__/printDesigner.test.tsx`.
3. **Task 1.3 (Sederhanakan Tab `Field` `PrintFormatDesigner.tsx`)**:
   - Tampilkan hanya 8–10 field paling penting secara default dengan label Bahasa Indonesia yang bersih.
   - Tambahkan tombol `+ Tambah Field` yang membuka modal/overlay card berkategori (`Dokumen`, `Pihak`, `Perusahaan`, `Keuangan & Pajak`, `Pengguna`, `Kustom`) lengkap dengan pencarian & pilihan tujuan sisip. Sembunyikan field teknis internal (`amended_from`, `lft`, `rgt`, `docstatus`, `idx`, `owner`, `modified_by`) secara default.
4. **Task 1.4 (Popover Tombol Lonceng Notifikasi)**:
   - Di `apps/desktop/src/shell/AppHeader.tsx`, aktifkan tombol `aria-label="Notifikasi"` dengan popover click-outside yang menampilkan notifikasi terbaru (jika ada) atau empty state yang jelas (*"Belum ada notifikasi atau pengumuman baru."*), serta peringatan jika `serverOnline === false`.
   - Tambah tes di `apps/desktop/src/__tests__/shellPhase1b.test.tsx`.
5. **Task 1.5 (Pembersihan UI Teknis)**:
   - Ganti `"Botanical Sage"` di `apps/desktop/src/App.tsx` → `"TailAdmin v2"`.
   - Ganti `"Contoh UMKM:"` di `apps/desktop/src/shell/CommandPalette.tsx` → `"Contoh:"`.
   - Rapikan `navConfig.ts`: hapus label `Ekspansi Fase 3`, sembunyikan tab teknis (`Workflow & Otomasi`, `Dasbor & Onboarding`, `Pengetahuan Flow`) dari sidebar utama pengguna bisnis, tempatkan `Kontak` di bawah Penjualan dan `Integrasi & Email` di bawah Setelan (tanpa menghapus file view/API agar tes lama tetap bisa diuji).

**Checkpoint Wave 1**: Jalankan `npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop test` dan `cargo test --offline -p countimo-rbac -p countimo-codegen -p countimo-print`. Perbaiki semua error sebelum lanjut ke Wave 2.

---

### WAVE 2 — Pengalaman Harian & AI UX
1. **Task 2.1 (Resizable Right AI Panel)**:
   - Di `apps/desktop/src/components/AiPanelOverlay.tsx`, tambahkan drag handle vertikal di tepi kiri panel (`min 300px`, `max min(640px, 50vw)`), simpan lebar ke `localStorage` (`nomia_ai_panel_width`), double-click untuk reset `360px`, plus tombol toggle lebar/normal di header panel.
2. **Task 2.2 (Quick Selector Model & Thinking Effort di Panel Chat AI)**:
   - `crates/countimo-agent-core/src/llm.rs` & `lib.rs`: tambahkan `ThinkingEffort` (`Low | Medium | High | Xhigh`) dan `#[serde(default)] pub thinking_effort: Option<ThinkingEffort>` pada `LlmProviderConfig`, implementasikan pengiriman parameter reasoning per provider dengan fallback retry 1× tanpa parameter reasoning jika provider membalas HTTP 400.
   - `apps/desktop/src-tauri/src/commands/agent.rs`: tambah `model_override: Option<String>` dan `thinking_effort: Option<ThinkingEffort>` pada `AiSendTurnInput` dan terapkan saat membuat `HttpLlmProvider`.
   - `apps/desktop/src/components/AiPanelOverlay.tsx` & `App.tsx`: tampilkan toolbar kompak di bawah input chat berisi dropdown **Provider/Model tersimpan** + dropdown **Thinking Effort (`Low`, `Medium`, `High`, `Extra High`)**, sinkronkan saat `LlmSettingsModal` ditutup, dan kirim ke `ai_send_turn`.
   - Tambah tes Rust (`countimo-agent-core`) dan frontend (`aiAgent.test.tsx`).
3. **Task 2.3 (Dashboard Beranda Berbasis Tab)**:
   - Di `apps/desktop/src/components/BerandaDashboard.tsx`, bangun 4 tab utama yang ramah awam: `Ringkasan`, `Penjualan`, `Pembelian`, dan `Persediaan` (lazy-fetch per tab dengan `Promise.allSettled`, grafik `recharts`, KPI ringkas, tabel terbaru, dan CTA langsung).

**Checkpoint Wave 2**: Jalankan typecheck + vitest + `cargo test --offline -p countimo-agent-core` + `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline`.

---

### WAVE 3 — Kelengkapan Pajak & UX Organisasi
1. **Task 3.1 (Pajak & CoreTax)**:
   - Di `apps/desktop/src/shell/navConfig.ts`, tautkan DocType pajak yang sudah ada di `specs/` ke menu `Pajak & CoreTax`: `coretax_xml_exporter`, `vat_output_metadata`, `coretax_importer`, `tax_invoice_number`, `tax_withholding_category` (PPh), dropdown `Templat & Kategori Pajak` (`sales_taxes_and_charges_template`, `purchase_taxes_and_charges_template`, `item_tax_template`, `tax_category`), dan `indonesia_localisation_settings`.
2. **Task 3.2 (Organisasi → Karyawan UX)**:
   - Di `apps/desktop/src/components/MetadataTreeView.tsx`, ganti label kaku `"Pohon Hierarki: ..."` / `"Tambah Induk Baru"` dengan label kontekstual yang manusiawi untuk `employee` (*"Struktur & Daftar Karyawan"* / *"+ Tambah Karyawan"*), `department`, `account`, dan `cost_center`.

## 4. Verifikasi Akhir Wajib (Laporkan Hasil Nyata)
Setelah semua Wave selesai, jalankan dan pastikan semuanya lulus tanpa error/warning:
1. `npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop test && npm --prefix apps/desktop run build`
2. `cargo fmt --all -- --check`
3. `cargo clippy --offline --workspace --all-targets -- -D warnings`
4. `cargo test --offline -p countimo-rbac -p countimo-codegen -p countimo-agent-core -p countimo-print`
5. `cargo check --offline -p countimo-server`
6. `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline`
7. `npm --prefix apps/desktop exec -- tauri build --no-bundle -- --offline`
8. `graphify update .`

Format laporan akhir:
- Ringkasan perubahan per Wave (file & baris utama)
- Hasil aktual setiap perintah verifikasi (jangan mengklaim lulus tanpa benar-benar dijalankan)
- Catatan migrasi DB (`0048_rbac_tier1_operational_roles.sql`) atau hal yang perlu diuji manual oleh user di aplikasi desktop.
```
