# Countimo — Aplikasi ERP Desktop UMKM Indonesia

**Countimo** adalah sistem ERP desktop berbasis **Rust (Tauri v2 + Axum + PostgreSQL 16)** dan **React/TypeScript** bergaya visual *Botanical Sage & Warm Alabaster*, dirancang khusus untuk **UMKM Indonesia** (prioritas manufaktur/produksi, dagang, jasa, serta kepatuhan pajak DJP CoreTax) dengan antarmuka **100% Bahasa Indonesia** dan **AI Agent Per-Desktop Zero-Trust**.

> **Kepatuhan Clean-Room (`ADR-008`)**: Seluruh spesifikasi di `specs/`, crate Rust di `crates/`, dan antarmuka desktop di `apps/desktop/` ditulis baru dari nol tanpa menyalin kode sumber berlisensi GPL/AGPL. Audit lisensi dependensi Rust ditegakkan lewat [`deny.toml`](./deny.toml).

---

## Arsitektur Monorepo (Status: Fase 0 Gate Passed — `v0.1.0-phase-0`)

```text
countimo/
├── docs/                           # 12 dokumen SDLC + indeks (README.md, docs/01..12)
├── specs/                          # Spesifikasi Clean-Room JSON (50 DocType Spike + 71 glosarium ID)
├── migrations/                     # Migrasi PostgreSQL 16 deterministik dari countimo-codegen
├── crates/
│   ├── countimo-types/             # Money/Quantity/Percent (rust_decimal), DocStatus, DoctypeSlug
│   ├── countimo-metadata/          # 41 FieldType, SafeExpr AST (tanpa eval()), MetadataRegistry
│   ├── countimo-codegen/           # Generator deterministik -> DDL PostgreSQL, manifest Rust, UI Schema JSON
│   └── countimo-server/            # Self-hosted server Axum + SQLx PostgreSQL 16 (Spike Mode Fase 0)
└── apps/
    └── desktop/                    # Tauri v2 + React 19 + Vite + Tailwind v4 + TanStack Table + Framer Motion
```

Untuk peta lengkap arsitektur, roadmap Fase 0–4, dan sistem desain visual, lihat [docs/README.md](./docs/README.md).

---

## Menjalankan Lingkungan Pengembangan (Fase 0)

1. **Nyalakan PostgreSQL 16 lokal (Podman)**:
   ```bash
   podman compose -f compose.dev.yaml up -d
   ```
2. **Validasi & jalankan tes Rust**:
   ```bash
   cargo run --offline -p countimo-codegen -- --specs-dir specs --out-root . check
   DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo test --workspace
   ```
3. **Jalankan server & desktop client**:
   ```bash
   # Terminal 1 — Countimo Server (127.0.0.1:8443)
   DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev cargo run -p countimo-server

   # Terminal 2 — Frontend / Desktop Vite (http://localhost:1420)
   npm --prefix apps/desktop run dev
   ```
