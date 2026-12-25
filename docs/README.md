# Dokumentasi Rekayasa Perangkat Lunak Desktop **Countimo**

Folder ini memuat paket lengkap **12 dokumen standar pengembangan perangkat lunak desktop** untuk membangun ulang fungsionalitas ERPNext v16 (`frappe 16.61.0`, `erpnext 16.60.0`, `erpnext_indonesia_localisation 1.2.0`) sebagai **aplikasi desktop berbasis Rust (Tauri v2 + React/TypeScript)** dengan **Server Self-Hosted Rust (Axum) + PostgreSQL** yang ringan bagi **UMKM Indonesia (prioritas Manufaktur/Produksi & Dagang/Jasa)**, berbahasa Indonesia sepenuhnya, bergaya visual *Botanical Sage & Warm Alabaster* (Floating Left Rail + Top Pill `segtrack` dari `Countimo.figcraft`), serta berpusat pada **AI Agent In-App (Tool Calling + Sandboxed In-App Computer Use)** di bawah kendali hierarki akun **Admin Server**.

> **Sumber Kebenaran & Ketertelusuran**: Setiap spesifikasi modul, entitas, field, menu, submenu, laporan, format cetak, dan tool AI di dalam folder ini merujuk dan dapat diverifikasi 100% terhadap hasil panen metadata read-only di `erpnext-harvest/` (`erpnext-harvest/LEDGER.md` & `erpnext-harvest/index/`).

> **Aturan Clean-Room (Kepatuhan Lisensi)**: ERPNext berlisensi **GPLv3**. Seluruh spesifikasi di `docs/` mengekstrak **perilaku bisnis, invarian data, struktur skema, dan alur navigasi** secara *clean-room* tanpa menyalin kode sumber GPLv3 ERPNext maupun teks UI Inggris aslinya. Seluruh implementasi Rust, TypeScript, UI Bahasa Indonesia, template COA PSAK, dan template DJP CoreTax ditulis baru dari nol.

---

## Peta Lengkap 12 Dokumen Pengembangan

| No | Dokumen | Fokus Utama | Peran Pembaca Utama | Sumber Utama `erpnext-harvest/` |
|---:|---|---|---|---|
| **01** | [01-PRD-dan-Visi-Produk.md](./01-PRD-dan-Visi-Produk.md) | Visi produk UMKM Manufaktur, persona 5 tingkat akun, fitur unggulan AI Agent, batas cakupan 35 modul aktif vs 5 drop/adaptasi, klausul Clean-Room | Product Owner, Founder, Semua Tim | `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/MODULE_MAP.md` |
| **02** | [02-SRS-Spesifikasi-Kebutuhan.md](./02-SRS-Spesifikasi-Kebutuhan.md) | Kebutuhan Fungsional (`FR-001`..`FR-046`) & Non-Fungsional (`NFR-001`..`NFR-010`) bernomor dan traceable | System Analyst, Engineer, QA | `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/ARCHITECTURE_AND_REBUILD_ANALYSIS.md` |
| **03** | [03-SAD-Arsitektur-Sistem-dan-ADR.md](./03-SAD-Arsitektur-Sistem-dan-ADR.md) | Arsitektur Tauri v2 + Axum Rust + PostgreSQL, topologi LAN & Online UMKM, Cargo workspace, & `ADR-001` s.d. `ADR-008` | Software Architect, Tech Lead, Backend/Frontend | `erpnext-harvest/index/ARCHITECTURE_AND_REBUILD_ANALYSIS.md`, `erpnext-harvest/ui/rea_web_bundle_analysis.json` |
| **04** | [04-Keamanan-Hierarki-Akun-dan-RBAC.md](./04-Keamanan-Hierarki-Akun-dan-RBAC.md) | Hierarki akun 5 tingkat (`Admin Server` -> `Viewer`), matriks batas otoritas, pemetaan `52 Role`, `5 Role Profile`, `1.575 DocPerm`, RLS, TLS/Tunnel | Security Lead, Backend Engineer, Admin Server | `erpnext-harvest/raw/lists/Role.json`, `erpnext-harvest/raw/lists/Role Profile.json`, `erpnext-harvest/raw/lists/Custom DocPerm.json`, `erpnext-harvest/index/doctypes_index.json` |
| **05** | [05-Spesifikasi-AI-Agent-dan-InApp-Computer-Use.md](./05-Spesifikasi-AI-Agent-dan-InApp-Computer-Use.md) | Arsitektur Per-Desktop LLM (ringan di server UMKM), Zero-Trust RBAC, `20` DocType `Flow`, `25 Flow Tool` (`8` gate konfirmasi), protokol In-App Computer Use | AI Engineer, Frontend Tauri, Backend Security | `erpnext-harvest/index/flow_agent_subsystem.json`, `erpnext-harvest/raw/flow__flow_tool/`, `erpnext-harvest/ui/frappe_boot.json` |
| **06** | [06-Model-Data-Mesin-Metadata-dan-Generator.md](./06-Model-Data-Mesin-Metadata-dan-Generator.md) | Mesin metadata 6 subtipe entitas, `countimo-codegen`, pemetaan `41 FieldType` (`14.683` field) ke PostgreSQL/Rust/React, `3.054` ER edges, Spike 50 DocType | Database Architect, Rust Core Engineer | `erpnext-harvest/index/doctypes_index.json`, `erpnext-harvest/index/fields_by_doctype.json`, `erpnext-harvest/index/FIELD_INDEX.md` |
| **07** | [07-Spesifikasi-Domain-Akuntansi-Stok-Manufaktur-CoreTax.md](./07-Spesifikasi-Domain-Akuntansi-Stok-Manufaktur-CoreTax.md) | Logika bisnis inti Rust: Double-Entry `GL`/`Payment Ledger`, `Stock Ledger` FIFO/Avg, `BOM`->`Work Order`->`Job Card`->HPP, `177` mapper lintas modul, `16` DocType CoreTax DJP | Domain/Accounting/ERP Engineer | `erpnext-harvest/index/CROSS_MODULE_INTEGRATIONS.md`, `erpnext-harvest/index/er_and_module_integrations.json`, `erpnext-harvest/raw/lists/Stock Entry Type.json`, `erpnext-harvest/raw/lists/Custom Field.json` |
| **08** | [08-Spesifikasi-UI-UX-Navigasi-dan-Lokalisasi-ID.md](./08-Spesifikasi-UI-UX-Navigasi-dan-Lokalisasi-ID.md) | Kamus 71 istilah & 4 posisi hint ramah awam + pemetaan 1:1 seluruh `27` Module Sidebar (`423` tautan) & `27` Workspace (`59` kartu, `335` link) Bahasa Indonesia | UI/UX Designer, Frontend React/Tauri Engineer | `erpnext-harvest/index/menu_tree.json`, `erpnext-harvest/index/MENU_AND_NAVIGATION_FLOW.md`, `erpnext-harvest/ui/frappe_live_navigation.json` |
| **09** | [09-Matriks-Paritas-dan-Ketertelusuran.md](./09-Matriks-Paritas-dan-Ketertelusuran.md) | Rekonsiliasi terprogram 100%: `40/40` Modul, `882/882` DocType, `205/205` Report, `72/72` Print Format, `88/88` Scheduled Job, `25/25` Flow Tool, `16/16` CoreTax | Project Manager, QA, Semua Engineer | `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/modules_summary.json`, `erpnext-harvest/index/doctypes_index.json`, `erpnext-harvest/index/reports_dashboards_jobs.json` |
| **10** | [10-Rencana-Pengujian-dan-Jaminan-Kualitas.md](./10-Rencana-Pengujian-dan-Jaminan-Kualitas.md) | Strategi QA: `proptest` saldo akuntansi & stok, uji penetrasi RBAC & AI Prompt-Injection Zero-Trust, uji konkurensi PostgreSQL, benchmark PC UMKM | QA Engineer, Security & Backend Engineer | `erpnext-harvest/index/doctypes_index.json`, `erpnext-harvest/index/flow_agent_subsystem.json`, `erpnext-harvest/index/CROSS_MODULE_INTEGRATIONS.md` |
| **11** | [11-Roadmap-Implementasi-dan-Rilis-Desktop.md](./11-Roadmap-Implementasi-dan-Rilis-Desktop.md) | Roadmap bertahap Fase 0–4 (Manufaktur + CoreTax di Fase 2), packaging installer Windows/Linux/macOS, wizard server UMKM, backup/DR, & manajemen risiko | Tech Lead, Release/DevOps, Founder | `erpnext-harvest/LEDGER.md`, `erpnext-harvest/index/MODULE_MAP.md` |
| **12** | [12-Sistem-Desain-Visual-Warna-dan-Animasi.md](./12-Sistem-Desain-Visual-Warna-dan-Animasi.md) | Sistem Desain Visual dari `Countimo.figcraft`: Color Theory *Botanical Sage* (Light & Dark), tipografi `Montserrat`, Floating Left Icon Rail + Top Pill `segtrack`, Hybrid Form Modal/Tab, & Motion System (`2.855` interaksi) | UI/UX Designer, Frontend React/Tauri Engineer | `Countimo.figcraft` + `erpnext-harvest/index/modules_summary.json`, `erpnext-harvest/index/menu_tree.json` |

### Dokumen Operasional & Rilis Tambahan

| No | Dokumen | Fokus Utama |
|---:|---|---|
| **13** | [13-Panduan-Instalasi-Linux-Native.md](./13-Panduan-Instalasi-Linux-Native.md) | Instalasi server & desktop Linux native (`.deb`, systemd, `.AppImage`) |
| **14** | [14-Panduan-Instalasi-Windows-Native.md](./14-Panduan-Instalasi-Windows-Native.md) | Instalasi server & desktop Windows native (NSIS, MSI, Windows Service) |
| **15** | [15-Panduan-Instalasi-macOS.md](./15-Panduan-Instalasi-macOS.md) | Bundel macOS universal (`.app`, `.dmg`) |
| **16** | [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md) | Auto-updater bertanda tangan & manifest `latest.json` |
| **17** | [17-Panduan-UAT-Lapangan-UMKM.md](./17-Panduan-UAT-Lapangan-UMKM.md) | Panduan UAT lapangan UMKM (skenario dagang, manufaktur, uji wajib) |
| **18** | [18-Checklist-Rilis-v1.0.md](./18-Checklist-Rilis-v1.0.md) | Checklist gerbang rilis v1.0.0 |
| **19** | [19-Quick-Start-Demo-v0.1.0.md](./19-Quick-Start-Demo-v0.1.0.md) | Panduan cepat 1 halaman untuk demo `v0.1.0-demo` |

---

## Ringkasan Rekonsiliasi Baseline (`erpnext-harvest/LEDGER.md`)

| Dimensi Baseline | Total di `erpnext-harvest/` | Cakupan Aktif Countimo | Drop / Adaptasi Eksplisit | Rekonsiliasi |
|---|---:|---:|---:|---|
| **Modul (`Module Def`)** | 40 | 35 | 5 (`Website`, `Portal`, `Studio`, `Telephony`, `Email Delivery Service`) | `35 + 5 = 40` (**100%**) |
| **Entitas (`DocType`)** | 882 | 826 | 56 (`39+2+10+5+0`) | `826 + 56 = 882` (**100%**) |
| **Field Efektif (`Std + Custom`)** | 14.683 | 14.145 | 538 (`403+2+93+40+0`) | `14.145 + 538 = 14.683` (**100%**) |
| **Submittable (`docstatus`)** | 79 | 78 | 1 (`Telephony Call Type`) | `78 + 1 = 79` (**100%**) |
| **Module Sidebars v16** | 27 | 24 aktif | 3 adaptasi/drop (`Website`, `Studio`, `Email Delivery Service`) | `24 + 3 = 27` (**100%**) |
| **Workspaces** | 27 | 26 aktif | 1 drop (`Website`) | `26 + 1 = 27` (**100%**) |
| **Flow AI Tools (`Flow Tool`)** | 25 | 25 (`8` konfirmasi + `17` baca/bantu) | 0 | `25 = 25` (**100%**) |
| **CoreTax Indonesia** | 16 DocType + 80 Custom Field | 16 DocType + 80 Custom Field | 0 | **100% Wajib Fase 2** |
