# 18 — Checklist Gerbang Rilis v1.0

Dokumen ini merangkum syarat yang wajib selesai sebelum Countimo dipublikasikan sebagai
**v1.0.0**. Versi aplikasi saat ini masih **0.1.0** dan belum dinaikkan sampai UAT lapangan
selesai serta checklist ini tuntas.

Sumber kriteria: `docs/10-Rencana-Pengujian-dan-Jaminan-Kualitas.md` §3 dan
`docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md` Fase 4.

---

## A. Gerbang Otomatis (bisa dijalankan berulang)

Jalankan:

```bash
scripts/release-readiness.sh
```

| No | Pemeriksaan | Status |
|---:|---|---|
| A1 | Clean-room: `git ls-files erpnext-harvest/` = 0 | ☐ |
| A2 | `countimo-codegen check`: 826/826 DocType, 0 drift | ☐ |
| A3 | `cargo fmt --all -- --check` | ☐ |
| A4 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | ☐ |
| A5 | `cargo test --offline --workspace` (dengan `DATABASE_URL`) | ☐ |
| A6 | `cargo check --offline --locked --manifest-path apps/desktop/src-tauri/Cargo.toml` | ☐ |
| A7 | Desktop: `npm run typecheck`, `npm run test`, `npm run build` | ☐ |

---

## B. Paket & Tanda Tangan

| No | Item | Status |
|---:|---|---|
| B1 | Linux: `countimo-server_<versi>_amd64.deb` + `.sha256` | ☐ |
| B2 | Linux: `Countimo_<versi>_amd64.deb` & `.AppImage` + `.sig` | ☐ |
| B3 | Windows: `countimo-server_<versi>_x64-setup.exe` + `.sha256` (dibangun di Windows) | ☐ |
| B4 | Windows: `Countimo_<versi>_x64_en-US.msi` & `_x64-setup.exe` + `.sig`, code-signed | ☐ |
| B5 | macOS: `Countimo_<versi>_universal.dmg` + `.sig`, code-signed & notarized | ☐ |
| B6 | Kunci privat updater `.secrets/countimo-updater.key` dibackup aman | ☐ |
| B7 | Manifest `latest.json` dihasilkan & diunggah ke hosting (`updates.countimo.id` atau domain lain) | ☐ |

---

## C. UAT & Uji Manual

Ikuti `docs/17-Panduan-UAT-Lapangan-UMKM.md`:

| No | Item | Status |
|---:|---|---|
| C1 | Skenario A (Dagang/Toko) lulus | ☐ |
| C2 | Skenario B (Manufaktur) lulus | ☐ |
| C3 | Backup & restore penuh (checksum cocok, saldo Neraca identik) | ☐ |
| C4 | Install bersih di Windows 10/11 | ☐ |
| C5 | Install bersih di Linux (Ubuntu/Arch) | ☐ |
| C6 | Install desktop di macOS | ☐ |
| C7 | Koneksi LAN kantor & Tunnel Online | ☐ |
| C8 | Update antar-versi bertanda tangan (end-to-end) | ☐ |
| C9 | RAM server idle < 256 MB & target PC 4 GB tercapai / disetujui | ☐ |
| C10 | Lembar temuan UAT ditutup semua / disetujui pemilik | ☐ |

### Catatan NFR yang perlu keputusan
- **NFR-002** menargetkan installer desktop < 35 MB. Per build Linux: `.deb` ~8 MB (memenuhi),
  `.AppImage` ~94 MB karena membawa pustaka WebKit (belum memenuhi). Perlu keputusan: terima
  sebagai catatan (AppImage memang bundle pustaka), atau evaluasi target ukuran.
- **NFR-001** (RAM server) diukur di UAT dan benchmark terpisah.

---

## D. Langkah Rilis v1.0.0 (setelah A–C lulus)

1. Naikkan versi ke `1.0.0` di:
   - `Cargo.toml` (`[workspace.package] version`)
   - `apps/desktop/package.json` dan lock bila perlu
   - `apps/desktop/src-tauri/Cargo.toml`
   - `apps/desktop/src-tauri/tauri.conf.json`
2. Jalankan `scripts/release-readiness.sh` hingga semua **PASS**.
3. Bangun paket final bertanda tangan di tiap platform
   (`scripts/package-server-deb.sh`, `scripts/build-desktop-linux.sh`,
   `scripts/package-server-windows.ps1`, `scripts/build-desktop-windows.ps1`,
   `scripts/build-desktop-macos.sh`).
4. Buat manifest updater:
   `node scripts/generate-update-manifest.mjs --base-url <URL-hosting> --notes "Rilis v1.0.0 ..."`.
5. Unggah artefak + `.sig` + `latest.json` ke hosting pembaruan.
6. Perbarui `CHANGELOG.md` entri `v1.0.0`, buat tag rilis `v1.0.0` di git, dan simpan
   arsip checksum rilis.

> **Penting:** jangan mempublikasikan sebagai v1.0.0 sebelum bagian C (UAT & uji manual) selesai
> dan ditandatangani.
