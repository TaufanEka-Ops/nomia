# 03 — Software Architecture Document (SAD) & Architecture Decision Records (ADR)

> **Ketertelusuran Sumber**: `erpnext-harvest/index/ARCHITECTURE_AND_REBUILD_ANALYSIS.md`, `erpnext-harvest/index/MODULE_MAP.md`, `erpnext-harvest/index/CROSS_MODULE_INTEGRATIONS.md`, `erpnext-harvest/ui/rea_web_bundle_analysis.json`, `erpnext-harvest/ui/rea_web_page_inventory.json`.

---

## 1. Gambaran Umum Arsitektur Sistem

**Countimo** mengadopsi arsitektur **Self-Hosted Client-Server Desktop** dengan pemisahan tegas antara:
1. **Countimo Server (`countimo-server`, Rust + Axum + PostgreSQL)** yang berjalan sangat ringan di PC server kantor UMKM sebagai *Single Source of Truth* untuk seluruh data, validasi akuntansi/stok/manufaktur/CoreTax, penegakan hierarki akun (`Admin Server`), dan audit log AI.
2. **Countimo Desktop Client (`apps/desktop`, Tauri v2 + React/TypeScript)** yang berjalan di PC masing-masing karyawan (Windows, Linux, macOS) serta memuat **Runtime AI Agent Lokal (Per-Desktop LLM + In-App Computer Use)** sehingga beban komputasi LLM tidak membebani server UMKM.
3. **Konsol Admin Server (Mode Super-Admin Terproteksi)** yang hanya dapat diakses dengan akun Tier 0 (`Admin Server`) dan verifikasi koneksi/kunci server lokal untuk mengelola seluruh akun, izin, kebijakan AI, jaringan online, dan backup.

```mermaid
flowchart TD
    subgraph ClientDesktop["Countimo Desktop Client (Tauri v2 - Windows / Linux / macOS)"]
        ReactUI["React 19 + TS + Tailwind + TanStack Table (UI 100% Bahasa Indonesia)"]
        MetadataRenderer["Metadata Form / List / Tree / Report / Print Renderer"]
        CU["Sandboxed In-App Computer Use Bridge (Registry Aksi Internal WebView)"]
        AgentHost["AI Agent Orchestrator (Rust Tauri Side / IPC)"]
        Keyring["OS Keyring (API Key LLM Lokal Terenkripsi)"]
        LLM["Model LLM Pilihan PC (Cloud API / Ollama Lokal)"]

        ReactUI --> MetadataRenderer
        ReactUI <--> CU
        CU <--> AgentHost
        AgentHost <--> Keyring
        AgentHost <--> LLM
    end

    subgraph NetworkLayer["Transport Aman (LAN / Online)"]
        TLS["LAN HTTP/HTTPS atau Online Reverse Proxy / Tunnel Aman (Cloudflare Tunnel / Tailscale)"]
    end

    subgraph ServerUMKM["Countimo Self-Hosted Server (Rust + Axum - Windows / Linux)"]
        Gateway["API Gateway + Auth Middleware (Argon2id / JWT / Device Binding)"]
        RBAC["Policy Engine (Tier 0-4, 52 Role, 1.575 DocPerm, User Permission, AI Policy)"]
        MetaEngine["Metadata CRUD Engine (826 DocType Aktif, 14.145 Field, 14 Tree, 377 Child Table)"]
        DomainEngine["Typed Domain Engine (GL Entry, Payment Ledger, Stock FIFO/Avg, BOM/WO/Job Card, CoreTax XML)"]
        ReportPrint["Report & Print Engine (205 Report, 72 Print Format PDF/XLSX/XML)"]
        Scheduler["Tokio Background Scheduler (88 Scheduled Job, Repost Valuation, Backup)"]
        PG[("PostgreSQL 16+ (ACID, NUMERIC(21,9), RLS, Audit Log, Flow Run)")]

        Gateway --> RBAC
        RBAC --> MetaEngine
        RBAC --> DomainEngine
        RBAC --> ReportPrint
        MetaEngine --> PG
        DomainEngine --> PG
        ReportPrint --> PG
        Scheduler --> PG
    end

    ReactUI -->|"REST / WebSocket + JWT Karyawan"| TLS
    AgentHost -->|"Tool Call Wajib Pakai JWT Karyawan"| TLS
    TLS --> Gateway
```

---

## 2. Arsitektur Monorepo & Struktur Crate Rust

Struktur proyek dirancang modular menggunakan **Cargo Workspace** agar tipe data, aturan validasi, dan kontrak API dapat dipakai bersama secara *compile-time safe* antara server dan desktop Tauri:

```text
countimo/
├── Cargo.toml                      # Cargo Workspace root
├── docs/                           # Paket 11 dokumen rekayasa (tahap saat ini)
├── specs/                          # Definisi skema bersih Clean-Room (JSON/TOML)
├── crates/
│   ├── countimo-types/             # Tipe bersama: Decimal wrapper, DocStatus, Error, DTO API
│   ├── countimo-metadata/          # Parser & runtime definisi DocType, Field, Workspace, Sidebar
│   ├── countimo-codegen/           # Generator Metadata -> Migrasi SQL PostgreSQL, Struct Rust, UI Schema JSON
│   ├── countimo-rbac/              # Engine Hierarki 5-Tier, Role, DocPerm, User Permission, AI Policy Gate
│   ├── countimo-ledger/            # Invarian Akuntansi: Double-Entry GL, Payment Ledger, Multi-Currency
│   ├── countimo-stock/             # Invarian Stok: FIFO/Moving Avg, Serial & Batch Bundle, Repost Valuation
│   ├── countimo-manufacturing/     # Invarian Produksi: BOM Costing, Production Plan, Work Order, Job Card
│   ├── countimo-coretax/           # Lokalisasi Pajak Indonesia: PPN/PPh, Faktur Pajak, Generator XML CoreTax DJP
│   ├── countimo-reports/           # Engine Query/Script Report & Ekspor XLSX/CSV/PDF
│   ├── countimo-print/             # Engine Render Template Cetak (PDF/Thermal 58-80mm)
│   ├── countimo-agent-core/        # Protokol Tool Calling, Planner, Guardrail Konfirmasi, Provider Adapter LLM
│   └── countimo-server/            # Binary Server Self-Hosted (Axum HTTP/WS, SQLx PostgreSQL, Tokio Scheduler)
└── apps/
    └── desktop/                    # Aplikasi Desktop Tauri v2
        ├── src-tauri/              # Bridge Rust Tauri: OS Keyring, IPC AI Agent, Cetak Lokal, Auto-Updater
        └── src/                    # Frontend React + TypeScript + Vite + Tailwind + TanStack Table + Framer Motion
            ├── theme/              # Token Warna Botanical Sage (Light/Dark), Montserrat, & Motion (docs/12)
            ├── shell/              # Floating Left Icon Rail (11 Area), Top Pill segtrack, Baris 2 Doc Chips, Command Palette (Ctrl+K)
            ├── workspace/          # Renderer 26 Workspace Aktif (Cards, KPI Strip, Charts, Number Cards, Onboarding)
            ├── engine/             # Metadata Form (Hybrid Modal/Full-Tab), 377 Editable Grid, Tree View, List/Report View
            ├── agent/              # Panel AI Overlay Kanan (<1360px adaptif), Dialog Konfirmasi, In-App Computer Use Controller
            └── admin-server/       # Konsol Khusus Admin Server (Tier 0: Akun, RBAC, Backup, Jaringan, AI Policy)
```

---

## 3. Arsitektur Konektivitas LAN & Online Tanpa IP Publik Statis

UMKM pada umumnya menggunakan koneksi ISP ritel (IP dinamis di belakang CGNAT). Countimo Server menyediakan **3 profil konektivitas** yang dikonfigurasi oleh `Admin Server`:

| Mode Akses | Mekanisme Teknis | Kebutuhan di PC Server UMKM | Keamanan |
|---|---|---|---|
| **1. LAN Kantor (Default)** | HTTP/HTTPS lokal pada IP LAN tetap atau mDNS (`countimo.local:8443`) dengan sertifikat TLS internal yang dibuat otomatis saat instalasi | Nol konfigurasi router/domain | Enkripsi TLS lokal + JWT |
| **2. Online via Tunnel Aman (Direkomendasikan UMKM)** | Integrasi terkelola **Cloudflare Tunnel (`cloudflared`)** atau **Tailscale** yang diarahkan oleh wizard Konsol `Admin Server` ke port loopback `127.0.0.1:8443` | **Tidak butuh IP Publik statis, tidak perlu buka port router (port forwarding)** | Zero inbound open port, TLS 1.3 end-to-end |
| **3. Online via Domain & Reverse Proxy** | Caddy / Nginx reverse proxy dengan sertifikat ACME otomatis (Let's Encrypt) untuk UMKM yang memiliki IP publik / VPS | Domain & port 443 terbuka | TLS 1.3 + HSTS + Rate Limiting |

---

## 4. Architecture Decision Records (ADR)

### ADR-001: Tauri v2 + React/TypeScript/Tailwind/TanStack Table untuk Desktop Client
- **Status**: Disetujui (`/grill-me` Q1 & Q5).
- **Konteks**: `erpnext-harvest/` mencatat `826` DocType aktif (`377` Child Table editable grid), `50` grafik dashboard, `72` format cetak, editor teks kaya (`175` `Text Editor`), dan kebutuhan **In-App Computer Use** berbasis inspeksi UI terstruktur.
- **Keputusan**: Menggunakan **Tauri v2** (backend client Rust untuk IPC aman, Keyring, print native, AI orchestrator) + **React + TypeScript + Vite + Tailwind CSS + TanStack Table**.
- **Konsekuensi**: Installer < 35 MB dan memori hemat dibanding Electron; ekosistem grid/form/chart matang; atribut semantik React (`data-countimo-field`, `data-countimo-action`) memudahkan In-App Computer Use yang deterministik.

### ADR-002: Self-Hosted Server-Authoritative (Rust Axum + PostgreSQL)
- **Status**: Disetujui (`/grill-me` Q2).
- **Konteks**: Banyak karyawan (kasir, gudang, produksi, akunting, cabang online) mencatat transaksi secara bersamaan yang memengaruhi saldo stok, nomor seri faktur pajak, dan jurnal akuntansi.
- **Keputusan**: Menggunakan satu server terpusat **Rust (Axum) + PostgreSQL** di komputer server kantor UMKM dengan transaksi ACID dan *row-level locking*.
- **Konsekuensi**: Tidak ada konflik sinkronisasi saldo stok atau *double-spending* nomor faktur; binary Rust sangat hemat RAM/CPU untuk PC server UMKM. Klien membutuhkan koneksi jaringan (LAN atau online) untuk transaksi server.

### ADR-003: Arsitektur Hybrid — Metadata Engine + Generator + Typed Domain Crates
- **Status**: Disetujui (berdasarkan analisis skala `882` DocType di `erpnext-harvest/LEDGER.md` & pola REA `reimplementation-brief.md`).
- **Konteks**: Menulis tangan `826` form dan tabel SQL secara manual rentan drift dan memakan waktu bertahun-tahun; sebaliknya, sistem dinamis murni tanpa tipe kuat berbahaya bagi logika buku besar dan HPP manufaktur.
- **Keputusan**:
  1. **Generator `countimo-codegen`** membangkitkan DDL PostgreSQL, metadata CRUD, dan skema Form/List UI secara otomatis untuk seluruh `826` DocType aktif.
  2. **Typed Domain Crates** ditulis manual dengan pengujian properti ketat untuk ~`78` DocType Submittable dan mesin kritis (`countimo-ledger`, `countimo-stock`, `countimo-manufacturing`, `countimo-coretax`).
- **Konsekuensi**: 100% entitas dapat dibuka, diisi, disimpan, dicari, dan dicetak dengan konsisten, sementara integritas uang dan stok dijamin *compile-time* oleh Rust.

### ADR-004: Per-Desktop LLM Orchestration dengan Server-Enforced Zero-Trust RBAC
- **Status**: Disetujui (`/grill-me` Q3 & Q4).
- **Konteks**: Server UMKM berspesifikasi ringan tidak sanggup menjalankan inferensi LLM berat untuk banyak karyawan sekaligus; namun setiap karyawan butuh AI Agent yang patuh batas hak akses.
- **Keputusan**: Konfigurasi provider LLM dan *agent loop* berjalan di **Desktop Client masing-masing PC** (mendukung Cloud API ringan maupun Ollama lokal), sedangkan **seluruh eksekusi tool data dan pencatatan audit `Flow Run` dieksekusi & divalidasi di Server Rust memakai token sesi akun karyawan**.
- **Konsekuensi**: Beban inferensi AI di server UMKM = **0%**; setiap percobaan bypass dari sisi client langsung diblokir oleh RBAC Server Rust.

### ADR-005: Presisi Desimal End-to-End (`rust_decimal` + `NUMERIC(21,9)`)
- **Status**: Disetujui.
- **Konteks**: `erpnext-harvest/` memiliki `768` field `Currency`, `613` field `Float`, dan `73` field `Percent`. Pembulatan biner IEEE-754 (`f64`) menyebabkan selisih Rp 0,01 yang membatalkan keseimbangan Neraca dan validasi XML CoreTax.
- **Keputusan**: Seluruh kalkulasi uang, pajak, kuantitas, dan biaya produksi memakai `rust_decimal::Decimal` di Rust, `NUMERIC(21,9)` di PostgreSQL, dan representasi string desimal di payload JSON API.
- **Konsekuensi**: Keseimbangan `SUM(debit) == SUM(credit)` terjamin mutlak secara matematis.

### ADR-006: Mesin Cetak Desktop Lokal & Ekspor Multi-Format
- **Status**: Disetujui.
- **Konteks**: `erpnext-harvest/raw/lists/Print Format.json` mencatat `72` Print Format (`63` Jinja, `9` JS) dan `205` Report.
- **Keputusan**: Menyediakan engine cetak terstruktur di Rust (template deklaratif -> PDF via **Typst / headless print renderer** + dukungan printer thermal ESC/POS 58/80mm untuk POS), ekspor `.xlsx` (`rust_xlsxwriter`), `.csv`, dan XML DJP CoreTax (`quick-xml` dengan validasi skema).
- **Konsekuensi**: Cetak faktur dan surat jalan cepat, offline-capable di sisi layout, dan tidak memerlukan instalasi `wkhtmltopdf` eksternal yang rentan error di Windows UMKM.

### ADR-007: Packaging Installer 1-Klik Lintas Platform untuk UMKM
- **Status**: Disetujui (`/grill-me` Q7).
- **Konteks**: UMKM tidak selalu memiliki tim DevOps untuk mengonfigurasi PostgreSQL, systemd, atau sertifikat TLS secara manual.
- **Keputusan**: Menyediakan dua paket rilis: (1) **Countimo Desktop Installer** (Tauri bundler `.msi`/`.exe`, `.deb`/`.AppImage`, `.dmg`) dan (2) **Countimo Server Installer** (Windows Service + PostgreSQL embedded/managed setup wizard & Linux package/Docker Compose).
- **Konsekuensi**: Instalasi di kantor UMKM dapat diselesaikan dalam < 10 menit oleh `Admin Server`.

### ADR-008: Kepatuhan Clean-Room & Isolasi Referensi `erpnext-harvest/`
- **Status**: Disetujui (`/grill-me` Q6).
- **Keputusan**: Memisahkan repositori spesifikasi (`erpnext-harvest/` sebagai referensi baca-saja) dari repositori kode sumber Countimo (`specs/`, `crates/`, `apps/`); melarang penyalinan file `.py`/`.js`/`.html`/`.po` dari ERPNext.
- **Konsekuensi**: Countimo aman secara hukum untuk lisensi komersial/proprietary UMKM.
