# 05 — Spesifikasi Fitur Unggulan: AI Agent In-App (Tool Calling & Sandboxed In-App Computer Use)

> **Ketertelusuran Sumber**: `erpnext-harvest/index/flow_agent_subsystem.json`, `erpnext-harvest/raw/flow__flow_tool/*.json` (`25` Flow Tool), `erpnext-harvest/raw/flow__flow_skill/*.json` (`1` Flow Skill), `erpnext-harvest/ui/frappe_boot.json` (`flow_supported_file_types`: `24` format), `erpnext-harvest/index/er_and_module_integrations.json` (`177` mapper lintas modul).

---

## 1. Filosofi Desain: AI Agent Ringan untuk UMKM, Aman secara Zero-Trust

Fitur **AI Agent In-App** adalah nilai jual utama **Countimo** untuk memangkas waktu pekerjaan harian karyawan UMKM (input pesanan/faktur multi-baris, ekstraksi nota/PDF pemasok, pemeriksaan stok bahan baku sebelum produksi, pembuatan draf Work Order/BOM, hingga tanya-jawab laporan keuangan & pajak CoreTax).

Tiga aturan arsitektur tak tergoyahkan:
1. **Per-Desktop LLM (Server UMKM 0% Beban Inferensi)**:
   - PC server kantor UMKM tidak perlu GPU atau RAM besar. Setiap komputer desktop client memilih dan menjalankan koneksi LLM-nya sendiri (mis. Gemini Flash / OpenAI / Anthropic / OpenRouter / DeepSeek API, atau Ollama/llama.cpp lokal pada PC yang berspesifikasi tinggi).
   - Kunci API LLM lokal disimpan terenkripsi dalam **OS Credential Store** (`keyring`) di masing-masing desktop, tidak pernah dikirim atau disimpan dalam database server dalam bentuk terbuka.
2. **Zero-Trust Server-Side Enforcement (Batas Hak Akun Mutlak)**:
   - AI Agent pada PC karyawan **tidak memiliki akun super-user sendiri**. Setiap permintaan *Tool Calling* data ke server wajib membawa JWT sesi milik karyawan yang sedang login.
   - Server Rust mengevaluasi RBAC 4-lapis (`docs/04`) + **`ai_account_policy`** yang diatur oleh **`Admin Server`**. Jika akun Staf Gudang tidak boleh melihat `GL Entry` atau tidak boleh `Submit` `Sales Invoice`, maka perintah ke AI Agent (termasuk upaya *prompt injection*) akan selalu ditolak oleh server (`403 Forbidden`).
3. **Sandboxed In-App Computer Use (Khusus di Dalam Aplikasi Countimo)**:
   - Kemampuan *computer use* AI Agent **dibatasi 100% di dalam jendela aplikasi Countimo** melalui *Semantic UI Action Bridge* (React + Tauri IPC).
   - AI **tidak pernah** mengontrol kursor/keyboard sistem operasi, tidak bisa membaca tab browser lain, dan tidak bisa mengakses folder OS di luar lampiran yang secara sadar diunggah pengguna.

---

## 2. Arsitektur Dual-Mode AI Agent (`countimo-agent-core` + Tauri Bridge)

```mermaid
flowchart LR
    User["Karyawan (Chat / Upload Nota PDF/Gambar)"] --> Panel["Panel AI Agent Countimo (React)"]
    Panel --> Orch["Agent Orchestrator (Rust Tauri Client)"]
    Orch <--> LLM["LLM Pilihan PC Ini (Cloud API / Ollama Lokal)"]
    Orch -->|"1. In-App Computer Use (UI Only)"| UIBridge["Semantic UI Bridge (Navigasi, Baca Layar, Isi Form/Grid, Sorot Review)"]
    UIBridge <--> AppDOM["Jendela UI Countimo (Hanya Internal WebView)"]
    Orch -->|"2. Server Tool Calling (JWT Karyawan)"| ServerGate["Countimo Rust Server (RBAC + AI Policy + Confirm Gate)"]
    ServerGate --> DB[("PostgreSQL + Audit Flow Run")]
    Orch -->|"Jika requires_confirmation = 1"| ConfirmUI["Dialog Konfirmasi Manusia Wajib"]
    ConfirmUI -->|"Setujui + Token Konfirmasi Sekali Pakai"| ServerGate
```

### 2.1 Mode 1 — Structured Server Tool Calling
Digunakan untuk pekerjaan data yang cepat, akurat, dan deterministik (tidak perlu klik layar berulang):
- Mencari dan membaca dokumen (`baca_rekaman`, `cari_entitas`, `deskripsi_skema`) sesuai izin akun.
- Menjalankan salah satu dari `205` laporan (`jalankan_laporan`) dan merangkum anomali (mis. faktur jatuh tempo, bahan baku kurang untuk Work Order).
- Memanggil salah satu dari **`177` fungsi pemetaan dokumen lintas modul** (`erpnext-harvest/index/er_and_module_integrations.json`), misalnya mengubah `Sales Order` menjadi draf `Delivery Note` / `Sales Invoice` / `Work Order` / `Material Request`.
- Membaca dan mengekstrak lampiran nota/PO/faktur PDF/gambar (`baca_lampiran` — mendukung seluruh `24` format file pada `frappe_boot.json`).

### 2.2 Mode 2 — Sandboxed In-App Computer Use (Asistensi Visual di Dalam Aplikasi)
Digunakan saat karyawan ingin AI **bekerja langsung di layar yang sedang dilihat** agar karyawan bisa memeriksa dan melengkapi input secara visual sebelum disimpan:

| Primitive In-App Computer Use | Efek di Jendela Countimo | Wajib Konfirmasi? |
|---|---|:---:|
| `ui.baca_layar_aktif()` | Membaca rute aktif (`/desk/...`), jenis tampilan (List/Form/Tree/Report), nilai field yang sedang terbuka (tanpa field `Password`), dan error validasi form | Tidak (`0`) |
| `ui.navigasi_menu(rute)` | Membuka sidebar/workspace/form/laporan tujuan (hanya rute yang diizinkan `Module Profile` akun) | Tidak (`0`) |
| `ui.buka_formulir_baru(doctype)` | Membuka form draf baru untuk entitas yang diizinkan `CREATE` | Tidak (`0`) |
| `ui.isi_field_formulir(peta_field)` | Mengisi input form secara visual di layar + memicu validasi `fetch_from`/`depends_on` (status form masih *belum tersimpan* / dirty) | Tidak (karena belum menulis ke DB) |
| `ui.isi_baris_tabel_anak(tabel, baris[])` | Menambahkan/mengisi baris pada `377` editable grid (`Sales Invoice Item`, `BOM Item`, `Purchase Order Item`, dsb.) secara visual | Tidak (belum menulis ke DB) |
| `ui.sorot_field_butuh_review(fields[])` | Memberi sorotan visual & catatan di layar pada field yang meragukan (mis. kode pajak CoreTax atau harga satuan dari hasil OCR nota) | Tidak (`0`) |
| `ui.terapkan_filter_daftar(filters)` | Memasang filter pada List View atau Report View agar karyawan langsung melihat data yang dimaksud | Tidak (`0`) |
| `ui.simpan_draf()` / `ui.jalankan_submit()` | Memicu penyimpanan ke Server Rust — **selalu memunculkan Dialog Konfirmasi Manusia** + validasi ulang RBAC Server | **YA WAJIB (`1`)** |

---

## 3. Gerbang Keamanan & Kontrol `Admin Server` untuk AI Agent

1. **Gerbang Konfirmasi Kriptografis (*Signed Confirmation Token*)**:
   - Untuk seluruh **8 tool bertanda `requires_confirmation = 1`** (dan semua mutasi DB/aksi dokumen), Server Rust menolak eksekusi langsung jika tidak disertai **Confirmation Challenge Token** sekali pakai yang hanya diterbitkan setelah karyawan menekan tombol **"Konfirmasi & Jalankan"** pada dialog pratinjau UI (bukan teks balasan chat LLM!).
   - Dialog pratinjau menampilkan: nama dokumen, daftar field yang berubah, total nominal uang (`Decimal`), dampak stok/jurnal, serta batas izin akun.
2. **Pertahanan Terhadap Prompt Injection**:
   - Konten eksternal (teks dari lampiran PDF/nota pemasok, catatan pelanggan, hasil `web_fetch`) dibungkus sebagai **data tidak tepercaya (*untrusted data fence*)** yang tidak boleh memicu tool bertanda `requires_confirmation = 1` secara otomatis.
   - Tool `frappe/execute` (eksekusi kode bebas di ERPNext) **dinonaktifkan secara default** di Countimo UMKM dan hanya digantikan oleh *deterministic calculation/batch tools* yang tervalidasi di Rust (`Admin Server` tidak perlu khawatir akan eksekusi kode arbitrer!).
3. **Audit Penuh, Sitasi Sumber Data, & Kill-Switch (`Admin Server`)**:
   - Setiap prompt, tool call, argumen (tersanitasi dari rahasia), status persetujuan/penolakan user, dan ID dokumen yang terpengaruh dicatat ke tabel server `flow_session`, `flow_session_message`, dan `flow_run`.
   - Selaras dengan aturan desain `Countimo.figcraft` (`docs/12`): **setiap jawaban AI yang memuat angka finansial, stok, atau pajak wajib menyertakan chip referensi sumber query/dokumen terverifikasi** agar karyawan dapat mengklik dan membuktikannya langsung, dan saat Panel AI overlay kanan terbuka pada layar **`< 1360px`**, kartu insight kanan otomatis disembunyikan mulus agar tabel utama tetap terbaca lega.
   - `Admin Server` memiliki tombol **Matikan AI Global (Kill-Switch)** dan tombol nonaktifkan AI per karyawan yang berlaku seketika pada panggilan tool berikutnya.

---

## 4. Pemetaan Lengkap `20` DocType `Flow` & `25` `Flow Tool` (`erpnext-harvest/`)

<!-- AUTO-GENERATED-SECTION:FLOW-TABLES -->
### 4.1 Katalog Lengkap `25` `Flow Tool` (`8` Wajib Konfirmasi + `17` Baca/Bantu)

> **Sumber**: `erpnext-harvest/index/flow_agent_subsystem.json` & `erpnext-harvest/raw/flow__flow_tool/*.json`.

| # | Slug ERPNext (`Flow Tool`) | Nama Tool Countimo (ID) | `requires_confirmation` | `background` | Peran & Batasan Keamanan Zero-Trust |
|---:|---|---|:---:|:---:|---|
| 1 | `frappe/call_api` | `panggil_aksi_domain` | **YA (1)** | Tidak (0) | Memanggil aksi bisnis server terdaftar (bukan API bebas). *Wajib Token Konfirmasi + RBAC* |
| 2 | `frappe/create` | `buat_dokumen_draf` | **YA (1)** | Tidak (0) | Membuat 1 atau beberapa dokumen baru (draf). *Wajib Token Konfirmasi + Izin CREATE + Batas Nominal* |
| 3 | `frappe/delete` | `hapus_dokumen_draf` | **YA (1)** | Tidak (0) | Menghapus dokumen berstatus Draf. *Wajib Token Konfirmasi + Izin DELETE* |
| 4 | `frappe/describe` | `deskripsi_entitas` | Tidak (0) | Tidak (0) | Membaca skema field, relasi, dan aturan validasi DocType. *Hanya entitas yang boleh dibaca akun* |
| 5 | `frappe/describe_api` | `deskripsi_aksi_domain` | Tidak (0) | Tidak (0) | Membaca kontrak parameter aksi bisnis. *Read-only metadata* |
| 6 | `frappe/execute` | `eksekusi_kalkulasi_terbatas` | **YA (1)** | Tidak (0) | Di ERPNext: sandbox Python; di Countimo UMKM: **NON-AKTIF default** diganti kalkulator/batch deterministik Rust. *Wajib Konfirmasi & Diblokir untuk non-Tier 0* |
| 7 | `frappe/find_apis` | `cari_aksi_domain` | Tidak (0) | Tidak (0) | Mencari daftar fungsi pemetaan dokumen (`make_*`) yang tersedia. *Read-only metadata* |
| 8 | `frappe/find_doctypes` | `cari_entitas` | Tidak (0) | Tidak (0) | Mencari nama DocType/menu berdasarkan kata kunci Bahasa Indonesia/Inggris. *Disaring Module Profile akun* |
| 9 | `frappe/grep` | `cari_spesifikasi_skema` | Tidak (0) | Tidak (0) | Pencarian pola pada spesifikasi metadata/SOP internal (bukan kode sumber OS). *Read-only terisolasi* |
| 10 | `frappe/load_skill` | `muat_keterampilan_ai` | Tidak (0) | Tidak (0) | Memuat instruksi prosedur kerja (SOP/Skill) terverifikasi UMKM. *Read-only* |
| 11 | `frappe/read` | `baca_dokumen_referensi` | Tidak (0) | Tidak (0) | Membaca file panduan/templat yang diizinkan. *Read-only terisolasi* |
| 12 | `frappe/read_attachment` | `baca_lampiran` | Tidak (0) | Tidak (0) | Membaca isi file lampiran (PDF nota, gambar faktur, CSV, XLSX). *Bungkus dalam Untrusted Data Fence* |
| 13 | `frappe/read_records` | `baca_rekaman` | Tidak (0) | Tidak (0) | Query data DocType dengan filter dan paginasi. *Disaring ketat RBAC + User Permission (RLS)* |
| 14 | `frappe/read_screen` | `ui.baca_layar_aktif` | Tidak (0) | Tidak (0) | Membaca rute, form, tabel, dan error yang sedang terbuka di jendela Countimo. *Hanya internal WebView; Password disensor* |
| 15 | `frappe/request_secret` | `minta_kredensial_aman` | **YA (1)** | Tidak (0) | Meminta token/password langsung lewat modal UI aman ke OS Keyring/Vault. *Wajib Konfirmasi; rahasia tidak masuk riwayat chat LLM* |
| 16 | `frappe/run_action` | `jalankan_aksi_dokumen` | **YA (1)** | Tidak (0) | Menjalankan Submit, Cancel, Amend, atau transisi Workflow dokumen. *Wajib Token Konfirmasi + Izin SUBMIT/CANCEL* |
| 17 | `frappe/run_report` | `jalankan_laporan` | Tidak (0) | Tidak (0) | Menjalankan salah satu dari 205 laporan dengan filter akun. *Disaring ketat RBAC Laporan + RLS Cabang* |
| 18 | `frappe/search_attachments` | `cari_lampiran` | Tidak (0) | Tidak (0) | Pencarian semantik/kata kunci pada lampiran sesi aktif. *Terisolasi per sesi pengguna* |
| 19 | `frappe/search_docs` | `cari_panduan_countimo` | Tidak (0) | Tidak (0) | Mencari dokumentasi panduan pengguna Countimo Bahasa Indonesia. *Read-only lokal* |
| 20 | `frappe/search_knowledge` | `cari_basis_pengetahuan` | Tidak (0) | Tidak (0) | RAG pada `Flow Knowledge Base` (SOP, katalog harga, kebijakan UMKM). *Disaring hak akses basis pengetahuan* |
| 21 | `frappe/subagent` | `delegasi_subagen` | Tidak (0) | Tidak (0) | Menjalankan sub-tugas terisolasi (mis. audit 10 faktur) dalam konteks bersih. *Mewarisi batas RBAC akun induk* |
| 22 | `frappe/update` | `ubah_dokumen_draf` | **YA (1)** | Tidak (0) | Mengubah nilai field pada dokumen yang sudah ada. *Wajib Token Konfirmasi + Izin WRITE* |
| 23 | `frappe/update_memory` | `simpan_memori_preferensi` | Tidak (0) | Tidak (0) | Menyimpan preferensi kerja pribadi pengguna (mis. format ringkasan). *Terisolasi per pengguna* |
| 24 | `frappe/web_fetch` | `ambil_halaman_web` | **YA (1)** | Tidak (0) | Mengambil referensi halaman web publik (mis. kurs BI / peraturan DJP). *Wajib Konfirmasi + Whitelist Domain oleh Admin Server* |
| 25 | `frappe/web_search` | `cari_web_referensi` | Tidak (0) | Tidak (0) | Pencarian web referensi publik (bisa dinonaktifkan Admin Server). *Tunduk kebijakan internet Admin Server* |

### 4.2 Seluruh `20` Entitas Modul `Flow` (`erpnext-harvest/raw/doctypes/`)

| # | DocType ERPNext | Jenis | Field | Peran di Countimo (Server vs Client) | Sumber `erpnext-harvest/` |
|---:|---|---|---:|---|---|
| 1 | `Flow Agent` | Document | 22 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Agent.json` |
| 2 | `Flow Agent Knowledge Base` | Child Table | 1 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Agent Knowledge Base.json` |
| 3 | `Flow Agent Memory` | Document | 9 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Agent Memory.json` |
| 4 | `Flow Agent Skill` | Child Table | 1 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Agent Skill.json` |
| 5 | `Flow Agent Sub Agent` | Child Table | 1 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Agent Sub Agent.json` |
| 6 | `Flow Agent Tool` | Child Table | 1 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Agent Tool.json` |
| 7 | `Flow Knowledge Base` | Document | 5 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Knowledge Base.json` |
| 8 | `Flow Knowledge Chunk` | Document | 9 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Knowledge Chunk.json` |
| 9 | `Flow Knowledge Settings` | Single | 8 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Knowledge Settings.json` |
| 10 | `Flow Knowledge Source` | Document | 24 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Knowledge Source.json` |
| 11 | `Flow Model` | Document | 12 | Konfigurasi Mandiri Per-Desktop (API Key di OS Keyring) | `erpnext-harvest/raw/doctypes/Flow Model.json` |
| 12 | `Flow Provider` | Document | 5 | Konfigurasi Mandiri Per-Desktop (API Key di OS Keyring) | `erpnext-harvest/raw/doctypes/Flow Provider.json` |
| 13 | `Flow Run` | Document | 24 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Run.json` |
| 14 | `Flow Session` | Document | 13 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Session.json` |
| 15 | `Flow Session Attachment` | Child Table | 6 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Session Attachment.json` |
| 16 | `Flow Session Message` | Child Table | 6 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Session Message.json` |
| 17 | `Flow Settings` | Single | 6 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Settings.json` |
| 18 | `Flow Skill` | Document | 10 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Skill.json` |
| 19 | `Flow Tool` | Document | 14 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Tool.json` |
| 20 | `Flow Trigger` | Document | 18 | Server PostgreSQL (Audit & Kebijakan Admin Server) | `erpnext-harvest/raw/doctypes/Flow Trigger.json` |

### 4.3 Format Lampiran AI Terdukung (`24` Tipe dari `erpnext-harvest/ui/frappe_boot.json`)

`bmp`, `csv`, `docx`, `gif`, `htm`, `html`, `jpeg`, `jpg`, `json`, `log`, `markdown`, `md`, `pdf`, `png`, `rst`, `text`, `tif`, `tiff`, `tsv`, `txt`, `webp`, `xlsx`, `yaml`, `yml`
<!-- END-AUTO-GENERATED-SECTION:FLOW-TABLES -->
