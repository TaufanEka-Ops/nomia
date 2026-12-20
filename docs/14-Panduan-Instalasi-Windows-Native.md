# 14 — Panduan Instalasi Windows Native (Fase 4)

Dokumen ini mencakup paket native Windows untuk **Countimo Server** dan **Countimo Desktop** (x64).
Status: konfigurasi, skrip build, wizard, dan service wrapper tersedia di repo. Artefak `.msi`/`.exe`
belum dibangun di host pengembangan Linux ini; build dan code-signing harus dijalankan di mesin
Windows/CI dengan prasyarat di bawah.

---

## 1. Countimo Server — Installer Windows (NSIS)

### Isi paket

- `countimo-server.exe` (release build)
- `specs\` (826 DocType)
- `countimo.env.example`
- `CountimoService.cs` (sumber Windows Service wrapper)
- `setup-wizard.ps1` (wizard pasca-instalasi)
- `uninstall.exe`

### Membangun installer

Prasyarat di mesin Windows:
- Rust toolchain MSVC (`x86_64-pc-windows-msvc`)
- NSIS (`makensis.exe` ada di `PATH`, mis. `choco install nsis`)
- Cache crate offline lengkap (skrip memakai `cargo build --offline`)

```powershell
scripts\package-server-windows.ps1
# lewati build binary bila sudah ada:
scripts\package-server-windows.ps1 -SkipBuild
```

Menghasilkan:

- `dist\windows\countimo-server_<versi>_x64-setup.exe`
- `dist\windows\countimo-server_<versi>_x64-setup.exe.sha256`

### Instalasi & wizard

1. Jalankan `countimo-server_<versi>_x64-setup.exe` sebagai Administrator.
   Installer memasang ke `C:\Program Files\Countimo Server`.
2. Di halaman akhir, pilih menjalankan **Wizard Setup** (`setup-wizard.ps1`).
3. Wizard akan:
   - membuat `C:\ProgramData\Countimo\{backups,logs}` dan `countimo.env`;
   - mendeteksi PostgreSQL lokal (`psql.exe` di `PATH` atau `C:\Program Files\PostgreSQL\*\bin`),
     membuat role `countimo` + database `countimo_dev` dengan password acak, lalu menulis
     `DATABASE_URL` ke `countimo.env` (bila PostgreSQL tidak terdeteksi, wizard meminta
     `DATABASE_URL` manual atau menampilkan panduan);
   - menanyakan **mode akses**: Lokal (`127.0.0.1:8443`), LAN (`0.0.0.0:8443`), Tunnel Online
     `cloudflared` (menulis `cloudflared-countimo.yml`), atau Tailscale (menulis
     `tailscale-command.txt`);
   - membangun `CountimoService.exe` dari `CountimoService.cs` memakai `csc.exe` .NET Framework 4
     lalu mendaftarkan **Windows Service** `CountimoServer` (start otomatis, recovery restart);
   - menjalankan `countimo-server doctor`, `migrate` (backup otomatis sebelum migrasi), dan
     `bootstrap --issue-token --token-file C:\ProgramData\Countimo\setup_token.txt`;
   - memulai service `CountimoServer`.

### Membuat akun Admin Server pertama

Bootstrap Tier 0 sengaja hanya bisa dari loopback (`127.0.0.1` / `::1`):

1. Buka **Countimo Desktop** di PC server yang sama.
2. Pada layar Setup Awal Admin Server, tempel token dari
   `C:\ProgramData\Countimo\setup_token.txt`.
3. Isi username, password kuat, aktivasi 2FA TOTP, dan simpan 8 recovery codes.

### Perintah CLI server di Windows

Konfigurasi default dibaca dari `C:\ProgramData\Countimo\countimo.env` (atau `COUNTIMO_CONFIG`).

```powershell
cd "C:\Program Files\Countimo Server"
.\countimo-server.exe doctor
.\countimo-server.exe migrate
.\countimo-server.exe backup --out "C:\ProgramData\Countimo\backups"
.\countimo-server.exe restore --file <dump> --sha256 <hex> --yes
.\countimo-server.exe version
```

Catatan:
- `BackupManager` mencari `pg_dump.exe`/`pg_restore.exe` di `PATH` atau env
  `COUNTIMO_PG_DUMP_BIN`/`COUNTIMO_PG_RESTORE_BIN`. Service wrapper otomatis mencari lokasi
  instalasi PostgreSQL umum (`C:\Program Files\PostgreSQL\*\bin`) bila env belum diset.
- Log service ditulis ke `C:\ProgramData\Countimo\logs\service.log`.
- Uninstaller menghentikan dan menghapus service, tetapi mempertahankan data di
  `C:\ProgramData\Countimo`.

### Upgrade aman

1. Pasang installer versi baru (konfigurasi dan data di `ProgramData` dipertahankan; wizard dapat
   memakai ulang `DATABASE_URL` yang ada).
2. Jalankan `.\countimo-server.exe migrate` — backup otomatis dibuat bila ada migrasi tertunda.
3. Restart service: `Restart-Service CountimoServer`.

---

## 2. Countimo Desktop — Bundel Windows (MSI + NSIS)

Konfigurasi khusus Windows ada di `apps\desktop\src-tauri\tauri.windows.conf.json`:
target `msi` + `nsis`, NSIS `perMachine`, bahasa English + Indonesian, `upgradeCode` MSI tetap,
`digestAlgorithm` SHA-256 dan `timestampUrl` DigiCert.

### Build

Prasyarat di mesin Windows:
- Node.js/npm (`npm --prefix apps/desktop install`)
- Rust toolchain MSVC
- WebView2 Runtime (installer Tauri menangani bootstrap WebView2)
- WiX/NSIS akan diunduh otomatis oleh Tauri CLI bila belum ada di cache

```powershell
scripts\build-desktop-windows.ps1
# hanya MSI:
scripts\build-desktop-windows.ps1 -Bundles msi
```

Skrip menjalankan `typecheck`, `test`, `tauri build --bundles msi,nsis` dengan
`CARGO_NET_OFFLINE=true`, lalu menyalin artefak + `.sha256` ke `dist\windows\`.
Skrip juga menandatangani artefak updater (`.sig`) memakai `.secrets\countimo-updater.key` atau
`TAURI_SIGNING_PRIVATE_KEY` (lihat [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md)).

### Code-signing

Tanpa sertifikat, installer tetap terbangun tanpa tanda tangan. Untuk menandatangani:

```powershell
$env:COUNTIMO_WINDOWS_CERT_THUMBPRINT = "<SHA1 thumbprint sertifikat code-signing>"
scripts\build-desktop-windows.ps1
```

Skrip menggabungkan `certificateThumbprint` + `digestAlgorithm: sha256` + `timestampUrl` melalui
`tauri build --config`; `signtool.exe` menandatangani binary dan installer.

---

## 3. Belum Termasuk / Belum Diverifikasi

- Build artefak `.msi`/`.exe` dan signing belum dijalankan di host Linux ini; perlu dijalankan di
  Windows/CI dan hasilnya dilampirkan ke rilis.
- Bundel macOS (.dmg universal) dan Auto-Updater bertanda tangan tersedia di
  [15-Panduan-Instalasi-macOS.md](./15-Panduan-Instalasi-macOS.md) dan
  [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md).
- UAT lapangan UMKM dan rilis penuh v1.0.
