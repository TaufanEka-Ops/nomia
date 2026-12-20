# 15 — Panduan Bundel macOS (Fase 4)

Dokumen ini mencakup paket desktop macOS untuk **Countimo Desktop** dalam satu berkas
`Countimo_<versi>_universal.dmg` yang dapat berjalan di Mac Apple Silicon (`aarch64`) maupun
Intel (`x86_64`).

Status: konfigurasi dan skrip build sudah tersedia di repo. Artefak `.dmg` belum dibangun/diuji
di host pengembangan Linux ini; build, tanda tangan, dan notarization harus dijalankan di Mac
atau CI macOS.

---

## 1. Cakupan

- **Countimo Desktop (macOS)**: bundel `.app` + `.dmg` universal (`aarch64` + `x86_64`).
- **Countimo Server**: belum ada installer macOS native (server resmi dipaketkan untuk Linux dan
  Windows). Server tetap dapat dijalankan dari source Rust di macOS bila diperlukan.

---

## 2. Prasyarat build (di Mac)

- macOS dengan Xcode Command Line Tools (`xcode-select --install`)
- Node.js/npm + `npm --prefix apps/desktop install`
- Rust toolchain + kedua target:
  ```bash
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  ```
- Cache crate offline lengkap (build memakai `CARGO_NET_OFFLINE=true`)

---

## 3. Membangun DMG

```bash
scripts/build-desktop-macos.sh
```

Skrip akan:
1. memeriksa bahwa berjalan di macOS dan kedua target Rust tersedia;
2. menjalankan `typecheck` + tes frontend;
3. membangun bundel Tauri dengan target `universal-apple-darwin` (`app,dmg`);
4. menyalin DMG + checksum `.sha256` ke `dist/macos/`.

Skrip juga menandatangani artefak updater (`.sig`) memakai `.secrets/countimo-updater.key` atau
`TAURI_SIGNING_PRIVATE_KEY` (lihat [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md)).

Prasyarat minimal macOS: `tauri.macos.conf.json` menetapkan `minimumSystemVersion` 10.15.

---

## 4. Tanda Tangan Digital & Notarization (opsional, disarankan)

Tanpa sertifikat Apple, DMG tetap dibuat tetapi belum ditandatangani/di-notarize sehingga
pengguna perlu membuka aplikasi lewat klik kanan → **Open** atau izin **System Settings → Privacy
& Security** (tidak disarankan untuk distribusi luas).

Untuk distribusi resmi, siapkan sertifikat **Developer ID Application** lalu set environment
berikut sebelum menjalankan skrip (nama variabel standar Tauri):

| Variabel | Isi |
|---|---|
| `APPLE_CERTIFICATE` | sertifikat `.p12` dalam base64 |
| `APPLE_CERTIFICATE_PASSWORD` | password sertifikat `.p12` |
| `APPLE_SIGNING_IDENTITY` | nama identitas sertifikat, mis. `Developer ID Application: ...` |
| `APPLE_ID` | Apple ID untuk notarization |
| `APPLE_PASSWORD` | app-specific password Apple ID |
| `APPLE_TEAM_ID` | Team ID Apple Developer |

Bila variabel tersebut tersedia, Tauri menandatangani `.app`, membuat DMG, lalu mengirimkannya
untuk notarization dan stapling.

---

## 5. Instalasi di Mac pengguna

1. Buka `Countimo_<versi>_universal.dmg`.
2. Seret ikon **Countimo** ke folder **Applications**.
3. Jalankan Countimo dari Applications.
4. Arahkan aplikasi ke alamat server Countimo (mis. `http://127.0.0.1:8443` bila server berada di
   Mac yang sama, atau alamat LAN/Tunnel kantor).

---

## 6. Belum Termasuk / Belum Diverifikasi

- Build artefak `.dmg`, code-signing, dan notarization belum dijalankan di host Linux ini; perlu
  dijalankan di Mac/CI dan hasilnya dilampirkan ke rilis.
- Auto-Updater bertanda tangan tersedia di [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md).
- UAT lapangan UMKM dan rilis penuh v1.0.
