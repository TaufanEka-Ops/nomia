# 17 — Panduan UAT Lapangan UMKM & Checklist Rilis v1.0

Dokumen ini adalah panduan **UAT Lapangan UMKM** (Uji Terima Pengguna) untuk Fase 4.
Isinya dibuat sederhana agar bisa dipakai tester di lapangan (pemilik toko/pabrik kecil,
admin, atau staf) tanpa perlu mengerti istilah teknis.

> **Konsep penting:** UAT adalah uji coba pakai sistem seperti pekerjaan sehari-hari.
> Kita mencatat apa yang berhasil dan apa yang gagal. Bila ada yang gagal, catat di
> **Lembar Temuan** di bagian akhir dokumen ini.

---

## 1. Alat & Persiapan

### Perangkat minimum
- 1 PC server (disarankan RAM 4 GB, Windows 10/11 atau Linux) dengan Countimo Server terpasang
  dan berjalan (`docs/13` untuk Linux, `docs/14` untuk Windows).
- 1 PC/klien dengan Countimo Desktop terpasang (Windows/Linux/macOS).
- Jaringan LAN (atau Tunnel Online seperti `cloudflared` / Tailscale bila ingin diuji).

### Data awal
1. Buka **Countimo Desktop** di PC server (harus lewat `127.0.0.1` untuk setup pertama).
2. Selesaikan **Setup Awal Admin Server**: tempel token dari `setup_token.txt`,
   buat username/password, aktifkan 2FA TOTP, simpan 8 recovery code.
3. Buka **Konsol Admin Server → tab Akun & Tier**:
   - Isi kolom **Perusahaan Diizinkan** dengan nama perusahaan uji, misalnya `PT UAT Sejahtera`.
   - Klik **Siapkan Data Contoh (COA PSAK, Pajak, Cetak)**. Ini otomatis menyiapkan
     bagan akun, template pajak, format cetak, dan pengetahuan dasar.
   - Buat akun uji yang dibutuhkan, misalnya:
     - `admin_ops` (Tier 1 — Admin Operasional)
     - `staf_gudang` (Tier 3 — Staf Operasional)
     - `kasir` (Tier 3 — Staf Operasional)
4. Catat nama perusahaan uji: `____________________________`

---

## 2. Skenario A — Usaha Dagang / Toko (Perkiraan waktu: 45 menit)

Isi kolom **Hasil** dengan **Lulus / Gagal** dan tulis catatan bila gagal.

| No | Langkah yang dicoba | Hasil yang diharapkan | Hasil | Catatan |
|---:|---|---|---|---|
| A1 | Buat barang `Kopi Bubuk 250g` (stok dipantau, harga beli 20.000, harga jual 35.000) | Barang tersimpan dan muncul di daftar barang | | |
| A2 | Catat penerimaan barang dari pemasok 20 pcs @ Rp20.000 | Stok bertambah menjadi 20 pcs | | |
| A3 | Buat faktur penjualan 3 pcs @ Rp35.000 + PPN 11% | Total = Rp116.550 (Rp105.000 + Rp11.550) | | |
| A4 | Submit faktur lalu cetak PDF / pratinjau | Faktur menjadi ter-submit, PDF muncul dan berbahasa Indonesia | | |
| A5 | Catat pembayaran pelanggan untuk faktur tersebut | Status pembayaran lunas; stok berkurang 3 pcs (sisa 17 pcs) | | |
| A6 | Buka laporan Laba Rugi, Neraca, Buku Besar | Angka seimbang (Debit = Kredit), penjualan dan biaya tampil benar | | |
| A7 | Buka kasir (POS): buat transaksi 1 barang senilai Rp70.000, bayar Rp100.000 | Kembalian tampil Rp30.000; stok berkurang; struk 58/80 mm bisa dicetak | | |
| A8 | Buka laporan Saldo Stok / Kartu Stok barang | Saldo akhir sesuai (17 − 1 = 16 pcs) | | |
| A9 | Coba login dengan akun `staf_gudang`, buka menu Konsol Admin | Menu Admin tidak boleh bisa dipakai (akses ditolak) | | |

---

## 3. Skenario B — Usaha Manufaktur / Produksi (Perkiraan waktu: 60 menit)

Contoh produk: **Meja Kayu Mini**.

| No | Langkah yang dicoba | Hasil yang diharapkan | Hasil | Catatan |
|---:|---|---|---|---|
| B1 | Siapkan bahan baku `Kayu` (stok 20, harga 50.000) dan `Cat` (stok 10, harga 20.000) | Kedua bahan tersimpan dengan stok yang benar | | |
| B2 | Buat BOM Meja Kayu Mini: 2 Kayu + 1 Cat + biaya kerja Rp10.000 | BOM tersimpan dengan total perkiraan biaya Rp130.000 per unit | | |
| B3 | Buat Work Order untuk 5 unit | Perintah kerja dibuat dengan status terbuka | | |
| B4 | Catat Job Card / penyelesaian produksi 5 unit | Progres produksi menunjukkan 5 dari 5 selesai | | |
| B5 | Transfer bahan ke lantai produksi lalu selesaikan produksi (Manufacture) | Stok bahan berkurang sesuai kebutuhan; barang jadi bertambah 5 unit | | |
| B6 | Periksa HPP per unit barang jadi | HPP per unit = Rp130.000 (bahan + tenaga kerja), sesuai perhitungan | | |
| B7 | Buka laporan progres produksi dan biaya manufaktur | Menampilkan 5/5 selesai dengan biaya yang benar | | |
| B8 | Batalkan salah satu dokumen uji (Cancel) lalu periksa laporan | Jurnal/stok dibalik dengan benar; saldo kembali seperti seharusnya | | |
| B9 | Sisipkan penerimaan stok bertanggal mundur (bila ada waktu) | Stok dan nilai persediaan dihitung ulang otomatis, laporan tetap seimbang | | |

---

## 4. Uji Wajib Sebelum Rilis (dilakukan pendamping teknis)

| No | Uji | Hasil yang diharapkan | Hasil | Catatan |
|---:|---|---|---|---|
| C1 | Backup database dari Konsol Admin Server | Berkas backup + kode SHA-256 muncul | | |
| C2 | Restore backup ke database bersih | Checksum cocok; saldo Neraca sama 100% dengan sebelum backup | | |
| C3 | Install bersih di Windows 10/11 | Server dan desktop terpasang, bisa login, cetak, backup | | |
| C4 | Install bersih di Linux (Ubuntu/Arch) | Server `.deb` dan desktop `.deb`/`.AppImage` berjalan | | |
| C5 | Install desktop di macOS | `.dmg` bisa dibuka dan tersambung ke server | | |
| C6 | Akses lewat LAN kantor | PC lain bisa login dan bertransaksi | | |
| C7 | Akses lewat Tunnel Online (cloudflared/Tailscale) | Bisa login dari luar tanpa membuka port berbahaya | | |
| C8 | Update aplikasi bertanda tangan (bila hosting sudah siap) | Aplikasi menemukan versi baru dan memasangnya | | |

---

## 5. Uji PC RAM 4 GB

Lakukan di PC server dengan RAM 4 GB:

1. Biarkan server menyala tanpa ada yang memakai (idle) selama 5 menit.
   Buka **Task Manager → Details**, cari `countimo-server.exe`, catat **Memory (private working set)**:
   - Target: di bawah **256 MB**. Hasil: `______ MB`
2. Buka 1 aplikasi desktop lalu login. Catat pemakaian RAM proses aplikasi desktop:
   - Target: di bawah **250 MB**. Hasil: `______ MB`
3. Coba transaksi biasa (buka daftar barang, buat faktur, simpan, cetak) sambil 2–3 desktop lain
   login. Rasakan apakah respons terasa lambat lebih dari 2 detik:
   - Hasil: `Lulus / Gagal`, catatan: `________________________________`
4. Buka laporan Buku Besar/Laba Rugi. Catat waktu tunggu:
   - Target: terasa cepat (< 2 detik untuk data uji). Hasil: `______ detik`

> Catatan: benchmark beban penuh 20 desktop + 100.000 baris jurnal (TC-PERF-01 di `docs/10`)
> dijalankan terpisah dengan skrip/lingkungan uji, bukan di UAT lapangan biasa.

---

## 6. Lembar Temuan

| No | Tanggal | Skenario/No | Yang terjadi | Tingkat (Ringan/Sedang/Penting) | Foto/Tangkapan layar |
|---:|---|---|---|---|---|
| 1 | | | | | |
| 2 | | | | | |
| 3 | | | | | |
| 4 | | | | | |
| 5 | | | | | |

---

## 7. Kriteria Lulus UAT

UAT dinyatakan **LULUS** bila:
- Semua langkah Skenario A dan B berstatus **Lulus**, atau kegagalan yang tersisa hanya
  kosmetik/ringan dan sudah disetujui pemilik usaha.
- Uji wajib C1–C7 berstatus **Lulus** (C8 menyusul setelah hosting update tersedia).
- Tidak ada kehilangan data, tidak ada saldo tidak seimbang, tidak ada aplikasi crash.
- Target RAM PC 4 GB tercapai atau ada catatan penyimpangan yang disetujui.

---

## 8. Pengesahan

| Peran | Nama | Tanda tangan / Tanggal |
|---|---|---|
| Pemilik/PIC UMKM (pengguna) | | |
| Pendamping UAT (teknis) | | |
| Saksi/Admin Server | | |

**Keputusan akhir UAT:** `LULUS` / `LULUS DENGAN CATATAN` / `BELUM LULUS`
