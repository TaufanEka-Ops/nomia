# 04 — Spesifikasi Keamanan, Hierarki Akun, & RBAC (**Admin Server** Governance)

> **Ketertelusuran Sumber**: `erpnext-harvest/raw/lists/Role.json` (`52` Role), `erpnext-harvest/raw/lists/Role Profile.json` (`5` Role Profile), `erpnext-harvest/raw/lists/Custom DocPerm.json` (`9` Custom DocPerm), `erpnext-harvest/index/doctypes_index.json` (`1.575` baris `DocPerm`), `erpnext-harvest/raw/doctypes/User Permission.json`, `erpnext-harvest/raw/doctypes/Module Profile.json`.

---

## 1. Prinsip Tata Kelola Akses Countimo

Sesuai kebutuhan operasional **self-hosted UMKM** yang diakses secara **LAN maupun Online** oleh seluruh karyawan, Countimo memisahkan otoritas infrastruktur server dari otoritas operasional bisnis secara mutlak:

1. **Otoritas Tunggal Pengelolaan Akun pada `Admin Server` (Tier 0)**:
   - Seluruh pembuatan akun, penetapan tier & peran (*Role*), batasan modul, batasan cabang/gudang, kebijakan AI per akun, hingga pencabutan sesi karyawan **hanya dapat diatur oleh `Admin Server`**.
   - Karyawan maupun `Admin Operasional` (Tier 1) **tidak pernah bisa** menaikkan hak akses dirinya sendiri atau mengubah pengaturan akun di luar batas yang diberikan `Admin Server`.
2. **Deny-by-Default & Server-Side Enforcement**:
   - Penyembunyian menu pada UI hanyalah kenyamanan visual; **penegakan izin sesungguhnya terjadi 100% di middleware `countimo-rbac` pada Server Rust** untuk setiap endpoint REST, WebSocket, Laporan, Ekspor, maupun *Tool Calling* AI Agent.
3. **Pemisahan Tugas (*Segregation of Duties*)**:
   - Pada dokumen finansial/stok/manufaktur (`78` Submittable aktif), hak **Buat Draf (`create`/`write`)**, hak **Submit/Posting (`submit`)**, dan hak **Batalkan (`cancel`)** dipisah secara eksplisit sehingga satu staf tidak dapat memposting transaksi tanpa pemeriksaan atasan bila dikehendaki `Admin Server`.

---

## 2. Hierarki Akun 5 Tingkat & Matriks Batasan Akses

```mermaid
flowchart TD
    T0["Tier 0: ADMIN SERVER (Di PC Server - Pemegang Otoritas Mutlak Akun, RBAC, Kebijakan AI, Jaringan, Backup)"]
    T1["Tier 1: ADMIN OPERASIONAL / PEMILIK (Konfigurasi Perusahaan, Master COA/Pajak, Semua Modul Bisnis)"]
    T2["Tier 2: KEPALA DIVISI / APPROVER (Submit, Cancel, Amend & Approval Modul Divisinya)"]
    T3["Tier 3: STAF OPERASIONAL (Buat & Ubah Draf, Input Harian, AI Agent Terbatas Izin Akun)"]
    T4["Tier 4: AUDITOR / VIEWER (Baca Saja Dokumen & Laporan, AI Agent Mode Baca Saja)"]

    T0 -->|"Membuat, Mengatur Batas & Mencabut Akses"| T1
    T0 -->|"Membuat, Mengatur Batas & Mencabut Akses"| T2
    T0 -->|"Membuat, Mengatur Batas & Mencabut Akses"| T3
    T0 -->|"Membuat, Mengatur Batas & Mencabut Akses"| T4
    T1 -.->|"Review Bisnis (Tidak Bisa Ubah Izin Akun)"| T2
    T2 -.->|"Approval / Submit Dokumen Draf"| T3
```

### Matriks Kewenangan & Batasan Mutlak per Tier Akun

| Kemampuan / Sumber Daya | Tier 0: **Admin Server** | Tier 1: **Admin Operasional** | Tier 2: **Kepala Divisi** | Tier 3: **Staf Operasional** | Tier 4: **Auditor / Viewer** |
|---|:---:|:---:|:---:|:---:|:---:|
| **Lokasi Login Wajib** | PC Server lokal (`localhost` / sertifikat perangkat server + MFA) | Desktop Client (LAN/Online) | Desktop Client (LAN/Online) | Desktop Client (LAN/Online) | Desktop Client (LAN/Online) |
| **Buat / Hapus / Nonaktifkan Akun Karyawan** | **Boleh (Eksklusif)** | Dilarang | Dilarang | Dilarang | Dilarang |
| **Atur Role, Role Profile, Module Profile, User Permission** | **Boleh (Eksklusif)** | Dilarang | Dilarang | Dilarang | Dilarang |
| **Atur Kebijakan AI per Akun & Kill-Switch AI** | **Boleh (Eksklusif)** | Dilarang | Dilarang | Dilarang | Dilarang |
| **Konfigurasi Server, TLS/Tunnel Online, Backup & Restore DB** | **Boleh (Eksklusif)** | Dilarang | Dilarang | Dilarang | Dilarang |
| **Lihat Audit Log Keamanan & `Flow Run` Semua Akun** | **Boleh (Eksklusif)** | Dibatasi* (Audit Log khusus Tier 0; `Flow Run` sesuai `DocPerm`) | Dibatasi* (`Flow Run` divisinya sesuai `DocPerm`) | Dibatasi* (`Flow Run` milik sendiri via `if_owner`) | Dibatasi* (`Flow Run` baca saja sesuai `DocPerm`) |
| **Atur Pengaturan Modul Bisnis (`Accounts/Stock/Mfg/CoreTax Settings`)** | **Boleh (Penuh — super-user, audit-logged)** | Dibatasi* (`System Manager` via `DocPerm`) | Dilarang | Dilarang | Dilarang |
| **Kelola Master Data (`COA`, `Item`, `BOM`, `Customer`, `Supplier`)** | **Boleh (Penuh — super-user, audit-logged)** | Dibatasi* (`DocPerm` & `User Permission`) | Dibatasi* (divisinya via `DocPerm` & `User Permission`) | Dibatasi* (baca / buat draf sesuai `DocPerm` & `User Permission`) | Dibatasi* (baca saja sesuai `DocPerm` & `User Permission`) |
| **Buat & Ubah Draf Transaksi (`docstatus = 0`)** | **Boleh (Penuh — super-user, audit-logged)** | Dibatasi* (`DocPerm` & `User Permission`) | Dibatasi* (modul & cabangnya via `DocPerm` & `User Permission`) | Dibatasi* (modul & cabangnya via `DocPerm` & `User Permission`) | Dilarang |
| **Submit / Posting Jurnal & Stok (`docstatus = 1`)** | **Boleh (Penuh — super-user, audit-logged)** | Dibatasi* (`DocPerm` & `Authorization Rule`) | Dibatasi* (modulnya via `DocPerm` & `Authorization Rule`) | Dilarang (Dibatasi* jika diberi izin `Submit` khusus POS/Gudang) | Dilarang |
| **Cancel & Amend Transaksi (`docstatus = 2`)** | **Boleh (Penuh — super-user, audit-logged)** | Dibatasi* (`DocPerm` & `Authorization Rule`) | Dibatasi* (modulnya via `DocPerm` & `Authorization Rule`) | Dilarang | Dilarang |
| **Ekspor XML CoreTax DJP & Nomor Faktur Pajak** | **Boleh (Penuh — super-user, audit-logged)** | Dibatasi* (`Pajak Admin` via `DocPerm`) | Dibatasi* (`Pajak Admin` via `DocPerm`) | Dibatasi* (draf saja via `Pajak User` & `DocPerm`) | Dibatasi* (baca saja sesuai `DocPerm`) |
| **Batas AI Agent (Tool Calling & In-App Computer Use)** | Penuh + Kelola Kebijakan | Sesuai kebijakan Tier 1 | Baca + Draf + Konfirmasi Submit | Baca + Isi Form Draf (Submit diblokir server) | **Mode Baca Saja** (0 mutasi) |

> *Catatan Prinsip Super-User & Audit Otomatis (Decision 2A)*: `Admin Server` (Tier 0) bertindak sebagai *full super-user* yang melewati (`bypass`) seluruh pembatasan `DocPerm` dan `User Permission` pada ke-826 DocType (termasuk PG RLS via `SET LOCAL countimo.bypass_rls = 'on'`), namun dikunci ketat hanya dari koneksi lokal `localhost`/`127.0.0.1`/`::1` dengan TOTP wajib dan tanda tangan *Server Device Key*, serta setiap aksinya dicatat otomatis ke `security_audit_log` yang bersifat *append-only*.
>
> *Catatan `Dibatasi*` (Decision 2C — `GLOSSARY.md`)*: Seluruh sel bertanda **`Dibatasi*`** pada `Tier 1..4` tidak di-hardcode dari angka tier, melainkan dievaluasi 100% di sisi server oleh **`PolicyGate`** + **`RlsCompiler`** (`countimo-rbac`) berdasarkan kombinasi **`ModuleProfile`**, **`DocPerm`** / **`CustomDocPerm`**, **`UserPermission`** (`Company`, `Branch`, `Warehouse`, `Cost Center`, `Territory`, `Customer`, `Supplier`, ekspansi `NestedSetTree` `lft..rgt`, dan `if_owner`), serta **`AuthorizationRule`** (batas nominal/diskon); `Tier 1..4` berfungsi sebagai preset bawaan saat pembuatan **`AuthAccount`** serta batas atas untuk **`KillSwitch`** / endpoint tata kelola Tier 0.

---

## 3. Model Izin 4 Lapis (Traceable ke `erpnext-harvest/`)

`countimo-rbac` mengevaluasi setiap permintaan API (baik dari klik UI maupun dari AI Agent) melalui **4 lapis pemeriksaan berurutan** di sisi server:

1. **Lapis 1 — Modul & Menu (`Module Profile`)**:
   - Menentukan modul mana dari `35` modul aktif (`24` Sidebar aktif) yang boleh dibuka oleh akun. Menu di luar `Module Profile` otomatis hilang dari payload `boot` dan ditolak dengan `403 Forbidden` pada API.
2. **Lapis 2 — Matriks Entitas & Aksi (`DocPerm` + `Custom DocPerm`)**:
   - Memetakan `1.575` baris `DocPerm` standar + `9` `Custom DocPerm` (`erpnext-harvest/index/doctypes_index.json`) ke bitmask izin per `(role, doctype, permlevel)`:
     `READ | WRITE | CREATE | DELETE | SUBMIT | CANCEL | AMEND | REPORT | EXPORT | IMPORT | PRINT | EMAIL | SELECT`.
   - Mendukung `permlevel` (0..9) untuk menyembunyikan/mengunci field sensitif (mis. `valuation_rate` / HPP hanya terlihat oleh `Accounts Manager` / `Stock Manager`, tidak terlihat oleh `Sales User`).
3. **Lapis 3 — Isolasi Baris Data (`User Permission` / Row-Level Security)**:
   - Setiap query SQL pada Server Rust otomatis menyuntikkan klausa `WHERE` berdasarkan `User Permission` akun:
     - Pembatasan per `Company`, `Branch`, `Warehouse`, `Cost Center`, `Territory`, atau `Customer`/`Supplier` tertentu.
     - Opsi `if_owner = 1`: staf hanya bisa membaca/mengubah draf yang dibuatnya sendiri.
4. **Lapis 4 — Batasan Otorisasi Nilai & Kebijakan AI (`Authorization Rule` + `AI Account Policy`)**:
   - Mengadopsi `Authorization Rule` (`erpnext-harvest/raw/doctypes/Authorization Rule.json`): membatasi diskon maksimum dan nominal transaksi yang boleh disubmit oleh peran tertentu.
   - Menambahkan tabel **`ai_account_policy`** yang diatur `Admin Server` per akun:
     - `ai_enabled: bool`
     - `ai_mode: enum('disabled', 'read_only', 'draft_only', 'full_with_confirmation')`
     - `allowed_llm_providers: text[]` (mis. mengizinkan Cloud API tertentu atau wajib LLM lokal)
     - `max_transaction_amount_ai: NUMERIC(21,9)` (batas nominal transaksi yang boleh disiapkan AI)
     - `blocked_tools: text[]` (tool yang dicabut khusus untuk akun ini)

---

## 4. Keamanan Autentikasi, Sesi Online, & Audit Trail

1. **Autentikasi & Kata Sandi**:
   - Hash kata sandi memakai **Argon2id** (memory-hard).
   - Kebijakan kata sandi kuat + penguncian sementara otomatis (*rate limit & exponential backoff*) setelah 5 kali gagal login (mencegah *brute force* pada akses online).
   - Dukungan opsional **2FA TOTP** wajib bagi `Admin Server` dan direkomendasikan bagi `Admin Operasional` serta `Kepala Divisi`.
2. **Manajemen Sesi & Device Binding**:
   - *Access Token* JWT berumur pendek (`15 menit`) + *Refresh Token* terotasi yang terikat pada ID perangkat desktop terdaftar (`device_id`, nama host, OS, alamat IP terakhir).
   - `Admin Server` dapat melihat daftar seluruh PC desktop yang sedang login dan menekan **Putuskan Sesi Instan** (*Revoke Device/Session*) bila perangkat karyawan hilang atau karyawan keluar.
3. **Audit Trail Imutabel (Append-Only)**:
   - Seluruh kejadian kritis dicatat dalam tabel `security_audit_log` (hanya `INSERT`, tanpa `UPDATE`/`DELETE` di level peran DB aplikasi): login/logout, kegagalan otorisasi `403`, perubahan akun/role oleh `Admin Server`, ekspor data/XML CoreTax, aksi `Submit`/`Cancel`, dan setiap *Tool Call* AI Agent (`flow_run`).

---

## 5. Pemetaan Lengkap `5 Role Profile`, `52 Role`, & `9 Custom DocPerm` (`erpnext-harvest/`)

<!-- AUTO-GENERATED-SECTION:RBAC-TABLES -->
### 5.1 Profil Peran Bawaan (`5 Role Profile` — `erpnext-harvest/raw/lists/Role Profile.json`)

| No | Role Profile ERPNext | Padanan Profil Countimo (ID) | Tier Default | Fokus Modul |
|---:|---|---|---|---|
| 1 | `Accounts` | **Profil Tim Keuangan & Pajak** | Tier 2 / Tier 3 | Akuntansi, Pembayaran, CoreTax Indonesia |
| 2 | `Inventory` | **Profil Tim Gudang & Persediaan** | Tier 2 / Tier 3 | Persediaan & Gudang, Pengiriman, Penerimaan |
| 3 | `Manufacturing` | **Profil Tim Produksi & Manufaktur** | Tier 2 / Tier 3 | Manufaktur (BOM, Work Order, Job Card), Stok Bahan |
| 4 | `Purchase` | **Profil Tim Pembelian** | Tier 2 / Tier 3 | Pembelian (MR, RFQ, PO, Penerimaan, Faktur Beli) |
| 5 | `Sales` | **Profil Tim Penjualan & Kasir** | Tier 2 / Tier 3 | Penjualan (Penawaran, SO, Surat Jalan, Faktur, POS), CRM |

### 5.2 Pemetaan Seluruh `52` Role (`erpnext-harvest/raw/lists/Role.json`) ke Hierarki 5 Tier Countimo

| # | Role ERPNext | Desk Access | Pemetaan Tier Countimo | Catatan Tata Kelola Admin Server |
|---:|---|:---:|---|---|
| 1 | `Academics User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 2 | `Accounts Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 3 | `Accounts User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 4 | `Administrator` | Ya | Tier 0 — Admin Server | Super-Admin Server (eksklusif di PC Server) |
| 5 | `All` | Ya | Dasar Semua Akun Aktif | Peran dasar akses desktop/AI sesuai kebijakan Admin Server |
| 6 | `Analytics` | Ya | Dasar Semua Akun Aktif | Peran dasar akses desktop/AI sesuai kebijakan Admin Server |
| 7 | `Auditor` | Ya | Tier 4 — Auditor / Viewer | Baca saja seluruh dokumen keuangan & laporan |
| 8 | `Customer` | Tidak | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 9 | `Dashboard Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 10 | `Delivery Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 11 | `Delivery User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 12 | `Desk User` | Ya | Dasar Semua Akun Aktif | Peran dasar akses desktop/AI sesuai kebijakan Admin Server |
| 13 | `Employee` | Ya | Dasar Semua Akun Aktif | Peran dasar akses desktop/AI sesuai kebijakan Admin Server |
| 14 | `Fleet Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 15 | `Flow User` | Ya | Dasar Semua Akun Aktif | Peran dasar akses desktop/AI sesuai kebijakan Admin Server |
| 16 | `Fulfillment User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 17 | `Guest` | Tidak | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 18 | `HR Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 19 | `HR User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 20 | `Inbox User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 21 | `Item Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 22 | `Knowledge Base Contributor` | Ya | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 23 | `Knowledge Base Editor` | Ya | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 24 | `Maintenance Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 25 | `Maintenance User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 26 | `Manufacturing Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 27 | `Manufacturing User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 28 | `Marketing Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 29 | `Newsletter Manager` | Ya | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 30 | `Pajak Admin` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 31 | `Pajak User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 32 | `Prepared Report User` | Ya | Dasar Semua Akun Aktif | Peran dasar akses desktop/AI sesuai kebijakan Admin Server |
| 33 | `Projects Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 34 | `Projects User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 35 | `Purchase Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 36 | `Purchase Master Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 37 | `Purchase User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 38 | `Quality Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 39 | `Report Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 40 | `Sales Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 41 | `Sales Master Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 42 | `Sales User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 43 | `Script Manager` | Ya | Tier 0/1 — Admin Server / Admin Operasional | Dikelola ketat Admin Server; Script Manager hanya Tier 0 |
| 44 | `Stock Manager` | Ya | Tier 2 — Kepala Divisi / Approver | Hak Submit, Cancel, Amend & persetujuan modulnya |
| 45 | `Stock User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 46 | `Studio User` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 47 | `Supplier` | Tidak | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 48 | `Support Team` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 49 | `System Manager` | Ya | Tier 0/1 — Admin Server / Admin Operasional | Dikelola ketat Admin Server; Script Manager hanya Tier 0 |
| 50 | `Translator` | Ya | Tier 3 — Staf Operasional | Input harian & buat draf pada modul divisinya |
| 51 | `Website Manager` | Ya | Drop / Adaptasi Web | Peran portal/CMS publik (non-aktif di desktop internal) |
| 52 | `Workspace Manager` | Ya | Tier 0/1 — Admin Server / Admin Operasional | Dikelola ketat Admin Server; Script Manager hanya Tier 0 |

### 5.3 Override Izin Bawaan (`9` `Custom DocPerm` — `erpnext-harvest/raw/lists/Custom DocPerm.json`)

| # | Target DocType | Role | Read | Write | Create | Delete | Submit |
|---:|---|---|:---:|:---:|:---:|:---:|:---:|
| 1 | `Address` | `Accounts User` | 1 | 1 | 1 | 0 | 0 |
| 2 | `Address` | `Purchase User` | 1 | 1 | 1 | 0 | 0 |
| 3 | `Address` | `All` | 1 | 1 | 1 | 0 | 0 |
| 4 | `Address` | `Sales User` | 1 | 1 | 1 | 0 | 0 |
| 5 | `Address` | `Maintenance User` | 1 | 1 | 1 | 0 | 0 |
| 6 | `Address` | `System Manager` | 1 | 1 | 1 | 1 | 0 |
| 7 | `Address` | `Accounts Manager` | 1 | 0 | 0 | 0 | 0 |
| 8 | `Address` | `System Manager` | 1 | 1 | 0 | 0 | 0 |
| 9 | `Address` | `Accounts Manager` | 1 | 1 | 0 | 0 | 0 |
<!-- END-AUTO-GENERATED-SECTION:RBAC-TABLES -->
