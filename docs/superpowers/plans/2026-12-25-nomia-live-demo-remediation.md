# Nomia — Rancangan Lengkap & Execution Plan Perbaikan Pasca-Evaluasi Live Demo

- **Tanggal**: 2026-12-25
- **Target Eksekutor**: DeepSeek V4.1 via OpenCode
- **Basis Evaluasi**: Rekaman live demo & review produk (`2026-12-25 01-57-11.mkv`) + verifikasi langsung codebase Nomia (`Rust / Axum / PostgreSQL 16 / Tauri v2 + React 19 / Tailwind v4`)
- **Ruang Lingkup Ditunda (Eksplisit Out of Scope)**:
  1. **Manual Book Visual PDF (screenshot + anotasi lingkaran merah)**: ditunda hingga seluruh revisi UI pada rencana ini selesai dan stabil.
  2. **Modul Full HR / Payroll & PPh 21 (TER, BPJS, slip gaji, 1721-A1)**: ditunda ke roadmap fase berikutnya; pada siklus ini hanya merapikan UX *Setelan → Organisasi → Karyawan*.
  3. **Deep Rename Internal**: JANGAN mengubah nama crate (`countimo-*`), env var (`COUNTIMO_*`), header (`X-Countimo-*`), DB role (`countimo_app`), bundle ID (`id.countimo.desktop`), URI (`countimo://`), maupun atribut DOM semantik (`data-countimo-*`).

---

## Ringkasan 3 Gelombang Eksekusi

| Wave | Fokus | Item Utama | Risiko |
| --- | --- | --- | --- |
| **Wave 1** | Stabilisasi & Bug Kritis | (1.1) Fix RBAC `Akses ditolak` (`Asset`, `Project`, child tables), (1.2) Fix drag & drop glitch `PrintFormatDesigner.tsx`, (1.3) Sederhanakan tab `Field` `PrintFormatDesigner.tsx`, (1.4) Aktifkan popover tombol Lonceng Notifikasi, (1.5) Bersihkan `Modul Lain`, `Ekspansi Fase 3`, & kartu `Botanical Sage` | Tinggi (harus tuntas dulu) |
| **Wave 2** | Pengalaman Harian & AI UX | (2.1) Panel Asisten AI kanan bisa di-resize (`300px–600px`), (2.2) Quick selector **Provider/Model** & **Thinking Effort** (`low/medium/high/xhigh`) di panel chat AI + wire ke `countimo-agent-core` & Tauri, (2.3) Dashboard Beranda berbasis tab (`Ringkasan \| Penjualan \| Pembelian \| Persediaan`) | Sedang |
| **Wave 3** | Kelengkapan Pajak & Organisasi | (3.1) Permukaan lengkap modul **Pajak & CoreTax** (hubungkan DocType PPh/Withholding & PPN Masukan yang sudah ada di `specs/`), (3.2) Rapikan UX **Setelan → Organisasi → Karyawan** (hapus istilah kaku *Pohon Hierarki* / *Tambah Induk Baru* untuk master karyawan) | Rendah–Sedang |

---

## WAVE 1 — Stabilisasi, Bug Kritis & Pembersihan UI Teknis

### Task 1.1 — Perbaiki Bug RBAC `Akses ditolak` pada `Asset`, `Project`, dan `child_table`

#### Root Cause Terverifikasi di Codebase
1. **`PolicyGate::evaluate_doctype_with_context`** ([crates/countimo-rbac/src/policy_gate.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-rbac/src/policy_gate.rs#L60-L141)):
   - Tier 0 (`principal.tier.is_admin_server()`) memang bypass penuh.
   - Namun pada live demo, akun `server` yang didaftarkan lewat kode registrasi tidak mendapat Tier 0 (karena [auth_service.rs:1030](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-rbac/src/auth_service.rs#L1030-L1034) mencegah registrasi kode menjadi Tier 0) **dan** akun Tier 1 (`tier1_admin_ops` — *Admin Operasional / Pemilik*) di [migrations/0003_seed_rbac_defaults.sql:113](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/migrations/0003_seed_rbac_defaults.sql#L113) hanya memiliki `["System Manager", "Workspace Manager", "All", "Analytics", "Desk User", "Employee", "Flow User", "Prepared Report User"]`.
   - Sementara [specs/doctypes/asset.json:22-90](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/specs/doctypes/asset.json#L22-L90) hanya memberi izin ke `Accounts User` & `Quality Manager` (BUKAN `System Manager`), dan [specs/doctypes/project.json:30-87](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/specs/doctypes/project.json#L30-L87) hanya memberi izin ke `Projects Manager` & `Projects User` (BUKAN `System Manager`). Akibatnya, pemilik usaha / Admin Operasional (Tier 1) pun langsung ditolak `403` saat membuka **Aset & Penyusutan** dan **CRM & Proyek**.
2. **Child Table tanpa `permissions` sendiri**:
   - [specs/doctypes/journal_entry_account.json](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/specs/doctypes/journal_entry_account.json#L1-L19) berjenis `"kind": "child_table"` sehingga array `permissions` kosong (`[]`).
   - `PolicyGate` mengevaluasi `effective_perms` yang kosong menjadi `allowed = false` untuk semua akun non-Tier 0.

#### Solusi Target
1. **Tier 1 (`Admin Operasional / Pemilik`) & Role `System Manager` di `PolicyGate` + Preset Seed**:
   - Di [crates/countimo-rbac/src/policy_gate.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-rbac/src/policy_gate.rs):
     - Untuk `spec.kind == DoctypeKind::ChildTable` (ketika `effective_perms` kosong dan bukan diblokir Module Profile), izinkan `Read`/`Write`/`Create`/`Delete` jika `principal` memiliki peran operasional yang relevan (minimal `System Manager`, `Accounts Manager`, `Accounts User`, `Sales Manager`, `Sales User`, `Purchase Manager`, `Purchase User`, `Stock Manager`, `Stock User`, `Manufacturing Manager`, `Projects Manager`) atau idealnya cek izin dari parent DocType bila diketahui / fallback peran operasional. **Tetap jaga** bahwa `Tier0Only` governance endpoints (`PolicyGate::require_tier0`) TIDAK boleh pernah terbuka untuk Tier 1–4.
   - Buat migrasi baru `migrations/0048_rbac_tier1_operational_roles.sql` (dan daftarkan di `NON_CODEGEN_MIGRATIONS` pada [crates/countimo-codegen/src/lib.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-codegen/src/lib.rs#L17-L27)):
     - Perbarui `sys_rbac_tier_preset` untuk `tier = 1` (`tier1_admin_ops`) agar menyertakan peran manajer operasional standar (`Accounts Manager`, `Stock Manager`, `Sales Manager`, `Purchase Manager`, `Manufacturing Manager`, `Projects Manager`, `Pajak Admin`, `HR Manager`, `Quality Manager`) sehingga pemilik usaha / Admin Operasional tidak tertolak pada `Asset`, `Project`, `Pajak`, dsb.
     - Perbarui juga akun aktif `tier = 1` yang sudah ada agar mendapat role operasional tambahan (idempoten, pakai deduplikasi `jsonb`).
2. **UI Hint Tier Akun + Bersihkan Menu Child Table Mentah**:
   - Di [apps/desktop/src/shell/navConfig.ts](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/shell/navConfig.ts): hapus item child table mentah yang membingungkan dari dropdown menu utama (`journal_entry_account`, `sales_invoice_item`, `sales_order_item`, `purchase_invoice_item`, `stock_entry_detail`, `bom_item`) karena baris anak seharusnya diedit di dalam dokumen induknya, bukan sebagai halaman terpisah.
   - Di [apps/desktop/src/shell/AppHeader.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/shell/AppHeader.tsx#L237-L245): tampilkan badge Tier yang jujur di dropdown profil (mis. `Admin Server (Tier 0)`, `Admin Operasional (Tier 1)`, `Staf (Tier 3)`) agar pengguna langsung tahu status akunnya.

#### Kriteria Terima & Tes
- Unit test baru di `crates/countimo-rbac/tests/s1a_unit_tests.rs`:
  - Tier 0 tetap bypass penuh & Tier 1 tetap 403 di endpoint `require_tier0`.
  - Tier 1 dengan preset baru mendapat izin `Read`/`Write` pada `Asset`, `Project`, dan `Journal Entry Account` (`child_table`).
  - Tier 4 (`Auditor`) tetap read-only dan tidak bisa menulis `child_table`.
- `cargo test --offline -p countimo-rbac -p countimo-codegen` lulus 100%.

---

### Task 1.2 — Perbaiki Bug Drag & Drop Glitch di `Desainer Format Dokumen`

#### Root Cause Terverifikasi di [PrintFormatDesigner.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/PrintFormatDesigner.tsx)
1. **Canvas Layout Shift saat `pointerdown`** ([lines 2078–2190](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/PrintFormatDesigner.tsx#L2078-L2190)):
   - Memilih blok inti me-mount `core-block-inspector` secara kondisional di atas kanvas (`flex-1`), mendorong kanvas turun 40–110px *saat tombol mouse masih ditekan*, membuat koordinat `startY` langsung meleset.
2. **Reload `<iframe srcDoc>` di Tengah Drag** ([lines 248–270](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/PrintFormatDesigner.tsx#L248-L270) & [lines 585–629](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/PrintFormatDesigner.tsx#L585-L629)):
   - `onMove` memutasi `layout` pada setiap pixel gerakan → memicu `previewPrintLayout` API setiap 250ms → mengganti `iframe.srcDoc` → WebKitGTK berkedip putih & melompat di tengah drag.
3. **Lompatan Flow → Absolute pada Drag Pertama** ([line 553](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/PrintFormatDesigner.tsx#L553) & [crates/countimo-print/src/html.rs:261](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-print/src/html.rs#L261)):
   - Saat `block_layouts` kosong, HTML dirender dalam normal flow; begitu satu blok disentuh, semua 7 blok langsung dipaksa ke koordinat hardcoded `defaultCoreBlockBoxes` dengan `position: absolute`, membuat blok lain mendadak berpindah/menumpuk/terpotong.
4. **Tidak Ada `setPointerCapture` dan Tidak Ada Draft Drag State**:
   - Drag state langsung mengubah state induk, dan pointer bisa lepas saat keluar area elemen.

#### Solusi Target
1. **Stabilkan Tinggi Header Kanvas (Zero Layout Shift)**:
   - Jangan mount/unmount `core-block-inspector` dan `canvas-el-inline-inspector` di atas kanvas secara bergantian yang mengubah tinggi viewport kanvas.
   - Pindahkan inspektor properti elemen/blok terpilih ke **panel kiri** (atau ke **slot fixed-height / floating bottom bar** di luar flow tinggi kanvas) sehingga koordinat `Y` kanvas tidak pernah bergeser 1px pun saat blok diklik atau dilepas.
2. **Pisahkan `dragDraft` Lokal dari `layout` (Zero API Call & Zero Iframe Reload Saat Drag)**:
   - Tambahkan state/ref `activeDragBox: { targetKind: "block" | "element"; id: string; box: PrintBlockBoxMm } | null` dan flag `isDraggingRef`.
   - Selama `pointermove`: **hanya perbarui `activeDragBox`** (render kotak overlay & guideline dari `activeDragBox` menggunakan `requestAnimationFrame` throttle), **JANGAN memanggil `setLayout`** dan **JANGAN memicu `previewPrintLayout`**!
   - Gunakan `(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId)` pada `pointerdown` dan clamp koordinat dalam batas kertas `(0..dims.w - w, 0..dims.h - h)`.
   - Pada `pointerup`: barulah commit **sekali** ke `setLayout(...)` sehingga preview backend hanya dirender 1× setelah pengguna selesai melepas objek.
3. **Hilangkan Lompatan Flow → Absolute**:
   - Pastikan default template (`defaultLayout()` dan `crates/countimo-print/src/html.rs`) punya posisi awal blok inti yang konsisten antara overlay kotak drag dan hasil render HTML:
     - Saat `previewHtml` dirender untuk layout standar, posisikan `defaultCoreBlockBoxes(dims)` agar selaras secara vertikal dengan proporsi nyata dokumen (header `12..34mm`, title `38..48mm`, meta `52..72mm`, items_table `76..136mm`, totals `140..168mm`, signatures `176..206mm`, footer `dims.h - 18..dims.h - 8mm`), dan pastikan `crates/countimo-print/src/html.rs` memakai `overflow: visible` dan tidak memotong blok header saat `use_abs_root = true`.
   - Tambahkan opsi tombol **Kunci Posisi** atau **Snap 2mm** yang bekerja halus tanpa memicu jitter pada angka pecahan (`Math.round`).

#### Kriteria Terima & Tes
- Update & tambah tes di [apps/desktop/src/__tests__/printDesigner.test.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/__tests__/printDesigner.test.tsx):
  - Simulasi `pointerdown` → 10× `pointermove` → `pointerup`: verifikasi `previewPrintLayout` **tidak dipanggil** selama `pointermove`, dan hanya dipanggil setelah `pointerup`.
  - Verifikasi kotak blok berpindah ke posisi akhir yang tepat & ter-clamp dalam batas halaman.
  - `cargo test --offline -p countimo-print` tetap lulus 100%.

---

### Task 1.3 — Sederhanakan Tab `Field` di `Desainer Format Dokumen`

#### Masalah dari Live Demo
- [PrintFormatDesigner.tsx:1360-1462](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/PrintFormatDesigner.tsx#L1360-L1462) membuang seluruh daftar puluhan field (termasuk kolom teknis seperti `doc.amended_from`, `doc.naming_series`, `doc.posting_time`, dll.) dalam satu scroll panjang penuh kode `{{...}}`.

#### Solusi Target
1. **Curated Default (Field Penting Saja — maks ~8–10 item)**:
   - Di tab `Field`, tampilkan secara default hanya field yang benar-benar dipakai bisnis harian (mis. *Nama Pelanggan*, *Alamat*, *No. Dokumen*, *Tanggal*, *Jatuh Tempo*, *Grand Total*, *PPN*, *NPWP*, *Nama Perusahaan*) dengan label Bahasa Indonesia yang ramah (sembunyikan sintaks `{{doc.xxx}}` ke tooltip/teks sekunder kecil, jangan jadi sorotan utama).
2. **Tombol `+ Tambah Field Lainnya` → Modal / Overlay Card Terkategorisasi**:
   - Tambahkan tombol primer **`+ Tambah Field`** (mengikuti gaya modal form *Buat Pesanan Pembelian* / *Buat Master Barang*).
   - Di dalam modal terdapat:
     - **Tab / Filter Kategori**: `Dokumen` | `Pihak (Pelanggan/Pemasok)` | `Perusahaan` | `Keuangan & Pajak` | `Pengguna` | `Kustom (Teks Bebas / Kotak Input)`.
     - **Kolom Pencarian** instan.
     - Opsi tujuan sisip yang sederhana (dropdown/radio: *Taruh di Kanvas*, *Sisipkan ke Kop/Header*, *Sisipkan ke Footer*, *Sisipkan ke Judul*).
     - Kategori **`Kustom`** langsung menyediakan tombol cepat *Kotak Teks Bebas*, *Label + Isian (Textbox)*, dan *Kotak Centang*.
   - Saring/sembunyikan field internal sistem (`amended_from`, `docstatus`, `idx`, `lft`, `rgt`, `naming_series`, `owner`, `modified_by`) kecuali pengguna mengaktifkan checkbox *"Tampilkan field teknis lanjutan"*.

---

### Task 1.4 — Aktifkan Popover Tombol Lonceng Notifikasi

#### Root Cause Terverifikasi
- [apps/desktop/src/shell/AppHeader.tsx:186-195](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/shell/AppHeader.tsx#L186-L195) merender `<button aria-label="Notifikasi"><Bell /></button>` **tanpa handler `onClick`**.

#### Solusi Target
1. Tambahkan state `notifOpen` + ref click-outside (konsisten dengan `profileOpen` / `menuRef` di file yang sama).
2. Saat diklik, buka popover (`w-80 rounded-2xl border ...`) yang memuat:
   - Header: **Notifikasi & Pengumuman** + tombol **Muat Ulang**.
   - Jika backend menyediakan log notifikasi (`GET /api/v1/messaging/notifications` atau jika kosong/offline), tampilkan 5–10 notifikasi terbaru (judul, waktu relatif, status baca).
   - **Empty State yang jelas** saat tidak ada data: ikon lonceng redup + *"Belum ada notifikasi atau pengumuman baru."* (dan jika `serverOnline === false`, tampilkan 1 kartu peringatan *"Server Nomia sedang offline — periksa koneksi server."*).
3. Tambahkan unit test di `apps/desktop/src/__tests__/shellPhase1b.test.tsx`: klik tombol `Notifikasi` membuka popover dan menampilkan empty state / peringatan offline.

---

### Task 1.5 — Bersihkan `Modul Lain` (`Ekspansi Fase 3`), Data Kotor, dan Kartu `Botanical Sage`

#### Target Perubahan (Sesuai Keputusan Produk)
1. **Perbaiki [apps/desktop/src/App.tsx:307](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/App.tsx#L307)**:
   - Ganti `{ label: "Tema Visual", val: "Botanical Sage", note: "Light & Dark Mode" }` → `{ label: "Desain Antarmuka", val: "TailAdmin v2", note: "Mode Terang & Gelap" }`.
2. **Rapikan [apps/desktop/src/shell/navConfig.ts:231-245](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/shell/navConfig.ts#L231-L245)**:
   - Ganti label tab `Ekspansi Fase 3` → hapus tab overview teknis tersebut; jadikan `CRM & Proyek` sebagai tab pertama di `Modul Lain` (atau ganti nama area `Modul Lain` → `CRM & Proyek` bila hanya berisi fitur bisnis relevan).
   - **Sembunyikan dari sidebar pelanggan biasa** (tetap pertahankan komponen & route backend-nya agar tidak memutus API/tes):
     - `Workflow & Otomasi` (log `JOB-AUTO-*` / `countimo.automation...` jangan tampil ke user bisnis)
     - `Dasbor & Onboarding` (daftar ID `Dash-1797...`)
     - `Pengetahuan Flow` (daftar `SOP-DATA-1797...` — manajemen memori/skill AI sudah jauh lebih rapi di `Setelan → Model & AI → Brain / Memory`)
   - **Pindahkan sesuai konteks bisnis**:
     - Tambahkan **Kontak** (daftar kontak pelanggan/pemasok bersih) di bawah **Penjualan** (atau dropdown Pelanggan/Kontak), bukan di `Kontak & EDI`.
     - Pindahkan **Integrasi Email (SMTP)** ke bawah **Setelan** (sebagai sub-item `Integrasi & Email`), dan sembunyikan tab teknis `EDI` / `Webhook` di belakang toggle *"Mode Lanjutan (Admin Server)"* khusus Tier 0.
3. **Pastikan Test Integration / Phase 3 Views Tidak Putus**:
   - Cek [apps/desktop/src/__tests__/phase3Views.test.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/__tests__/phase3Views.test.tsx) dan [apps/desktop/src/__tests__/shellPhase1b.test.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/__tests__/shellPhase1b.test.tsx) — komponen view tetap diekspor & dapat diuji; yang dirapikan adalah navigasi sidebar default untuk pengguna bisnis.
4. **Sapu Sisa Label Kecil**:
   - Ganti `Contoh UMKM:` → `Contoh:` di [apps/desktop/src/shell/CommandPalette.tsx:177](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/shell/CommandPalette.tsx#L177).

---

## WAVE 2 — Pengalaman Harian & Asisten AI UX

### Task 2.1 — Panel Asisten AI Kanan Bisa Di-Resize (Drag Handle)

#### Lokasi Target
- [apps/desktop/src/components/AiPanelOverlay.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/AiPanelOverlay.tsx#L154-L160)

#### Spesifikasi Implementasi
1. Ganti lebar statis `w-[340px]` / `w-[290px]` menjadi lebar dinamis berbasis state `panelWidth` (default `360px`, atau `300px` pada narrow viewport), disimpan ke `localStorage` (`nomia_ai_panel_width`).
2. Clamp lebar ketat pada **`min = 300px`**, **`max = Math.min(640, Math.floor(window.innerWidth * 0.5))`**.
3. Pasang **vertical drag splitter** (`w-1.5 cursor-col-resize hover:bg-brand-500/40 active:bg-brand-500`) di tepi kiri `<aside data-testid="panel-ai">`:
   - Gunakan `pointerdown` + `setPointerCapture` + `pointermove` + `pointerup` (ringan, tanpa memblokir seleksi teks di dalam chat).
   - Double-click pada splitter mengembalikan lebar ke default `360px`.
4. Tambahkan tombol kecil **Perlebar / Normal** (`Maximize2` / `Minimize2`) di header panel AI untuk pengguna touchpad.
5. **Sidebar Kiri**: tetap menggunakan mode collapse/expand yang sudah ada (`276px ↔ 80px`) agar navigasi dan tabel tidak pecah — jangan ditambah drag-resize bebas pada sidebar kiri.

---

### Task 2.2 — Quick Selector **Provider/Model** & **Thinking Effort** di Panel Chat AI

#### Arsitektur End-to-End (Frontend → Tauri → `countimo-agent-core`)
1. **Rust Core (`crates/countimo-agent-core`)**:
   - Di [crates/countimo-agent-core/src/llm.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-agent-core/src/llm.rs):
     - Tambahkan enum:
       ```rust
       #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
       #[serde(rename_all = "snake_case")]
       pub enum ThinkingEffort {
           Low,
           #[default]
           Medium,
           High,
           Xhigh,
       }
       ```
     - Tambahkan field opsional `#[serde(default)] pub thinking_effort: Option<ThinkingEffort>` pada `LlmProviderConfig` (tetap backward-compatible dengan deserialisasi JSON lama!).
     - Terapkan mapping *graceful* per provider di `HttpLlmProvider`:
       - **OpenAI-compat (termasuk OpenAI / DeepSeek / OpenRouter)**:
         - Hanya kirim `reasoning_effort` (`"low" | "medium" | "high"`) bila model mendukung reasoning (mis. nama model mengandung `reasoner`, `r1`, `o1`, `o3`, `o4`, `gpt-5`, `v4`, `thinking`, atau `deepseek-v4`) — untuk `Xhigh`, map ke `"high"` (atau `"xhigh"` untuk endpoint yang mendukung; jika provider menolak field `reasoning_effort` dengan HTTP 400, fallback retry 1× tanpa `reasoning_effort` agar tidak pernah memecahkan model non-reasoning!).
       - **Anthropic**: jika `thinking_effort` di-set dan model Claude 3.7+/4+, bisa kirim `thinking: { type: "enabled", budget_tokens: ... }` (`low=1024`, `medium=4096`, `high=8192`, `xhigh=16384`) dengan `max_tokens` disesuaikan, plus fallback aman bila HTTP 400.
       - **Gemini**: jika model Gemini 2.5+/3+, kirim `generationConfig.thinkingConfig.thinkingBudget` (`low=512`, `medium=2048`, `high=8192`, `xhigh=16384`), fallback aman bila HTTP 400.
       - **Ollama**: kirim `think: true` (jika `thinking_effort` >= `Medium` dan model reasoning seperti `deepseek-r1`/`qwen3`) atau lewati untuk model biasa.
     - Re-export `ThinkingEffort` dari `crates/countimo-agent-core/src/lib.rs`.
2. **Tauri Command ([apps/desktop/src-tauri/src/commands/agent.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src-tauri/src/commands/agent.rs))**:
   - Pada `AiSendTurnInput`, tambahkan field opsional:
     - `pub model_override: Option<String>`
     - `pub thinking_effort: Option<ThinkingEffort>`
   - Di `ai_send_turn`: jika `request.provider_id` dikirim, gunakan provider tersebut; jika `request.model_override` tidak kosong, override `cfg.model`; jika `request.thinking_effort` ada, set `cfg.thinking_effort`.
   - Tambahkan juga command ringan (atau perluas respons `list_llm_provider_configs`) agar panel chat bisa membaca daftar semua provider yang sudah disimpan beserta model aktifnya dan status `active_provider_id`.
3. **Frontend ([AiPanelOverlay.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/AiPanelOverlay.tsx) & [App.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/App.tsx))**:
   - Di bawah kotak input chat (`<form>`), tambahkan **toolbar kompak 1 baris** bergaya Antigravity:
     - **Dropdown Model / Provider** (mis. `DeepSeek • deepseek-flash`, `Ollama • qwen2.5:7b`, `Gemini • gemini-2.5-flash`) — memuat semua provider tersimpan dari `list_llm_provider_configs` (termasuk daftar model yang pernah di-scan bila tersedia di state/localStorage), plus tombol cepat *"Tambah / Atur Provider..."* yang membuka `LlmSettingsModal`.
     - **Dropdown Thinking Effort** (`Low` | `Medium` | `High` | `Extra High`) dengan ikon kecil (`Brain` / `Gauge`), default `Medium`, tersimpan di `localStorage` (`nomia_ai_thinking_effort`).
   - Saat user mengirim pesan, teruskan `{ providerId, modelOverride, thinkingEffort }` dari `AiPanelOverlay` → `onSendTurn` → `App.tsx` → `invoke("ai_send_turn", ...)`.
   - Jika `LlmSettingsModal` ditutup setelah simpan provider baru, refresh daftar model di `AiPanelOverlay` secara otomatis.

#### Kriteria Terima & Tes
- Rust unit test di `crates/countimo-agent-core`: serialisasi `ThinkingEffort`, backward compatibility `LlmProviderConfig` tanpa `thinking_effort`, dan fallback aman saat HTTP 400.
- Frontend test di `apps/desktop/src/__tests__/aiAgent.test.tsx`: dropdown model & thinking effort tampil, pilihan terkirim ke `onSendTurn`, dan persist di state.

---

### Task 2.3 — Dashboard Beranda Berbasis Tab (`Ringkasan | Penjualan | Pembelian | Persediaan`)

#### Lokasi Target
- [apps/desktop/src/components/BerandaDashboard.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/BerandaDashboard.tsx)

#### Spesifikasi Implementasi
1. Tambahkan **Tab Switcher Utama** di bagian atas halaman `Beranda` (di bawah header Beranda, jelas & ramah awam):
   - **`Ringkasan`** (tampilan menyeluruh saat ini: KPI utama, tren pemasukan vs pengeluaran, rasio faktur, akses cepat)
   - **`Penjualan (Pemasukan)`**:
     - 4 Kartu KPI ramah awam: *Total Penjualan*, *Faktur Lunas / Disubmit*, *Pesanan Berjalan (SO)*, *Pelanggan Aktif*.
     - Grafik Penjualan Bulanan (BarChart) + Tabel **Faktur Penjualan Terbaru** + CTA *Buat Faktur Penjualan* & *Buat Pesanan Penjualan*.
   - **`Pembelian (Pengeluaran)`**:
     - 4 Kartu KPI ramah awam: *Total Pembelian*, *Faktur Beli Disubmit*, *Pesanan Beli (PO)*, *Pemasok Aktif*.
     - Grafik Pengeluaran Pembelian Bulanan (BarChart) + Tabel **Faktur Pembelian Terbaru** + CTA *Buat Pesanan Pembelian* & *Buat Faktur Pembelian*.
   - **`Persediaan (Stok)`**:
     - 4 Kartu KPI ramah awam: *Total Master Barang*, *Jumlah Gudang*, *Mutasi Stok Terbaru*, *Permintaan Material*.
     - Tabel **Daftar Barang Terbaru / Status Stok** (nama, kode, kelompok, satuan) + Tabel **Mutasi Stok Terbaru** + CTA *Tambah Barang* & *Catat Mutasi Stok*.
2. **Efisiensi Fetch (Lazy per Tab)**:
   - Data tambahan (`purchase_order`, `supplier`, `warehouse`, `stock_entry`, `material_request`) hanya di-fetch saat tab `Pembelian` atau `Persediaan` dibuka (atau `Promise.allSettled` ringan dengan cache di state sampai klik *Muat Ulang*), sehingga waktu buka Beranda awal tetap instan dan tidak menimbulkan 403 error yang memblokir layar jika peran user terbatas (gunakan `Promise.allSettled` + empty state yang ramah).
3. **Bahasa Awam**:
   - Hindari jargon seperti *"DocType aktif"* di kartu utama Beranda — ganti dengan bahasa bisnis sederhana (contoh: *"Belum ada transaksi bulan ini. Klik tombol di bawah untuk mencatat penjualan pertama."*).

---

## WAVE 3 — Kelengkapan Modul Pajak & Penyempurnaan UX Organisasi

### Task 3.1 — Lengkapi Menu `Pajak & CoreTax` (PPN & PPh yang Sudah Ada di Specs)

#### Temuan Audit Codebase
`specs/doctypes/index.json` **sudah memiliki** DocType pajak lengkap yang belum ditautkan ke sidebar `Pajak & CoreTax`:
- `tax_withholding_category` (*Kategori Potong/Pungut Pajak (PPh)* — PPh 21/23/4(2)/22)
- `coretax_importer` (*Impor CoreTax / PPN Masukan*)
- `sales_taxes_and_charges_template` (*Templat Pajak Penjualan*)
- `purchase_taxes_and_charges_template` (*Templat Pajak Pembelian*)
- `item_tax_template` (*Templat Pajak Barang*)
- `tax_category` (*Kategori Pajak*)

#### Solusi Target
1. Perbarui area `laporan_pajak` di [apps/desktop/src/shell/navConfig.ts:214-230](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/shell/navConfig.ts#L214-L230):
   - `CoreTax XML` (`coretax_xml_exporter`)
   - `PPN Keluaran` (`vat_output_metadata`)
   - `Impor CoreTax / Masukan` (`coretax_importer`)
   - `Nomor Faktur Pajak (NSFP)` (`tax_invoice_number`)
   - `PPh (Potong/Pungut)` (`tax_withholding_category`)
   - `Templat & Kategori Pajak` (dropdown):
     - `Templat Pajak Penjualan` (`sales_taxes_and_charges_template`)
     - `Templat Pajak Pembelian` (`purchase_taxes_and_charges_template`)
     - `Templat Pajak Barang` (`item_tax_template`)
     - `Kategori Pajak` (`tax_category`)
   - `Setelan Pajak ID` (`indonesia_localisation_settings`)
2. Pastikan semua DocType pajak di atas dapat diakses oleh `Admin Server (Tier 0)`, `Admin Operasional (Tier 1)`, dan peran `Pajak Admin` / `Accounts Manager` tanpa `403`.

---

### Task 3.2 — Rapikan UX `Setelan → Organisasi → Karyawan`

#### Masalah dari Live Demo
- [apps/desktop/src/components/MetadataTreeView.tsx:256](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/MetadataTreeView.tsx#L256) menampilkan judul kaku **`Pohon Hierarki: Karyawan`** dan tombol **`Tambah Induk Baru`**, serta empty state *"Belum ada node Karyawan. Klik 'Tambah Induk Baru' untuk membuat akar pohon."* — membuat pemilik bisnis bingung apakah ini untuk mendaftarkan perusahaan atau karyawan.

#### Solusi Target
1. Di [MetadataTreeView.tsx](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/apps/desktop/src/components/MetadataTreeView.tsx):
   - Sediakan label kontekstual yang manusiawi untuk DocType pohon tertentu (`employee`, `department`, `account`, `cost_center`):
     - `employee`: judul **"Struktur & Daftar Karyawan"**, subtitle *"Kelola data karyawan dan struktur atasan-bawahan (opsional)."*, tombol **"+ Tambah Karyawan"**, empty state *"Belum ada data karyawan. Klik '+ Tambah Karyawan' untuk menambahkan karyawan pertama."*
     - `department`: judul **"Struktur Departemen"**, tombol **"+ Tambah Departemen"**.
     - `account`: judul **"Bagan Akun (COA)"**, tombol **"+ Tambah Akun Induk"**.
     - `cost_center`: judul **"Pusat Biaya"**, tombol **"+ Tambah Pusat Biaya"**.
   - Tambahkan tombol pengalih cepat **`Tampilan Daftar` ↔ `Tampilan Struktur`** (atau buka tampilan tabel daftar secara default untuk `employee` jika pengguna lebih terbiasa dengan daftar karyawan biasa).

---

## Gerbang Verifikasi Wajib (Setelah Setiap Wave & Final)

Jalankan semua perintah berikut dan pastikan **0 error / 0 warning**:
```bash
# 1. Frontend typecheck, unit/integration tests, production bundle
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop test
npm --prefix apps/desktop run build

# 2. Rust formatting, clippy, unit tests & server compile
cargo fmt --all -- --check
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo test --offline -p countimo-rbac -p countimo-codegen -p countimo-agent-core -p countimo-print
cargo check --offline -p countimo-server

# 3. Tauri desktop Rust tests & release binary check (non-bundle)
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline
npm --prefix apps/desktop exec -- tauri build --no-bundle -- --offline

# 4. Sinkronkan Graphify knowledge graph
graphify update .
```

Jika database PostgreSQL 16 dev aktif (`127.0.0.1:5433`), verifikasi juga bahwa migrasi `0047_rebrand_nomia_labels.sql` dan `0048_rbac_tier1_operational_roles.sql` berjalan bersih tanpa error.
