# 16 — Auto-Updater Desktop Bertanda Tangan (Fase 4)

Dokumen ini menjelaskan pembaruan otomatis aplikasi **Countimo Desktop** yang memakai
`tauri-plugin-updater` resmi dengan verifikasi tanda tangan digital (minisign/Ed25519).

---

## 1. Cara Kerja Singkat

1. Di menu **Pengaturan → Pengalaman → Pembaruan Aplikasi**, pengguna menekan **Periksa Pembaruan**.
2. Aplikasi membaca manifest `latest.json` dari endpoint yang dikonfigurasi
   (`https://updates.countimo.id/latest.json` di `apps/desktop/src-tauri/tauri.conf.json`).
3. Bila versi di manifest lebih baru, aplikasi menampilkan versi & catatan rilis, lalu pengguna
   menekan **Pasang Pembaruan**.
4. Aplikasi mengunduh paket, mencocokkan **tanda tangan digital** dengan public key yang tertanam
   di aplikasi. Paket yang tidak cocok/tidak bertanda tangan ditolak.
5. Setelah terpasang:
   - **Windows**: installer NSIS/MSI dijalankan otomatis lalu aplikasi keluar.
   - **Linux/macOS**: aplikasi diminta mulai ulang untuk memakai versi baru.
6. Saat server di-restart/upgrade, `countimo-server serve`/`migrate` tetap membuat **backup
   PostgreSQL otomatis** sebelum menjalankan migrasi skema yang tertunda.

---

## 2. Kunci Tanda Tangan

- Kunci privat: `.secrets/countimo-updater.key` (sudah dibuat; **tidak masuk git** karena
  `.secrets/` ada di `.gitignore`).
- Kunci publik: sudah tertanam di `apps/desktop/src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).

> **Penting untuk Bos:** simpan cadangan berkas `.secrets/countimo-updater.key` di tempat aman.
> Jika berkas ini hilang, kita tidak bisa lagi menandatangani pembaruan untuk aplikasi yang sudah
> beredar (aplikasi lama hanya percaya kunci yang sama).

Kunci dapat diberi password (disarankan untuk produksi):

```bash
apps/desktop/node_modules/.bin/tauri signer generate -w .secrets/countimo-updater.key -p "<password>"
```

Jika kunci dibuat ulang, ganti `plugins.updater.pubkey` di `tauri.conf.json` dengan isi
`.secrets/countimo-updater.key.pub` dan rilis ulang aplikasi.

Variabel lingkungan yang dipakai saat build:
- `TAURI_SIGNING_PRIVATE_KEY` — isi kunci privat atau path berkas (skrip build otomatis memakai
  `.secrets/countimo-updater.key` bila variabel belum diset).
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — password kunci (opsional; bisa dari
  `.secrets/countimo-updater.key.password`).

---

## 3. Build Rilis & Publikasi Manifest

1. Naikkan `version` di `apps/desktop/src-tauri/tauri.conf.json` (dan `package.json` desktop).
2. Bangun paket di platform yang dituju (skrip otomatis menghasilkan artefak updater + `.sig`):
   - Linux: `scripts/build-desktop-linux.sh`
   - Windows: `scripts\build-desktop-windows.ps1`
   - macOS: `scripts/build-desktop-macos.sh`
3. Buat manifest dan kumpulkan artefak bertanda tangan:
   ```bash
   node scripts/generate-update-manifest.mjs \
     --base-url https://updates.countimo.id \
     --notes "Perbaikan dan fitur baru"
   ```
   Hasil: `dist/updates/latest.json` + salinan artefak updater dan berkas `.sig`.
4. Unggah seluruh isi `dist/updates/` ke hosting yang melayani `https://updates.countimo.id/`.
5. Uji: jalankan versi lama, buka Pengaturan → Periksa Pembaruan → Pasang Pembaruan.

Format `latest.json` (format statis Tauri updater):

```json
{
  "version": "0.1.0",
  "notes": "Catatan rilis",
  "pub_date": "2026-12-20T00:00:00.000Z",
  "platforms": {
    "linux-x86_64-appimage": { "signature": "<isi .sig>", "url": "https://.../Countimo_0.1.0_amd64.AppImage.tar.gz" },
    "windows-x86_64-nsis": { "signature": "<isi .sig>", "url": "https://.../Countimo_0.1.0_x64-setup.exe.zip" },
    "darwin-aarch64": { "signature": "<isi .sig>", "url": "https://.../Countimo_0.1.0_universal.app.tar.gz" },
    "darwin-x86_64": { "signature": "<isi .sig>", "url": "https://.../Countimo_0.1.0_universal.app.tar.gz" }
  }
}
```

Ganti endpoint di `apps/desktop/src-tauri/tauri.conf.json` bila domain hosting berbeda.

---

## 4. Status & Keterbatasan

- Plugin updater, perintah Tauri (`check_desktop_update`, `install_desktop_update`,
  `restart_desktop_app`), panel Pengaturan, skrip manifest, dan tanda tangan build sudah ditambahkan.
- **Sudah diverifikasi di Linux**: `scripts/build-desktop-linux.sh` menghasilkan
  `Countimo_0.1.0_amd64.deb` + `.sig` dan `Countimo_0.1.0_amd64.AppImage` + `.sig`, lalu
  `scripts/generate-update-manifest.mjs` berhasil membuat `latest.json` dengan tanda tangan nyata.
- Hosting `https://updates.countimo.id` belum disediakan di repo ini; endpoint masih perlu diarahkan
  ke hosting statis yang melayani `latest.json` + artefak.
- Alur pembaruan lintas-versi (versi lama → versi baru) belum diuji end-to-end karena membutuhkan
  hosting manifest dan dua rilis bertanda tangan; build Windows/macOS juga belum dijalankan di
  host Linux ini.
