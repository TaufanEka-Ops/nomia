# 19 — Quick Start Demo (`v0.1.0-demo`)

Panduan ringkas 1 halaman untuk menjalankan demo **Nomia** (*ERP Software for Your Business*) di Linux menggunakan bundel terbaru `v0.1.0-demo`.

## 1. Artefak Linux (`dist/linux/`)

- **Server**: `countimo-server_0.1.0_amd64.deb` (+ `.sha256`)
- **Desktop**: `Nomia_0.1.0_amd64.deb` (+ `.sha256`)
- **Desktop Portable**: `Nomia_0.1.0_amd64.AppImage` (+ `.sha256`)

Verifikasi integritas sebelum pemasangan:

```bash
cd dist/linux
sha256sum -c countimo-server_0.1.0_amd64.deb.sha256
sha256sum -c Nomia_0.1.0_amd64.deb.sha256
sha256sum -c Nomia_0.1.0_amd64.AppImage.sha256
```

## 2. Pasang & Jalankan PC Server

```bash
sudo apt install ./dist/linux/countimo-server_0.1.0_amd64.deb
sudo -u countimo countimo-server doctor
sudo -u countimo countimo-server migrate
sudo -u countimo countimo-server bootstrap --issue-token
sudo systemctl start countimo-server
```

Atau jalankan langsung mode pengembangan dengan PostgreSQL 16 (`127.0.0.1:5433`):

```bash
DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev \
  ./target/release/countimo-server serve
```

## 3. Pasang Desktop & Setup Perusahaan (PC Server)

```bash
sudo apt install ./dist/linux/Nomia_0.1.0_amd64.deb
# atau jalankan AppImage:
chmod +x ./dist/linux/Nomia_0.1.0_amd64.AppImage && ./dist/linux/Nomia_0.1.0_amd64.AppImage
```

1. Login sebagai akun Tier 0 (**Admin Server**).
2. Buka **Setelan → Setup Perusahaan** (`CompanySetupStudio`).
3. Pilih salah satu dari **5 Quick Preset** industri (atau sesuaikan modul, penomoran `{YYYY}/{ROMAN_MM}/{####}`, dan profil form ringkas), lalu simpan.
4. Buka konsol Admin Server dan buat kode registrasi unik **`CT-XXXX-XXXX`** untuk PC Klien.

## 4. Hubungkan PC Klien

1. Buka aplikasi **Nomia** di PC Klien → pilih mode **PC Klien**.
2. Masukkan alamat server (`http://<IP-Server>:8443`), kode registrasi **`CT-XXXX-XXXX`**, dan data akun.
3. Setelah registrasi Ed25519 selesai, layar **Live Sync** otomatis menarik konfigurasi perusahaan, modul aktif, dan format penomoran dari server.

## 5. Skenario Demo Cepat (5 Menit)

1. **Beranda**: tinjau 4 tab (`Ringkasan | Penjualan | Pembelian | Persediaan`).
2. **Transaksi Ringkas**: buat `Pesanan Pembelian` → `Penerimaan Barang` (isi *No. Surat Jalan Pemasok*) → `Surat Jalan` (tampilan operasional tanpa clutter pajak).
3. **Produksi**: buka **Tracking Produksi** untuk melihat status SPK.
4. **Cetak Dokumen**: pratinjau HTML/PDF dari halaman dokumen atau ubah tata letak di **Desainer Format Dokumen**.
5. **Pajak & CoreTax**: buka tab **Pajak & CoreTax** (7 tab) untuk referensi NPWP/NSFP/XML.

## 6. Batasan Demo `v0.1.0-demo`

- Belum termasuk installer bertanda tangan untuk **Windows** dan **macOS** (target rilis penuh `v1.0.0`).
- `security.csp` di `tauri.conf.json` (`null`) dan endpoint updater (`https://updates.countimo.id/latest.json`) masih konfigurasi pra-produksi.
- Fitur **AI Vision Print Format Helper** dan **Manual Book Visual PDF** dijadwalkan di backlog Issue `#9`.
