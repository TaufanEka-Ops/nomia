# 09 — Matriks Paritas Penuh & Ketertelusuran (`100%` Terprogram dari `erpnext-harvest/`)

> **Dibangkitkan secara terprogram** dari `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/modules_summary.json`, `erpnext-harvest/index/doctypes_index.json`, `erpnext-harvest/index/reports_dashboards_jobs.json`, dan `erpnext-harvest/index/flow_agent_subsystem.json`.
> Menjamin **0 baris hilang** dan **100% rekonsiliasi angka** terhadap hasil harvest.

---

## 1. Ringkasan Rekonsiliasi Paritas Tingkat Atas

| Kategori Inventaris | Total di `erpnext-harvest/` | Cakupan Aktif Countimo | Drop / Adaptasi Eksplisit | Verifikasi Jumlah |
|---|---:|---:|---:|---|
| **Modul (`Module Def`)** | **40** | 35 | 5 | `35 + 5 = 40` (100%) |
| **Entitas (`DocType`)** | **882** | 826 | 56 | `826 + 56 = 882` (100%) |
| **Field Efektif (`Std + Custom`)** | **14,683** | 14,145 | 538 | `14,145 + 538 = 14,683` (100%) |
| **Laporan (`Report`)** | **205** | 203 | 2 | 100% Tercatat |
| **Format Cetak (`Print Format`)** | **72** | 72 | 0 | 100% Tercatat |
| **Tugas Terjadwal (`Scheduled Job Type`)** | **88** | 88 (dievaluasi per modul) | - | 100% Tercatat |
| **Alat AI (`Flow Tool`)** | **25** | 25 (`8` konfirmasi + `17` baca/bantu) | 0 | 100% Tercatat |


### 1.1 Ringkasan Audit Implementasi Nyata (Gate 3)

> **Penting:** Angka pada tabel §1 adalah **rekonsiliasi inventaris** (berapa DocType/laporan/format/job yang masuk cakupan aktif vs Drop). Audit di bawah mencatat bukti kode + tes PG16 nyata dan memisahkan `Terimplementasi`, `Adaptasi`, `Drop`, dan `Backlog` (kini `0` pada §4–§6).

| Area | Status Nyata (Audit Gate 3) | Bukti / Catatan |
|---|---|---|
| **Modul Fase 3** | 5 modul `Drop`/`Adaptasi` di §2; modul fungsional yang tercakup §2.1 memiliki route/engine/tes PG16; sisanya Adaptasi metadata/CRUD generik | Lihat §2.1 untuk peta modul → file → tes |
| **Submittable Fase 2 (61)** | **61/61 `ok`** (0 `needs_payload`, 0 `needs_seed`, 0 `unsupported`) | `m2_submittable_smoke_pg16` (output live) + `m3e_extended_submittables_pg16` |
| **Laporan (205)** | 87 terimplementasi (endpoint khusus/engine terkelompok), 87 adaptasi, 31 drop, 0 backlog | §4; `report_engine.rs` + katalog `/api/v1/reports` (uji `m3m_reports_engine_pg16`, `m2_finish_5d_pg16`) |
| **Format Cetak (72)** | 12 terimplementasi (preset Fase 3), 45 adaptasi (layout/preset/ekspor), 15 drop, 0 backlog | §5; `print_routes.rs`, `countimo-print::presets`, uji `m3l_phase3_print_pg16`, `m2_print_routes_pg16`/`m2_pos_pg16` |
| **Tugas Terjadwal (88)** | 36 terimplementasi (handler nyata), 26 adaptasi (handler/worker setara), 26 drop, 0 backlog | §6; `automation_runner.rs`, `repost_worker.rs`, uji `m3k_scheduled_jobs_pg16`, `m3d`/`m3a`/`m3g`/`m2_repost_worker_pg16` |

**Kesimpulan jujur Gate 3:** paritas inventaris 35 modul aktif / 826 DocType / 203 laporan aktif / 72 format / 88 job tetap 100% tercatat, dan seluruh baris §4–§6 kini berstatus `Terimplementasi`, `Adaptasi`, atau `Drop` dengan bukti kode/tes nyata (**0 `Backlog`**): 87/205 laporan terimplementasi (engine terkelompok `report_engine.rs`, 87 adaptasi, 31 drop), 12/72 format cetak terimplementasi (preset Fase 3 `countimo-print` + `print_routes.rs`, 45 adaptasi, 15 drop), dan 36/88 job terjadwal terimplementasi (handler nyata `automation_runner.rs`, 26 adaptasi, 26 drop). Desktop Fase 3 (`apps/desktop/src/components/phase3/`) telah tersambung ke endpoint nyata dengan 54 tes Vitest lulus.

---

## 2. Matriks Paritas Seluruh `40` Modul (`erpnext-harvest/index/modules_summary.json`)

| # | Modul ERPNext | Padanan Countimo (ID) | App Asal | DocType | Submittable | Field | Reports | Workspaces | Sidebar | Status & Fase | Keterangan |
|---:|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| 1 | `Accounts` | **Akuntansi** | `erpnext` | 191 | 27 | 3,462 | 57 | 4 | 46 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 2 | `Core` | **Inti Platform** | `frappe` | 106 | 1 | 1,246 | 5 | 0 | 0 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 3 | `Stock` | **Persediaan & Gudang** | `erpnext` | 76 | 15 | 2,049 | 52 | 1 | 34 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 4 | `Desk` | **Ruang Kerja** | `frappe` | 67 | 0 | 684 | 1 | 0 | 0 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 5 | `Manufacturing` | **Manufaktur & Produksi** | `erpnext` | 50 | 8 | 1,028 | 21 | 1 | 31 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 6 | `Setup` | **Pengaturan Awal** | `erpnext` | 40 | 1 | 590 | 0 | 2 | 36 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 7 | `Website` | **Situs Web (Drop Desktop)** | `frappe` | 39 | 0 | 403 | 1 | 1 | 8 | **Drop** | CMS web/blog publik di luar cakupan aplikasi desktop ERP UMKM |
| 8 | `CRM` | **CRM & Pelanggan** | `erpnext` | 28 | 1 | 359 | 9 | 1 | 40 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 9 | `Assets` | **Aset Tetap** | `erpnext` | 26 | 8 | 421 | 3 | 1 | 22 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 10 | `Integrations` | **Integrasi** | `frappe` | 24 | 0 | 274 | 0 | 1 | 12 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 11 | `Buying` | **Pembelian** | `erpnext` | 20 | 4 | 786 | 10 | 1 | 24 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 12 | `Flow` | **Agen AI (Flow)** | `frappe` | 20 | 0 | 195 | 0 | 1 | 15 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 13 | `Selling` | **Penjualan** | `erpnext` | 20 | 4 | 794 | 23 | 1 | 26 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 14 | `Email` | **Email** | `frappe` | 17 | 0 | 257 | 0 | 1 | 6 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 15 | `Automation` | **Otomasi** | `frappe` | 16 | 0 | 182 | 0 | 1 | 7 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 16 | `ERPNext Indonesia Localisation` | **Lokalisasi Pajak Indonesia** | `erpnext_indonesia_localisation` | 16 | 2 | 183 | 1 | 3 | 16 | **Wajib — Fase 2** | ERP Inti UMKM Manufaktur, Akuntansi, Stok, Penjualan/Pembelian & CoreTax |
| 17 | `Quality Management` | **Manajemen Mutu** | `erpnext` | 16 | 0 | 93 | 1 | 1 | 20 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 18 | `Projects` | **Proyek** | `erpnext` | 15 | 2 | 239 | 5 | 1 | 19 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 19 | `Subcontracting` | **Maklon & Subkontrak** | `erpnext` | 13 | 3 | 443 | 3 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 20 | `Support` | **Layanan Pelanggan** | `erpnext` | 11 | 0 | 168 | 4 | 1 | 12 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 21 | `Studio` | **Studio (Drop Desktop)** | `frappe` | 10 | 0 | 93 | 0 | 0 | 6 | **Drop** | Builder visual Frappe Cloud diganti countimo-codegen + Custom Field terkontrol |
| 22 | `Workflow` | **Alur Persetujuan** | `frappe` | 9 | 0 | 57 | 0 | 0 | 6 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 23 | `Printing` | **Pencetakan** | `frappe` | 8 | 0 | 127 | 0 | 1 | 5 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 24 | `Contacts` | **Kontak & Alamat** | `frappe` | 7 | 0 | 64 | 1 | 0 | 7 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 25 | `Custom` | **Kustomisasi** | `frappe` | 7 | 0 | 220 | 1 | 0 | 0 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 26 | `Maintenance` | **Pemeliharaan** | `erpnext` | 5 | 2 | 96 | 1 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 27 | `Regional` | **Regional** | `erpnext` | 5 | 0 | 34 | 4 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 28 | `Telephony` | **Telephony** | `erpnext` | 5 | 1 | 40 | 0 | 0 | 0 | **Tunda / Drop v1.0** | Integrasi VoIP/PBX tidak menjadi prioritas UMKM v1.0 |
| 29 | `Utilities` | **Utilities** | `erpnext` | 4 | 0 | 24 | 1 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 30 | `Bulk Transaction` | **Bulk Transaction** | `erpnext` | 2 | 0 | 15 | 0 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 31 | `Communication` | **Communication** | `erpnext` | 2 | 0 | 12 | 0 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 32 | `EDI` | **EDI** | `erpnext` | 2 | 0 | 19 | 0 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 33 | `Geo` | **Wilayah & Negara** | `frappe` | 2 | 0 | 15 | 0 | 0 | 4 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 34 | `Portal` | **Portal** | `erpnext` | 2 | 0 | 2 | 0 | 0 | 0 | **Drop** | Portal pelanggan web publik Frappe di luar cakupan desktop internal |
| 35 | `ERPNext Integrations` | **ERPNext Integrations** | `erpnext` | 1 | 0 | 9 | 0 | 0 | 0 | **Wajib — Fase 3** | Ekspansi Operasional Lengkap (Aset, CRM, Proyek, Subkontrak, Mutu, Dukungan) |
| 36 | `Build` | **Pengembang & Sistem** | `frappe` | 0 | 0 | 0 | 0 | 1 | 41 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 37 | `Data` | **Manajemen Data** | `frappe` | 0 | 0 | 0 | 0 | 0 | 10 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 38 | `Email Delivery Service` | **Layanan Email (Adaptasi SMTP)** | `email_delivery_service` | 0 | 0 | 0 | 1 | 0 | 2 | **Adaptasi** | Relay Frappe Cloud diganti konfigurasi SMTP standar pada modul Email |
| 39 | `System` | **Administrasi Sistem** | `frappe` | 0 | 0 | 0 | 0 | 1 | 18 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |
| 40 | `Users` | **Pengguna & Akses** | `frappe` | 0 | 0 | 0 | 0 | 1 | 21 | **Wajib — Fase 1** | Fondasi Platform, RBAC Admin Server, & AI Agent Flow |


### 2.1 Bukti Implementasi Modul Fase 3 (Kode & Tes PG16)

| Modul | Status | Bukti implementasi | Tes PG16 |
|---|---|---|---|
| `Assets` | Terimplementasi & teruji | `assets_lifecycle_routes.rs` (jadwal penyusutan SL/DDB, posting GL, handler scheduler) | `m3a_assets_depreciation_pg16.rs` |
| `Subcontracting` | Terimplementasi & teruji | `subcontracting_lifecycle_routes.rs` (order → transfer → receipt, valuasi) | `m3b_subcontracting_pg16.rs` |
| `CRM`/`Projects`/`Support`/`Maintenance` | Terimplementasi & teruji | `mappers_routes.rs`, `operational_lifecycle_routes.rs`, laporan biaya proyek | `m3c_operational_modules_pg16.rs` |
| `Quality Management` | Terimplementasi & teruji | `quality_management_routes.rs` (prosedur, evaluasi inspeksi, resolve NC, review goal, ringkasan) | `m3f_quality_management_pg16.rs` |
| `Workflow` | Terimplementasi & teruji | `workflow_transition_routes.rs` (transisi, role, self-approval, `SafeExpr`) | `m3d_workflow_automation_pg16.rs` |
| `Automation` | Terimplementasi & teruji | `automation_runner.rs` (drain SKIP LOCKED, Auto Repeat, Assignment Rule, handler depresiasi/email/notifikasi/webhook) | `m3d`, `m3g`, `m3a` |
| `Email`/`Notification`/`Webhook` | Terimplementasi & teruji | `messaging_routes.rs` (SMTP queue+flush, processor notifikasi, webhook HMAC, log) | `m3g_messaging_pg16.rs` |
| `Contacts` | Terimplementasi & teruji | `operational_extra_routes.rs` (`/contacts/search`, `/contacts/upsert`, child email/phone/link) | `m3h_contacts_regional_bulk_edi_pg16.rs` |
| `Regional` | Terimplementasi & teruji (inti) | `operational_extra_routes.rs` (settings, validasi LDC, konfigurasi `import_supplier_invoice`) | `m3h` (settings UAE/SA VAT hanya dibaca statusnya) |
| `Bulk Transaction` | Terimplementasi & teruji | `operational_extra_routes.rs` (`/bulk-transaction/update`, log detail) | `m3h` |
| `EDI` | Terimplementasi & teruji | `operational_extra_routes.rs` (impor `code_list`/`common_code`, lookup) | `m3h` |
| `Dashboard`/`Dashboard Chart`/`Number Card` | Terimplementasi & teruji (subset) | `analytics_onboarding_routes.rs` (Count/Sum/Average/Group By/Report chart; number card Count/Sum/Avg/Min/Max/Custom) | `m3i_analytics_onboarding_pg16.rs` (catatan: `time_interval`/heatmap belum diimplementasikan) |
| `Module Onboarding` | Terimplementasi & teruji | `analytics_onboarding_routes.rs` (9 modul/69 langkah Bahasa Indonesia, `is_complete`) | `m3i` |
| `Flow Knowledge Base` | Terimplementasi & teruji | `knowledge_base_routes.rs` (ingest Text/URL/File/DocType, chunk SHA-256, retrieval leksikal, integrasi provider) | `m3j_knowledge_base_pg16.rs` |
| `Integrations` | Terimplementasi sebagian | webhook framework (m3g), EDI (m3h); integrasi eksternal lain (Plaid, Google Calendar) ditandai Drop/Adaptasi di §6 | `m3g`, `m3h` |
| `Utilities` | Terimplementasi sebagian | Bulk Transaction (m3h); Video/YouTube ditandai Drop | `m3h` |
| `Geo`/`Communication`/`Printing`/`ERPNext Integrations` | Adaptasi metadata/CRUD generik | Spesifikasi DocType + CRUD generik (`specs/doctypes`); tidak ada route domain khusus | Smoke/CRUD generik |

---

## 3. Matriks Paritas & Ketertelusuran Seluruh `882` DocType (`erpnext-harvest/raw/doctypes/*.json`)

| # | DocType | Modul | Jenis | Total Field | Status & Fase | Lapis Implementasi | Sumber `erpnext-harvest/` |
|---:|---|---|---|---:|---|---|---|
| 1 | `API Request Log` | Core | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/API Request Log.json` |
| 2 | `About Us Settings` | Website | Single | 11 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/About Us Settings.json` |
| 3 | `About Us Team Member` | Website | Child Table | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/About Us Team Member.json` |
| 4 | `Access Log` | Core | Document | 17 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Access Log.json` |
| 5 | `Account` | Accounts | Tree | 21 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Account.json` |
| 6 | `Account Category` | Accounts | Document | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Account Category.json` |
| 7 | `Account Closing Balance` | Accounts | Document | 16 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Account Closing Balance.json` |
| 8 | `Accounting Dimension` | Accounts | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Accounting Dimension.json` |
| 9 | `Accounting Dimension Detail` | Accounts | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Accounting Dimension Detail.json` |
| 10 | `Accounting Dimension Filter` | Accounts | Document | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Accounting Dimension Filter.json` |
| 11 | `Accounting Period` | Accounts | Document | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Accounting Period.json` |
| 12 | `Accounts Settings` | Accounts | Single | 112 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Accounts Settings.json` |
| 13 | `Activity Cost` | Projects | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Activity Cost.json` |
| 14 | `Activity Log` | Core | Document | 21 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Activity Log.json` |
| 15 | `Activity Type` | Projects | Document | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Activity Type.json` |
| 16 | `Address` | Contacts | Document | 21 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Address.json` |
| 17 | `Address Template` | Contacts | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Address Template.json` |
| 18 | `Advance Payment Ledger Entry` | Accounts | Document | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Advance Payment Ledger Entry.json` |
| 19 | `Advance Taxes and Charges` | Accounts | Child Table | 24 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Advance Taxes and Charges.json` |
| 20 | `Allowed Dimension` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Allowed Dimension.json` |
| 21 | `Allowed To Transact With` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Allowed To Transact With.json` |
| 22 | `Amended Document Naming Settings` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Amended Document Naming Settings.json` |
| 23 | `Applicable On Account` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Applicable On Account.json` |
| 24 | `Appointment` | CRM | Document | 18 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Appointment.json` |
| 25 | `Appointment Booking Settings` | CRM | Single | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Appointment Booking Settings.json` |
| 26 | `Appointment Booking Slots` | CRM | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Appointment Booking Slots.json` |
| 27 | `Asset` | Assets | Submittable | 77 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset.json` |
| 28 | `Asset Activity` | Assets | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Activity.json` |
| 29 | `Asset Capitalization` | Assets | Submittable | 39 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Capitalization.json` |
| 30 | `Asset Capitalization Asset Item` | Assets | Child Table | 15 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Capitalization Asset Item.json` |
| 31 | `Asset Capitalization Service Item` | Assets | Child Table | 13 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Capitalization Service Item.json` |
| 32 | `Asset Capitalization Stock Item` | Assets | Child Table | 23 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Capitalization Stock Item.json` |
| 33 | `Asset Category` | Assets | Document | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Category.json` |
| 34 | `Asset Category Account` | Assets | Child Table | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Category Account.json` |
| 35 | `Asset Depreciation Schedule` | Assets | Submittable | 25 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Depreciation Schedule.json` |
| 36 | `Asset Finance Book` | Assets | Child Table | 18 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Finance Book.json` |
| 37 | `Asset Maintenance` | Assets | Document | 13 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Maintenance.json` |
| 38 | `Asset Maintenance Log` | Assets | Submittable | 23 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Maintenance Log.json` |
| 39 | `Asset Maintenance Task` | Assets | Child Table | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Maintenance Task.json` |
| 40 | `Asset Maintenance Team` | Assets | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Maintenance Team.json` |
| 41 | `Asset Movement` | Assets | Submittable | 11 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Movement.json` |
| 42 | `Asset Movement Item` | Assets | Child Table | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Movement Item.json` |
| 43 | `Asset Repair` | Assets | Submittable | 38 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Repair.json` |
| 44 | `Asset Repair Consumed Item` | Assets | Child Table | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Repair Consumed Item.json` |
| 45 | `Asset Repair Purchase Invoice` | Assets | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Repair Purchase Invoice.json` |
| 46 | `Asset Shift Allocation` | Assets | Submittable | 10 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Shift Allocation.json` |
| 47 | `Asset Shift Factor` | Assets | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Asset Shift Factor.json` |
| 48 | `Asset Value Adjustment` | Assets | Submittable | 17 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Asset Value Adjustment.json` |
| 49 | `Assignment Rule` | Automation | Document | 22 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Assignment Rule.json` |
| 50 | `Assignment Rule Day` | Automation | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Assignment Rule Day.json` |
| 51 | `Assignment Rule User` | Automation | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Assignment Rule User.json` |
| 52 | `Attachment Queue` | Core | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Attachment Queue.json` |
| 53 | `Audit Trail` | Core | Single | 13 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Audit Trail.json` |
| 54 | `Authorization Control` | Setup | Single | 0 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Authorization Control.json` |
| 55 | `Authorization Rule` | Setup | Document | 18 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Authorization Rule.json` |
| 56 | `Auto Email Report` | Email | Document | 29 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Auto Email Report.json` |
| 57 | `Auto Repeat` | Automation | Document | 28 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Auto Repeat.json` |
| 58 | `Auto Repeat Day` | Automation | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Auto Repeat Day.json` |
| 59 | `Auto Repeat User` | Automation | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Auto Repeat User.json` |
| 60 | `Automation Action` | Automation | Child Table | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Action.json` |
| 61 | `Automation Event Subscription` | Automation | Document | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Event Subscription.json` |
| 62 | `Automation Flow` | Automation | Document | 30 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Flow.json` |
| 63 | `Automation Run` | Automation | Document | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Run.json` |
| 64 | `Automation Run Step` | Automation | Child Table | 12 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Run Step.json` |
| 65 | `Automation Settings` | Automation | Single | 17 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Settings.json` |
| 66 | `Automation Trigger Queue` | Automation | Document | 15 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Automation Trigger Queue.json` |
| 67 | `Availability Of Slots` | CRM | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Availability Of Slots.json` |
| 68 | `BOM` | Manufacturing | Submittable | 96 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/BOM.json` |
| 69 | `BOM Creator` | Manufacturing | Submittable | 44 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/BOM Creator.json` |
| 70 | `BOM Creator Item` | Manufacturing | Child Table | 40 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Creator Item.json` |
| 71 | `BOM Creator Material` | Manufacturing | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Creator Material.json` |
| 72 | `BOM Creator Operation` | Manufacturing | Child Table | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Creator Operation.json` |
| 73 | `BOM Explosion Item` | Manufacturing | Child Table | 20 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Explosion Item.json` |
| 74 | `BOM Item` | Manufacturing | Child Table | 38 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Item.json` |
| 75 | `BOM Operation` | Manufacturing | Child Table | 35 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Operation.json` |
| 76 | `BOM Secondary Item` | Manufacturing | Child Table | 23 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Secondary Item.json` |
| 77 | `BOM Update Batch` | Manufacturing | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Update Batch.json` |
| 78 | `BOM Update Log` | Manufacturing | Submittable | 11 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/BOM Update Log.json` |
| 79 | `BOM Update Tool` | Manufacturing | Single | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Update Tool.json` |
| 80 | `BOM Website Item` | Manufacturing | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Website Item.json` |
| 81 | `BOM Website Operation` | Manufacturing | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/BOM Website Operation.json` |
| 82 | `Bank` | Accounts | Document | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank.json` |
| 83 | `Bank Account` | Accounts | Document | 30 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Account.json` |
| 84 | `Bank Account Balance` | Accounts | Document | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Account Balance.json` |
| 85 | `Bank Account Subtype` | Accounts | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Account Subtype.json` |
| 86 | `Bank Account Type` | Accounts | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Account Type.json` |
| 87 | `Bank Clearance` | Accounts | Single | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Clearance.json` |
| 88 | `Bank Clearance Detail` | Accounts | Child Table | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Clearance Detail.json` |
| 89 | `Bank Guarantee` | Accounts | Submittable | 30 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Bank Guarantee.json` |
| 90 | `Bank Reconciliation Tool` | Accounts | Single | 16 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Reconciliation Tool.json` |
| 91 | `Bank Statement Import` | Accounts | Document | 27 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Statement Import.json` |
| 92 | `Bank Statement Import Log` | Accounts | Document | 24 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Statement Import Log.json` |
| 93 | `Bank Statement Import Log Column Map` | Accounts | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Statement Import Log Column Map.json` |
| 94 | `Bank Transaction` | Accounts | Submittable | 37 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Bank Transaction.json` |
| 95 | `Bank Transaction Mapping` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Transaction Mapping.json` |
| 96 | `Bank Transaction Payments` | Accounts | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Transaction Payments.json` |
| 97 | `Bank Transaction Rule` | Accounts | Document | 19 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Transaction Rule.json` |
| 98 | `Bank Transaction Rule Accounts` | Accounts | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Transaction Rule Accounts.json` |
| 99 | `Bank Transaction Rule Description Conditions` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bank Transaction Rule Description Conditions.json` |
| 100 | `Batch` | Stock | Document | 26 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Batch.json` |
| 101 | `Bin` | Stock | Document | 26 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bin.json` |
| 102 | `Bisect Accounting Statements` | Accounts | Single | 27 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bisect Accounting Statements.json` |
| 103 | `Bisect Nodes` | Accounts | Document | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bisect Nodes.json` |
| 104 | `Blanket Order` | Manufacturing | Submittable | 26 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Blanket Order.json` |
| 105 | `Blanket Order Item` | Manufacturing | Child Table | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Blanket Order Item.json` |
| 106 | `Block Module` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Block Module.json` |
| 107 | `Branch` | Setup | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Branch.json` |
| 108 | `Brand` | Setup | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Brand.json` |
| 109 | `Budget` | Accounts | Submittable | 40 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Budget.json` |
| 110 | `Budget Account` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Budget Account.json` |
| 111 | `Budget Distribution` | Accounts | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Budget Distribution.json` |
| 112 | `Bulk Transaction Log` | Bulk Transaction | Virtual | 7 | Adaptasi (Fase 3) | Rust Virtual Runtime Provider | `erpnext-harvest/raw/doctypes/Bulk Transaction Log.json` |
| 113 | `Bulk Transaction Log Detail` | Bulk Transaction | Document | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bulk Transaction Log Detail.json` |
| 114 | `Bulk Update` | Desk | Single | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Bulk Update.json` |
| 115 | `Buying Settings` | Buying | Single | 47 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Buying Settings.json` |
| 116 | `CRM Note` | CRM | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CRM Note.json` |
| 117 | `CRM Settings` | CRM | Single | 19 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CRM Settings.json` |
| 118 | `Calendar View` | Desk | Document | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Calendar View.json` |
| 119 | `Call Log` | Telephony | Document | 21 | Tunda / Drop v1.0 | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Call Log.json` |
| 120 | `Campaign` | CRM | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Campaign.json` |
| 121 | `Campaign Email Schedule` | CRM | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Campaign Email Schedule.json` |
| 122 | `Campaign Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Campaign Item.json` |
| 123 | `Cashier Closing` | Accounts | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Cashier Closing.json` |
| 124 | `Cashier Closing Payments` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Cashier Closing Payments.json` |
| 125 | `Chart of Accounts Importer` | Accounts | Single | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Chart of Accounts Importer.json` |
| 126 | `Cheque Print Template` | Accounts | Document | 40 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Cheque Print Template.json` |
| 127 | `Client Script` | Custom | Document | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Client Script.json` |
| 128 | `Closed Document` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Closed Document.json` |
| 129 | `Code List` | EDI | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Code List.json` |
| 130 | `Color` | Website | Document | 1 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Color.json` |
| 131 | `Comment` | Core | Document | 13 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Comment.json` |
| 132 | `Common Code` | EDI | Document | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Common Code.json` |
| 133 | `Communication` | Core | Document | 47 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Communication.json` |
| 134 | `Communication Link` | Core | Child Table | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Communication Link.json` |
| 135 | `Communication Medium` | Communication | Document | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Communication Medium.json` |
| 136 | `Communication Medium Timeslot` | Communication | Child Table | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Communication Medium Timeslot.json` |
| 137 | `Company` | Setup | Tree | 136 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Company.json` |
| 138 | `Company History` | Website | Child Table | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Company History.json` |
| 139 | `Company Restriction` | Stock | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Company Restriction.json` |
| 140 | `Competitor` | CRM | Document | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Competitor.json` |
| 141 | `Competitor Detail` | CRM | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Competitor Detail.json` |
| 142 | `Connected App` | Integrations | Document | 19 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Connected App.json` |
| 143 | `Console Log` | Desk | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Console Log.json` |
| 144 | `Contact` | Contacts | Document | 33 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Contact.json` |
| 145 | `Contact Email` | Contacts | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Contact Email.json` |
| 146 | `Contact Phone` | Contacts | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Contact Phone.json` |
| 147 | `Contact Us Settings` | Website | Single | 19 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Contact Us Settings.json` |
| 148 | `Contract` | CRM | Submittable | 32 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Contract.json` |
| 149 | `Contract Fulfilment Checklist` | CRM | Child Table | 6 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Contract Fulfilment Checklist.json` |
| 150 | `Contract Template` | CRM | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Contract Template.json` |
| 151 | `Contract Template Fulfilment Terms` | CRM | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Contract Template Fulfilment Terms.json` |
| 152 | `CoreTax Additional Info Ref` | ERPNext Indonesia Localisation | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CoreTax Additional Info Ref.json` |
| 153 | `CoreTax Barang Jasa Ref` | ERPNext Indonesia Localisation | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CoreTax Barang Jasa Ref.json` |
| 154 | `CoreTax Facility Stamp Ref` | ERPNext Indonesia Localisation | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CoreTax Facility Stamp Ref.json` |
| 155 | `CoreTax Importer` | ERPNext Indonesia Localisation | Document | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CoreTax Importer.json` |
| 156 | `CoreTax Transaction Code Ref` | ERPNext Indonesia Localisation | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CoreTax Transaction Code Ref.json` |
| 157 | `CoreTax Unit Ref` | ERPNext Indonesia Localisation | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/CoreTax Unit Ref.json` |
| 158 | `Coretax XML Exporter` | ERPNext Indonesia Localisation | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Coretax XML Exporter.json` |
| 159 | `Cost Center` | Accounts | Tree | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Cost Center.json` |
| 160 | `Cost Center Allocation` | Accounts | Submittable | 7 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Cost Center Allocation.json` |
| 161 | `Cost Center Allocation Percentage` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Cost Center Allocation Percentage.json` |
| 162 | `Country` | Geo | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Country.json` |
| 163 | `Coupon Code` | Accounts | Document | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Coupon Code.json` |
| 164 | `Currency` | Geo | Document | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Currency.json` |
| 165 | `Currency Exchange` | Setup | Document | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Currency Exchange.json` |
| 166 | `Currency Exchange Settings` | Accounts | Single | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Currency Exchange Settings.json` |
| 167 | `Currency Exchange Settings Details` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Currency Exchange Settings Details.json` |
| 168 | `Currency Exchange Settings Result` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Currency Exchange Settings Result.json` |
| 169 | `Custom DocPerm` | Core | Document | 26 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Custom DocPerm.json` |
| 170 | `Custom Field` | Custom | Document | 63 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Custom Field.json` |
| 171 | `Custom HTML Block` | Desk | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Custom HTML Block.json` |
| 172 | `Custom Role` | Core | Document | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Custom Role.json` |
| 173 | `Custom Sidebar` | Desk | Document | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Custom Sidebar.json` |
| 174 | `Custom Workspace` | Desk | Document | 15 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Custom Workspace.json` |
| 175 | `Customer` | Selling | Document | 113 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customer.json` |
| 176 | `Customer Credit Limit` | Selling | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customer Credit Limit.json` |
| 177 | `Customer Group` | Setup | Tree | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customer Group.json` |
| 178 | `Customer Group Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customer Group Item.json` |
| 179 | `Customer Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customer Item.json` |
| 180 | `Customer Number At Supplier` | Buying | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customer Number At Supplier.json` |
| 181 | `Customize Form` | Custom | Single | 65 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customize Form.json` |
| 182 | `Customize Form Field` | Custom | Child Table | 64 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customize Form Field.json` |
| 183 | `Customs Tariff Number` | Stock | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Customs Tariff Number.json` |
| 184 | `Dashboard` | Desk | Document | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dashboard.json` |
| 185 | `Dashboard Chart` | Desk | Document | 40 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dashboard Chart.json` |
| 186 | `Dashboard Chart Field` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dashboard Chart Field.json` |
| 187 | `Dashboard Chart Link` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dashboard Chart Link.json` |
| 188 | `Dashboard Chart Source` | Desk | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dashboard Chart Source.json` |
| 189 | `Dashboard Settings` | Desk | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dashboard Settings.json` |
| 190 | `Data Export` | Core | Single | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Data Export.json` |
| 191 | `Data Import` | Core | Document | 29 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Data Import.json` |
| 192 | `Data Import Log` | Core | Document | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Data Import Log.json` |
| 193 | `Data Import Skipped Row` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Data Import Skipped Row.json` |
| 194 | `Data Import Value Mapping` | Core | Child Table | 13 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Data Import Value Mapping.json` |
| 195 | `DefaultValue` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DefaultValue.json` |
| 196 | `Deleted Document` | Core | Document | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Deleted Document.json` |
| 197 | `Delivery Note` | Stock | Submittable | 164 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Delivery Note.json` |
| 198 | `Delivery Note Item` | Stock | Child Table | 108 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Delivery Note Item.json` |
| 199 | `Delivery Schedule Item` | Selling | Document | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Delivery Schedule Item.json` |
| 200 | `Delivery Settings` | Stock | Single | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Delivery Settings.json` |
| 201 | `Delivery Stop` | Stock | Child Table | 24 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Delivery Stop.json` |
| 202 | `Delivery Trip` | Stock | Submittable | 23 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Delivery Trip.json` |
| 203 | `Department` | Setup | Tree | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Department.json` |
| 204 | `Dependent Task` | Projects | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dependent Task.json` |
| 205 | `Depreciation Schedule` | Assets | Child Table | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Depreciation Schedule.json` |
| 206 | `Designation` | Setup | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Designation.json` |
| 207 | `Desktop Icon` | Desk | Document | 19 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Desktop Icon.json` |
| 208 | `Desktop Layout` | Desk | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Desktop Layout.json` |
| 209 | `Desktop Settings` | Desk | Single | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Desktop Settings.json` |
| 210 | `Discounted Invoice` | Accounts | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Discounted Invoice.json` |
| 211 | `Discussion Reply` | Website | Document | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Discussion Reply.json` |
| 212 | `Discussion Topic` | Website | Document | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Discussion Topic.json` |
| 213 | `DocField` | Core | Child Table | 78 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocField.json` |
| 214 | `DocPerm` | Core | Child Table | 25 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocPerm.json` |
| 215 | `DocShare` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocShare.json` |
| 216 | `DocType` | Core | Document | 97 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType.json` |
| 217 | `DocType Action` | Core | Child Table | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType Action.json` |
| 218 | `DocType Layout` | Custom | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType Layout.json` |
| 219 | `DocType Layout Field` | Custom | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType Layout Field.json` |
| 220 | `DocType Link` | Core | Child Table | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType Link.json` |
| 221 | `DocType Settings Map` | Core | Document | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType Settings Map.json` |
| 222 | `DocType Settings Map Item` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType Settings Map Item.json` |
| 223 | `DocType State` | Core | Child Table | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DocType State.json` |
| 224 | `Dock` | Desk | Document | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dock.json` |
| 225 | `Dock Item` | Desk | Child Table | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dock Item.json` |
| 226 | `Doctype To Sync` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Doctype To Sync.json` |
| 227 | `Document Follow` | Email | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Document Follow.json` |
| 228 | `Document Naming Rule` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Document Naming Rule.json` |
| 229 | `Document Naming Rule Condition` | Core | Child Table | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Document Naming Rule Condition.json` |
| 230 | `Document Naming Settings` | Core | Single | 18 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Document Naming Settings.json` |
| 231 | `Document Share Key` | Core | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Document Share Key.json` |
| 232 | `Domain` | Core | Document | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Domain.json` |
| 233 | `Domain Settings` | Core | Single | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Domain Settings.json` |
| 234 | `Downtime Entry` | Manufacturing | Document | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Downtime Entry.json` |
| 235 | `Driver` | Setup | Document | 17 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Driver.json` |
| 236 | `Driving License Category` | Setup | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Driving License Category.json` |
| 237 | `DuckDB Sync` | Core | Submittable | 6 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/DuckDB Sync.json` |
| 238 | `DuckDB Sync Item` | Core | Child Table | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/DuckDB Sync Item.json` |
| 239 | `Dunning` | Accounts | Submittable | 55 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Dunning.json` |
| 240 | `Dunning Letter Text` | Accounts | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dunning Letter Text.json` |
| 241 | `Dunning Type` | Accounts | Document | 14 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dunning Type.json` |
| 242 | `Dynamic Link` | Core | Child Table | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Dynamic Link.json` |
| 243 | `Email Account` | Email | Document | 88 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Account.json` |
| 244 | `Email Campaign` | CRM | Document | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Campaign.json` |
| 245 | `Email Digest` | Setup | Document | 43 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Digest.json` |
| 246 | `Email Digest Recipient` | Setup | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Digest Recipient.json` |
| 247 | `Email Domain` | Email | Document | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Domain.json` |
| 248 | `Email Flag Queue` | Email | Document | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Flag Queue.json` |
| 249 | `Email Group` | Email | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Group.json` |
| 250 | `Email Group Member` | Email | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Group Member.json` |
| 251 | `Email Queue` | Email | Document | 22 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Queue.json` |
| 252 | `Email Queue Recipient` | Email | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Queue Recipient.json` |
| 253 | `Email Rule` | Email | Document | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Rule.json` |
| 254 | `Email Template` | Email | Document | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Template.json` |
| 255 | `Email Unsubscribe` | Email | Document | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Email Unsubscribe.json` |
| 256 | `Employee` | Setup | Tree | 109 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Employee.json` |
| 257 | `Employee Education` | Setup | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Employee Education.json` |
| 258 | `Employee External Work History` | Setup | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Employee External Work History.json` |
| 259 | `Employee Group` | Setup | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Employee Group.json` |
| 260 | `Employee Group Table` | Setup | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Employee Group Table.json` |
| 261 | `Employee Internal Work History` | Setup | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Employee Internal Work History.json` |
| 262 | `Error Log` | Core | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Error Log.json` |
| 263 | `Event` | Desk | Document | 48 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Event.json` |
| 264 | `Event Notifications` | Desk | Child Table | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Event Notifications.json` |
| 265 | `Event Participants` | Desk | Child Table | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Event Participants.json` |
| 266 | `Exchange Rate Revaluation` | Accounts | Submittable | 13 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Exchange Rate Revaluation.json` |
| 267 | `Exchange Rate Revaluation Account` | Accounts | Child Table | 20 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Exchange Rate Revaluation Account.json` |
| 268 | `File` | Core | Document | 24 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/File.json` |
| 269 | `Finance Book` | Accounts | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Finance Book.json` |
| 270 | `Financial Report Row` | Accounts | Child Table | 21 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Financial Report Row.json` |
| 271 | `Financial Report Template` | Accounts | Document | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Financial Report Template.json` |
| 272 | `Fiscal Year` | Accounts | Document | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Fiscal Year.json` |
| 273 | `Fiscal Year Company` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Fiscal Year Company.json` |
| 274 | `Flow Agent` | Flow | Document | 22 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Agent.json` |
| 275 | `Flow Agent Knowledge Base` | Flow | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Agent Knowledge Base.json` |
| 276 | `Flow Agent Memory` | Flow | Document | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Agent Memory.json` |
| 277 | `Flow Agent Skill` | Flow | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Agent Skill.json` |
| 278 | `Flow Agent Sub Agent` | Flow | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Agent Sub Agent.json` |
| 279 | `Flow Agent Tool` | Flow | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Agent Tool.json` |
| 280 | `Flow Knowledge Base` | Flow | Document | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Knowledge Base.json` |
| 281 | `Flow Knowledge Chunk` | Flow | Document | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Knowledge Chunk.json` |
| 282 | `Flow Knowledge Settings` | Flow | Single | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Knowledge Settings.json` |
| 283 | `Flow Knowledge Source` | Flow | Document | 24 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Knowledge Source.json` |
| 284 | `Flow Model` | Flow | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Model.json` |
| 285 | `Flow Provider` | Flow | Document | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Provider.json` |
| 286 | `Flow Run` | Flow | Document | 24 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Flow Run.json` |
| 287 | `Flow Session` | Flow | Document | 13 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Flow Session.json` |
| 288 | `Flow Session Attachment` | Flow | Child Table | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Session Attachment.json` |
| 289 | `Flow Session Message` | Flow | Child Table | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Session Message.json` |
| 290 | `Flow Settings` | Flow | Single | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Settings.json` |
| 291 | `Flow Skill` | Flow | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Skill.json` |
| 292 | `Flow Tool` | Flow | Document | 14 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Flow Tool.json` |
| 293 | `Flow Trigger` | Flow | Document | 18 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Flow Trigger.json` |
| 294 | `Form Tour` | Desk | Document | 20 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Form Tour.json` |
| 295 | `Form Tour Step` | Desk | Child Table | 25 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Form Tour Step.json` |
| 296 | `Frappe CRM Allowed User` | CRM | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Frappe CRM Allowed User.json` |
| 297 | `GL Entry` | Accounts | Document | 47 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/GL Entry.json` |
| 298 | `Gender` | Contacts | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Gender.json` |
| 299 | `Geolocation Settings` | Integrations | Single | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Geolocation Settings.json` |
| 300 | `Global Defaults` | Setup | Single | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Global Defaults.json` |
| 301 | `Global Search DocType` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Global Search DocType.json` |
| 302 | `Global Search Settings` | Desk | Single | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Global Search Settings.json` |
| 303 | `Google Calendar` | Integrations | Document | 15 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Google Calendar.json` |
| 304 | `Google Contacts` | Integrations | Document | 13 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Google Contacts.json` |
| 305 | `Google Settings` | Integrations | Single | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Google Settings.json` |
| 306 | `Has Domain` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Has Domain.json` |
| 307 | `Has Role` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Has Role.json` |
| 308 | `Help Article` | Website | Document | 14 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Help Article.json` |
| 309 | `Help Category` | Website | Document | 5 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Help Category.json` |
| 310 | `Holiday` | Setup | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Holiday.json` |
| 311 | `Holiday List` | Setup | Document | 19 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Holiday List.json` |
| 312 | `IMAP Folder` | Email | Child Table | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/IMAP Folder.json` |
| 313 | `Import Supplier Invoice` | Regional | Document | 11 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Import Supplier Invoice.json` |
| 314 | `Incoming Call Handling Schedule` | Telephony | Child Table | 4 | Tunda / Drop v1.0 | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Incoming Call Handling Schedule.json` |
| 315 | `Incoming Call Settings` | Telephony | Document | 7 | Tunda / Drop v1.0 | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Incoming Call Settings.json` |
| 316 | `Incoterm` | Setup | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Incoterm.json` |
| 317 | `Indonesia Localisation Settings` | ERPNext Indonesia Localisation | Single | 38 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Indonesia Localisation Settings.json` |
| 318 | `Industry Type` | Selling | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Industry Type.json` |
| 319 | `Installation Note` | Selling | Submittable | 23 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Installation Note.json` |
| 320 | `Installation Note Item` | Selling | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Installation Note Item.json` |
| 321 | `Installed Application` | Core | Child Table | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Installed Application.json` |
| 322 | `Installed Applications` | Core | Single | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Installed Applications.json` |
| 323 | `Integration Request` | Integrations | Document | 18 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Integration Request.json` |
| 324 | `Inventory Dimension` | Stock | Document | 24 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Inventory Dimension.json` |
| 325 | `Invoice Discounting` | Accounts | Submittable | 22 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Invoice Discounting.json` |
| 326 | `Issue` | Support | Document | 46 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Issue.json` |
| 327 | `Issue Priority` | Support | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Issue Priority.json` |
| 328 | `Issue Type` | Support | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Issue Type.json` |
| 329 | `Item` | Stock | Document | 139 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Item.json` |
| 330 | `Item Alternative` | Stock | Document | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Alternative.json` |
| 331 | `Item Attribute` | Stock | Document | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Attribute.json` |
| 332 | `Item Attribute Value` | Stock | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Attribute Value.json` |
| 333 | `Item Barcode` | Stock | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Barcode.json` |
| 334 | `Item Customer Detail` | Stock | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Customer Detail.json` |
| 335 | `Item Default` | Stock | Child Table | 28 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Default.json` |
| 336 | `Item Group` | Setup | Tree | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Group.json` |
| 337 | `Item Lead Time` | Stock | Document | 25 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Lead Time.json` |
| 338 | `Item Manufacturer` | Stock | Document | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Manufacturer.json` |
| 339 | `Item Price` | Stock | Document | 27 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Price.json` |
| 340 | `Item Quality Inspection Parameter` | Stock | Child Table | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Quality Inspection Parameter.json` |
| 341 | `Item Reorder` | Stock | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Reorder.json` |
| 342 | `Item Supplier` | Stock | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Supplier.json` |
| 343 | `Item Tax` | Stock | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Tax.json` |
| 344 | `Item Tax Template` | Accounts | Document | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Tax Template.json` |
| 345 | `Item Tax Template Detail` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Tax Template Detail.json` |
| 346 | `Item Variant` | Stock | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Variant.json` |
| 347 | `Item Variant Attribute` | Stock | Child Table | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Variant Attribute.json` |
| 348 | `Item Variant Settings` | Stock | Single | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Variant Settings.json` |
| 349 | `Item Website Specification` | Stock | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Website Specification.json` |
| 350 | `Item Wise Tax Detail` | Accounts | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Item Wise Tax Detail.json` |
| 351 | `Job Card` | Manufacturing | Submittable | 90 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Job Card.json` |
| 352 | `Job Card Item` | Manufacturing | Child Table | 14 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Job Card Item.json` |
| 353 | `Job Card Operation` | Manufacturing | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Job Card Operation.json` |
| 354 | `Job Card Scheduled Time` | Manufacturing | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Job Card Scheduled Time.json` |
| 355 | `Job Card Secondary Item` | Manufacturing | Child Table | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Job Card Secondary Item.json` |
| 356 | `Job Card Time Log` | Manufacturing | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Job Card Time Log.json` |
| 357 | `Journal Entry` | Accounts | Submittable | 74 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Journal Entry.json` |
| 358 | `Journal Entry Account` | Accounts | Child Table | 32 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Journal Entry Account.json` |
| 359 | `Journal Entry Template` | Accounts | Document | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Journal Entry Template.json` |
| 360 | `Journal Entry Template Account` | Accounts | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Journal Entry Template Account.json` |
| 361 | `Kanban Board` | Desk | Document | 24 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Kanban Board.json` |
| 362 | `Kanban Board Column` | Desk | Child Table | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Kanban Board Column.json` |
| 363 | `Kanban Board Field` | Desk | Child Table | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Kanban Board Field.json` |
| 364 | `Kanban Board Group Field` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Kanban Board Group Field.json` |
| 365 | `LDAP Group Mapping` | Integrations | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/LDAP Group Mapping.json` |
| 366 | `LDAP Settings` | Integrations | Single | 43 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/LDAP Settings.json` |
| 367 | `Landed Cost Item` | Stock | Child Table | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Landed Cost Item.json` |
| 368 | `Landed Cost Purchase Receipt` | Stock | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Landed Cost Purchase Receipt.json` |
| 369 | `Landed Cost Taxes and Charges` | Stock | Child Table | 16 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Landed Cost Taxes and Charges.json` |
| 370 | `Landed Cost Vendor Invoice` | Stock | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Landed Cost Vendor Invoice.json` |
| 371 | `Landed Cost Voucher` | Stock | Submittable | 20 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Landed Cost Voucher.json` |
| 372 | `Language` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Language.json` |
| 373 | `Lead` | CRM | Document | 71 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Lead.json` |
| 374 | `Ledger Health` | Accounts | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Ledger Health.json` |
| 375 | `Ledger Health Monitor` | Accounts | Single | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Ledger Health Monitor.json` |
| 376 | `Ledger Health Monitor Company` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Ledger Health Monitor Company.json` |
| 377 | `Ledger Merge` | Accounts | Document | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Ledger Merge.json` |
| 378 | `Ledger Merge Accounts` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Ledger Merge Accounts.json` |
| 379 | `Letter Head` | Printing | Document | 25 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Letter Head.json` |
| 380 | `Linked Location` | Assets | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Linked Location.json` |
| 381 | `List Filter` | Desk | Document | 14 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/List Filter.json` |
| 382 | `List View Settings` | Desk | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/List View Settings.json` |
| 383 | `List of Sales Invoice` | ERPNext Indonesia Localisation | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/List of Sales Invoice.json` |
| 384 | `Location` | Assets | Tree | 17 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Location.json` |
| 385 | `Log Setting User` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Log Setting User.json` |
| 386 | `Log Settings` | Core | Single | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Log Settings.json` |
| 387 | `Logs To Clear` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Logs To Clear.json` |
| 388 | `Lost Reason Detail` | CRM | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Lost Reason Detail.json` |
| 389 | `Lower Deduction Certificate` | Regional | Document | 18 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Lower Deduction Certificate.json` |
| 390 | `Loyalty Point Entry` | Accounts | Document | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Loyalty Point Entry.json` |
| 391 | `Loyalty Point Entry Redemption` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Loyalty Point Entry Redemption.json` |
| 392 | `Loyalty Program` | Accounts | Document | 22 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Loyalty Program.json` |
| 393 | `Loyalty Program Collection` | Accounts | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Loyalty Program Collection.json` |
| 394 | `Maintenance Schedule` | Maintenance | Submittable | 24 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Maintenance Schedule.json` |
| 395 | `Maintenance Schedule Detail` | Maintenance | Child Table | 12 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Maintenance Schedule Detail.json` |
| 396 | `Maintenance Schedule Item` | Maintenance | Child Table | 16 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Maintenance Schedule Item.json` |
| 397 | `Maintenance Team Member` | Assets | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Maintenance Team Member.json` |
| 398 | `Maintenance Visit` | Maintenance | Submittable | 32 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Maintenance Visit.json` |
| 399 | `Maintenance Visit Purpose` | Maintenance | Child Table | 12 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Maintenance Visit Purpose.json` |
| 400 | `Manufacturer` | Stock | Document | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Manufacturer.json` |
| 401 | `Manufacturing Settings` | Manufacturing | Single | 34 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Manufacturing Settings.json` |
| 402 | `Market Segment` | CRM | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Market Segment.json` |
| 403 | `Master Production Schedule` | Manufacturing | Document | 27 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Master Production Schedule.json` |
| 404 | `Master Production Schedule Item` | Manufacturing | Child Table | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Master Production Schedule Item.json` |
| 405 | `Material Request` | Stock | Submittable | 40 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Material Request.json` |
| 406 | `Material Request Item` | Stock | Child Table | 61 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Material Request Item.json` |
| 407 | `Material Request Plan Item` | Manufacturing | Child Table | 32 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Material Request Plan Item.json` |
| 408 | `Milestone` | Automation | Document | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Milestone.json` |
| 409 | `Milestone Tracker` | Automation | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Milestone Tracker.json` |
| 410 | `Mode of Payment` | Accounts | Document | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Mode of Payment.json` |
| 411 | `Mode of Payment Account` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Mode of Payment Account.json` |
| 412 | `Module Def` | Core | Document | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Module Def.json` |
| 413 | `Module Onboarding` | Desk | Document | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Module Onboarding.json` |
| 414 | `Module Profile` | Core | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Module Profile.json` |
| 415 | `Monthly Distribution` | Accounts | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Monthly Distribution.json` |
| 416 | `Monthly Distribution Percentage` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Monthly Distribution Percentage.json` |
| 417 | `Navbar Item` | Core | Child Table | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Navbar Item.json` |
| 418 | `Navbar Settings` | Core | Single | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Navbar Settings.json` |
| 419 | `Network Printer Settings` | Printing | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Network Printer Settings.json` |
| 420 | `Non Conformance` | Quality Management | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Non Conformance.json` |
| 421 | `Note` | Desk | Document | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Note.json` |
| 422 | `Note Seen By` | Desk | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Note Seen By.json` |
| 423 | `Notification` | Email | Document | 47 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification.json` |
| 424 | `Notification Log` | Desk | Document | 25 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification Log.json` |
| 425 | `Notification Recipient` | Email | Child Table | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification Recipient.json` |
| 426 | `Notification Settings` | Desk | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification Settings.json` |
| 427 | `Notification Subscribed Document` | Desk | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification Subscribed Document.json` |
| 428 | `Notification Type` | Desk | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification Type.json` |
| 429 | `Notification Type Preference` | Desk | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Notification Type Preference.json` |
| 430 | `Number Card` | Desk | Document | 29 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Number Card.json` |
| 431 | `Number Card Link` | Desk | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Number Card Link.json` |
| 432 | `OAuth Authorization Code` | Integrations | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Authorization Code.json` |
| 433 | `OAuth Bearer Token` | Integrations | Document | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Bearer Token.json` |
| 434 | `OAuth Client` | Integrations | Document | 26 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Client.json` |
| 435 | `OAuth Client Role` | Integrations | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Client Role.json` |
| 436 | `OAuth Provider Settings` | Integrations | Single | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Provider Settings.json` |
| 437 | `OAuth Scope` | Integrations | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Scope.json` |
| 438 | `OAuth Settings` | Integrations | Single | 19 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/OAuth Settings.json` |
| 439 | `Onboarding Permission` | Desk | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Onboarding Permission.json` |
| 440 | `Onboarding Step` | Desk | Document | 30 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Onboarding Step.json` |
| 441 | `Onboarding Step Map` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Onboarding Step Map.json` |
| 442 | `Opening Invoice Creation Tool` | Accounts | Single | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opening Invoice Creation Tool.json` |
| 443 | `Opening Invoice Creation Tool Item` | Accounts | Child Table | 19 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opening Invoice Creation Tool Item.json` |
| 444 | `Operation` | Manufacturing | Document | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Operation.json` |
| 445 | `Opportunity` | CRM | Document | 84 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opportunity.json` |
| 446 | `Opportunity Item` | CRM | Child Table | 18 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opportunity Item.json` |
| 447 | `Opportunity Lost Reason` | CRM | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opportunity Lost Reason.json` |
| 448 | `Opportunity Lost Reason Detail` | CRM | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opportunity Lost Reason Detail.json` |
| 449 | `Opportunity Type` | CRM | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Opportunity Type.json` |
| 450 | `Overdue Payment` | Accounts | Child Table | 18 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Overdue Payment.json` |
| 451 | `POS Closing Entry` | Accounts | Submittable | 31 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/POS Closing Entry.json` |
| 452 | `POS Closing Entry Detail` | Accounts | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Closing Entry Detail.json` |
| 453 | `POS Closing Entry Taxes` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Closing Entry Taxes.json` |
| 454 | `POS Customer Group` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Customer Group.json` |
| 455 | `POS Field` | Accounts | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Field.json` |
| 456 | `POS Invoice` | Accounts | Submittable | 185 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/POS Invoice.json` |
| 457 | `POS Invoice Item` | Accounts | Child Table | 100 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Invoice Item.json` |
| 458 | `POS Invoice Merge Log` | Accounts | Submittable | 15 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/POS Invoice Merge Log.json` |
| 459 | `POS Invoice Reference` | Accounts | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Invoice Reference.json` |
| 460 | `POS Item Group` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Item Group.json` |
| 461 | `POS Opening Entry` | Accounts | Submittable | 16 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/POS Opening Entry.json` |
| 462 | `POS Opening Entry Detail` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Opening Entry Detail.json` |
| 463 | `POS Payment Method` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Payment Method.json` |
| 464 | `POS Profile` | Accounts | Document | 76 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Profile.json` |
| 465 | `POS Profile User` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Profile User.json` |
| 466 | `POS Search Fields` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Search Fields.json` |
| 467 | `POS Settings` | Accounts | Single | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/POS Settings.json` |
| 468 | `PSOA Cost Center` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/PSOA Cost Center.json` |
| 469 | `PSOA Project` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/PSOA Project.json` |
| 470 | `Package` | Core | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Package.json` |
| 471 | `Package Import` | Core | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Package Import.json` |
| 472 | `Package Release` | Core | Document | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Package Release.json` |
| 473 | `Packed Item` | Stock | Child Table | 40 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Packed Item.json` |
| 474 | `Packing Slip` | Stock | Submittable | 22 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Packing Slip.json` |
| 475 | `Packing Slip Item` | Stock | Child Table | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Packing Slip Item.json` |
| 476 | `Page` | Core | Document | 14 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Page.json` |
| 477 | `Party Account` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Party Account.json` |
| 478 | `Party Link` | Accounts | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Party Link.json` |
| 479 | `Party Specific Item` | Selling | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Party Specific Item.json` |
| 480 | `Party Type` | Setup | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Party Type.json` |
| 481 | `Patch Log` | Core | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Patch Log.json` |
| 482 | `Pause SLA On Status` | Support | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pause SLA On Status.json` |
| 483 | `Payment Entry` | Accounts | Submittable | 92 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Payment Entry.json` |
| 484 | `Payment Entry Deduction` | Accounts | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Entry Deduction.json` |
| 485 | `Payment Entry Reference` | Accounts | Child Table | 21 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Entry Reference.json` |
| 486 | `Payment Gateway Account` | Accounts | Document | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Gateway Account.json` |
| 487 | `Payment Ledger Entry` | Accounts | Document | 20 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Payment Ledger Entry.json` |
| 488 | `Payment Order` | Accounts | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Payment Order.json` |
| 489 | `Payment Order Reference` | Accounts | Child Table | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Order Reference.json` |
| 490 | `Payment Reconciliation` | Accounts | Single | 31 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Reconciliation.json` |
| 491 | `Payment Reconciliation Allocation` | Accounts | Child Table | 23 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Reconciliation Allocation.json` |
| 492 | `Payment Reconciliation Invoice` | Accounts | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Reconciliation Invoice.json` |
| 493 | `Payment Reconciliation Payment` | Accounts | Child Table | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Reconciliation Payment.json` |
| 494 | `Payment Reference` | Accounts | Child Table | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Reference.json` |
| 495 | `Payment Request` | Accounts | Submittable | 60 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Payment Request.json` |
| 496 | `Payment Schedule` | Accounts | Child Table | 27 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Schedule.json` |
| 497 | `Payment Term` | Accounts | Document | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Term.json` |
| 498 | `Payment Terms Template` | Accounts | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Terms Template.json` |
| 499 | `Payment Terms Template Detail` | Accounts | Child Table | 16 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Payment Terms Template Detail.json` |
| 500 | `Pegged Currencies` | Accounts | Single | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pegged Currencies.json` |
| 501 | `Pegged Currency Details` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pegged Currency Details.json` |
| 502 | `Period Closing Voucher` | Accounts | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Period Closing Voucher.json` |
| 503 | `Permission Inspector` | Core | Single | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Permission Inspector.json` |
| 504 | `Permission Log` | Core | Document | 15 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Permission Log.json` |
| 505 | `Permission Type` | Core | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Permission Type.json` |
| 506 | `Personal Data Deletion Request` | Website | Document | 4 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Personal Data Deletion Request.json` |
| 507 | `Personal Data Deletion Step` | Website | Child Table | 5 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Personal Data Deletion Step.json` |
| 508 | `Personal Data Download Request` | Website | Document | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Personal Data Download Request.json` |
| 509 | `Pick List` | Stock | Submittable | 35 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Pick List.json` |
| 510 | `Pick List Item` | Stock | Child Table | 37 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pick List Item.json` |
| 511 | `Plaid Settings` | ERPNext Integrations | Single | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Plaid Settings.json` |
| 512 | `Plant Floor` | Manufacturing | Document | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Plant Floor.json` |
| 513 | `Portal Menu Item` | Website | Child Table | 6 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Portal Menu Item.json` |
| 514 | `Portal Settings` | Website | Single | 7 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Portal Settings.json` |
| 515 | `Portal User` | Utilities | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Portal User.json` |
| 516 | `Prepared Report` | Core | Document | 13 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Prepared Report.json` |
| 517 | `Price List` | Stock | Document | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Price List.json` |
| 518 | `Price List Country` | Stock | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Price List Country.json` |
| 519 | `Pricing Rule` | Accounts | Document | 88 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pricing Rule.json` |
| 520 | `Pricing Rule Brand` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pricing Rule Brand.json` |
| 521 | `Pricing Rule Detail` | Accounts | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pricing Rule Detail.json` |
| 522 | `Pricing Rule Item Code` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pricing Rule Item Code.json` |
| 523 | `Pricing Rule Item Group` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Pricing Rule Item Group.json` |
| 524 | `Print Format` | Printing | Document | 45 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Print Format.json` |
| 525 | `Print Format Field Template` | Printing | Document | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Print Format Field Template.json` |
| 526 | `Print Format Snippet` | Printing | Document | 7 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Print Format Snippet.json` |
| 527 | `Print Heading` | Printing | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Print Heading.json` |
| 528 | `Print Settings` | Printing | Single | 31 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Print Settings.json` |
| 529 | `Print Style` | Printing | Document | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Print Style.json` |
| 530 | `Process Deferred Accounting` | Accounts | Submittable | 8 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Process Deferred Accounting.json` |
| 531 | `Process Payment Reconciliation` | Accounts | Submittable | 20 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Process Payment Reconciliation.json` |
| 532 | `Process Payment Reconciliation Log` | Accounts | Document | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Process Payment Reconciliation Log.json` |
| 533 | `Process Payment Reconciliation Log Allocations` | Accounts | Child Table | 20 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Process Payment Reconciliation Log Allocations.json` |
| 534 | `Process Period Closing Voucher` | Accounts | Submittable | 9 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Process Period Closing Voucher.json` |
| 535 | `Process Period Closing Voucher Detail` | Accounts | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Process Period Closing Voucher Detail.json` |
| 536 | `Process Statement Of Accounts` | Accounts | Document | 58 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Process Statement Of Accounts.json` |
| 537 | `Process Statement Of Accounts CC` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Process Statement Of Accounts CC.json` |
| 538 | `Process Statement Of Accounts Customer` | Accounts | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Process Statement Of Accounts Customer.json` |
| 539 | `Process Subscription` | Accounts | Submittable | 3 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Process Subscription.json` |
| 540 | `Product Bundle` | Selling | Document | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Product Bundle.json` |
| 541 | `Product Bundle Item` | Selling | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Product Bundle Item.json` |
| 542 | `Production Plan` | Manufacturing | Submittable | 60 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Production Plan.json` |
| 543 | `Production Plan Item` | Manufacturing | Child Table | 24 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Production Plan Item.json` |
| 544 | `Production Plan Item Reference` | Manufacturing | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Production Plan Item Reference.json` |
| 545 | `Production Plan Material Request` | Manufacturing | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Production Plan Material Request.json` |
| 546 | `Production Plan Material Request Warehouse` | Manufacturing | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Production Plan Material Request Warehouse.json` |
| 547 | `Production Plan Sales Order` | Manufacturing | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Production Plan Sales Order.json` |
| 548 | `Production Plan Sub Assembly Item` | Manufacturing | Child Table | 35 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Production Plan Sub Assembly Item.json` |
| 549 | `Proforma Invoice` | Selling | Submittable | 29 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Proforma Invoice.json` |
| 550 | `Proforma Invoice Item` | Selling | Child Table | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Proforma Invoice Item.json` |
| 551 | `Project` | Projects | Document | 71 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Project.json` |
| 552 | `Project Template` | Projects | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Project Template.json` |
| 553 | `Project Template Task` | Projects | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Project Template Task.json` |
| 554 | `Project Type` | Projects | Document | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Project Type.json` |
| 555 | `Project Update` | Projects | Submittable | 9 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Project Update.json` |
| 556 | `Project User` | Projects | Child Table | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Project User.json` |
| 557 | `Projects Settings` | Projects | Single | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Projects Settings.json` |
| 558 | `Promotional Scheme` | Accounts | Document | 37 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Promotional Scheme.json` |
| 559 | `Promotional Scheme Price Discount` | Accounts | Child Table | 24 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Promotional Scheme Price Discount.json` |
| 560 | `Promotional Scheme Product Discount` | Accounts | Child Table | 26 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Promotional Scheme Product Discount.json` |
| 561 | `Property Setter` | Custom | Document | 14 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Property Setter.json` |
| 562 | `Prospect` | CRM | Document | 31 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Prospect.json` |
| 563 | `Prospect Lead` | CRM | Child Table | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Prospect Lead.json` |
| 564 | `Prospect Opportunity` | CRM | Child Table | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Prospect Opportunity.json` |
| 565 | `Purchase Invoice` | Accounts | Submittable | 205 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Purchase Invoice.json` |
| 566 | `Purchase Invoice Advance` | Accounts | Child Table | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Invoice Advance.json` |
| 567 | `Purchase Invoice Item` | Accounts | Child Table | 116 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Invoice Item.json` |
| 568 | `Purchase Order` | Buying | Submittable | 158 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Purchase Order.json` |
| 569 | `Purchase Order Item` | Buying | Child Table | 108 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Order Item.json` |
| 570 | `Purchase Order Item Supplied` | Buying | Child Table | 20 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Order Item Supplied.json` |
| 571 | `Purchase Receipt` | Stock | Submittable | 149 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Purchase Receipt.json` |
| 572 | `Purchase Receipt Item` | Stock | Child Table | 128 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Receipt Item.json` |
| 573 | `Purchase Receipt Item Supplied` | Buying | Child Table | 23 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Receipt Item Supplied.json` |
| 574 | `Purchase Taxes and Charges` | Accounts | Child Table | 32 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Taxes and Charges.json` |
| 575 | `Purchase Taxes and Charges Template` | Accounts | Document | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Purchase Taxes and Charges Template.json` |
| 576 | `Push Notification Settings` | Integrations | Single | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Push Notification Settings.json` |
| 577 | `Putaway Rule` | Stock | Document | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Putaway Rule.json` |
| 578 | `Quality Action` | Quality Management | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Action.json` |
| 579 | `Quality Action Resolution` | Quality Management | Child Table | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Action Resolution.json` |
| 580 | `Quality Feedback` | Quality Management | Document | 6 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Feedback.json` |
| 581 | `Quality Feedback Parameter` | Quality Management | Child Table | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Feedback Parameter.json` |
| 582 | `Quality Feedback Template` | Quality Management | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Feedback Template.json` |
| 583 | `Quality Feedback Template Parameter` | Quality Management | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Feedback Template Parameter.json` |
| 584 | `Quality Goal` | Quality Management | Document | 8 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Goal.json` |
| 585 | `Quality Goal Objective` | Quality Management | Child Table | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Goal Objective.json` |
| 586 | `Quality Inspection` | Stock | Submittable | 30 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Quality Inspection.json` |
| 587 | `Quality Inspection Parameter` | Stock | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Inspection Parameter.json` |
| 588 | `Quality Inspection Parameter Group` | Stock | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Inspection Parameter Group.json` |
| 589 | `Quality Inspection Reading` | Stock | Child Table | 26 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Inspection Reading.json` |
| 590 | `Quality Inspection Template` | Stock | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Inspection Template.json` |
| 591 | `Quality Meeting` | Quality Management | Document | 6 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Meeting.json` |
| 592 | `Quality Meeting Agenda` | Quality Management | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Meeting Agenda.json` |
| 593 | `Quality Meeting Minutes` | Quality Management | Child Table | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Meeting Minutes.json` |
| 594 | `Quality Procedure` | Quality Management | Tree | 11 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Procedure.json` |
| 595 | `Quality Procedure Process` | Quality Management | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Procedure Process.json` |
| 596 | `Quality Review` | Quality Management | Document | 9 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Review.json` |
| 597 | `Quality Review Objective` | Quality Management | Child Table | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quality Review Objective.json` |
| 598 | `Query Parameters` | Integrations | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Query Parameters.json` |
| 599 | `Quick Stock Balance` | Stock | Single | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quick Stock Balance.json` |
| 600 | `Quotation` | Selling | Submittable | 130 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Quotation.json` |
| 601 | `Quotation Item` | Selling | Child Table | 78 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quotation Item.json` |
| 602 | `Quotation Lost Reason` | Setup | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quotation Lost Reason.json` |
| 603 | `Quotation Lost Reason Detail` | Setup | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Quotation Lost Reason Detail.json` |
| 604 | `RQ Job` | Core | Virtual | 15 | Adaptasi (Fase 1) | Rust Virtual Runtime Provider | `erpnext-harvest/raw/doctypes/RQ Job.json` |
| 605 | `RQ Worker` | Core | Virtual | 16 | Adaptasi (Fase 1) | Rust Virtual Runtime Provider | `erpnext-harvest/raw/doctypes/RQ Worker.json` |
| 606 | `Recorder` | Core | Virtual | 22 | Adaptasi (Fase 1) | Rust Virtual Runtime Provider | `erpnext-harvest/raw/doctypes/Recorder.json` |
| 607 | `Recorder Event` | Core | Child Table | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Recorder Event.json` |
| 608 | `Recorder Query` | Core | Child Table | 13 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Recorder Query.json` |
| 609 | `Recorder Suggested Index` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Recorder Suggested Index.json` |
| 610 | `Reminder` | Automation | Document | 6 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Reminder.json` |
| 611 | `Rename Tool` | Utilities | Single | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Rename Tool.json` |
| 612 | `Reply To Address` | Email | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Reply To Address.json` |
| 613 | `Report` | Core | Document | 30 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Report.json` |
| 614 | `Report Column` | Core | Child Table | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Report Column.json` |
| 615 | `Report Filter` | Core | Child Table | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Report Filter.json` |
| 616 | `Repost Accounting Ledger` | Accounts | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Repost Accounting Ledger.json` |
| 617 | `Repost Accounting Ledger Items` | Accounts | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Repost Accounting Ledger Items.json` |
| 618 | `Repost Allowed Types` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Repost Allowed Types.json` |
| 619 | `Repost Item Valuation` | Stock | Submittable | 31 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Repost Item Valuation.json` |
| 620 | `Repost Payment Ledger` | Accounts | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Repost Payment Ledger.json` |
| 621 | `Repost Payment Ledger Items` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Repost Payment Ledger Items.json` |
| 622 | `Request for Quotation` | Buying | Submittable | 42 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Request for Quotation.json` |
| 623 | `Request for Quotation Item` | Buying | Child Table | 30 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Request for Quotation Item.json` |
| 624 | `Request for Quotation Supplier` | Buying | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Request for Quotation Supplier.json` |
| 625 | `Role` | Core | Document | 20 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Role.json` |
| 626 | `Role Permission for Page and Report` | Core | Single | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Role Permission for Page and Report.json` |
| 627 | `Role Profile` | Core | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Role Profile.json` |
| 628 | `Route History` | Desk | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Route History.json` |
| 629 | `Routing` | Manufacturing | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Routing.json` |
| 630 | `SLA Fulfilled On Status` | Support | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/SLA Fulfilled On Status.json` |
| 631 | `SMS Center` | Selling | Single | 13 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/SMS Center.json` |
| 632 | `SMS Log` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/SMS Log.json` |
| 633 | `SMS Parameter` | Core | Child Table | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/SMS Parameter.json` |
| 634 | `SMS Settings` | Core | Single | 8 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/SMS Settings.json` |
| 635 | `Sales Forecast` | Manufacturing | Submittable | 20 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Sales Forecast.json` |
| 636 | `Sales Forecast Item` | Manufacturing | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Forecast Item.json` |
| 637 | `Sales Invoice` | Accounts | Submittable | 255 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Sales Invoice.json` |
| 638 | `Sales Invoice Advance` | Accounts | Child Table | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Invoice Advance.json` |
| 639 | `Sales Invoice Item` | Accounts | Child Table | 129 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Invoice Item.json` |
| 640 | `Sales Invoice Payment` | Accounts | Child Table | 9 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Invoice Payment.json` |
| 641 | `Sales Invoice Reference` | Accounts | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Invoice Reference.json` |
| 642 | `Sales Invoice Timesheet` | Accounts | Child Table | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Invoice Timesheet.json` |
| 643 | `Sales Order` | Selling | Submittable | 172 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Sales Order.json` |
| 644 | `Sales Order Item` | Selling | Child Table | 112 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Order Item.json` |
| 645 | `Sales Partner` | Setup | Document | 25 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Partner.json` |
| 646 | `Sales Partner Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Partner Item.json` |
| 647 | `Sales Partner Type` | Selling | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Partner Type.json` |
| 648 | `Sales Person` | Setup | Tree | 14 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Person.json` |
| 649 | `Sales Stage` | CRM | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Stage.json` |
| 650 | `Sales Taxes and Charges` | Accounts | Child Table | 30 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Taxes and Charges.json` |
| 651 | `Sales Taxes and Charges Template` | Accounts | Document | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Taxes and Charges Template.json` |
| 652 | `Sales Team` | Selling | Child Table | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sales Team.json` |
| 653 | `Salutation` | Contacts | Document | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Salutation.json` |
| 654 | `Scheduled Job Log` | Core | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Scheduled Job Log.json` |
| 655 | `Scheduled Job Type` | Core | Document | 11 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Scheduled Job Type.json` |
| 656 | `Scheduler Event` | Core | Document | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Scheduler Event.json` |
| 657 | `Security Settings` | Core | Single | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Security Settings.json` |
| 658 | `Security Settings Contact` | Core | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Security Settings Contact.json` |
| 659 | `Security Settings Language` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Security Settings Language.json` |
| 660 | `Selling Settings` | Selling | Single | 60 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Selling Settings.json` |
| 661 | `Serial No` | Stock | Document | 36 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Serial No.json` |
| 662 | `Serial and Batch Bundle` | Stock | Submittable | 30 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Serial and Batch Bundle.json` |
| 663 | `Serial and Batch Entry` | Stock | Child Table | 27 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Serial and Batch Entry.json` |
| 664 | `Server Script` | Core | Document | 18 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Server Script.json` |
| 665 | `Service Day` | Support | Child Table | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Service Day.json` |
| 666 | `Service Level Agreement` | Support | Document | 25 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Service Level Agreement.json` |
| 667 | `Service Level Priority` | Support | Child Table | 7 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Service Level Priority.json` |
| 668 | `Session Default` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Session Default.json` |
| 669 | `Session Default Settings` | Core | Single | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Session Default Settings.json` |
| 670 | `Share Balance` | Accounts | Child Table | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Share Balance.json` |
| 671 | `Share Transfer` | Accounts | Submittable | 26 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Share Transfer.json` |
| 672 | `Share Type` | Accounts | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Share Type.json` |
| 673 | `Shareholder` | Accounts | Document | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shareholder.json` |
| 674 | `Shipment` | Stock | Submittable | 56 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Shipment.json` |
| 675 | `Shipment Delivery Note` | Stock | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shipment Delivery Note.json` |
| 676 | `Shipment Parcel` | Stock | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shipment Parcel.json` |
| 677 | `Shipment Parcel Template` | Stock | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shipment Parcel Template.json` |
| 678 | `Shipping Rule` | Accounts | Document | 20 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shipping Rule.json` |
| 679 | `Shipping Rule Condition` | Accounts | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shipping Rule Condition.json` |
| 680 | `Shipping Rule Country` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Shipping Rule Country.json` |
| 681 | `Sidebar` | Desk | Document | 11 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sidebar.json` |
| 682 | `Sidebar Item` | Desk | Child Table | 29 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sidebar Item.json` |
| 683 | `Sidebar Item Group` | Desk | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sidebar Item Group.json` |
| 684 | `Sidebar Item Group Link` | Desk | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sidebar Item Group Link.json` |
| 685 | `Slack Webhook URL` | Integrations | Document | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Slack Webhook URL.json` |
| 686 | `Social Link Settings` | Website | Child Table | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Social Link Settings.json` |
| 687 | `Social Login Key` | Integrations | Document | 25 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Social Login Key.json` |
| 688 | `South Africa VAT Account` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/South Africa VAT Account.json` |
| 689 | `South Africa VAT Settings` | Regional | Document | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/South Africa VAT Settings.json` |
| 690 | `Stock Closing Balance` | Stock | Document | 25 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Stock Closing Balance.json` |
| 691 | `Stock Closing Entry` | Stock | Submittable | 7 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Stock Closing Entry.json` |
| 692 | `Stock Entry` | Stock | Submittable | 87 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Stock Entry.json` |
| 693 | `Stock Entry Detail` | Stock | Child Table | 78 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Stock Entry Detail.json` |
| 694 | `Stock Entry Type` | Stock | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Stock Entry Type.json` |
| 695 | `Stock Ledger Entry` | Stock | Document | 36 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Stock Ledger Entry.json` |
| 696 | `Stock Reconciliation` | Stock | Submittable | 25 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Stock Reconciliation.json` |
| 697 | `Stock Reconciliation Item` | Stock | Child Table | 33 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Stock Reconciliation Item.json` |
| 698 | `Stock Reposting Settings` | Stock | Single | 17 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Stock Reposting Settings.json` |
| 699 | `Stock Reservation Entry` | Stock | Submittable | 34 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Stock Reservation Entry.json` |
| 700 | `Stock Settings` | Stock | Single | 80 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Stock Settings.json` |
| 701 | `Studio AI Message` | Studio | Document | 8 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio AI Message.json` |
| 702 | `Studio AI Session` | Studio | Document | 6 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio AI Session.json` |
| 703 | `Studio App` | Studio | Document | 11 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio App.json` |
| 704 | `Studio App File` | Studio | Document | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio App File.json` |
| 705 | `Studio Component` | Studio | Document | 9 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio Component.json` |
| 706 | `Studio Component Input` | Studio | Child Table | 7 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio Component Input.json` |
| 707 | `Studio Page` | Studio | Document | 19 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio Page.json` |
| 708 | `Studio Page Resource` | Studio | Child Table | 25 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio Page Resource.json` |
| 709 | `Studio Page Variable` | Studio | Child Table | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio Page Variable.json` |
| 710 | `Studio Settings` | Studio | Single | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Studio Settings.json` |
| 711 | `Sub Operation` | Manufacturing | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Sub Operation.json` |
| 712 | `Subcontracting BOM` | Subcontracting | Document | 13 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting BOM.json` |
| 713 | `Subcontracting Inward Order` | Subcontracting | Submittable | 31 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Subcontracting Inward Order.json` |
| 714 | `Subcontracting Inward Order Item` | Subcontracting | Child Table | 17 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Inward Order Item.json` |
| 715 | `Subcontracting Inward Order Received Item` | Subcontracting | Child Table | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Inward Order Received Item.json` |
| 716 | `Subcontracting Inward Order Secondary Item` | Subcontracting | Child Table | 13 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Inward Order Secondary Item.json` |
| 717 | `Subcontracting Inward Order Service Item` | Subcontracting | Child Table | 14 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Inward Order Service Item.json` |
| 718 | `Subcontracting Order` | Subcontracting | Submittable | 58 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Subcontracting Order.json` |
| 719 | `Subcontracting Order Item` | Subcontracting | Child Table | 50 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Order Item.json` |
| 720 | `Subcontracting Order Service Item` | Subcontracting | Child Table | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Order Service Item.json` |
| 721 | `Subcontracting Order Supplied Item` | Subcontracting | Child Table | 21 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Order Supplied Item.json` |
| 722 | `Subcontracting Receipt` | Subcontracting | Submittable | 80 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Subcontracting Receipt.json` |
| 723 | `Subcontracting Receipt Item` | Subcontracting | Child Table | 73 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Receipt Item.json` |
| 724 | `Subcontracting Receipt Supplied Item` | Subcontracting | Child Table | 33 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subcontracting Receipt Supplied Item.json` |
| 725 | `Submission Queue` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Submission Queue.json` |
| 726 | `Subscription` | Accounts | Document | 33 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subscription.json` |
| 727 | `Subscription Invoice` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subscription Invoice.json` |
| 728 | `Subscription Plan` | Accounts | Document | 20 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subscription Plan.json` |
| 729 | `Subscription Plan Detail` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subscription Plan Detail.json` |
| 730 | `Subscription Settings` | Accounts | Single | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Subscription Settings.json` |
| 731 | `Success Action` | Core | Document | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Success Action.json` |
| 732 | `Supplier` | Buying | Document | 82 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier.json` |
| 733 | `Supplier Group` | Setup | Tree | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Group.json` |
| 734 | `Supplier Group Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Group Item.json` |
| 735 | `Supplier Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Item.json` |
| 736 | `Supplier Number At Customer` | Selling | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Number At Customer.json` |
| 737 | `Supplier Quotation` | Buying | Submittable | 111 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Supplier Quotation.json` |
| 738 | `Supplier Quotation Item` | Buying | Child Table | 73 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Quotation Item.json` |
| 739 | `Supplier Scorecard` | Buying | Document | 21 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard.json` |
| 740 | `Supplier Scorecard Criteria` | Buying | Document | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard Criteria.json` |
| 741 | `Supplier Scorecard Period` | Buying | Submittable | 12 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Supplier Scorecard Period.json` |
| 742 | `Supplier Scorecard Scoring Criteria` | Buying | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard Scoring Criteria.json` |
| 743 | `Supplier Scorecard Scoring Standing` | Buying | Child Table | 15 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard Scoring Standing.json` |
| 744 | `Supplier Scorecard Scoring Variable` | Buying | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard Scoring Variable.json` |
| 745 | `Supplier Scorecard Standing` | Buying | Document | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard Standing.json` |
| 746 | `Supplier Scorecard Variable` | Buying | Document | 6 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Supplier Scorecard Variable.json` |
| 747 | `Support Search Source` | Support | Child Table | 20 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Support Search Source.json` |
| 748 | `Support Settings` | Support | Single | 23 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Support Settings.json` |
| 749 | `System Console` | Desk | Single | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Console.json` |
| 750 | `System Health Report` | Desk | Single | 63 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Health Report.json` |
| 751 | `System Health Report Errors` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Health Report Errors.json` |
| 752 | `System Health Report Failing Jobs` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Health Report Failing Jobs.json` |
| 753 | `System Health Report Queue` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Health Report Queue.json` |
| 754 | `System Health Report Tables` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Health Report Tables.json` |
| 755 | `System Health Report Workers` | Desk | Child Table | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Health Report Workers.json` |
| 756 | `System Settings` | Core | Single | 131 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/System Settings.json` |
| 757 | `Tag` | Desk | Document | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tag.json` |
| 758 | `Tag Link` | Desk | Document | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tag Link.json` |
| 759 | `Target Detail` | Setup | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Target Detail.json` |
| 760 | `Task` | Projects | Tree | 51 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Task.json` |
| 761 | `Task Depends On` | Projects | Child Table | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Task Depends On.json` |
| 762 | `Task Type` | Projects | Document | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Task Type.json` |
| 763 | `Tax Category` | Accounts | Document | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Category.json` |
| 764 | `Tax Invoice Exporter` | ERPNext Indonesia Localisation | Submittable | 16 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Tax Invoice Exporter.json` |
| 765 | `Tax Invoice Exporter Item` | ERPNext Indonesia Localisation | Child Table | 11 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Invoice Exporter Item.json` |
| 766 | `Tax Invoice Number` | ERPNext Indonesia Localisation | Document | 10 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Tax Invoice Number.json` |
| 767 | `Tax Invoice Number Importer` | ERPNext Indonesia Localisation | Single | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Invoice Number Importer.json` |
| 768 | `Tax Prefix Code` | ERPNext Indonesia Localisation | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Prefix Code.json` |
| 769 | `Tax Rule` | Accounts | Document | 32 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Rule.json` |
| 770 | `Tax Withholding Account` | Accounts | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Withholding Account.json` |
| 771 | `Tax Withholding Category` | Accounts | Document | 12 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Withholding Category.json` |
| 772 | `Tax Withholding Entry` | Accounts | Child Table | 29 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Withholding Entry.json` |
| 773 | `Tax Withholding Group` | Accounts | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Withholding Group.json` |
| 774 | `Tax Withholding Rate` | Accounts | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Tax Withholding Rate.json` |
| 775 | `Telephony Call Type` | Telephony | Submittable | 2 | Tunda / Drop v1.0 | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Telephony Call Type.json` |
| 776 | `Terms and Conditions` | Setup | Document | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Terms and Conditions.json` |
| 777 | `Territory` | Setup | Tree | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Territory.json` |
| 778 | `Territory Item` | Accounts | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Territory Item.json` |
| 779 | `Timesheet` | Projects | Submittable | 37 | Wajib (Fase 3) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Timesheet.json` |
| 780 | `Timesheet Detail` | Projects | Child Table | 28 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Timesheet Detail.json` |
| 781 | `ToDo` | Desk | Document | 18 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/ToDo.json` |
| 782 | `Token Cache` | Integrations | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Token Cache.json` |
| 783 | `Top Bar Item` | Website | Child Table | 6 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Top Bar Item.json` |
| 784 | `Transaction Deletion Record` | Setup | Submittable | 19 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Transaction Deletion Record.json` |
| 785 | `Transaction Deletion Record Details` | Accounts | Child Table | 4 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Transaction Deletion Record Details.json` |
| 786 | `Transaction Deletion Record Item` | Setup | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Transaction Deletion Record Item.json` |
| 787 | `Transaction Deletion Record To Delete` | Setup | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Transaction Deletion Record To Delete.json` |
| 788 | `Translation` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Translation.json` |
| 789 | `UAE VAT Account` | Regional | Child Table | 1 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/UAE VAT Account.json` |
| 790 | `UAE VAT Settings` | Regional | Document | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/UAE VAT Settings.json` |
| 791 | `UOM` | Setup | Document | 10 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/UOM.json` |
| 792 | `UOM Category` | Stock | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/UOM Category.json` |
| 793 | `UOM Conversion Detail` | Stock | Child Table | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/UOM Conversion Detail.json` |
| 794 | `UOM Conversion Factor` | Setup | Document | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/UOM Conversion Factor.json` |
| 795 | `UTM Campaign` | Website | Document | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/UTM Campaign.json` |
| 796 | `UTM Medium` | Website | Document | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/UTM Medium.json` |
| 797 | `UTM Source` | Website | Document | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/UTM Source.json` |
| 798 | `Unhandled Email` | Email | Document | 5 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Unhandled Email.json` |
| 799 | `Unreconcile Payment` | Accounts | Submittable | 6 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Unreconcile Payment.json` |
| 800 | `Unreconcile Payment Entries` | Accounts | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Unreconcile Payment Entries.json` |
| 801 | `User` | Core | Document | 113 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/User.json` |
| 802 | `User Document Type` | Core | Child Table | 17 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Document Type.json` |
| 803 | `User Email` | Core | Child Table | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Email.json` |
| 804 | `User Group` | Core | Document | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Group.json` |
| 805 | `User Group Member` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Group Member.json` |
| 806 | `User Invitation` | Core | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Invitation.json` |
| 807 | `User Permission` | Core | Document | 10 | Wajib (Fase 1) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/User Permission.json` |
| 808 | `User Role` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Role.json` |
| 809 | `User Role Profile` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Role Profile.json` |
| 810 | `User Select Document Type` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Select Document Type.json` |
| 811 | `User Session Display` | Core | Child Table | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Session Display.json` |
| 812 | `User Social Login` | Core | Child Table | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Social Login.json` |
| 813 | `User Type` | Core | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Type.json` |
| 814 | `User Type Module` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Type Module.json` |
| 815 | `User Workspaces` | Core | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/User Workspaces.json` |
| 816 | `VAT Output Metadata` | ERPNext Indonesia Localisation | Document | 46 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/VAT Output Metadata.json` |
| 817 | `VOM barangjasa item` | ERPNext Indonesia Localisation | Child Table | 8 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/VOM barangjasa item.json` |
| 818 | `Variant Field` | Stock | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Variant Field.json` |
| 819 | `Vehicle` | Setup | Document | 28 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Vehicle.json` |
| 820 | `Version` | Core | Document | 6 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Version.json` |
| 821 | `Video` | Utilities | Document | 16 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Video.json` |
| 822 | `Video Settings` | Utilities | Single | 4 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Video Settings.json` |
| 823 | `View Log` | Core | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/View Log.json` |
| 824 | `Voice Call Settings` | Telephony | Document | 6 | Tunda / Drop v1.0 | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Voice Call Settings.json` |
| 825 | `Warehouse` | Stock | Tree | 35 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Warehouse.json` |
| 826 | `Warehouse Type` | Stock | Document | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Warehouse Type.json` |
| 827 | `Warranty Claim` | Support | Document | 38 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Warranty Claim.json` |
| 828 | `Web Form` | Website | Document | 65 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Form.json` |
| 829 | `Web Form Field` | Website | Child Table | 24 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Form Field.json` |
| 830 | `Web Form List Column` | Website | Child Table | 4 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Form List Column.json` |
| 831 | `Web Form Request` | Website | Document | 11 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Form Request.json` |
| 832 | `Web Page` | Website | Document | 45 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Page.json` |
| 833 | `Web Page Block` | Website | Child Table | 15 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Page Block.json` |
| 834 | `Web Page View` | Website | Document | 12 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Page View.json` |
| 835 | `Web Template` | Website | Document | 5 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Template.json` |
| 836 | `Web Template Field` | Website | Child Table | 6 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Web Template Field.json` |
| 837 | `Webhook` | Integrations | Document | 25 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Webhook.json` |
| 838 | `Webhook Data` | Integrations | Child Table | 3 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Webhook Data.json` |
| 839 | `Webhook Header` | Integrations | Child Table | 2 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Webhook Header.json` |
| 840 | `Webhook Request Log` | Integrations | Document | 10 | Wajib (Fase 3) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Webhook Request Log.json` |
| 841 | `Website Attribute` | Portal | Child Table | 1 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Attribute.json` |
| 842 | `Website Filter Field` | Portal | Child Table | 1 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Filter Field.json` |
| 843 | `Website Item Group` | Setup | Child Table | 1 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Website Item Group.json` |
| 844 | `Website Meta Tag` | Website | Child Table | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Meta Tag.json` |
| 845 | `Website Route Meta` | Website | Document | 1 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Route Meta.json` |
| 846 | `Website Route Redirect` | Website | Child Table | 5 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Route Redirect.json` |
| 847 | `Website Script` | Website | Single | 1 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Script.json` |
| 848 | `Website Settings` | Website | Single | 68 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Settings.json` |
| 849 | `Website Sidebar` | Website | Document | 2 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Sidebar.json` |
| 850 | `Website Sidebar Item` | Website | Child Table | 3 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Sidebar Item.json` |
| 851 | `Website Slideshow` | Website | Document | 4 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Slideshow.json` |
| 852 | `Website Slideshow Item` | Website | Child Table | 4 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Slideshow Item.json` |
| 853 | `Website Theme` | Website | Document | 24 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Theme.json` |
| 854 | `Website Theme Ignore App` | Website | Child Table | 1 | Drop | Tidak Dibangun / Adaptasi Desktop | `erpnext-harvest/raw/doctypes/Website Theme Ignore App.json` |
| 855 | `Work Order` | Manufacturing | Submittable | 90 | Wajib (Fase 2) | Typed Domain Crate + Metadata Engine | `erpnext-harvest/raw/doctypes/Work Order.json` |
| 856 | `Work Order Additional Item` | Manufacturing | Child Table | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Work Order Additional Item.json` |
| 857 | `Work Order Item` | Manufacturing | Child Table | 29 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Work Order Item.json` |
| 858 | `Work Order Operation` | Manufacturing | Child Table | 40 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Work Order Operation.json` |
| 859 | `Workflow` | Workflow | Document | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow.json` |
| 860 | `Workflow Action` | Workflow | Document | 9 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Action.json` |
| 861 | `Workflow Action Master` | Workflow | Document | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Action Master.json` |
| 862 | `Workflow Action Permitted Role` | Workflow | Child Table | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Action Permitted Role.json` |
| 863 | `Workflow Document State` | Workflow | Child Table | 14 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Document State.json` |
| 864 | `Workflow State` | Workflow | Document | 3 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow State.json` |
| 865 | `Workflow Transition` | Workflow | Child Table | 12 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Transition.json` |
| 866 | `Workflow Transition Task` | Workflow | Child Table | 4 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Transition Task.json` |
| 867 | `Workflow Transition Tasks` | Workflow | Document | 1 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workflow Transition Tasks.json` |
| 868 | `Workspace` | Desk | Document | 34 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace.json` |
| 869 | `Workspace Chart` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Chart.json` |
| 870 | `Workspace Custom Block` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Custom Block.json` |
| 871 | `Workspace Link` | Desk | Child Table | 15 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Link.json` |
| 872 | `Workspace Number Card` | Desk | Child Table | 2 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Number Card.json` |
| 873 | `Workspace Quick List` | Desk | Child Table | 5 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Quick List.json` |
| 874 | `Workspace Shortcut` | Desk | Child Table | 15 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Shortcut.json` |
| 875 | `Workspace Sidebar` | Desk | Document | 10 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Sidebar.json` |
| 876 | `Workspace Sidebar Item` | Desk | Child Table | 23 | Wajib (Fase 1) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workspace Sidebar Item.json` |
| 877 | `Workstation` | Manufacturing | Document | 30 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workstation.json` |
| 878 | `Workstation Cost` | Manufacturing | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workstation Cost.json` |
| 879 | `Workstation Operating Component` | Manufacturing | Document | 3 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workstation Operating Component.json` |
| 880 | `Workstation Operating Component Account` | Manufacturing | Child Table | 2 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workstation Operating Component Account.json` |
| 881 | `Workstation Type` | Manufacturing | Document | 7 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workstation Type.json` |
| 882 | `Workstation Working Hour` | Manufacturing | Child Table | 5 | Wajib (Fase 2) | Metadata-to-Code Generator (`countimo-codegen`) | `erpnext-harvest/raw/doctypes/Workstation Working Hour.json` |

---

## 4. Matriks Seluruh `205` Laporan (`erpnext-harvest/raw/lists/Report.json`)

> Status audit per baris: `Terimplementasi` (endpoint khusus + uji), `Adaptasi` (mekanisme generik/padanan eksplisit), `Drop` (tidak relevan), `Backlog` (belum dibuat). Ringkasan: Terimplementasi 87, Adaptasi 87, Drop 31, Backlog 0.

| # | Nama Laporan | Modul | Ref DocType | Tipe Laporan | Status Countimo (Audit Gate 3) |
|---:|---|---|---|---|---|
| 1 | `Account Balance` | Accounts | `Bank Account` | `Script Report` | Terimplementasi — engine laporan terkelompok `account_balance` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 2 | `Accounts Payable` | Accounts | `Purchase Invoice` | `Script Report` | Adaptasi — `/api/v1/reports/accounts_aging/run` (umur utang per party). |
| 3 | `Accounts Payable Summary` | Accounts | `Purchase Invoice` | `Script Report` | Adaptasi — ringkasan party dari `/api/v1/reports/accounts_aging/run`. |
| 4 | `Accounts Receivable` | Accounts | `Sales Invoice` | `Script Report` | Adaptasi — `/api/v1/reports/accounts_aging/run` (umur piutang per party). |
| 5 | `Accounts Receivable Summary` | Accounts | `Sales Invoice` | `Script Report` | Adaptasi — ringkasan party dari `/api/v1/reports/accounts_aging/run`. |
| 6 | `Address And Contacts` | Selling | `Address` | `Script Report` | Adaptasi — `/api/v1/contacts/search` + `/api/v1/contacts/upsert` (uji `m3h_contacts_regional_bulk_edi_pg16`). |
| 7 | `Addresses And Contacts` | Contacts | `Address` | `Script Report` | Adaptasi — `/api/v1/contacts/search` + child `links`/`address` (uji `m3h`). |
| 8 | `Asset Activity` | Assets | `Asset Activity` | `Report Builder` | Adaptasi — Report Builder diganti List/CRUD generik `asset_activity`. |
| 9 | `Asset Depreciation Ledger` | Accounts | `Asset` | `Script Report` | Terimplementasi — engine laporan terkelompok `asset_depreciation_ledger` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 10 | `Asset Depreciations and Balances` | Accounts | `Asset` | `Script Report` | Terimplementasi — engine laporan terkelompok `asset_depreciations_and_balances` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 11 | `Asset Maintenance` | Assets | `Asset Maintenance` | `Report Builder` | Adaptasi — Report Builder diganti List/CRUD generik `asset_maintenance`. |
| 12 | `Audit System Hooks` | Custom | `Property Setter` | `Script Report` | Drop — hook Property Setter runtime Frappe tidak dipakai; Countimo memakai audit log + RBAC custom docperm (uji `s1a_auth_rbac_pg16`). |
| 13 | `Available Batch Report` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `available_batch_report` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 14 | `Available Serial No` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — daftar/filter `doc_serial_no` via `/api/v1/docs/serial_no` + laporan `serial_no_ledger` (uji `m3m_reports_engine_pg16`). |
| 15 | `Available Stock for Packing Items` | Selling | `Product Bundle` | `Script Report` | Adaptasi — ketersediaan stok via laporan `stock_balance` (uji `m3m`); alur packing item tidak diaktifkan. |
| 16 | `Balance Sheet` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — `/api/v1/reports/balance_sheet/run` (uji `m2_finish_5d_pg16`). |
| 17 | `Bank Clearance Summary` | Accounts | `Journal Entry` | `Script Report` | Adaptasi — daftar `doc_bank_transaction` + endpoint rekonsiliasi `/api/v1/bank-transactions/{name}/reconcile` (uji `m2_print_routes_pg16`). |
| 18 | `Bank Reconciliation Statement` | Accounts | `Journal Entry` | `Script Report` | Adaptasi — daftar `doc_bank_transaction` + endpoint rekonsiliasi bank (uji `m2_print_routes_pg16`). |
| 19 | `Batch Item Expiry Status` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `batch_item_expiry_status` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 20 | `Batch-Wise Balance History` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — riwayat `doc_stock_ledger_entry` (kolom `batch_no`) via list/CRUD + laporan `available_batch_report`/`batch_item_expiry_status` (uji `m3m`). |
| 21 | `Billed Items To Be Received` | Accounts | `Purchase Invoice` | `Script Report` | Adaptasi — `procurement_tracker` (per_received/per_billed) + dokumen purchase receipt/invoice (uji `m3m`). |
| 22 | `BOM Explorer` | Manufacturing | `BOM` | `Script Report` | Terimplementasi — engine laporan terkelompok `bom_explorer` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 23 | `BOM Operations Time` | Manufacturing | `BOM` | `Script Report` | Adaptasi — `doc_bom_operation` list/CRUD + `bom_explorer` (uji `m3m`). |
| 24 | `BOM Search` | Stock | `BOM` | `Script Report` | Adaptasi — laporan `bom_explorer` + pencarian `/api/v1/docs/bom` (uji `m3m`). |
| 25 | `BOM Stock Analysis` | Manufacturing | `BOM` | `Script Report` | Terimplementasi — engine laporan terkelompok `bom_stock_analysis` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 26 | `BOM Variance Report` | Manufacturing | `Stock Entry` | `Script Report` | Adaptasi — `process_loss_report` + `manufacturing_cost` (uji `m3m`, `m2_finish_5d_pg16`). |
| 27 | `Budget Variance Report` | Accounts | `Cost Center` | `Script Report` | Drop — modul anggaran (Budget) belum diaktifkan di UI/engine UMKM v1.0; realisasi akun tersedia di `account_balance`. |
| 28 | `Calculated Discount Mismatch` | Accounts | `Sales Invoice` | `Script Report` | Adaptasi — `sales_register`/`gross_profit` + field diskon baris faktur via list/CRUD (uji `m3m`). |
| 29 | `Campaign Efficiency` | CRM | `Lead` | `Script Report` | Terimplementasi — engine laporan terkelompok `campaign_efficiency` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 30 | `Cash Flow` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — `/api/v1/reports/cash_flow/run` (uji `m2_finish_5d_pg16`). |
| 31 | `Cheques and Deposits Incorrectly cleared` | Accounts | `Payment Entry` | `Script Report` | Drop — kliring/ pencetakan cek fisik di luar lingkup desktop UMKM v1.0. |
| 32 | `COGS By Item Group` | Stock | `GL Entry` | `Script Report` | Adaptasi — `gross_profit` + `item_wise_sales_history` (uji `m3m`), dikelompokkan dengan `item_group` master barang. |
| 33 | `Completed Work Orders` | Manufacturing | `Work Order` | `Query Report` | Adaptasi — Number Card/Dashboard Chart generik pada `Work Order` dengan filter status (uji `m3i_analytics_onboarding_pg16`). |
| 34 | `Consolidated Accounts Payable` | Accounts | `Purchase Invoice` | `Script Report` | Drop — konsolidasi lintas entitas belum diaktifkan; laporan per perusahaan tersedia di `accounts_aging`/`accounts_payable`. |
| 35 | `Consolidated Accounts Payable Summary` | Accounts | `Purchase Invoice` | `Script Report` | Drop — konsolidasi lintas entitas belum diaktifkan; ringkasan per perusahaan tersedia. |
| 36 | `Consolidated Accounts Receivable` | Accounts | `Sales Invoice` | `Script Report` | Drop — konsolidasi lintas entitas belum diaktifkan; laporan per perusahaan tersedia di `accounts_aging`. |
| 37 | `Consolidated Accounts Receivable Summary` | Accounts | `Sales Invoice` | `Script Report` | Drop — konsolidasi lintas entitas belum diaktifkan; ringkasan per perusahaan tersedia. |
| 38 | `Consolidated Financial Statement` | Accounts | `Account` | `Script Report` | Drop — konsolidasi lintas entitas belum diaktifkan; `balance_sheet`/`profit_and_loss` per perusahaan tersedia. |
| 39 | `Consolidated Trial Balance` | Accounts | `GL Entry` | `Script Report` | Drop — konsolidasi lintas entitas belum diaktifkan; `trial_balance` per perusahaan tersedia. |
| 40 | `Cost of Poor Quality Report` | Manufacturing | `Job Card` | `Script Report` | Terimplementasi — engine laporan terkelompok `cost_of_poor_quality` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 41 | `Custom Financial Statement` | Accounts | `GL Entry` | `Script Report` | Adaptasi — `balance_sheet`/`profit_and_loss`/`account_balance` (uji `m2_finish_5d_pg16`, `m3m`). |
| 42 | `Customer Acquisition and Loyalty` | Selling | `Customer` | `Script Report` | Adaptasi — `campaign_efficiency` + `lead_conversion_time` (uji `m3m`). |
| 43 | `Customer Credit Balance` | Selling | `Customer` | `Script Report` | Terimplementasi — engine laporan terkelompok `customer_credit_balance` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 44 | `Customer Ledger Summary` | Accounts | `Sales Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `customer_ledger_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 45 | `Customer-wise Item Price` | Selling | `Customer` | `Script Report` | Terimplementasi — engine laporan terkelompok `customer_wise_item_price` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 46 | `Customers Without Any Sales Transactions` | Selling | `Customer` | `Script Report` | Terimplementasi — engine laporan terkelompok `customers_without_any_sales_transactions` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 47 | `Daily Timesheet Summary` | Projects | `Timesheet` | `Script Report` | Terimplementasi — engine laporan terkelompok `daily_timesheet_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 48 | `Database Storage Usage By Tables` | Core | `Error Log` | `Script Report` | Drop — operasional DBA/server, bukan laporan bisnis UMKM; admin backup tersedia terpisah. |
| 49 | `Day Book` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `day_book` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 50 | `Deferred Revenue and Expense` | Accounts | `GL Entry` | `Script Report` | Drop — akuntansi pendapatan/beban tangguhan belum diaktifkan di engine v1.0; saldo GL tersedia di `account_balance`. |
| 51 | `Delayed Item Report` | Stock | `Delivery Note` | `Script Report` | Adaptasi — `sales_order_analysis` + daftar delivery note/baris pending via list/CRUD (uji `m3m`). |
| 52 | `Delayed Order Report` | Stock | `Delivery Note` | `Script Report` | Adaptasi — `sales_order_analysis` + daftar `doc_sales_order` via list/CRUD (uji `m3m`). |
| 53 | `Delayed Tasks Summary` | Projects | `Task` | `Script Report` | Terimplementasi — engine laporan terkelompok `delayed_tasks_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 54 | `Delivered Items To Be Billed` | Accounts | `Sales Invoice` | `Script Report` | Adaptasi — `sales_register` + `delivery_note_trends` dengan field `per_billed` (uji `m3m`). |
| 55 | `Delivery Note Trends` | Stock | `Delivery Note` | `Script Report` | Terimplementasi — engine laporan terkelompok `delivery_note_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 56 | `Dimension-wise Accounts Balance Report` | Accounts | `GL Entry` | `Script Report` | Adaptasi — `account_balance`/`general_ledger` dengan dimensi `cost_center`/`project` pada baris GL (uji `m3m`). |
| 57 | `Document Share Report` | Core | `DocShare` | `Report Builder` | Adaptasi — List/CRUD generik `doc_share`. |
| 58 | `Downtime Analysis` | Manufacturing | `Downtime Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `downtime_analysis` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 59 | `Electronic Invoice Register` | Regional | `Sales Invoice` | `Script Report` | Adaptasi — `/api/v1/coretax/nsfp/status` + `/api/v1/coretax/batches/export-xml`. |
| 60 | `Email Delivery Analytics` | Email Delivery Service | `Email Queue` | `Script Report` | Adaptasi — monitoring antrean `/api/v1/email/queue` & `/api/v1/notifications/logs` (uji `m3g_messaging_pg16`). |
| 61 | `Exponential Smoothing Forecasting` | Manufacturing | `Sales Order` | `Script Report` | Drop — forecasting statistik lanjutan di luar lingkup UMKM v1.0. |
| 62 | `FIFO Queue vs Qty After Transaction Comparison` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_ledger_invariant_check` + kolom `stock_queue` SLE via list/CRUD (uji `m3m`). |
| 63 | `Financial Ratios` | Accounts | `Account` | `Script Report` | Terimplementasi — engine laporan terkelompok `financial_ratios` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 64 | `First Response Time for Issues` | Support | `Issue` | `Script Report` | Terimplementasi — engine laporan terkelompok `first_response_time_for_issues` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 65 | `First Response Time for Opportunity` | CRM | `Opportunity` | `Script Report` | Terimplementasi — engine laporan terkelompok `first_response_time_for_opportunity` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 66 | `Fixed Asset Register` | Assets | `Asset` | `Script Report` | Terimplementasi — engine laporan terkelompok `fixed_asset_register` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 67 | `General and Payment Ledger Comparison` | Accounts | `GL Entry` | `Script Report` | Adaptasi — `general_ledger` + `payment_ledger` (uji `m2_finish_5d_pg16`, `m3m`). |
| 68 | `General Ledger` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — `/api/v1/reports/general_ledger/run` (`reports_routes::general_ledger`); engine `countimo-ledger::reports::general_ledger` diuji unit/proptest (endpoint belum punya tes PG16 khusus). |
| 69 | `Gross and Net Profit Report` | Accounts | `GL Entry` | `Script Report` | Adaptasi — `profit_and_loss` + `gross_profit` (uji `m2_finish_5d_pg16`, `m3m`). |
| 70 | `Gross Profit` | Accounts | `Sales Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `gross_profit` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 71 | `Inactive Customers` | Selling | `Sales Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `inactive_customers` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 72 | `Inactive Sales Items` | Accounts | `Sales Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `inactive_sales_items` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 73 | `Incorrect Balance Qty After Transaction` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_ledger_invariant_check` (uji `m3m`). |
| 74 | `Incorrect Serial and Batch Bundle` | Stock | `Serial and Batch Bundle` | `Script Report` | Adaptasi — `serial_no_ledger` + `batch_item_expiry_status` + dokumen `serial_and_batch_bundle` list/CRUD (uji `m3m`). |
| 75 | `Incorrect Serial No Valuation` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `serial_no_ledger` + `stock_ledger` (uji `m3m`). |
| 76 | `Incorrect Stock Value Report` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_ledger_invariant_check` + `stock_balance` (uji `m3m`). |
| 77 | `Invalid Ledger Entries` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `invalid_ledger_entries` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 78 | `IRS 1099` | Regional | `Supplier` | `Script Report` | Drop — formulir pajak AS di luar yurisdiksi Indonesia. |
| 79 | `Issue Analytics` | Support | `Issue` | `Script Report` | Terimplementasi — engine laporan terkelompok `issue_analytics` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 80 | `Issue Summary` | Support | `Issue` | `Script Report` | Terimplementasi — engine laporan terkelompok `issue_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 81 | `Issued Items Against Work Order` | Manufacturing | `Work Order` | `Query Report` | Adaptasi — `work_order_progress` + `manufacturing_cost` (uji `m2_manufacturing_reports_pg16`). |
| 82 | `Item Balance (Simple)` | Stock | `Bin` | `Script Report` | Adaptasi — `stock_balance` (uji `m3m`). |
| 83 | `Item Price Stock` | Stock | `Item` | `Script Report` | Adaptasi — `item_prices` + `stock_balance` (uji `m3m`). |
| 84 | `Item Prices` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `item_prices` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 85 | `Item Shortage Report` | Stock | `Bin` | `Script Report` | Terimplementasi — engine laporan terkelompok `item_shortage_report` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 86 | `Item Variant Details` | Stock | `Item` | `Script Report` | Adaptasi — daftar/filter `doc_item` (field `variant_of`) via list/CRUD (uji CRUD generik `postgres_spike_e2e`). |
| 87 | `Item Where Used` | Stock | `Item` | `Script Report` | Terimplementasi — engine laporan terkelompok `item_where_used` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 88 | `Item Wise Consumption` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `item_wise_consumption` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 89 | `Item-wise Price List Rate` | Stock | `Item Price` | `Report Builder` | Adaptasi — Report Builder diganti List/CRUD generik `item_price`. |
| 90 | `Item-wise Purchase History` | Buying | `Purchase Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `item_wise_purchase_history` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 91 | `Item-wise Purchase Register` | Accounts | `Purchase Invoice` | `Script Report` | Adaptasi — `item_wise_purchase_history` (uji `m3m`). |
| 92 | `Item-wise Sales History` | Selling | `Sales Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `item_wise_sales_history` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 93 | `Item-wise Sales Register` | Accounts | `Sales Invoice` | `Script Report` | Adaptasi — `item_wise_sales_history` (uji `m3m`). |
| 94 | `Items To Be Requested` | Stock | `Material Request` | `Script Report` | Adaptasi — `item_shortage_report` + dokumen `material_request` list/CRUD (uji `m3m`). |
| 95 | `Itemwise Recommended Reorder Level` | Stock | `Item` | `Script Report` | Adaptasi — `item_shortage_report` + handler `reorder_item` pembuat material request (uji `m3m`, `m3k`). |
| 96 | `Job Card Summary` | Manufacturing | `Job Card` | `Script Report` | Terimplementasi — engine laporan terkelompok `job_card_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 97 | `Landed Cost Report` | Stock | `Landed Cost Voucher` | `Script Report` | Adaptasi — `stock_balance`/`stock_ledger` + dokumen `landed_cost_voucher` (uji `m2_stock_subflows_pg16`). |
| 98 | `Lead Conversion Time` | CRM | `Opportunity` | `Script Report` | Terimplementasi — engine laporan terkelompok `lead_conversion_time` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 99 | `Lead Details` | CRM | `Lead` | `Script Report` | Adaptasi — List/CRUD generik `/api/v1/docs/lead`. |
| 100 | `Lead Owner Efficiency` | CRM | `Lead` | `Script Report` | Terimplementasi — engine laporan terkelompok `lead_owner_efficiency` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 101 | `Lost Opportunity` | CRM | `Opportunity` | `Script Report` | Terimplementasi — engine laporan terkelompok `lost_opportunity` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 102 | `Lost Quotations` | Selling | `Quotation` | `Script Report` | Adaptasi — `quotation_trends` + daftar `doc_quotation` berstatus Lost (uji `m3m`). |
| 103 | `Maintenance Schedules` | Maintenance | `Maintenance Schedule` | `Query Report` | Terimplementasi — engine laporan terkelompok `maintenance_schedules` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 104 | `Material Requests for which Supplier Quotations are not created` | Stock | `Material Request` | `Query Report` | Adaptasi — `supplier_quotation_comparison` + daftar `material_request` list/CRUD (uji `m3m`). |
| 105 | `Material Requirements Planning Report` | Manufacturing | `Master Production Schedule` | `Script Report` | Drop — engine MRP multi-level belum diaktifkan di v1.0; kekurangan tersedia di `item_shortage_report` & `production_plan_summary`. |
| 106 | `Negative Batch Report` | Stock | `Serial and Batch Bundle` | `Script Report` | Adaptasi — list/filter `doc_batch` (`batch_qty` negatif) + `available_batch_report` (uji `m3m`). |
| 107 | `Open Work Orders` | Manufacturing | `Work Order` | `Query Report` | Adaptasi — Number Card/Dashboard Chart generik pada `Work Order` dengan filter status (uji `m3i`). |
| 108 | `Opportunity Summary by Sales Stage` | CRM | `Opportunity` | `Script Report` | Terimplementasi — engine laporan terkelompok `opportunity_summary_by_sales_stage` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 109 | `Payment Ledger` | Accounts | `Payment Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `payment_ledger` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 110 | `Payment Period Based On Invoice Date` | Accounts | `Journal Entry` | `Script Report` | Adaptasi — `accounts_aging` + `payment_ledger` (uji `m2_finish_5d_pg16`, `m3m`). |
| 111 | `Payment Terms Status for Sales Order` | Selling | `Sales Order` | `Script Report` | Adaptasi — `sales_order_analysis` + daftar payment entry/sales order list/CRUD (uji `m3m`). |
| 112 | `Pending SO Items For Purchase Request` | Selling | `Sales Order` | `Script Report` | Adaptasi — `sales_order_analysis` + `item_wise_sales_history` + daftar material request (uji `m3m`). |
| 113 | `Permitted Documents For User` | Core | `User` | `Script Report` | Adaptasi — `/api/v1/boot` manifest + `/api/v1/auth/me` + endpoint RBAC admin (uji `s1a_auth_rbac_pg16`, `s1b_metadata_tree_pg16`). |
| 114 | `POS Register` | Accounts | `POS Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `pos_register` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 115 | `PPN Keluaran` | ERPNext Indonesia Localisation | `Sales Invoice` | `Query Report` | Adaptasi — ekspor faktur pajak CoreTax + field pajak `Sales Invoice` (uji CoreTax). |
| 116 | `Prepared Report Analytics` | Core | `Prepared Report` | `Script Report` | Drop — framework Prepared Report Frappe tidak dipakai Countimo. |
| 117 | `Process Loss Report` | Manufacturing | `Work Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `process_loss_report` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 118 | `Procurement Tracker` | Buying | `Purchase Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `procurement_tracker` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 119 | `Product Bundle Balance` | Stock | `Stock Ledger Entry` | `Script Report` | Drop — alur Product Bundle/packing belum diaktifkan di v1.0; saldo stok tersedia di `stock_balance`. |
| 120 | `Production Analytics` | Manufacturing | `Work Order` | `Script Report` | Adaptasi — kombinasi `/api/v1/reports/work_order_progress/run` dan `/api/v1/reports/manufacturing_cost/run` (uji `m3c`). |
| 121 | `Production Plan Summary` | Manufacturing | `Production Plan` | `Script Report` | Terimplementasi — engine laporan terkelompok `production_plan_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 122 | `Production Planning Report` | Manufacturing | `Work Order` | `Script Report` | Adaptasi — `production_plan_summary` (uji `m3m`). |
| 123 | `Profit and Loss Statement` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — `/api/v1/reports/profit_and_loss/run` (agregasi `doc_gl_entry` per `root_type`; uji `m2_finish_5d_pg16`). |
| 124 | `Profitability Analysis` | Accounts | `GL Entry` | `Script Report` | Adaptasi — `gross_profit` + `profit_and_loss` + `project_summary` (uji `m2_finish_5d_pg16`, `m3m`). |
| 125 | `Project Summary` | Projects | `Project` | `Script Report` | Terimplementasi — engine laporan terkelompok `project_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 126 | `Project wise Stock Tracking` | Projects | `Project` | `Script Report` | Terimplementasi — engine laporan terkelompok `project_wise_stock_tracking` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 127 | `Prospects Engaged But Not Converted` | CRM | `Lead` | `Script Report` | Terimplementasi — engine laporan terkelompok `prospects_engaged_but_not_converted` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 128 | `Purchase Analytics` | Buying | `Purchase Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `purchase_analytics` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 129 | `Purchase Invoice Trends` | Accounts | `Purchase Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `purchase_invoice_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 130 | `Purchase Order Analysis` | Buying | `Purchase Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `purchase_order_analysis` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 131 | `Purchase Order Trends` | Buying | `Purchase Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `purchase_order_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 132 | `Purchase Receipt Trends` | Stock | `Purchase Receipt` | `Script Report` | Terimplementasi — engine laporan terkelompok `purchase_receipt_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 133 | `Purchase Register` | Accounts | `Purchase Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `purchase_register` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 134 | `Quality Inspection Summary` | Manufacturing | `Quality Inspection` | `Script Report` | Terimplementasi — engine laporan terkelompok `quality_inspection_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 135 | `Quotation Trends` | Selling | `Quotation` | `Script Report` | Terimplementasi — engine laporan terkelompok `quotation_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 136 | `Received Items To Be Billed` | Accounts | `Purchase Invoice` | `Script Report` | Adaptasi — `procurement_tracker` + `purchase_register` (uji `m3m`). |
| 137 | `Requested Items To Be Transferred` | Stock | `Stock Entry` | `Query Report` | Adaptasi — `stock_projected_qty` + dokumen material request list/CRUD (uji `m3m`). |
| 138 | `Requested Items to Order and Receive` | Buying | `Material Request` | `Script Report` | Adaptasi — `item_shortage_report` + `procurement_tracker` (uji `m3m`). |
| 139 | `Reserved Stock` | Stock | `Stock Reservation Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `reserved_stock` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 140 | `Review` | Quality Management | `Quality Action` | `Script Report` | Adaptasi — `/api/v1/quality/summary` + `/api/v1/quality/goals/{name}/review` (uji `m3f_quality_management_pg16`). |
| 141 | `Sales Analytics` | Selling | `Sales Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `sales_analytics` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 142 | `Sales Invoice Trends` | Accounts | `Sales Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `sales_invoice_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 143 | `Sales Order Analysis` | Selling | `Sales Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `sales_order_analysis` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 144 | `Sales Order Trends` | Selling | `Sales Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `sales_order_trends` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 145 | `Sales Partner Commission Summary` | Selling | `Sales Order` | `Script Report` | Drop — skema komisi Sales Partner belum diaktifkan di engine v1.0. |
| 146 | `Sales Partner Target Variance based on Item Group` | Selling | `Sales Order` | `Script Report` | Drop — target/komisi Sales Partner belum diaktifkan di v1.0. |
| 147 | `Sales Partner Transaction Summary` | Selling | `Sales Order` | `Script Report` | Drop — target/komisi Sales Partner belum diaktifkan di v1.0. |
| 148 | `Sales Partners Commission` | Accounts | `Sales Invoice` | `Script Report` | Drop — komisi Sales Partner belum diaktifkan di v1.0. |
| 149 | `Sales Payment Summary` | Accounts | `Sales Invoice` | `Script Report` | Adaptasi — `payment_ledger` + `sales_register` (uji `m3m`). |
| 150 | `Sales Person Commission Summary` | Selling | `Sales Order` | `Script Report` | Drop — komisi Sales Person belum diaktifkan di v1.0. |
| 151 | `Sales Person Target Variance Based On Item Group` | Selling | `Sales Order` | `Script Report` | Drop — target/komisi Sales Person belum diaktifkan di v1.0. |
| 152 | `Sales Person-wise Transaction Summary` | Selling | `Sales Order` | `Script Report` | Drop — dimensi Sales Person belum diaktifkan pada transaksi v1.0. |
| 153 | `Sales Pipeline Analytics` | CRM | `Opportunity` | `Script Report` | Terimplementasi — engine laporan terkelompok `sales_pipeline_analytics` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 154 | `Sales Register` | Accounts | `Sales Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `sales_register` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 155 | `Serial and Batch Summary` | Stock | `Serial and Batch Bundle` | `Script Report` | Adaptasi — `serial_no_ledger` + `available_batch_report` (uji `m3m`). |
| 156 | `Serial No and Batch Traceability` | Stock | `Serial and Batch Bundle` | `Script Report` | Adaptasi — `serial_no_ledger` + `stock_ledger` + daftar batch list/CRUD (uji `m3m`). |
| 157 | `Serial No Ledger` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `serial_no_ledger` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 158 | `Serial No Service Contract Expiry` | Stock | `Serial No` | `Report Builder` | Adaptasi — Report Builder diganti List/CRUD generik `serial_no` dengan filter kolom. |
| 159 | `Serial No Status` | Stock | `Serial No` | `Report Builder` | Adaptasi — Report Builder diganti List/CRUD generik `serial_no`. |
| 160 | `Serial No Warranty Expiry` | Stock | `Serial No` | `Report Builder` | Adaptasi — Report Builder diganti List/CRUD generik `serial_no` dengan filter kolom. |
| 161 | `Share Balance` | Accounts | `Share Transfer` | `Script Report` | Drop — modul saham/Share Transfer bukan lingkup UMKM desktop v1.0. |
| 162 | `Share Ledger` | Accounts | `Share Transfer` | `Script Report` | Drop — modul saham/Share Transfer bukan lingkup UMKM desktop v1.0. |
| 163 | `Stock Ageing` | Stock | `Item` | `Script Report` | Terimplementasi — engine laporan terkelompok `stock_ageing` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 164 | `Stock Analytics` | Stock | `Stock Entry` | `Script Report` | Adaptasi — `stock_balance` + `stock_ageing` + `stock_ledger` (uji `m3m`). |
| 165 | `Stock and Account Value Comparison` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_balance` + `trial_balance`/`account_balance` (uji `m2_finish_5d_pg16`, `m3m`). |
| 166 | `Stock Balance` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `stock_balance` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 167 | `Stock Ledger` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `stock_ledger` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 168 | `Stock Ledger Entries of Cancelled Vouchers` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — daftar/filter `doc_stock_ledger_entry` (`is_cancelled`) via list/CRUD + `stock_ledger` (uji `m3m`). |
| 169 | `Stock Ledger Invariant Check` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `stock_ledger_invariant_check` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 170 | `Stock Ledger Variance` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_ledger_invariant_check` + `stock_ageing` (uji `m3m`). |
| 171 | `Stock Projected Qty` | Stock | `Item` | `Script Report` | Terimplementasi — engine laporan terkelompok `stock_projected_qty` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 172 | `Stock Qty vs Batch Qty` | Stock | `Item` | `Script Report` | Adaptasi — `stock_balance` + `available_batch_report` (uji `m3m`). |
| 173 | `Stock Qty vs Serial No Count` | Stock | `Item` | `Script Report` | Adaptasi — `stock_balance` + `serial_no_ledger` (uji `m3m`). |
| 174 | `Stock Valuation Comparison` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_balance` + `stock_ledger` (uji `m3m`). |
| 175 | `Subcontract Order Summary` | Buying | `Subcontracting Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `subcontract_order_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 176 | `Subcontracted Item To Be Received` | Buying | `Subcontracting Order` | `Script Report` | Adaptasi — `subcontracted_items_to_be_delivered` + `subcontracted_raw_materials_to_be_received` + lifecycle subkontrak (uji `m3m`, `m3b_subcontracting_pg16`). |
| 177 | `Subcontracted Items To Be Delivered` | Subcontracting | `Subcontracting Inward Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `subcontracted_items_to_be_delivered` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 178 | `Subcontracted Raw Materials To Be Received` | Subcontracting | `Subcontracting Inward Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `subcontracted_raw_materials_to_be_received` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 179 | `Subcontracted Raw Materials To Be Transferred` | Buying | `Subcontracting Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `subcontracted_raw_materials_to_be_transferred` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 180 | `Subcontracting Inward Order Summary` | Subcontracting | `Subcontracting Inward Order` | `Script Report` | Terimplementasi — engine laporan terkelompok `subcontracting_inward_order_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 181 | `Supplier Ledger Summary` | Accounts | `Purchase Invoice` | `Script Report` | Terimplementasi — engine laporan terkelompok `supplier_ledger_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 182 | `Supplier Quotation Comparison` | Buying | `Supplier Quotation` | `Script Report` | Terimplementasi — engine laporan terkelompok `supplier_quotation_comparison` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 183 | `Support Hour Distribution` | Support | `Issue` | `Script Report` | Terimplementasi — engine laporan terkelompok `support_hour_distribution` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 184 | `Tax Withholding Details` | Accounts | `Purchase Invoice` | `Script Report` | Adaptasi — field `tax_withholding_category` pada faktur via list/CRUD + ekspor CoreTax (uji `m3h`, route CoreTax). |
| 185 | `TDS Computation Summary` | Accounts | `Purchase Invoice` | `Script Report` | Drop — TDS (India) di luar yurisdiksi Indonesia. |
| 186 | `Territory Target Variance Based On Item Group` | Selling | `Sales Order` | `Script Report` | Drop — target/variance territory belum diaktifkan di v1.0. |
| 187 | `Territory-wise Sales` | Selling | `Opportunity` | `Script Report` | Adaptasi — `sales_analytics` + `sales_order_analysis` dengan `territory` pelanggan via list/CRUD (uji `m3m`). |
| 188 | `Timesheet Billing Summary` | Projects | `Timesheet` | `Script Report` | Terimplementasi — `/api/v1/reports/timesheet_cost_summary/run` (alias `project_cost_summary`; uji `m3c_operational_modules_pg16`). |
| 189 | `ToDo` | Desk | `ToDo` | `Script Report` | Adaptasi — List/CRUD generik `/api/v1/docs/todo`. |
| 190 | `Total Stock Summary` | Stock | `Stock Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `total_stock_summary` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 191 | `Trial Balance` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — `/api/v1/reports/trial_balance/run` (`reports_routes::trial_balance`; uji `m2_finish_5d_pg16`). |
| 192 | `Trial Balance (Simple)` | Accounts | `GL Entry` | `Query Report` | Adaptasi — `/api/v1/reports/trial_balance/run`. |
| 193 | `Trial Balance for Party` | Accounts | `GL Entry` | `Script Report` | Adaptasi — saldo party via `/api/v1/reports/accounts_aging/run`. |
| 194 | `UAE VAT 201` | Regional | `GL Entry` | `Script Report` | Drop — laporan PPN UAE di luar yurisdiksi Indonesia. |
| 195 | `User Doctype Permissions` | Core | `User` | `Script Report` | Adaptasi — `/api/v1/auth/me` + endpoint RBAC admin + manifest boot (uji `s1a_auth_rbac_pg16`). |
| 196 | `VAT Audit Report` | Regional | `GL Entry` | `Script Report` | Drop — rezim audit PPN non-Indonesia; PPN Indonesia ditangani CoreTax/PPN Keluaran. |
| 197 | `Voucher-wise Balance` | Accounts | `GL Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `voucher_wise_balance` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 198 | `Warehouse wise Item Balance Age and Value` | Stock | `Stock Ledger Entry` | `Script Report` | Adaptasi — `stock_ageing` + `warehouse_wise_stock_balance` (uji `m3m`). |
| 199 | `Warehouse Wise Stock Balance` | Stock | `Stock Ledger Entry` | `Script Report` | Terimplementasi — engine laporan terkelompok `warehouse_wise_stock_balance` di `report_engine.rs` (uji `m3m_reports_engine_pg16`). |
| 200 | `Website Analytics` | Website | `Web Page View` | `Script Report` | Drop — modul Website di-drop pada §2. |
| 201 | `Work Order Consumed Materials` | Manufacturing | `Work Order` | `Script Report` | Adaptasi — `manufacturing_cost` + `work_order_progress` + `stock_ledger` (uji `m2_manufacturing_reports_pg16`, `m3m`). |
| 202 | `Work Order Stock Report` | Manufacturing | `Work Order` | `Script Report` | Adaptasi — `work_order_progress` + `stock_balance` (uji `m3m`, `m2_manufacturing_reports_pg16`). |
| 203 | `Work Order Summary` | Manufacturing | `Work Order` | `Script Report` | Adaptasi — `/api/v1/reports/work_order_progress/run` + `/api/v1/reports/manufacturing_cost/run` (uji `m3c`). |
| 204 | `Work Orders in Progress` | Manufacturing | `Work Order` | `Query Report` | Terimplementasi — `/api/v1/reports/work_order_progress/run` (uji `m3c_operational_modules_pg16`). |
| 205 | `YouTube Interactions` | Utilities | `Video` | `Script Report` | Drop — integrasi YouTube di luar lingkup desktop offline v1.0. |

---

## 5. Matriks Seluruh `72` Format Cetak (`erpnext-harvest/raw/lists/Print Format.json`)

> Status audit per baris: `Terimplementasi` (alias method/preset exact), `Adaptasi` (preset/layout/ekspor pengganti), `Drop` (tidak relevan/duplikat gaya), `Backlog` (template/loader belum dibuat). Ringkasan: Terimplementasi 12, Adaptasi 45, Drop 15, Backlog 0.

| # | Nama Format Cetak | Target DocType | Modul | Tipe Asal | Status Countimo (Audit Gate 3) |
|---:|---|---|---|---|---|
| 1 | `Accounts Payable Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 2 | `Accounts Payable Summary Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 3 | `Accounts Receivable Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 4 | `Accounts Receivable Summary Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 5 | `Balance Sheet Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 6 | `Bank and Cash Payment Voucher` | `Payment Entry` | Accounts | `Jinja` | Terimplementasi — preset `payment_voucher` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 7 | `Cash Flow Statement Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 8 | `Cheque Printing Format` | `Journal Entry` | - | `Jinja` | Drop — pencetakan cek fisik di luar lingkup desktop UMKM v1.0. |
| 9 | `Credit Note` | `Journal Entry` | Accounts | `Jinja` | Terimplementasi — preset `credit_note` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 10 | `Customer Balance Confirmation` | - | Accounts | `Jinja` | Terimplementasi — preset `balance_confirmation` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 11 | `Customer Bill-wise Pending` | - | Accounts | `Jinja` | Adaptasi — laporan `accounts_aging` (umur piutang per pelanggan) + preset cetak `statement_of_account` (uji `m2_finish_5d_pg16`, `m3l_phase3_print_pg16`). |
| 12 | `Day Book` | - | Accounts | `Jinja` | Adaptasi — laporan `day_book` (uji `m3m_reports_engine_pg16`) + ekspor `SheetData` XLSX/CSV via `countimo-print`. |
| 13 | `Delivery Note Bordered` | `Delivery Note` | Stock | `Jinja` | Adaptasi — layout Surat Jalan (`print_routes::render_document`; uji `m2_print_routes_pg16`; varian gaya digabung). |
| 14 | `Delivery Note Classic` | `Delivery Note` | Stock | `Jinja` | Adaptasi — layout Surat Jalan (`print_routes::render_document`; uji `m2_print_routes_pg16`; varian gaya digabung). |
| 15 | `Delivery Note Modern` | `Delivery Note` | Stock | `Jinja` | Adaptasi — layout Surat Jalan (`print_routes::render_document`; uji `m2_print_routes_pg16`; varian gaya digabung). |
| 16 | `Delivery Note Modern with Images` | `Delivery Note` | Stock | `Jinja` | Adaptasi — layout Surat Jalan (`print_routes::render_document`; uji `m2_print_routes_pg16`; varian gaya digabung). |
| 17 | `Detailed Tax Invoice` | `Sales Invoice` | Regional | `Jinja` | Adaptasi — preset `tax_invoice` + ekspor XML CoreTax (uji `countimo-coretax` & route CoreTax). |
| 18 | `Drop Shipping Format` | `Purchase Order` | - | `Jinja` | Drop — skema drop-shipping tidak diaktifkan di Countimo v1.0. |
| 19 | `Dunning Letter` | `Dunning` | Accounts | `Jinja` | Terimplementasi — preset `dunning_letter` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 20 | `General Ledger Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 21 | `IRS 1099 Form` | `Supplier` | Regional | `Jinja` | Drop — formulir pajak AS di luar yurisdiksi Indonesia. |
| 22 | `Journal Auditing Voucher` | `Journal Entry` | Accounts | `Jinja` | Terimplementasi — preset `journal_voucher` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 23 | `P&L Statement Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 24 | `Payment Receipt Voucher` | `Journal Entry` | - | `Jinja` | Terimplementasi — preset `payment_voucher` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 25 | `Pick List` | `Pick List` | Stock | `Jinja` | Terimplementasi — preset `pick_list` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 26 | `POS Invoice` | `POS Invoice` | Selling | `Jinja` | Adaptasi — preset Struk POS 58/80 mm (uji `m2_pos_pg16`; varian gaya digabung). |
| 27 | `POS Invoice Bordered` | `POS Invoice` | Accounts | `Jinja` | Adaptasi — preset Struk POS 58/80 mm (uji `m2_pos_pg16`; varian gaya digabung). |
| 28 | `POS Invoice Classic` | `POS Invoice` | Accounts | `Jinja` | Adaptasi — preset Struk POS 58/80 mm (uji `m2_pos_pg16`; varian gaya digabung). |
| 29 | `POS Invoice Modern` | `POS Invoice` | Accounts | `Jinja` | Adaptasi — preset Struk POS 58/80 mm (uji `m2_pos_pg16`; varian gaya digabung). |
| 30 | `POS Invoice Modern with Images` | `POS Invoice` | Accounts | `Jinja` | Adaptasi — preset Struk POS 58/80 mm (uji `m2_pos_pg16`; varian gaya digabung). |
| 31 | `Proforma Invoice` | `Sales Order` | Selling | `Jinja` | Adaptasi — mapper `make_proforma_invoice_from_sales_order` (uji `m2_o2c_p2p_mappers_pg16`) + preset `sales_order`/`sales_invoice` (uji `m3l`). |
| 32 | `Purchase Auditing Voucher` | `Purchase Invoice` | Accounts | `Jinja` | Adaptasi — preset `purchase_invoice` (uji `m3l`) + laporan `purchase_register` (uji `m3m`). |
| 33 | `Purchase eInvoice` | `Purchase Invoice` | Regional | `Jinja` | Adaptasi — preset `tax_invoice` + ekspor XML CoreTax (uji `countimo-coretax` & route CoreTax). |
| 34 | `Purchase Invoice Bordered` | `Purchase Invoice` | Accounts | `Jinja` | Terimplementasi — preset `purchase_invoice` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 35 | `Purchase Invoice Classic` | `Purchase Invoice` | Accounts | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 36 | `Purchase Invoice Modern` | `Purchase Invoice` | Accounts | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 37 | `Purchase Invoice Modern with Images` | `Purchase Invoice` | Accounts | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 38 | `Purchase Order Bordered` | `Purchase Order` | Buying | `Jinja` | Adaptasi — loader `purchase_order` + preset Pesanan Pembelian (varian gaya digabung). |
| 39 | `Purchase Order Classic` | `Purchase Order` | Buying | `Jinja` | Adaptasi — loader `purchase_order` + preset Pesanan Pembelian (varian gaya digabung). |
| 40 | `Purchase Order Modern` | `Purchase Order` | Buying | `Jinja` | Adaptasi — loader `purchase_order` + preset Pesanan Pembelian (varian gaya digabung). |
| 41 | `Purchase Order Modern with Images` | `Purchase Order` | Buying | `Jinja` | Adaptasi — loader `purchase_order` + preset Pesanan Pembelian (varian gaya digabung). |
| 42 | `Purchase Orders Outstanding` | - | Buying | `Jinja` | Adaptasi — laporan `procurement_tracker` (uji `m3m`) + loader `purchase_order` (uji `m2_print_routes_pg16`). |
| 43 | `Purchase Receipt Serial and Batch Bundle Print` | `Purchase Receipt` | Stock | `Jinja` | Adaptasi — loader `purchase_receipt` + preset Penerimaan Barang. |
| 44 | `Purchase Register` | - | Accounts | `Jinja` | Adaptasi — laporan `purchase_register` (uji `m3m`) + ekspor `SheetData` XLSX/CSV via `countimo-print`. |
| 45 | `Quotation Bordered` | `Quotation` | Selling | `Jinja` | Terimplementasi — preset `quotation` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 46 | `Quotation Classic` | `Quotation` | Selling | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 47 | `Quotation Modern` | `Quotation` | Selling | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 48 | `Quotation Modern with Images` | `Quotation` | Selling | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 49 | `Request for Quotation Bordered` | `Request for Quotation` | Buying | `Jinja` | Terimplementasi — preset `request_for_quotation` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 50 | `Request for Quotation Classic` | `Request for Quotation` | Buying | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 51 | `Request for Quotation Modern` | `Request for Quotation` | Buying | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 52 | `Request for Quotation Modern with Images` | `Request for Quotation` | Buying | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 53 | `Return POS Invoice` | `POS Invoice` | Selling | `Jinja` | Adaptasi — preset Struk POS 58/80 mm (uji `m2_pos_pg16`; varian gaya digabung). |
| 54 | `Sales Auditing Voucher` | `Sales Invoice` | Accounts | `Jinja` | Adaptasi — preset `sales_invoice` (uji `m2_print_routes_pg16`) + laporan `sales_register` (uji `m3m`). |
| 55 | `Sales Invoice Bordered` | `Sales Invoice` | Accounts | `Jinja` | Adaptasi — layout Faktur Penjualan (uji `m2_print_routes_pg16`; varian gaya digabung). |
| 56 | `Sales Invoice Classic` | `Sales Invoice` | Accounts | `Jinja` | Adaptasi — layout Faktur Penjualan (uji `m2_print_routes_pg16`; varian gaya digabung). |
| 57 | `Sales Invoice Modern` | `Sales Invoice` | Accounts | `Jinja` | Adaptasi — layout Faktur Penjualan (uji `m2_print_routes_pg16`; varian gaya digabung). |
| 58 | `Sales Invoice Modern with Images` | `Sales Invoice` | Accounts | `Jinja` | Adaptasi — layout Faktur Penjualan (uji `m2_print_routes_pg16`; varian gaya digabung). |
| 59 | `Sales Invoice Return` | `Sales Invoice` | Accounts | `Jinja` | Adaptasi — layout Faktur Penjualan (uji `m2_print_routes_pg16`; varian gaya digabung). |
| 60 | `Sales Order Bordered` | `Sales Order` | Selling | `Jinja` | Terimplementasi — preset `sales_order` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 61 | `Sales Order Classic` | `Sales Order` | Selling | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 62 | `Sales Order Modern` | `Sales Order` | Selling | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 63 | `Sales Order Modern with Images` | `Sales Order` | Selling | `Jinja` | Drop — varian gaya duplikat; satu layout ringkas per DocType. |
| 64 | `Sales Orders Outstanding` | - | Selling | `Jinja` | Adaptasi — laporan `sales_order_analysis`/`sales_register` (uji `m3m`) + preset `sales_order` (uji `m3l`). |
| 65 | `Sales Register` | - | Accounts | `Jinja` | Adaptasi — laporan `sales_register` (uji `m3m`) + ekspor `SheetData` XLSX/CSV via `countimo-print`. |
| 66 | `Simplified Tax Invoice` | `Sales Invoice` | Regional | `Jinja` | Adaptasi — preset `tax_invoice` + ekspor XML CoreTax (uji `countimo-coretax` & route CoreTax). |
| 67 | `Statement of Account` | - | Accounts | `Jinja` | Terimplementasi — preset `statement_of_account` di `countimo-print::presets` + rute `print_routes` (uji `m3l_phase3_print_pg16`). |
| 68 | `Supplier Balance Confirmation` | - | Accounts | `Jinja` | Adaptasi — preset `balance_confirmation` (uji `m3l`) dengan data `purchase_register`/`supplier_ledger_summary` (uji `m3m`). |
| 69 | `Supplier Bill-wise Pending` | - | Accounts | `Jinja` | Adaptasi — laporan `accounts_aging` (uji `m2_finish_5d_pg16`) + `supplier_ledger_summary` (uji `m3m`). |
| 70 | `Tax Invoice` | `Sales Invoice` | Regional | `Jinja` | Adaptasi — preset `tax_invoice` + ekspor XML CoreTax (uji `countimo-coretax` & route CoreTax). |
| 71 | `Trial Balance Standard` | - | Accounts | `JS` | Adaptasi — ekspor `SheetData` XLSX/CSV via `countimo-print` (uji unit `countimo-print::tests`); template JS ERPNext tidak dipakai. |
| 72 | `Warehouse Stock Summary` | - | Stock | `Jinja` | Adaptasi — laporan `warehouse_wise_stock_balance` (uji `m3m`) + ekspor `SheetData` XLSX/CSV via `countimo-print`. |

---

## 6. Matriks Seluruh `88` Tugas Terjadwal (`erpnext-harvest/raw/lists/Scheduled Job Type.json`)

> Status audit per baris: `Terimplementasi` (method/alias exact di `automation_runner`), `Adaptasi` (handler/worker/padanan manual yang teruji), `Drop` (tidak relevan/framework internal), `Backlog` (handler scheduler belum ada). Ringkasan: Terimplementasi 36, Adaptasi 26, Drop 26, Backlog 0.

| # | Method Referensi | Frekuensi | Cron | Status Countimo (Audit Gate 3) |
|---:|---|---|---|---|
| 1 | `frappe.email.doctype.auto_email_report.auto_email_report.send_monthly` | `Monthly` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 2 | `frappe.twofactor.delete_all_barcodes_for_users` | `Hourly Maintenance` | `-` | Drop — autentikasi sesi lokal Countimo tanpa barcode 2FA. |
| 3 | `frappe.utils.telemetry.pulse.client.send_queued_events` | `Cron` | `0/15 * * * *` | Drop — telemetri Frappe Cloud. |
| 4 | `frappe.email.doctype.notification.notification.trigger_offset_alerts` | `Cron` | `0/5 * * * *` | Adaptasi — `countimo.notifications.process` mengevaluasi `days_in_advance`/`minutes_offset` (uji `m3g`). |
| 5 | `frappe.automation_engine.drainer.drain_due` | `Cron` | `0/5 * * * *` | Adaptasi — worker generik `automation_runner::drain_due_scheduled_jobs` (uji `m3d`). |
| 6 | `frappe.automation_engine.scheduler.process_date_based` | `Hourly` | `-` | Adaptasi — worker generik `automation_runner` (uji `m3d`). |
| 7 | `frappe.website.doctype.personal_data_deletion_request.personal_data_deletion_request.remove_unverified_record` | `Daily Maintenance` | `-` | Drop — modul Website di-drop (§2). |
| 8 | `frappe.desk.form.document_follow.send_hourly_updates` | `Hourly Maintenance` | `-` | Adaptasi — notifikasi + antrean email SMTP (`m3g`); konfigurasi event manual. |
| 9 | `frappe.core.doctype.user_invitation.user_invitation.mark_expired_invitations` | `Daily Maintenance` | `-` | Drop — undangan pengguna diganti alur admin lokal. |
| 10 | `frappe.search.sqlite_search.build_index_if_not_exists` | `Cron` | `0 */3 * * *` | Drop — indeks pencarian SQLite Frappe digantikan pencarian metadata/pengetahuan Countimo. |
| 11 | `frappe.desk.form.document_follow.send_weekly_updates` | `Weekly Long` | `-` | Adaptasi — notifikasi + antrean email SMTP (`m3g`); konfigurasi event manual. |
| 12 | `frappe.desk.utils.delete_old_exported_report_files` | `Hourly Maintenance` | `-` | Drop — berkas ekspor dikelola desktop lokal. |
| 13 | `frappe.core.doctype.security_settings.security_settings_alert.check_security_txt_expiry` | `Cron` | `0 6 * * *` | Drop — tidak ada situs web publik. |
| 14 | `frappe.desk.notifications.clear_notifications` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 15 | `frappe.website.doctype.personal_data_deletion_request.personal_data_deletion_request.process_data_deletion_request` | `Hourly Maintenance` | `-` | Drop — modul Website di-drop (§2). |
| 16 | `frappe.email.queue.retry_sending_emails` | `All` | `-` | Adaptasi — `countimo.email.flush_queue` mengirim antrean (uji `m3g`; retry gagal belum dibedakan). |
| 17 | `frappe.website.doctype.web_page.web_page.check_publish_status` | `Hourly Maintenance` | `-` | Drop — modul Website di-drop (§2). |
| 18 | `frappe.oauth.delete_oauth2_data` | `Hourly Maintenance` | `-` | Drop — tidak ada OAuth pihak ketiga. |
| 19 | `frappe.automation.doctype.reminder.reminder.send_reminders` | `Cron` | `0/15 * * * *` | Adaptasi — processor notifikasi berbasis tanggal + antrean email SMTP (`m3g`); alias scheduler belum dipasang. |
| 20 | `frappe.email.doctype.email_account.email_account.notify_unreplied` | `Cron` | `0/15 * * * *` | Drop — Countimo hanya klien SMTP keluar; kotak masuk ditangani klien email. |
| 21 | `frappe.flow.knowledge.ingest.sync_due_sources` | `Daily` | `-` | Adaptasi — `knowledge_base_routes` ingest + flag `auto_sync` (uji `m3j_knowledge_base_pg16`); cron otomatis belum dipasang. |
| 22 | `frappe.deferred_insert.save_to_db` | `Cron` | `0/15 * * * *` | Drop — buffer internal framework Frappe. |
| 23 | `frappe.email.doctype.auto_email_report.auto_email_report.send_daily` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 24 | `frappe.automation_engine.drainer.purge_queue` | `Daily Maintenance` | `-` | Adaptasi — siklus drain/queue `automation_runner` (uji `m3d`). |
| 25 | `frappe.automation_engine.scheduler.process_cron` | `Cron` | `0/5 * * * *` | Adaptasi — evaluator cron `automation_runner::cron_matches` (uji `m3d`). |
| 26 | `frappe.desk.page.backups.backups.delete_downloadable_backups` | `Hourly Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 27 | `frappe.utils.global_search.sync_global_search` | `Cron` | `0/15 * * * *` | Drop — pencarian global Frappe digantikan pencarian lokal UI/pengetahuan. |
| 28 | `frappe.integrations.doctype.google_calendar.google_calendar.sync` | `All` | `-` | Drop — integrasi kalender eksternal di luar lingkup desktop v1.0. |
| 29 | `frappe.email.doctype.email_account.email_account.pull` | `Cron` | `0/10 * * * *` | Drop — Countimo hanya klien SMTP keluar; IMAP pull tidak didukung. |
| 30 | `frappe.model.utils.user_settings.sync_user_settings` | `Hourly Maintenance` | `-` | Drop — preferensi UI disimpan di klien desktop. |
| 31 | `frappe.desk.doctype.event.event.send_event_digest` | `Daily` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 32 | `frappe.utils.change_log.check_for_update` | `Weekly Long` | `-` | Drop — auto-update ditangani installer/rilis Fase 4, bukan scheduler ERP. |
| 33 | `frappe.core.doctype.prepared_report.prepared_report.expire_stalled_report` | `Hourly Maintenance` | `-` | Drop — prepared report framework Frappe tidak dipakai. |
| 34 | `frappe.monitor.flush` | `All` | `-` | Drop — monitoring internal framework Frappe. |
| 35 | `frappe.sessions.clear_expired_sessions` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 36 | `frappe.automation.doctype.auto_repeat.auto_repeat.make_auto_repeat_entry` | `Daily Maintenance` | `-` | Adaptasi — handler `countimo.automation.process_auto_repeat` (uji drain `m3d_workflow_automation_pg16`). |
| 37 | `frappe.core.doctype.log_settings.log_settings.run_log_clean_up` | `Daily Maintenance` | `-` | Drop — retensi log ditangani operasional/backup server. |
| 38 | `frappe.flow.triggers.dispatch_scheduled` | `Cron` | `0/5 * * * *` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 39 | `frappe.model.utils.link_count.update_link_count` | `Cron` | `0/15 * * * *` | Drop — denormalisasi link count internal Frappe. |
| 40 | `frappe.email.doctype.notification.notification.trigger_daily_alerts` | `Daily` | `-` | Adaptasi — `countimo.notifications.process` mengevaluasi event berbasis tanggal (uji `m3g`). |
| 41 | `frappe.email.queue.flush` | `All` | `-` | Terimplementasi — alias method di `automation_runner::execute_job_handler` (`countimo.email.flush_queue`); fungsi flush diuji `m3g_messaging_pg16`. |
| 42 | `frappe.desk.form.document_follow.send_daily_updates` | `Daily` | `-` | Adaptasi — notifikasi + antrean email SMTP (`m3g`); konfigurasi event manual. |
| 43 | `erpnext.accounts.doctype.gl_entry.gl_entry.rename_gle_sle_docs` | `Cron` | `30 * * * *` | Drop — penamaan dokumen ERPNext; Countimo memakai nama dokumen tetap. |
| 44 | `erpnext.manufacturing.doctype.bom_update_log.bom_update_log.resume_bom_cost_update_jobs` | `Cron` | `0/15 * * * *` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 45 | `erpnext.stock.doctype.repost_item_valuation.repost_item_valuation.run_parallel_reposting` | `Cron` | `0/15 * * * *` | Adaptasi — `RepostItemValuationWorker` (uji `m2_repost_worker_pg16`); alias scheduler belum dipasang. |
| 46 | `erpnext.support.doctype.service_level_agreement.service_level_agreement.fail_overdue_agreements` | `Hourly` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 47 | `erpnext.projects.doctype.project.project.update_project_sales_billing` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 48 | `erpnext.crm.doctype.email_campaign.email_campaign.set_email_campaign_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 49 | `erpnext.crm.doctype.appointment.appointment.handle_expired_unverified_appointments` | `Hourly Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 50 | `erpnext.controllers.accounts_controller.update_invoice_status` | `Daily Maintenance` | `-` | Adaptasi — status voucher dikelola lifecycle/posting (`m3-0`/`m3e`). |
| 51 | `erpnext.stock.doctype.serial_no.serial_no.update_maintenance_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 52 | `erpnext.setup.doctype.company.company.cache_companies_monthly_sales_history` | `Daily Maintenance` | `-` | Drop — cache internal Frappe. |
| 53 | `erpnext.utilities.bulk_transaction.retry` | `Hourly Maintenance` | `-` | Adaptasi — endpoint bulk update + log `doc_bulk_transaction_log_detail` (uji `m3h`); retry worker belum. |
| 54 | `erpnext.assets.doctype.asset.asset.update_maintenance_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 55 | `erpnext.projects.doctype.project.project.collect_project_status` | `Hourly Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 56 | `erpnext.projects.doctype.project.project.hourly_reminder` | `Hourly` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 57 | `erpnext.utilities.doctype.video.video.update_youtube_data` | `Hourly Maintenance` | `-` | Drop — integrasi YouTube di luar lingkup v1.0. |
| 58 | `erpnext.crm.doctype.contract.contract.update_status_for_contracts` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 59 | `erpnext.accounts.utils.auto_create_exchange_rate_revaluation_daily` | `Daily Maintenance` | `-` | Adaptasi — lifecycle `exchange_rate_revaluation` (`m3e_extended_submittables_pg16`); auto-create scheduler belum dipasang. |
| 60 | `erpnext.support.doctype.issue.issue.auto_close_tickets` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 61 | `erpnext.crm.doctype.opportunity.opportunity.auto_close_opportunity` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 62 | `erpnext.buying.doctype.supplier_quotation.supplier_quotation.set_expired_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 63 | `erpnext.accounts.doctype.fiscal_year.fiscal_year.auto_create_fiscal_year` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 64 | `erpnext.crm.utils.open_leads_opportunities_based_on_todays_event` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 65 | `erpnext.assets.doctype.asset_maintenance_log.asset_maintenance_log.update_asset_maintenance_log_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 66 | `erpnext.manufacturing.doctype.bom_update_tool.bom_update_tool.auto_update_latest_price_in_all_boms` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 67 | `erpnext.accounts.doctype.process_statement_of_accounts.process_statement_of_accounts.send_auto_email` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 68 | `erpnext.quality_management.doctype.quality_review.quality_review.review` | `Daily Maintenance` | `-` | Adaptasi — endpoint `/api/v1/quality/goals/{name}/review` (uji `m3f`); belum via scheduler. |
| 69 | `erpnext.accounts.doctype.bank_transaction_rule.bank_transaction_rule.scheduler_run_rule_evaluation` | `Hourly Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 70 | `erpnext.accounts.utils.run_ledger_health_checks` | `Daily Maintenance` | `-` | Adaptasi — invariant ledger diuji di `countimo-ledger` + laporan saldo; endpoint health check terjadwal belum. |
| 71 | `erpnext.projects.doctype.project.project.send_project_status_email_to_users` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 72 | `erpnext.erpnext_integrations.doctype.plaid_settings.plaid_settings.automatic_synchronization` | `Hourly Maintenance` | `-` | Drop — integrasi Plaid bank asing tidak diaktifkan. |
| 73 | `erpnext.selling.doctype.quotation.quotation.set_expired_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 74 | `erpnext.assets.doctype.asset.asset.make_post_gl_entry` | `Daily Maintenance` | `-` | Adaptasi — lifecycle submit aset memposting GL (`m3a`). |
| 75 | `erpnext.stock.doctype.repost_item_valuation.repost_item_valuation.repost_entries` | `Hourly Maintenance` | `-` | Adaptasi — `RepostItemValuationWorker` (uji `m2_repost_worker_pg16`); alias scheduler belum dipasang. |
| 76 | `erpnext.accounts.doctype.process_subscription.process_subscription.create_subscription_process` | `Daily Maintenance` | `-` | Adaptasi — lifecycle `process_subscription` (`m2_submittable_smoke_pg16` 61/61); scheduler belum. |
| 77 | `erpnext.accounts.utils.auto_create_exchange_rate_revaluation_weekly` | `Weekly` | `-` | Adaptasi — lifecycle `exchange_rate_revaluation` (`m3e`); auto-create scheduler belum dipasang. |
| 78 | `erpnext.stock.reorder_item.reorder_item` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 79 | `erpnext.projects.doctype.task.task.set_tasks_as_overdue` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 80 | `erpnext.buying.doctype.supplier_scorecard.supplier_scorecard.refresh_scorecards` | `Daily Maintenance` | `-` | Drop — engine penilaian kriteria scorecard pemasok belum diaktifkan di v1.0; data pemasok tersedia via `procurement_tracker`/`purchase_order_analysis` (uji `m3m`). |
| 81 | `erpnext.support.doctype.service_level_agreement.service_level_agreement.check_agreement_status` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 82 | `erpnext.assets.doctype.asset.depreciation.post_depreciation_entries` | `Daily Maintenance` | `-` | Terimplementasi — `countimo.assets.post_depreciation_entries` (uji drain `m3a_assets_depreciation_pg16`). |
| 83 | `erpnext.stock.doctype.stock_reposting_settings.stock_reposting_settings.repost_incorrect_valuation_entries` | `Weekly` | `-` | Adaptasi — `RepostItemValuationWorker` (uji `m2_repost_worker_pg16`). |
| 84 | `erpnext.setup.doctype.email_digest.email_digest.send` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 85 | `erpnext.projects.doctype.project.project.project_status_update_reminder` | `Hourly Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 86 | `erpnext.crm.doctype.email_campaign.email_campaign.send_email_to_leads_or_contacts` | `Daily Maintenance` | `-` | Terimplementasi — handler di `automation_runner.rs` (uji `m3k_scheduled_jobs_pg16`). |
| 87 | `erpnext.accounts.deferred_revenue.process_deferred_accounting` | `Monthly Long` | `-` | Adaptasi — lifecycle `process_deferred_accounting` (`m2_submittable_smoke_pg16` 61/61); scheduler belum. |
| 88 | `erpnext.accounts.utils.auto_create_exchange_rate_revaluation_monthly` | `Monthly Long` | `-` | Adaptasi — lifecycle `exchange_rate_revaluation` (`m3e`); auto-create scheduler belum dipasang. |

---

## Apendiks Status Implementasi Submittable Fase 2 (Task P5)

Bagian ini **tidak mengubah angka paritas** di atas; ia hanya menambahkan bukti status
eksekusi untuk 61 DocType ber-`kind = submittable` pada modul Fase 2.

**Cara daftar diturunkan:** `crates/countimo-server/tests/m2_submittable_smoke_pg16.rs`
membaca `specs/doctypes/*.json` lewat `MetadataRegistry`, menyaring
`kind == submittable` dan modul Fase 2, lalu mengurutkan `(modul, slug)`. Jumlahnya
divalidasi di tes: **61 total** dengan rincian Accounts 27, Buying 4,
ERPNext Indonesia Localisation 2, Manufacturing 8, Selling 4, Setup 1, Stock 15.

**Cara status ditentukan:** untuk tiap DocType tes mencoba `POST /api/v1/docs/{slug}`
(payload domain untuk engine yang sudah tersambung, atau payload field wajib generik).
Jika draf berhasil dibuat, tes mencoba `POST /api/v1/docs/{slug}/{name}/submit` lalu
`/cancel`. Kegagalan diklasifikasikan:

- `ok` — create → submit → cancel benar-benar berhasil;
- `needs_payload` — ditolak karena field/item wajib yang spesifik domain belum diisi;
- `needs_seed` — draf diterima tetapi submit butuh master data/stok rujukan;
- `unsupported` — endpoint lifecycle generik belum punya engine untuk DocType tersebut (kini 0).

**Ringkasan eksekusi terakhir (live PG16):** total 61 | `ok` **61** | `needs_payload` 0 |
`needs_seed` 0 | `unsupported` 0 | `unexpected` 0.

**Cakupan engine lifecycle yang terbukti `ok`:** voucher stok inti
(`delivery_note`, `purchase_receipt`, `stock_entry`, `stock_reconciliation`,
`landed_cost_voucher`), voucher buku besar (`journal_entry`, `payment_entry`,
`sales_invoice`, `purchase_invoice`, `period_closing_voucher`), POS Invoice, manufaktur
(`work_order`, `job_card`), aset (`asset` dan turunannya), maklon
(`subcontracting_order`, `subcontracting_receipt`), inspeksi mutu (`quality_inspection`),
serta seluruh DocType non-posting dan 7 lifecycle lanjutan pada
`extended_accounting_lifecycle_routes.rs`.

**7 DocType yang sebelumnya `unsupported` sudah ditutup pada Tahap 3-E** (`64ea99b`) lewat
modul `extended_accounting_lifecycle_routes.rs` dan diverifikasi oleh
`m3e_extended_submittables_pg16`: `exchange_rate_revaluation` (posting selisih kurs),
`process_payment_reconciliation` (matching PLE invoice/payment), `repost_accounting_ledger`
dan `repost_payment_ledger` (status processing + queue/skip), `unreconcile_payment`
(melalui `LedgerEngine`), `repost_item_valuation` (queue/skip), serta
`stock_reservation_entry` (reservasi terhadap `doc_bin`). Semua kini berstatus `ok`.

Reproduksi:
`DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo test --offline -p countimo-server --test m2_submittable_smoke_pg16 -- --nocapture`

| No | Modul | DocType | Status | Bukti / Alasan |
|---:|---|---|---|---|
| 1 | Accounts | `bank_guarantee` | `ok` | create → submit → cancel |
| 2 | Accounts | `bank_transaction` | `ok` | create → submit → cancel |
| 3 | Accounts | `budget` | `ok` | create → submit → cancel |
| 4 | Accounts | `cashier_closing` | `ok` | create → submit → cancel |
| 5 | Accounts | `cost_center_allocation` | `ok` | create → submit → cancel |
| 6 | Accounts | `dunning` | `ok` | create → submit → cancel |
| 7 | Accounts | `exchange_rate_revaluation` | `ok` | create → submit (posting jurnal selisih kurs) → cancel |
| 8 | Accounts | `invoice_discounting` | `ok` | create → submit → cancel |
| 9 | Accounts | `journal_entry` | `ok` | create → submit → cancel |
| 10 | Accounts | `payment_entry` | `ok` | create → submit → cancel |
| 11 | Accounts | `payment_order` | `ok` | create → submit → cancel |
| 12 | Accounts | `payment_request` | `ok` | create → submit → cancel |
| 13 | Accounts | `period_closing_voucher` | `ok` | create → submit → cancel |
| 14 | Accounts | `pos_closing_entry` | `ok` | create → submit → cancel |
| 15 | Accounts | `pos_invoice` | `ok` | create → submit → cancel |
| 16 | Accounts | `pos_invoice_merge_log` | `ok` | create → submit → cancel |
| 17 | Accounts | `pos_opening_entry` | `ok` | create → submit → cancel |
| 18 | Accounts | `process_deferred_accounting` | `ok` | create → submit → cancel |
| 19 | Accounts | `process_payment_reconciliation` | `ok` | create → submit (matching PLE invoice/payment) → cancel |
| 20 | Accounts | `process_period_closing_voucher` | `ok` | create → submit → cancel |
| 21 | Accounts | `process_subscription` | `ok` | create → submit → cancel |
| 22 | Accounts | `purchase_invoice` | `ok` | create → submit → cancel |
| 23 | Accounts | `repost_accounting_ledger` | `ok` | create → submit (status processing) → cancel |
| 24 | Accounts | `repost_payment_ledger` | `ok` | create → submit (status processing) → cancel |
| 25 | Accounts | `sales_invoice` | `ok` | create → submit → cancel |
| 26 | Accounts | `share_transfer` | `ok` | create → submit → cancel |
| 27 | Accounts | `unreconcile_payment` | `ok` | create → submit (unreconcile via LedgerEngine) → cancel |
| 28 | Buying | `purchase_order` | `ok` | create → submit → cancel |
| 29 | Buying | `request_for_quotation` | `ok` | create → submit → cancel |
| 30 | Buying | `supplier_quotation` | `ok` | create → submit → cancel |
| 31 | Buying | `supplier_scorecard_period` | `ok` | create → submit → cancel |
| 32 | ERPNext Indonesia Localisation | `coretax_xml_exporter` | `ok` | create → submit → cancel |
| 33 | ERPNext Indonesia Localisation | `tax_invoice_exporter` | `ok` | create → submit → cancel |
| 34 | Manufacturing | `blanket_order` | `ok` | create → submit → cancel |
| 35 | Manufacturing | `bom` | `ok` | create → submit → cancel |
| 36 | Manufacturing | `bom_creator` | `ok` | create → submit → cancel |
| 37 | Manufacturing | `bom_update_log` | `ok` | create → submit → cancel |
| 38 | Manufacturing | `job_card` | `ok` | create → submit → cancel |
| 39 | Manufacturing | `production_plan` | `ok` | create → submit → cancel |
| 40 | Manufacturing | `sales_forecast` | `ok` | create → submit → cancel |
| 41 | Manufacturing | `work_order` | `ok` | create → submit → cancel |
| 42 | Selling | `installation_note` | `ok` | create → submit → cancel |
| 43 | Selling | `proforma_invoice` | `ok` | create → submit → cancel |
| 44 | Selling | `quotation` | `ok` | create → submit → cancel |
| 45 | Selling | `sales_order` | `ok` | create → submit → cancel |
| 46 | Setup | `transaction_deletion_record` | `ok` | create → submit → cancel |
| 47 | Stock | `delivery_note` | `ok` | create → submit → cancel |
| 48 | Stock | `delivery_trip` | `ok` | create → submit → cancel |
| 49 | Stock | `landed_cost_voucher` | `ok` | create → submit → cancel |
| 50 | Stock | `material_request` | `ok` | create → submit → cancel |
| 51 | Stock | `packing_slip` | `ok` | create → submit → cancel |
| 52 | Stock | `pick_list` | `ok` | create → submit → cancel |
| 53 | Stock | `purchase_receipt` | `ok` | create → submit → cancel |
| 54 | Stock | `quality_inspection` | `ok` | create → submit → cancel |
| 55 | Stock | `repost_item_valuation` | `ok` | create → submit (queue/skip) → cancel |
| 56 | Stock | `serial_and_batch_bundle` | `ok` | create → submit → cancel |
| 57 | Stock | `shipment` | `ok` | create → submit → cancel |
| 58 | Stock | `stock_closing_entry` | `ok` | create → submit → cancel |
| 59 | Stock | `stock_entry` | `ok` | create → submit → cancel |
| 60 | Stock | `stock_reconciliation` | `ok` | create → submit → cancel |
| 61 | Stock | `stock_reservation_entry` | `ok` | create → submit (reservasi `doc_bin`) → cancel |
