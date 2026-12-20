# 13 — Panduan Instalasi Linux Native (Fase 4)

Dokumen ini mencakup paket native Linux untuk **Countimo Server** dan konfigurasi bundel **Countimo Desktop**. Fokus Fase 4 saat ini: Linux native terlebih dahulu (Windows tersedia di [14-Panduan-Instalasi-Windows-Native.md](./14-Panduan-Instalasi-Windows-Native.md), macOS di [15-Panduan-Instalasi-macOS.md](./15-Panduan-Instalasi-macOS.md), auto-updater di [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md)).

---

## 1. Countimo Server — Paket `.deb`

### Membangun paket

```bash
scripts/package-server-deb.sh
```

Menghasilkan:

- `dist/linux/countimo-server_<versi>_<arsitektur>.deb`
- `dist/linux/countimo-server_<versi>_<arsitektur>.deb.sha256`

Prasyarat build: Rust toolchain, `dpkg-deb`, akses PostgreSQL 16 untuk pengujian.

Isi paket:

- `/usr/bin/countimo-server`
- `/usr/lib/countimo/specs` (826 DocType)
- `/lib/systemd/system/countimo-server.service`
- `/etc/countimo/countimo.env.example`
- `/usr/share/doc/countimo-server/README-linux.md`

### Instalasi

```bash
sudo apt install ./dist/linux/countimo-server_0.1.0_amd64.deb
sudoedit /etc/countimo/countimo.env
sudo -u countimo countimo-server doctor
sudo -u countimo countimo-server migrate
sudo -u countimo countimo-server bootstrap --issue-token
sudo systemctl start countimo-server
sudo systemctl status countimo-server
```

Catatan:
- `apt install` memasang dependensi `postgresql-client` dan `ca-certificates`; `postgresql` dipasang sebagai `Recommends` (default apt).
- `postinst` membuat user sistem `countimo`, direktori `/var/lib/countimo/{backups,logs}`, menyalin konfigurasi contoh bila `/etc/countimo/countimo.env` belum ada, lalu meng-`enable` service.
- Bila PostgreSQL lokal tersedia dan dapat dihubungi, `postinst` otomatis membuat role `countimo`, database `countimo_dev`, dan mengisi `DATABASE_URL` di `/etc/countimo/countimo.env` dengan password acak (berkas `0640 root:countimo`). Ini hanya dilakukan saat berkas konfigurasi baru dibuat; upgrade tidak menimpa konfigurasi yang sudah ada.
- Bila auto-provisioning tidak berjalan (mis. paket `postgresql` tidak terpasang atau layanan belum aktif), siapkan manual:
  ```bash
  sudo -u postgres createuser --pwprompt countimo
  sudo -u postgres createdb -O countimo countimo_dev
  ```
  lalu isi `DATABASE_URL=postgres://countimo:<password>@127.0.0.1:5432/countimo_dev` di `/etc/countimo/countimo.env`.
- Service tidak dijalankan otomatis sebelum `DATABASE_URL` diisi dan `migrate` dijalankan.

### Perintah CLI server

| Perintah | Fungsi |
|---|---|
| `countimo-server` / `serve` | Menjalankan server HTTP + scheduler |
| `doctor` | Memeriksa konfigurasi, spesifikasi, backup, koneksi DB, migrasi tertunda |
| `migrate` | Backup otomatis bila ada migrasi tertunda, lalu migrasi |
| `backup --out <dir>` | Backup PostgreSQL + checksum SHA-256 |
| `restore --file <dump> --sha256 <hex> --yes` | Verifikasi checksum lalu restore |
| `bootstrap ...` | One-time setup token / bootstrap Tier 0 (migrasi tetap didahului backup otomatis) |
| `version` | Menampilkan versi |

### Konfigurasi

Urutan prioritas: environment proses > `/etc/countimo/countimo.env` (atau `COUNTIMO_CONFIG`) > default.

| Variabel | Default | Keterangan |
|---|---|---|
| `DATABASE_URL` | dev lokal | Koneksi PostgreSQL |
| `COUNTIMO_SPECS_DIR` | `specs` | Direktori spesifikasi |
| `COUNTIMO_BIND` | `127.0.0.1:8443` | Alamat bind HTTP |
| `COUNTIMO_BACKUP_DIR` | `backups` | Direktori backup |
| `COUNTIMO_SCHEDULER_INTERVAL_SECS` | `60` | Interval scheduler (`0` nonaktif) |
| `COUNTIMO_BACKUP_BEFORE_MIGRATION` | `true` | Backup otomatis sebelum migrasi |
| `COUNTIMO_SETUP_TOKEN_FILE` | - | Berkas token bootstrap |
| `RUST_LOG` | `info` | Level log |

### Upgrade aman

1. Pasang `.deb` versi baru.
2. Jalankan `sudo -u countimo countimo-server migrate` → bila ada migrasi tertunda, server membuat backup lebih dulu; kegagalan backup membatalkan migrasi.
3. Restart service: `sudo systemctl restart countimo-server`.

---

## 2. Countimo Desktop — Bundel Linux

`apps/desktop/src-tauri/tauri.conf.json` diaktifkan untuk target Linux:

- `.deb` (dependensi WebKitGTK 4.1, GTK 3, AppIndicator)
- `.AppImage`

Build:

```bash
scripts/build-desktop-linux.sh
# atau hanya deb:
COUNTIMO_BUNDLES=deb scripts/build-desktop-linux.sh
```

Skrip menjalankan typecheck + tes frontend, membangun bundel dengan `CARGO_NET_OFFLINE=true`, lalu menyalin artefak ke `dist/linux/` beserta checksum `.sha256`:

- `dist/linux/Countimo_<versi>_<arch>.deb`
- `dist/linux/Countimo_<versi>_<arch>.AppImage`

Sejak auto-updater ditambahkan, skrip juga menandatangani artefak updater (`.sig`) memakai `.secrets/countimo-updater.key` atau `TAURI_SIGNING_PRIVATE_KEY` (lihat [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md)).

Prasyarat pada mesin build:
- Node.js/npm + `npm --prefix apps/desktop install` (menyediakan Tauri CLI lokal `@tauri-apps/cli`)
- Rust toolchain + cache crate offline yang lengkap
- `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`
- `dpkg-deb` dan `pkg-config`

Catatan offline:
- Crate `version-compare` 0.2.1 disertakan di `apps/desktop/src-tauri/vendor/version-compare` dan dipasang lewat `[patch.crates-io]` agar `cargo --offline` tidak membutuhkan entri indeks crates.io.
- Build `.AppImage` pertama kali mengunduh `AppRun`/`linuxdeploy` ke cache Tauri (`~/.cache/tauri`); setelah cache tersedia, build dapat berjalan offline.

**Status jujur saat ini:** bundel desktop Linux x86_64 sudah terbangun dan diverifikasi (`Countimo_0.1.0_amd64.deb` ~7.1 MiB dan `Countimo_0.1.0_amd64.AppImage` ~93.9 MiB). Konfigurasi & skrip paket Windows tersedia di [14-Panduan-Instalasi-Windows-Native.md](./14-Panduan-Instalasi-Windows-Native.md), bundel macOS di [15-Panduan-Instalasi-macOS.md](./15-Panduan-Instalasi-macOS.md), dan auto-updater bertanda tangan di [16-Sistem-Auto-Updater.md](./16-Sistem-Auto-Updater.md).

---

## 3. Belum Termasuk pada Increment Ini

- Build artefak installer Windows (konfigurasi & skrip ada di docs/14; perlu build/signing di Windows).
- Build artefak DMG macOS (konfigurasi & skrip ada di docs/15; perlu build/signing/notarization di Mac).
- Hosting manifest updater `latest.json` dan uji alur update lintas-versi (lihat docs/16).
- Paket RPM/Fedora.
- UAT lapangan UMKM dan rilis penuh v1.0.
