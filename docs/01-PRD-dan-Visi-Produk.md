# 01 — Product Requirements Document (PRD) & Visi Produk **Countimo**

> **Ketertelusuran Sumber**: `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/MODULE_MAP.md`, `erpnext-harvest/index/ARCHITECTURE_AND_REBUILD_ANALYSIS.md`, `erpnext-harvest/index/flow_agent_subsystem.json`.

---

## 1. Visi & Latar Belakang Produk

**Countimo** adalah aplikasi **ERP Desktop berbasis Rust** yang dibangun ulang secara *clean-room* dengan mengacu pada kedalaman struktur data, alur kerja lintas modul, dan navigasi **ERPNext v16** (`frappe 16.61.0`, `erpnext 16.60.0`, `erpnext_indonesia_localisation 1.2.0`), dirancang khusus untuk **UMKM Indonesia — dengan prioritas utama sektor Manufaktur/Produksi, Distribusi, Dagang, dan Jasa**.

### Masalah Nyata yang Diselesaikan
1. **ERP Enterprise Terlalu Kompleks untuk Operator UMKM**: ERP kelas enterprise memiliki ratusan layar dan formulir (pada hasil panen: `882` DocType, `14.683` field, `205` laporan). Karyawan UMKM sering kewalahan mencari menu, mengisi puluhan kolom berulang, dan menautkan pesanan ke produksi, surat jalan, faktur, dan pajak.
2. **Beban Infrastruktur & Biaya Langganan Cloud**: Banyak UMKM membutuhkan kepemilikan data penuh di kantor sendiri (*self-hosted*) dengan PC kantor spesifikasi rendah, namun tetap perlu diakses oleh staf lapangan/cabang secara **online**.
3. **Kepatuhan Pajak Indonesia (DJP CoreTax)**: UMKM yang sudah PKP membutuhkan dukungan langsung faktur pajak keluaran/masukan, NPWP/NIK/NITKU, kode transaksi faktur, serta ekspor XML CoreTax DJP tanpa perangkat lunak terpisah.
4. **Ketiadaan AI Agent yang Aman & Terikat Hak Akses**: Asisten AI umum tidak bisa bekerja langsung di dalam layar ERP, atau jika diberi akses tulis tanpa kontrol ketat berisiko merusak pembukuan dan melanggar pemisahan wewenang antar karyawan.

### Proposisi Nilai Utama Countimo
- **AI Agent In-App sebagai Fitur Utama**: Setiap karyawan memiliki asisten AI langsung di dalam aplikasi desktop yang mampu menjalankan **Tool Calling** (membaca data, merangkum laporan, memetakan dokumen lintas modul, menyiapkan draf transaksi) dan **Sandboxed In-App Computer Use** (menavigasi menu, mengisi form dan tabel item secara visual di dalam jendela Countimo), **tanpa membebani PC server UMKM** karena model LLM dapat dikonfigurasi mandiri pada tiap komputer desktop.
- **Tata Kelola Akses Terpusat oleh `Admin Server`**: Seluruh hierarki akun, batasan menu/dokumen/cabang, serta batas gerak AI Agent setiap karyawan dikendalikan mutlak oleh `Admin Server` dari komputer server.
- **Performa Native Rust + Antarmuka 100% Bahasa Indonesia**: Binary server Rust yang sangat ringan di PC kantor UMKM, dipadukan antarmuka desktop Tauri v2 berbahasa Indonesia dengan struktur menu yang familiar mengikuti ERPNext v16.

---

## 2. Target Pasar & Persona Pengguna

| Tier | Persona / Peran | Perangkat & Akses | Kebutuhan Utama | Batasan Kritis |
|---:|---|---|---|---|
| **Tier 0** | **Admin Server** (Pemilik IT / Penanggung Jawab Server Kantor) | PC Server UMKM (Akses Konsol Admin Server lokal/khusus) | Mengatur seluruh akun karyawan, hierarki peran, batas modul/cabang, kebijakan AI per akun, akses online/TLS, backup & restore database | Otoritas tertinggi sistem; satu-satunya yang berwenang membuat/mengubah hak akses akun & kebijakan server |
| **Tier 1** | **Admin Operasional / Pemilik Usaha** | Desktop Client (LAN / Online) | Mengatur profil perusahaan, Bagan Akun (COA), kebijakan akuntansi/stok/pajak, melihat seluruh dashboard & laporan keuangan | Tidak dapat mengambil alih kendali `Admin Server`, mengubah kebijakan keamanan server, atau mengakses akun di luar izin `Admin Server` |
| **Tier 2** | **Kepala Divisi / Approver** (Manajer Keuangan, Produksi, Gudang, Penjualan, Pembelian, Pajak) | Desktop Client (LAN / Online) | Memeriksa dan melakukan **Submit (`docstatus=1`)**, **Cancel (`docstatus=2`)**, dan **Amend** transaksi; memantau BOM, Work Order, HPP, dan ekspor CoreTax | Hanya berwenang pada modul & cabang/gudang yang ditetapkan `Admin Server` |
| **Tier 3** | **Staf Operasional** (Admin Penjualan, Staf Gudang, Operator Produksi, Staf Pembelian, Staf Akunting/Pajak) | Desktop Client (LAN / Online) | Membuat draf transaksi cepat dibantu **AI Agent** (ekstrak PO/faktur, isi form/tabel anak, cetak surat jalan/faktur) | Hanya melihat menu sesuai izin; tidak bisa `Submit`/`Cancel` tanpa wewenang; AI Agent-nya terkunci pada izin yang sama |
| **Tier 4** | **Auditor / Konsultan Pajak / Viewer** | Desktop Client (LAN / Online) | Membaca jejak audit, Buku Besar (`GL Entry`), Kartu Stok, dan `205` laporan secara *read-only* | Nol hak tulis/ubah/hapus; AI Agent hanya berjalan dalam mode baca (*read-only*) |

---

## 3. Ruang Lingkup Produk (Rekonsiliasi Terhadap `erpnext-harvest/`)

Berdasarkan `erpnext-harvest/index/modules_summary.json` (`40` modul, `882` DocType, `14.683` field):

### 3.1 Cakupan Aktif — 35 Modul (`826` DocType, `14.145` Field)
1. **Inti Platform, Keamanan, & AI Agent (Tahap Fondasi — Fase 1)**:
   - `Core` (`106` DT), `Desk` (`67` DT), `Flow` (`20` DT + `25` Flow Tool), `Workflow` (`9` DT), `Printing` (`8` DT), `Custom` (`7` DT), `Users`, `System`, `Data`, `Build`.
2. **Inti Bisnis UMKM Manufaktur, Dagang, Akuntansi & CoreTax (Prioritas Utama — Fase 2)**:
   - `Accounts` (`191` DT, `27` Submittable, `57` Report)
   - `Stock` (`76` DT, `15` Submittable, `52` Report)
   - `Manufacturing` (`50` DT, `8` Submittable, `21` Report) — *BOM, Production Plan, Work Order, Job Card, Workstation, Operation*
   - `Setup` (`40` DT, `8` Tree Master)
   - `Buying` (`20` DT, `4` Submittable, `10` Report)
   - `Selling` (`20` DT, `4` Submittable, `23` Report)
   - `ERPNext Indonesia Localisation / CoreTax` (`16` DT, `2` Submittable + `80` Custom Field + `201` Property Setter)
   - *(Total Fase 2: `7` modul inti bisnis, `413` DocType, `61` Submittable, `8.892` field, `164` laporan)*.
3. **Ekspansi Operasional Lengkap (Fase 3)**:
   - `CRM` (`28` DT), `Assets` (`26` DT), `Integrations` (`24` DT), `Email` (`17` DT), `Automation` (`16` DT), `Quality Management` (`16` DT), `Projects` (`15` DT), `Subcontracting` (`13` DT), `Support` (`11` DT), `Contacts` (`7` DT), `Maintenance` (`5` DT), `Regional` (`5` DT), `Utilities` (`4` DT), `Bulk Transaction` (`2` DT), `Communication` (`2` DT), `EDI` (`2` DT), `Geo` (`2` DT), `ERPNext Integrations` (`1` DT).

### 3.2 Modul di Luar Cakupan Desktop (Drop / Adaptasi Eksplisit — 5 Modul, `56` DocType, `538` Field)
Sesuai prinsip transparansi paritas, 5 modul spesifik CMS Web publik / layanan SaaS Frappe Cloud berikut ditandai eksplisit pada `docs/09-Matriks-Paritas-dan-Ketertelusuran.md`:
1. `Website` (`39` DT, `403` field) — **Drop**: CMS situs web & blog publik bukan tanggung jawab aplikasi ERP desktop UMKM.
2. `Portal` (`2` DT, `2` field) — **Drop**: Portal pelanggan web publik Frappe.
3. `Studio` (`10` DT, `93` field) — **Drop**: Visual builder internal Frappe Cloud Studio (digantikan `countimo-codegen` + kustomisasi `Custom Field` terkontrol).
4. `Email Delivery Service` (`0` DT, `2` sidebar link) — **Adaptasi**: Layanan relay email khusus Frappe Cloud diganti konfigurasi SMTP standar di modul `Email`.
5. `Telephony` (`5` DT, `40` field) — **Tunda / Drop v1.0**: Integrasi VoIP/PBX bukan prioritas UMKM tahap awal.

---

## 4. Fitur Unggulan & Pembeda Utama

1. **AI Agent In-App Per-Desktop (Zero-Trust Server Enforcement)**:
   - Berjalan langsung dari panel samping di dalam desktop Countimo; tiap komputer client dapat memilih model LLM sendiri (Cloud API ringan maupun Ollama lokal) agar server UMKM tidak berat.
   - Mendukung **Tool Calling terstruktur** (merujuk `25 Flow Tool` & `177` fungsi pemetaan dokumen di `erpnext-harvest/`) dan **In-App Computer Use terisolasi** (navigasi menu, baca konteks layar aktif, isi form/tabel anak, ekstrak faktur PDF/gambar).
   - **Wajib konfirmasi manusia** untuk seluruh aksi tulis/ubah/hapus/submit/API (`requires_confirmation = 1`), dengan otorisasi penuh di server sesuai akun yang login.
2. **Manufaktur UMKM Terintegrasi Penuh ke Stok & Akuntansi**:
   - Alur langsung dari Pesanan Penjualan / Rencana Produksi -> `BOM` -> `Perintah Kerja (Work Order)` -> `Kartu Kerja (Job Card)` -> mutasi bahan baku & barang jadi (`Stock Entry`) -> kalkulasi otomatis HPP & jurnal akuntansi (`GL Entry`).
3. **Kepatuhan Akuntansi PSAK & DJP CoreTax Indonesia Bawaan**:
   - Aritmetika uang `Decimal` mutlak (`0` kesalahan pembulatan *floating-point*), dokumen tersubmit bersifat imutabel (koreksi wajib via pembatalan & revisi), dan ekspor XML CoreTax langsung dari Faktur Penjualan.
4. **Antarmuka 100% Bahasa Indonesia dengan Navigasi Familiar ERPNext v16**:
   - Mengikuti pola `27` Sidebar modul dan `27` Workspace ERPNext v16 yang sudah teruji, namun seluruh label, pesan galat, tooltip, cetak faktur, dan panduan onboarding ditulis dalam Bahasa Indonesia yang baku dan konsisten.

---

## 5. Kriteria Keberhasilan Produk (Success Metrics)

| Metrik | Target v1.0 | Cara Pengukuran |
|---|---|---|
| **Efisiensi Input Transaksi dengan AI Agent** | Pengurangan waktu input transaksi multi-baris (PO/Faktur/BOM) ≥ 50% dibanding input manual | Pengujian skenario E2E terhadap 10 alur transaksi UMKM |
| **Keamanan & Isolasi Otorisasi** | 0 kasus eskalasi izin antar-tier akun maupun lewat *prompt injection* AI Agent | Suite uji penetrasi RBAC & Zero-Trust AI (`docs/10`) |
| **Integritas Akuntansi & Stok** | 100% transaksi `GL Entry` seimbang (`Debit == Kredit`) & 0 anomali pembulatan desimal | Property-based test `proptest` (`10.000+` skenario acak) |
| **Keringanan Server UMKM** | Server Rust aktif dengan RAM idle < 256 MB & lancar di PC RAM 4 GB untuk 10–25 desktop simultan | Benchmark beban simulasi transaksi simultan (`docs/10`) |
| **Ketertelusuran & Paritas** | 100% dari `882` DocType, `40` modul, dan `27` sidebar tercatat eksplisit statusnya | Audit otomatis `docs/09-Matriks-Paritas-dan-Ketertelusuran.md` |

---

## 6. Klausul Kepatuhan Lisensi Clean-Room

Untuk menjamin Countimo dapat didistribusikan secara komersial untuk pasar UMKM tanpa pelanggaran lisensi **GPLv3** ERPNext:
1. Folder `erpnext-harvest/` berperan **eksklusif sebagai dokumen spesifikasi observasi perilaku, struktur data, dan arsitektur navigasi** — **tidak pernah** dimasukkan ke dalam repositori build produk akhir maupun dikompilasi ke binary.
2. Seluruh kode backend Rust (`crates/`), frontend React/TypeScript (`apps/desktop/`), generator skema, dan migrasi SQL ditulis 100% dari awal oleh tim Countimo.
3. Seluruh string UI Bahasa Indonesia, pesan validasi, template format cetak (`docs/08`), Bagan Akun standar PSAK Indonesia, dan referensi aturan pajak CoreTax ditulis ulang dari standar publik PSAK & peraturan DJP Indonesia (tidak menyalin terjemahan atau fixture berhak cipta ERPNext).
4. Setiap keputusan desain yang diadaptasi dicatat dalam log ketertelusuran `docs/09-Matriks-Paritas-dan-Ketertelusuran.md`.
