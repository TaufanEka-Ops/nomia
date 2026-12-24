# Countimo — Aplikasi ERP Desktop UMKM Indonesia

**Countimo** adalah sistem ERP desktop berbasis **Rust (Tauri v2 + Axum + PostgreSQL 16)** dan **React/TypeScript** dengan sistem desain **TailAdmin React v2** (`Outfit` + `recharts`, mode terang & gelap), dirancang khusus untuk **UMKM Indonesia** (manufaktur/produksi, dagang, jasa, serta kepatuhan pajak DJP CoreTax) dengan antarmuka **100% Bahasa Indonesia** dan **AI Agent Per-Desktop Zero-Trust**.

> **Panduan Kontributor / Agent**: Lihat [`AGENTS.md`](./AGENTS.md) untuk perintah harian, aturan clean-room, dan arsitektur singkat.

> **Kepatuhan Clean-Room (`ADR-008`)**: Seluruh spesifikasi di `specs/`, crate Rust di `crates/`, dan antarmuka desktop di `apps/desktop/` ditulis baru dari nol tanpa menyalin kode sumber berlisensi GPL/AGPL. Audit lisensi dependensi Rust ditegakkan lewat [`deny.toml`](./deny.toml).

---

## Arsitektur Monorepo (Status: Fase 4 QA Hardening — `v0.1.0`)

- **UI/UX**: Shell **TailAdmin React v2** (`AppSidebar` collapsible + `AppHeader` sticky + `BerandaDashboard` berbasis `recharts`, ekspor CSV laporan dengan UTF-8 BOM & proteksi formula).
- **Autentikasi & Pairing PC Klien**: Admin Server (Tier 0) menerbitkan **Kode Registrasi berkuota (`CT-XXXX-XXXX`)**; komputer klien mendaftar sekali (mengikat *Ed25519 Device Key* secara atomik), lalu login harian cukup **Username & Password** (2FA TOTP hanya bila diaktifkan per akun).

```text
countimo/
├── GLOSSARY.md                     # Kamus domain & terminologi terkunci
├── docs/                           # 12 dokumen SDLC + docs/adr/0001..0003
├── specs/                          # 826 DocType aktif + index.json, rbac/ (52 Role, 5 Role Profile, Custom DocPerm, Tier Presets), navigation/ (24 Sidebar, 26 Workspace), i18n/ (71 glosarium ID)
├── migrations/                     # Migrasi PostgreSQL 16 deterministik (0001..0043)
├── crates/
│   ├── countimo-types/             # Money/Quantity/Percent (rust_decimal), DocStatus, DoctypeSlug
│   ├── countimo-metadata/          # 41 FieldType, SafeExpr AST (tanpa eval()), MetadataRegistry
│   ├── countimo-rbac/              # Auth Argon2id/Ed25519 JWT/Device Binding, SessionGate, PolicyGate 5-Tier/52 Role, Hybrid PG RLS
│   ├── countimo-agent-core/        # Orchestrator LLM per-desktop, 25 Flow Tools, UntrustedDataFence, 24 ekstraktor, Sandboxed UiBridge
│   ├── countimo-codegen/           # Generator deterministik -> DDL PostgreSQL, manifest Rust, skema UI
│   ├── countimo-server/            # Server Axum + SQLx PG16 (Admin Server Tier 0, Nested-Set Tree, fetch_from, AI Zero-Trust Gate, lifecycle & rute domain Fase 2)
│   ├── countimo-ledger/            # LedgerEngine double-entry, laporan keuangan & proptest 10k
│   ├── countimo-stock/             # StockEngine FIFO/Moving Average, anti-oversell & posting GL
│   ├── countimo-manufacturing/     # BOM DAG, Job Card costing & engine HPP
│   ├── countimo-coretax/           # Engine pajak, alokasi NSFP, export & validasi XML V1 DJP
│   └── countimo-print/             # Pipeline cetak pure-Rust (PDF, ESC/POS, XLSX/CSV, HTML)
└── apps/
    └── desktop/                    # Tauri v2 + OS Keyring + Rust countimo-agent-core bridge + React 19 TailAdmin v2 (Auth/Registrasi Kode, Admin Server Console, Dashboard, AI Computer Use)
```

Untuk peta lengkap arsitektur, roadmap Fase 0–4, dan sistem desain visual, lihat [docs/README.md](./docs/README.md).

---

## UAT & Kesiapan Rilis (Fase 4)

- Panduan uji lapangan UMKM: [docs/17-Panduan-UAT-Lapangan-UMKM.md](./docs/17-Panduan-UAT-Lapangan-UMKM.md)
- Checklist rilis v1.0: [docs/18-Checklist-Rilis-v1.0.md](./docs/18-Checklist-Rilis-v1.0.md)
- Cek gerbang otomatis kesiapan rilis:
  ```bash
  DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev scripts/release-readiness.sh
  ```

---

## Auto-Updater Desktop (Fase 4)

Panduan lengkap ada di [docs/16-Sistem-Auto-Updater.md](./docs/16-Sistem-Auto-Updater.md).

- Panel **Pengaturan → Pengalaman → Pembaruan Aplikasi** memeriksa, mengunduh, dan memasang pembaruan bertanda tangan (`tauri-plugin-updater`).
- Skrip build Linux/Windows/macOS otomatis menandatangani artefak updater memakai `.secrets/countimo-updater.key` (atau `TAURI_SIGNING_PRIVATE_KEY`).
- Buat manifest rilis:
  ```bash
  node scripts/generate-update-manifest.mjs --base-url https://updates.countimo.id --notes "Catatan rilis"
  ```


---

## macOS (Fase 4)

Panduan lengkap ada di [docs/15-Panduan-Instalasi-macOS.md](./docs/15-Panduan-Instalasi-macOS.md).

```bash
# Bangun DMG universal (Apple Silicon + Intel) di macOS
scripts/build-desktop-macos.sh
```


---

## Windows Native (Fase 4)

Panduan lengkap ada di [docs/14-Panduan-Instalasi-Windows-Native.md](./docs/14-Panduan-Instalasi-Windows-Native.md).

```powershell
# Bangun installer server Windows (butuh Rust MSVC + NSIS)
scripts\package-server-windows.ps1

# Bangun bundle desktop Windows (MSI + NSIS)
scripts\build-desktop-windows.ps1

# Code-signing opsional
$env:COUNTIMO_WINDOWS_CERT_THUMBPRINT = "<SHA1 thumbprint sertifikat>"
scripts\build-desktop-windows.ps1
```


---

## Linux Native (Fase 4)

Panduan lengkap ada di [docs/13-Panduan-Instalasi-Linux-Native.md](./docs/13-Panduan-Instalasi-Linux-Native.md).

```bash
# Bangun paket .deb server
scripts/package-server-deb.sh

# Perintah server setelah instalasi
countimo-server doctor
countimo-server migrate
countimo-server backup --out /var/lib/countimo/backups
countimo-server restore --file <dump> --sha256 <hex> --yes

# Bangun bundle desktop Linux (butuh Tauri CLI + dependensi WebKitGTK)
scripts/build-desktop-linux.sh
```


---

## Menjalankan Lingkungan Pengembangan (Fase 2)

1. **Nyalakan PostgreSQL 16 lokal (Podman)**:
   ```bash
   podman compose -f compose.dev.yaml up -d
   ```
2. **Validasi Clean-Room, generator skema, lisensi, & tes penuh**:
   ```bash
   cargo run --offline -p countimo-codegen -- --specs-dir specs --out-root . check
   cargo deny --offline --target x86_64-unknown-linux-gnu check licenses
   DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo test --offline --workspace
   # Jika pg_dump/pg_restore host ber-versi 17.x sementara server PG16, paksa backend container:
   # COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump COUNTIMO_PG_RESTORE_BIN=/nonexistent/pg_restore
   cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --offline
   npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop run test && npm --prefix apps/desktop run build
   ```
3. **Jalankan server, bootstrap Tier 0 (inisialisasi pertama), & desktop client**:
   ```bash
   # Terminal 1 — Countimo Server (127.0.0.1:8443)
   # Saat setup pertama pada loopback, gunakan wizard Bootstrap Tier 0 atau jalankan:
   # DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo run -p countimo-server -- bootstrap
   DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo run -p countimo-server

   # Terminal 2 — Frontend / Desktop Vite (http://localhost:1420)
   npm --prefix apps/desktop run dev
   ```
