# 08 — Spesifikasi UI/UX Desktop, Navigasi Menu/Submenu, & Lokalisasi 100% Bahasa Indonesia

> **Ketertelusuran Sumber**: `erpnext-harvest/index/menu_tree.json`, `erpnext-harvest/index/MENU_AND_NAVIGATION_FLOW.md`, `erpnext-harvest/ui/frappe_live_navigation.json`, `erpnext-harvest/ui/desk_setup_home.png`, `erpnext-harvest/raw/workspaces/*.json` (`27` Workspace), `erpnext-harvest/raw/lists/Module Onboarding.json` (`9` Onboarding / `69` langkah).
> **Bagian tabel navigasi 1:1 dibangkitkan secara terprogram** agar seluruh `27` Sidebar (`423` tautan, `71` grup submenu, `273` sub-submenu) dan `27` Workspace (`59` kartu, `335` link, `33` shortcut) tercatat utuh tanpa satu pun menu yang terlewat.

---

## 1. Prinsip Antarmuka Desktop Countimo (Tauri v2 + React — Gaya Visual `Countimo.figcraft`)

> **Referensi Token Visual, Warna, Tipografi & Motion Lengkap**: Lihat `docs/12-Sistem-Desain-Visual-Warna-dan-Animasi.md` (seluruh palet *Botanical Sage & Warm Alabaster*, tipografi `Montserrat`, & animasi *Smart Animate / Dissolve* dari `Countimo.figcraft`).

1. **Struktur Navigasi Hybrid `Countimo.figcraft` × Skala ERPNext v16 (`35` Modul Aktif)**:
   - **Floating Left Icon Rail Gelap (`#141715`, `64px`, `radius 29px`)**: Menampung **11 Area Ikon Utama** (*Beranda, Penjualan, Pembelian, Persediaan, Manufaktur, Kas & Bank, Buku Besar, Aset Tetap, Laporan & Pajak, Modul Lain, Setelan*) dengan label permanen `#D7E2D9` di bawah ikon, otomatis disaring `Module Profile` akun.
   - **Top Horizontal Pill `segtrack` (`#262B26`, Baris 1 Atas)**: Menggantikan sidebar vertikal panjang ERPNext; menampilkan maks. 6–8 tab sub-menu horizontal dengan **sliding active white pill `#FFFFFF`** serta indikator dropdown untuk sub-submenu tingkat 3 (`Laporan`, `Master`, `Pengaturan` modul).
   - **Baris 2 (`doc-tab-row`)**: Menampilkan chip dokumen terbuka (`#F6EFD9`, teks `#6B5520`, tombol `×`) serta sub-pill kontekstual.
   - **Kanvas Utama (Gradasi `#D8EBE4 → #F6F0E4` + Kartu `#FFFFFF`)**: Merender *Dashboard/Workspace* (Kartu KPI, Shortcut, Grafik), *List View* (TanStack Table + Kartu Insight Kanan), *Hybrid Form* (Modal Overlay `940×640` untuk entri cepat + tombol ekspansi **Tab Dokumen Layar Penuh** di Baris 2 untuk form multi-tab kompleks & `377` Editable Grid), *Tree View* (`14` Master Pohon), *Report View* (`205` Laporan), dan *Print Preview* (`72` Format Cetak).
   - **Panel Overlay Kanan — Asisten AI Agent (`panel-ai`, Toggle `Ctrl+Shift+A`)**: Panel `#FFFFFF` di sisi kanan; otomatis menyembunyikan kartu insight kanan saat layar `< 1360px` dan menampilkan chip sumber query/dokumen pada setiap jawaban angka AI.
   - **Bilah Kanan Atas**: Tombol overflow `Kelola data`, sakelar **Mode Panduan Pemula**, `Bell` notifikasi, `Profile`, `AI Assistant`, serta **Command Palette (`Ctrl+K`)** untuk loncat instan ke seluruh `826` DocType, `205` Laporan, & Kamus Istilah.
2. **Kontrak Atribut Semantik untuk In-App Computer Use**:
   - Seluruh elemen interaktif wajib memasang atribut deterministik (`data-countimo-route`, `data-countimo-doctype`, `data-countimo-field`, `data-countimo-table`, `data-countimo-action`) agar AI Agent tidak bergantung pada koordinat piksel.
3. **Standar Lokalisasi Bahasa Indonesia (100% UI)**:
   - Format tanggal `DD-MM-YYYY`, pemisah ribuan `.` dan desimal `,` (`Rp 1.250.000,00`), zona waktu WIB/WITA/WIT (`Asia/Jakarta`, `Asia/Makassar`, `Asia/Jayapura`).
   - Seluruh label tombol, validasi, status (`Draf`, `Disubmit`, `Dibatalkan`, `Lunas`, `Belum Lunas`, `Jatuh Tempo`), dan cetak dokumen menggunakan Bahasa Indonesia baku (istilah industri seperti `BOM`, `POS`, `RFQ`, `CoreTax`, `NPWP`, `SKU` boleh dipertahankan dengan penjelasan Bahasa Indonesia).

---

## 2. Sistem Kamus Istilah, Terjemahan Bahasa Indonesia, & Rekomendasi Penempatan Hint Ramah Orang Awam

Karena banyak pengguna UMKM (pemilik usaha, staf gudang, operator produksi, kasir) bukan berlatar belakang pendidikan akuntansi formal atau ERP enterprise, Countimo **tidak cukup sekadar menerjemahkan label**. Setiap istilah akuntansi/pajak/manufaktur yang diterjemahkan ke Bahasa Indonesia **maupun** istilah/singkatan Inggris yang tetap dipertahankan wajib dilengkapi **hint penjelasan singkat dengan bahasa sederhana yang mudah dipahami orang awam**.

### 2.1 Rekomendasi 4 Posisi Penempatan Hint di Antarmuka Desktop (*Progressive Disclosure*)

Agar antarmuka tetap bersih bagi pengguna berpengalaman namun sangat membantu bagi pemula, hint ditempatkan secara terstruktur pada **4 posisi**:

| Posisi | Lokasi Tampil di Desktop | Kapan Dipakai | Desain Visual & Interaksi |
|---|---|---|---|
| **Posisi 1 — Tooltip Ikon `(?)`** | Di samping **Judul Halaman**, **Label Field Form**, **Judul Kolom Tabel/Laporan**, dan **Item Sidebar** | Untuk **seluruh** istilah akuntansi, pajak, manufaktur, dan singkatan Inggris (`BOM`, `FIFO`, `WIP`, `COA`, dll.) | Muncul otomatis saat hover (`delay 300 ms`) atau saat ikon `?` diklik/difokuskan lewat keyboard. Isi maksimal 2 kalimat sederhana + contoh UMKM + tautan kecil *"Tanya AI →"*. |
| **Posisi 2 — Teks Bantu 1 Baris (*Inline Helper Text*)** | Tepat di bawah **Judul Halaman Workspace/Form** dan di bawah **Kotak Input Field Kritis** | Khusus untuk field yang rawan salah isi oleh staf UMKM (mis. `DPP Nilai Lain`, `Kode Transaksi CoreTax`, `Gudang WIP`, `Metode Valuasi FIFO`, `Voucher Biaya Tambahan`) | Teks abu-abu lembut (`12px`, 1 baris) langsung terlihat tanpa perlu hover agar operator tidak salah klik. |
| **Posisi 3 — Kamus Instan di `Command Palette (Ctrl+K)`** | Modal pencarian cepat `Ctrl+K` & tombol **Kamus Istilah** di bilah atas | Saat karyawan mendengar/melihat istilah asing (mis. mengetik `"apa itu BOM"`, `"FIFO"`, `"piutang"`, `"faktur"`, `"WIP"`) | Menampilkan kartu arti sederhana ramah awam + contoh transaksi + tombol pintas langsung menuju menu/layar terkait. |
| **Posisi 4 — Toggle *Mode Panduan Pemula* + Tautan AI Agent** | Sakelar (*toggle*) di bilah atas desktop (tersimpan per profil user) | Untuk karyawan baru di minggu-minggu pertama adaptasi | Saat **Aktif**: seluruh ikon `?` & deskripsi 1 baris halaman selalu tampil jelas. Saat **Mati** (pengguna mahir): ikon `?` tampil samar saat hover saja agar layar super lega. |

**Arsitektur Penyimpanan Terpusat (`specs/i18n/glossary_id.json`)**:
- Seluruh definisi istilah disimpan terpusat di satu berkas JSON (`glossary_key`, `istilah_en`, `label_id`, `kategori`, `hint_awam`, `contoh_umkm`, `posisi_default`) dan dibaca otomatis oleh `countimo-codegen` (`docs/06`) ke komponen React `<TermHint termKey="..." />` sehingga penjelasan 100% konsisten di sidebar, form, laporan, dan dialog konfirmasi AI.

### 2.2 Kamus Istilah Umum Akuntansi, Pajak, Bisnis & Manufaktur (Terjemahan Indonesia + Hint Ramah Awam)

| Istilah Inggris Umum | Label Bahasa Indonesia Countimo | Hint Penjelasan Singkat untuk Orang Awam | Rekomendasi Posisi Hint |
|---|---|---|---|
| `Tax` | **Pajak** | Pungutan resmi negara atas transaksi jual-beli atau penghasilan usaha (misalnya PPN 11%/12% atau PPh). | Tooltip `(?)` + Helper Field Pajak |
| `Invoice` | **Faktur / Tagihan** | Bukti tagihan resmi atas barang yang dijual atau jasa yang diberikan, menjadi dasar pencatatan utang/piutang. | Tooltip `(?)` + Subjudul Halaman |
| `Sales Invoice` | **Faktur Penjualan** | Tagihan resmi yang kita kirim ke pelanggan setelah menjual barang/jasa; otomatis menambah catatan omzet dan piutang. | Tooltip `(?)` + Subjudul Halaman |
| `Purchase Invoice` | **Faktur Pembelian** | Tagihan resmi yang kita terima dari pemasok/supplier saat membeli bahan baku atau barang dagang; mencatat utang usaha. | Tooltip `(?)` + Subjudul Halaman |
| `Proforma Invoice` | **Faktur Sementara (Proforma)** | Perkiraan tagihan awal sebelum barang dikirim atau transaksi final (belum masuk pembukuan maupun faktur pajak resmi). | Tooltip `(?)` + Inline Helper |
| `Tax Invoice` | **Faktur Pajak** | Bukti pungutan PPN resmi untuk dilaporkan ke Direktorat Jenderal Pajak (DJP) melalui sistem CoreTax. | Tooltip `(?)` + Inline Helper |
| `Credit Note` | **Nota Kredit (Retur Penjualan)** | Dokumen pengurang tagihan ke pelanggan jika ada barang dikembalikan (retur) atau potongan harga setelah faktur terbit. | Tooltip `(?)` + Inline Helper |
| `Debit Note` | **Nota Debit (Retur Pembelian)** | Dokumen pengurang utang kita ke pemasok jika kita mengembalikan barang cacat atau ada koreksi harga beli. | Tooltip `(?)` + Inline Helper |
| `General Ledger` | **Buku Besar** | Catatan lengkap seluruh keluar-masuk uang dan nilai transaksi pada setiap akun dari awal sampai akhir periode. | Tooltip `(?)` + Subjudul Laporan |
| `Trial Balance` | **Neraca Saldo** | Ringkasan saldo seluruh akun (Debit dan Kredit) pada periode tertentu untuk memastikan pembukuan seimbang. | Tooltip `(?)` + Subjudul Laporan |
| `Balance Sheet` | **Neraca Keuangan** | Laporan yang menunjukkan posisi kekayaan usaha (Aset), total kewajiban (Utang), dan Modal pemilik pada tanggal tertentu. | Tooltip `(?)` + Subjudul Laporan |
| `Profit and Loss` | **Laporan Laba Rugi** | Laporan yang menunjukkan total pendapatan penjualan dikurangi biaya-biaya sehingga terlihat usaha untung atau rugi. | Tooltip `(?)` + Subjudul Laporan |
| `Cash Flow` | **Laporan Arus Kas** | Laporan aliran uang tunai dan bank yang benar-benar masuk dan keluar dari operasional, investasi, dan pendanaan usaha. | Tooltip `(?)` + Subjudul Laporan |
| `Accounts Receivable` | **Piutang Usaha** | Daftar uang yang masih harus dibayar oleh pelanggan kepada kita (tagihan penjualan yang belum lunas). | Tooltip `(?)` + Subjudul Laporan |
| `Accounts Payable` | **Utang Usaha** | Daftar uang yang masih harus kita bayarkan kepada pemasok/supplier (tagihan pembelian yang belum kita lunasi). | Tooltip `(?)` + Subjudul Laporan |
| `Cost of Goods Sold (COGS)` | **Harga Pokok Penjualan (HPP)** | Total biaya modal langsung untuk membeli atau memproduksi barang yang terjual (bahan baku + ongkos produksi). | Tooltip `(?)` + Inline Helper |
| `Journal Entry` | **Jurnal Umum** | Pencatatan transaksi keuangan manual langsung ke akun Debit dan Kredit (misalnya bayar listrik, setor modal, atau koreksi). | Tooltip `(?)` + Subjudul Halaman |
| `Payment Entry` | **Bukti Pembayaran** | Pencatatan uang masuk dari pelunasan pelanggan atau uang keluar untuk membayar tagihan pemasok. | Tooltip `(?)` + Subjudul Halaman |
| `Bank Reconciliation` | **Rekonsiliasi Bank** | Proses mencocokkan catatan transaksi bank di Countimo dengan mutasi rekening koran bank asli agar tidak ada selisih. | Tooltip `(?)` + Subjudul Halaman |
| `Fiscal Year` | **Tahun Buku (Tahun Fiskal)** | Rentang waktu 12 bulan untuk menghitung laporan keuangan dan pajak tahunan perusahaan (umumnya 1 Jan – 31 Des). | Tooltip `(?)` + Inline Helper |
| `Cost Center` | **Pusat Biaya** | Unit, cabang, atau divisi (mis. Pabrik A, Toko B) yang dipakai untuk melacak biaya dan menghitung untung-rugi per bagian. | Tooltip `(?)` + Inline Helper |
| `Budget` | **Anggaran** | Batas rencana pengeluaran biaya per divisi/akun dalam satu periode agar pengeluaran usaha tetap terkontrol. | Tooltip `(?)` + Subjudul Halaman |
| `Depreciation` | **Penyusutan Aset** | Penurunan nilai mesin, kendaraan, atau peralatan secara bertahap tiap bulan karena pemakaian dan umur ekonomis. | Tooltip `(?)` + Inline Helper |
| `Quotation` | **Penawaran Penjualan** | Surat penawaran harga resmi ke calon pelanggan sebelum mereka sepakat memesan barang/jasa. | Tooltip `(?)` + Subjudul Halaman |
| `Sales Order` | **Pesanan Penjualan** | Konfirmasi pesanan resmi dari pelanggan yang menjadi dasar tim gudang mengirim barang atau tim pabrik mulai produksi. | Tooltip `(?)` + Subjudul Halaman |
| `Delivery Note` | **Surat Jalan** | Bukti fisik pengiriman barang keluar dari gudang ke pelanggan; otomatis mengurangi jumlah stok barang di gudang. | Tooltip `(?)` + Subjudul Halaman |
| `Purchase Order` | **Pesanan Pembelian** | Surat pesanan resmi dari perusahaan kita ke pemasok berisi rincian barang, jumlah, dan harga beli yang disepakati. | Tooltip `(?)` + Subjudul Halaman |
| `Purchase Receipt` | **Penerimaan Barang** | Bukti fisik barang dari pemasok sudah tiba dan diperiksa di gudang kita; otomatis menambah jumlah stok barang. | Tooltip `(?)` + Subjudul Halaman |
| `Material Request` | **Permintaan Material** | Pengajuan kebutuhan barang/bahan baku dari staf gudang atau produksi ke bagian pembelian atau antar-gudang. | Tooltip `(?)` + Subjudul Halaman |
| `Pick List` | **Daftar Pengambilan Barang** | Daftar petunjuk bagi petugas gudang mengenai barang dan rak mana saja yang harus diambil untuk pesanan atau produksi. | Tooltip `(?)` + Subjudul Halaman |
| `Packing Slip` | **Daftar Kemasan** | Rincian isi paket/kardus yang ditempel pada kiriman agar penerima mudah mencocokkan jumlah barang per koli. | Tooltip `(?)` + Subjudul Halaman |
| `Stock Entry` | **Mutasi Stok** | Pencatatan perpindahan barang di dalam perusahaan: pindah gudang, masuk bahan ke produksi, hasil produksi jadi, atau barang rusak. | Tooltip `(?)` + Subjudul Halaman |
| `Stock Reconciliation` | **Opname / Penyesuaian Stok** | Penyesuaian data stok di sistem agar cocok dengan hasil hitung fisik barang nyata di gudang. | Tooltip `(?)` + Subjudul Halaman |
| `Landed Cost Voucher` | **Biaya Tambahan Pembelian** | Pembagian biaya ongkir, asuransi, atau bea masuk ke harga pokok barang yang baru dibeli agar modal barang akurat. | Tooltip `(?)` + Inline Helper |
| `Quality Inspection` | **Inspeksi Mutu** | Pemeriksaan kelayakan barang masuk, barang sedang diproduksi, atau barang jadi sebelum dikirim ke pelanggan. | Tooltip `(?)` + Subjudul Halaman |
| `Work Order` | **Perintah Kerja Produksi** | Surat perintah resmi ke bagian pabrik/bengkel untuk memproduksi sejumlah barang jadi berdasarkan resep bahan baku (BOM). | Tooltip `(?)` + Subjudul Halaman |
| `Production Plan` | **Rencana Produksi** | Perhitungan otomatis jumlah produk yang perlu dibuat dan bahan baku yang kurang berdasarkan seluruh pesanan pelanggan. | Tooltip `(?)` + Subjudul Halaman |
| `Workstation` | **Stasiun Kerja / Mesin** | Lokasi mesin, meja kerja, atau lini produksi tempat pengerjaan berlangsung beserta tarif biaya listrik/tenaga kerjanya per jam. | Tooltip `(?)` + Inline Helper |
| `Operation` | **Tahap Operasi Produksi** | Langkah kerja spesifik dalam produksi (misalnya Pemotongan, Perakitan, Pengecatan, Pengepakan). | Tooltip `(?)` + Inline Helper |
| `Scrap` | **Sisa / Limbah Produksi** | Sisa bahan atau produk sampingan yang dihasilkan selama produksi dan masih bisa dijual atau dicatat nilainya. | Tooltip `(?)` + Inline Helper |
| `Warehouse` | **Gudang** | Tempat penyimpanan fisik atau virtual untuk barang dagang, bahan baku, barang setengah jadi, maupun barang jadi. | Tooltip `(?)` + Subjudul Halaman |
| `Fixed Asset` | **Aset Tetap** | Harta berwujud milik usaha untuk operasional jangka panjang (mesin produksi, kendaraan, komputer, bangunan), bukan untuk dijual. | Tooltip `(?)` + Subjudul Halaman |
| `Dunning` | **Pengingat Tunggakan** | Surat peringatan dan perhitungan denda keterlambatan untuk tagihan pelanggan yang melewati tanggal jatuh tempo. | Tooltip `(?)` + Subjudul Halaman |
| `Timesheet` | **Catatan Jam Kerja** | Rekaman durasi waktu kerja karyawan pada proyek atau layanan untuk menghitung biaya tenaga kerja atau tagihan jasa. | Tooltip `(?)` + Subjudul Halaman |
| `Warranty Claim` | **Klaim Garansi** | Pencatatan permintaan perbaikan atau penggantian produk rusak dari pelanggan yang masih dalam masa garansi. | Tooltip `(?)` + Subjudul Halaman |

### 2.3 Kamus Istilah & Singkatan Bahasa Inggris yang Tetap Dipertahankan (+ Penjelasan Sederhana Orang Awam)

Istilah berikut lazim dipakai secara internasional di dunia akuntansi, manufaktur, perpajakan, dan perangkat lunak ERP sehingga **tidak dipaksakan diterjemahkan secara kaku** agar tidak membingungkan; sebagai gantinya, Countimo wajib menampilkan **hint ramah orang awam** di setiap kemunculannya:

| Istilah / Singkatan | Tampilan di UI Countimo | Penjelasan Sederhana untuk Orang Awam | Contoh Nyata UMKM | Rekomendasi Posisi Hint |
|---|---|---|---|---|
| `BOM (Bill of Materials)` | **Daftar Bahan Baku (BOM)** | Resep atau daftar rincian bahan baku beserta takaran dan ongkos kerja yang diperlukan untuk membuat 1 unit barang jadi. | *1 Meja Kayu butuh 2 papan kayu + 16 sekrup + 0,5 liter pernis.* | Tooltip `(?)` + Subjudul + `Ctrl+K` |
| `WIP (Work in Progress)` | **Barang Setengah Jadi (WIP)** | Barang yang bahan bakunya sudah keluar dari gudang dan sedang dalam proses pengerjaan di pabrik, belum menjadi barang jadi. | *Kain yang sudah dipotong tapi belum selesai dijahit jadi baju.* | Tooltip `(?)` + Inline Helper Gudang WIP |
| `SKU (Stock Keeping Unit)` | **Kode Barang (SKU)** | Kode unik identitas untuk membedakan tiap jenis, ukuran, atau warna barang di gudang agar tidak tertukar. | *`KAOS-HTM-L` untuk Kaos Hitam ukuran L.* | Tooltip `(?)` + Inline Helper Kode Barang |
| `FIFO (First In, First Out)` | **Metode FIFO** | Cara hitung nilai stok dengan aturan barang yang pertama kali masuk gudang dianggap keluar/terjual paling dulu. | *Beli gula batch 1 Rp14.000 lalu batch 2 Rp15.000; saat terjual, modal pakai Rp14.000 dulu.* | Tooltip `(?)` + Inline Helper Pengaturan Stok |
| `Moving Average` | **Rata-rata Bergerak (Moving Average)** | Cara hitung harga modal barang dengan merata-ratakan nilai stok lama dan stok baru setiap kali ada pembelian masuk. | *Stok lama 10 pcs @Rp10.000 + beli 10 pcs @Rp12.000 -> modal baru jadi @Rp11.000.* | Tooltip `(?)` + Inline Helper Pengaturan Stok |
| `COA (Chart of Accounts)` | **Bagan Akun (COA)** | Daftar lengkap kode dan nama pos keuangan (Kas, Bank, Piutang, Persediaan, Penjualan, Biaya) yang menjadi kerangka laporan keuangan. | *1101 Kas Kecil, 1102 Bank BCA, 4101 Penjualan Produk.* | Tooltip `(?)` + Subjudul + `Ctrl+K` |
| `RFQ (Request for Quotation)` | **Permintaan Penawaran (RFQ)** | Surat permintaan harga yang dikirim serentak ke beberapa pemasok untuk membandingkan harga termurah dan terbaik sebelum membeli. | *Minta penawaran harga 500 kg tepung ke 3 distributor sekaligus.* | Tooltip `(?)` + Subjudul Halaman |
| `POS (Point of Sale)` | **Kasir (POS)** | Layar kasir cepat untuk melayani pembeli langsung di toko/outlet, menghitung kembalian, dan langsung mencetak struk. | *Transaksi penjualan eceran harian di meja kasir toko.* | Tooltip `(?)` + Subjudul Halaman |
| `UOM (Unit of Measure)` | **Satuan (UOM)** | Satuan hitung atau ukuran barang beserta konversinya antara satuan beli dan satuan jual. | *Beli 1 Dus = 24 Pcs; jual eceran per Pcs.* | Tooltip `(?)` + Inline Helper |
| `Routing` | **Alur Proses (Routing)** | Daftar urutan langkah pengerjaan produk di pabrik dari tahap pertama hingga selesai beserta mesin yang digunakan. | *Tahap 1 Potong -> Tahap 2 Las -> Tahap 3 Cat -> Tahap 4 Cek Mutu.* | Tooltip `(?)` + Inline Helper BOM |
| `Job Card` | **Kartu Kerja (Job Card)** | Lembar catatan pengerjaan untuk setiap tahap produksi: mencatat siapa operatornya, jam mulai-selesai, dan jumlah hasil bagus/cacat. | *Operator Budi mengerjakan Tahap Jahit untuk 50 baju dari jam 08.00–12.00.* | Tooltip `(?)` + Subjudul Halaman |
| `Batch / Lot` | **Nomor Batch** | Kode kelompok barang yang diproduksi atau dibeli bersamaan, dipakai untuk melacak tanggal kedaluwarsa atau asal bahan. | *Batch `PRD-202612-01` untuk produk makanan dengan kedaluwarsa 6 bulan.* | Tooltip `(?)` + Inline Helper Item |
| `Serial Number (SN)` | **Nomor Seri (SN)** | Nomor unik berbeda untuk setiap satu unit barang agar mudah melacak garansi dan riwayat servis per unit. | *Nomor IMEI ponsel atau nomor mesin pada unit genset.* | Tooltip `(?)` + Inline Helper Item |
| `CoreTax / XML e-Faktur` | **CoreTax DJP (XML)** | Sistem perpajakan resmi Direktorat Jenderal Pajak (DJP); Countimo mengekspor data faktur menjadi file `.xml` siap unggah ke CoreTax. | *Ekspor 30 Faktur Penjualan bulan ini menjadi 1 file XML untuk lapor PPN.* | Tooltip `(?)` + Inline Helper + Subjudul |
| `DPP & DPP Nilai Lain` | **DPP / DPP Nilai Lain** | Dasar Pengenaan Pajak: nilai rupiah transaksi yang menjadi dasar pengali tarif PPN sesuai ketentuan pajak terbaru (mis. 11/12 harga jual). | *Harga jual Rp12.000.000 -> DPP Nilai Lain Rp11.000.000 x 12% = PPN Rp1.320.000.* | Tooltip `(?)` + Inline Helper Field Pajak |
| `Subcontracting (Maklon)` | **Maklon (Subcontracting)** | Menitipkan bahan baku kita ke bengkel/pabrik luar untuk diolah jadi barang jadi, atau menerima jasa olah bahan milik pelanggan. | *Kirim kain & kancing ke konveksi rekanan, lalu terima kemeja jadi.* | Tooltip `(?)` + Subjudul Halaman |
| `Lead / Prospect / Opportunity` | **Prospek / Calon / Peluang** | Tiga tahap calon pembeli: Lead (baru kontak awal), Prospect (cocok dengan produk kita), Opportunity (sudah ada rencana beli & nilai transaksi). | *Pengunjung pameran (Lead) -> minta katalog (Prospect) -> minta penawaran 100 unit (Opportunity).* | Tooltip `(?)` + Subjudul CRM |
| `SLA (Service Level Agreement)` | **Batas Waktu Layanan (SLA)** | Janji batas waktu maksimal tim dukungan dalam merespons dan menyelesaikan keluhan atau servis pelanggan. | *Keluhan prioritas tinggi wajib direspons maksimal dalam 2 jam.* | Tooltip `(?)` + Inline Helper Support |
| `Double-Entry` | **Pembukuan Berpasangan** | Aturan akuntansi di mana setiap transaksi selalu punya dua sisi yang jumlahnya sama persis (Debit = Kredit) agar catatan uang tidak pernah bocor. | *Terima tunai Rp1 juta: Kas bertambah di Debit Rp1 juta, Penjualan bertambah di Kredit Rp1 juta.* | Tooltip `(?)` + `Ctrl+K` |
| `Perpetual Inventory` | **Persediaan Otomatis (Perpetual)** | Mode pembukuan di mana setiap kali barang masuk atau keluar gudang, nilai persediaan di Neraca dan HPP langsung terhitung otomatis seketika. | *Saat Surat Jalan disubmit, nilai Persediaan berkurang dan HPP langsung tercatat.* | Tooltip `(?)` + Inline Helper Pengaturan Perusahaan |
| `Submit / Cancel / Amend` | **Kunci (Submit) / Batalkan / Revisi** | **Submit** = mengesahkan dokumen agar resmi masuk laporan & stok (tidak bisa diedit sembarangan); **Cancel** = membatalkan dokumen sah dengan catatan balik; **Amend** = membuat salinan baru untuk memperbaiki dokumen yang dibatalkan. | *Faktur salah jumlah setelah disubmit -> klik Batalkan -> klik Revisi untuk buat versi perbaikan `-1`.* | Tooltip `(?)` pada Tombol Aksi + Dialog Konfirmasi |
| `Backdated / Repost Valuation` | **Transaksi Tanggal Mundur** | Mencatat penerimaan/pengeluaran stok pada tanggal yang sudah lewat; sistem otomatis menghitung ulang harga pokok stok setelah tanggal tersebut. | *Lupa input penerimaan bahan baku kemarin -> input hari ini dengan tanggal kemarin -> sistem otomatis rapikan HPP.* | Tooltip `(?)` + Peringatan Inline |
| `RBAC (Role-Based Access Control)` | **Hak Akses Berbasis Peran** | Pengaturan menu, tombol, dan data apa saja yang boleh dibuka karyawan berdasarkan jabatannya; diatur sepenuhnya oleh Admin Server. | *Staf Gudang hanya bisa buka menu Stok & Surat Jalan, tidak bisa melihat Laporan Laba Rugi.* | Tooltip `(?)` di Konsol Admin Server |
| `Tool Calling (AI)` | **Pemanggilan Alat AI** | Kemampuan AI Agent menjalankan aksi nyata di sistem (mencari data, membuka laporan, menyiapkan draf) sesuai izin akun karyawan, bukan sekadar mengobrol. | *Minta AI: "Cek stok bahan kayu yang kurang untuk pesanan minggu ini" -> AI langsung membaca data gudang.* | Tooltip `(?)` di Panel AI Agent |
| `In-App Computer Use` | **Asistensi Layar Dalam Aplikasi** | Kemampuan AI Agent membantu membuka menu dan mengisi kolom formulir langsung di depan mata Anda di dalam jendela Countimo saja (tidak menyentuh aplikasi lain di komputer). | *Unggah foto nota supplier -> AI membuka form Faktur Pembelian dan mengisikan seluruh baris barang untuk Anda periksa.* | Tooltip `(?)` di Panel AI Agent |
| `Zero-Trust AI` | **Keamanan AI Terikat Akun** | Prinsip keamanan bahwa AI Agent di komputer karyawan tidak pernah punya hak lebih tinggi dari akun karyawan yang sedang login dan wajib meminta persetujuan manusia sebelum menyimpan transaksi. | *Jika akun Anda hanya boleh buat Draf, AI tidak mungkin bisa melakukan Submit atau Hapus data.* | Tooltip `(?)` di Panel AI & Konsol Admin Server |

---

## 3. Pemetaan Lengkap 1:1 Seluruh `27` Module Sidebars (`423` Tautan, `71` Grup Submenu, `273` Sub-submenu)

> **Sumber**: `erpnext-harvest/index/menu_tree.json` (`module_sidebars`). Seluruh menu disaring dinamis oleh server berdasarkan `Module Profile` dan `DocPerm` akun karyawan.

### 3.1 Sidebar: **Akuntansi** (`Accounts` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Accounting` | `/desk/accounts/accounting` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Accounts` | `/desk/accounts/dashboard-view/Accounts` |
| Menu Utama | `Chart of Accounts` | **Bagan Akun (COA)** | `DocType` | `Account` | `/desk/accounts/account` |
| Menu Utama | `Sales Invoice` | **Faktur Penjualan** | `DocType` | `Sales Invoice` | `/desk/accounts/sales-invoice` |
| Menu Utama | `Purchase Invoice` | **Faktur Pembelian** | `DocType` | `Purchase Invoice` | `/desk/accounts/purchase-invoice` |
| Menu Utama | `Payment Entry` | **Bukti Pembayaran** | `DocType` | `Payment Entry` | `/desk/accounts/payment-entry` |
| Menu Utama | `Journal Entry` | **Jurnal Umum** | `DocType` | `Journal Entry` | `/desk/accounts/journal-entry` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `General Ledger` | Buku Besar | `Report` | `General Ledger` | `/desk/accounts/query-report/General Ledger` |
| &nbsp;&nbsp;↳ Sub-submenu | `Trial Balance` | Neraca Saldo | `Report` | `Trial Balance` | `/desk/accounts/query-report/Trial Balance` |
| &nbsp;&nbsp;↳ Sub-submenu | `Trial Balance for Party` | Neraca Saldo per Pihak | `Report` | `Trial Balance for Party` | `/desk/accounts/query-report/Trial Balance for Party` |
| &nbsp;&nbsp;↳ Sub-submenu | `Profit and Loss` | Laba Rugi | `Report` | `Profit and Loss Statement` | `/desk/accounts/query-report/Profit and Loss Statement` |
| &nbsp;&nbsp;↳ Sub-submenu | `Balance Sheet` | Neraca Keuangan | `Report` | `Balance Sheet` | `/desk/accounts/query-report/Balance Sheet` |
| &nbsp;&nbsp;↳ Sub-submenu | `Cash Flow` | Laporan Arus Kas | `Report` | `Cash Flow` | `/desk/accounts/query-report/Cash Flow` |
| &nbsp;&nbsp;↳ Sub-submenu | `Consolidated Report` | Laporan Konsolidasi | `Report` | `Consolidated Financial Statement` | `/desk/accounts/query-report/Consolidated Financial Statement` |
| &nbsp;&nbsp;↳ Sub-submenu | `Profitability Analysis` | Analisis Profitabilitas | `Report` | `Profitability Analysis` | `/desk/accounts/query-report/Profitability Analysis` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Receivable` | Piutang Usaha | `Report` | `Accounts Receivable` | `/desk/accounts/query-report/Accounts Receivable` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Payable` | Utang Usaha | `Report` | `Accounts Payable` | `/desk/accounts/query-report/Accounts Payable` |
| **Grup Submenu** | `Banking` | **Perbankan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Banking` | Perbankan | `URL` | `/banking` | `/banking` |
| &nbsp;&nbsp;↳ Sub-submenu | `Bank Account` | Rekening Bank | `DocType` | `Bank Account` | `/desk/accounts/bank-account` |
| &nbsp;&nbsp;↳ Sub-submenu | `Bank Clearance` | Bank Clearance | `DocType` | `Bank Clearance` | `/desk/accounts/bank-clearance/Bank Clearance` |
| **Grup Submenu** | `Taxes` | **Pajak** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Tax Template` | Penjualan Pajak Templat | `DocType` | `Sales Taxes and Charges Template` | `/desk/accounts/sales-taxes-and-charges-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Purchase Tax Template` | Pembelian Pajak Templat | `DocType` | `Purchase Taxes and Charges Template` | `/desk/accounts/purchase-taxes-and-charges-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Item Tax Template` | Templat Pajak Barang | `DocType` | `Item Tax Template` | `/desk/accounts/item-tax-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Tax Rule` | Pajak Aturan | `DocType` | `Tax Rule` | `/desk/accounts/tax-rule` |
| &nbsp;&nbsp;↳ Sub-submenu | `Tax Withholding Category` | Pajak Withholding Kategori | `DocType` | `Tax Withholding Category` | `/desk/accounts/tax-withholding-category` |
| **Grup Submenu** | `Budgeting` | **Budgeting** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Budget` | Anggaran | `DocType` | `Budget` | `/desk/accounts/budget` |
| &nbsp;&nbsp;↳ Sub-submenu | `Cost Center Allocation` | Cost Center Allocation | `DocType` | `Cost Center Allocation` | `/desk/accounts/cost-center-allocation` |
| &nbsp;&nbsp;↳ Sub-submenu | `Monthly Distribution` | Monthly Distribution | `DocType` | `Monthly Distribution` | `/desk/accounts/monthly-distribution` |
| &nbsp;&nbsp;↳ Sub-submenu | `Budget Variance` | Budget Variance | `Report` | `Budget Variance Report` | `/desk/accounts/query-report/Budget Variance Report` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Company` | Perusahaan | `DocType` | `Company` | `/desk/accounts/company` |
| &nbsp;&nbsp;↳ Sub-submenu | `Fiscal Year` | Tahun Fiskal | `DocType` | `Fiscal Year` | `/desk/accounts/fiscal-year` |
| &nbsp;&nbsp;↳ Sub-submenu | `Chart of Cost Centers` | Chart of Cost Centers | `DocType` | `Cost Center` | `/desk/accounts/cost-center` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounting Dimension` | Accounting Dimension | `DocType` | `Accounting Dimension` | `/desk/accounts/accounting-dimension` |
| &nbsp;&nbsp;↳ Sub-submenu | `Account Category` | Akun Kategori | `DocType` | `Account Category` | `/desk/accounts/account-category` |
| &nbsp;&nbsp;↳ Sub-submenu | `Financial Report Template` | Financial Laporan Templat | `DocType` | `Financial Report Template` | `/desk/accounts/financial-report-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Mode of Payment` | Metode Pembayaran | `DocType` | `Mode of Payment` | `/desk/accounts/mode-of-payment` |
| &nbsp;&nbsp;↳ Sub-submenu | `Payment Terms Template` | Templat Termin Pembayaran | `DocType` | `Payment Terms Template` | `/desk/accounts/payment-terms-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Currency Exchange` | Kurs Mata Uang | `DocType` | `Currency Exchange` | `/desk/accounts/currency-exchange` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Settings` | Pengaturan Akuntansi | `DocType` | `Accounts Settings` | `/desk/accounts/accounts-settings/Accounts Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Subscription Settings` | Subscription Pengaturan | `DocType` | `Subscription Settings` | `/desk/accounts/subscription-settings/Subscription Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Currency Exchange Settings` | Currency Exchange Pengaturan | `DocType` | `Currency Exchange Settings` | `/desk/accounts/currency-exchange-settings/Currency Exchange Settings` |

### 3.2 Sidebar: **Aset Tetap** (`Assets` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Assets` | `/desk/assets` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Asset` | `/desk/assets/dashboard-view/Asset` |
| Menu Utama | `Asset` | **Aset Tetap** | `DocType` | `Asset` | `/desk/assets/asset` |
| Menu Utama | `Depreciation Schedule` | **Depreciation Jadwal** | `DocType` | `Asset Depreciation Schedule` | `/desk/assets/asset-depreciation-schedule` |
| Menu Utama | `Asset Movement` | **Perpindahan Aset** | `DocType` | `Asset Movement` | `/desk/assets/asset-movement` |
| Menu Utama | `Fixed Asset Register` | **Fixed Aset Daftar** | `Report` | `Fixed Asset Register` | `/desk/assets/query-report/Fixed Asset Register` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Depreciation Ledger` | Aset Depreciation Ledger | `Report` | `Asset Depreciation Ledger` | `/desk/assets/query-report/Asset Depreciation Ledger` |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Depreciations and Balances` | Aset Depreciations and Balances | `Report` | `Asset Depreciations and Balances` | `/desk/assets/query-report/Asset Depreciations and Balances` |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Activity` | Aset Activity | `Report` | `Asset Activity` | `/desk/assets/asset-activity/view/report/Asset Activity` |
| **Grup Submenu** | `Value Changes` | **Value Changes** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Capitalization` | Aset Capitalization | `DocType` | `Asset Capitalization` | `/desk/assets/asset-capitalization` |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Value Adjustment` | Aset Value Adjustment | `DocType` | `Asset Value Adjustment` | `/desk/assets/asset-value-adjustment` |
| **Grup Submenu** | `Maintenance` | **Pemeliharaan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Maintenance` | Pemeliharaan Aset | `DocType` | `Asset Maintenance` | `/desk/assets/asset-maintenance` |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Maintenance Log` | Aset Pemeliharaan Log | `DocType` | `Asset Maintenance Log` | `/desk/assets/asset-maintenance-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Repair` | Perbaikan Aset | `DocType` | `Asset Repair` | `/desk/assets/asset-repair` |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Maintenance Team` | Aset Pemeliharaan Team | `DocType` | `Asset Maintenance Team` | `/desk/assets/asset-maintenance-team` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Asset Category` | Kategori Aset | `DocType` | `Asset Category` | `/desk/assets/asset-category` |
| &nbsp;&nbsp;↳ Sub-submenu | `Location` | Lokasi | `DocType` | `Location` | `/desk/assets/location` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Settings` | Pengaturan Akuntansi | `DocType` | `Accounts Settings` | `/desk/assets/accounts-settings/Accounts Settings#assets_tab` |

### 3.3 Sidebar: **Otomasi** (`Automation` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Automation Flow` | **Automation Flow** | `DocType` | `Automation Flow` | `/desk/automation/automation-flow` |
| Menu Utama | `Automation Trigger Queue` | **Automation Trigger Queue** | `DocType` | `Automation Trigger Queue` | `/desk/automation/automation-trigger-queue` |
| Menu Utama | `Assignment Rule` | **Aturan Penugasan** | `DocType` | `Assignment Rule` | `/desk/automation/assignment-rule` |
| Menu Utama | `Milestone` | **Milestone** | `DocType` | `Milestone` | `/desk/automation/milestone` |
| Menu Utama | `Auto Repeat` | **Transaksi Berulang** | `DocType` | `Auto Repeat` | `/desk/automation/auto-repeat` |
| Menu Utama | `Auto Email Report` | **Auto Email Laporan** | `DocType` | `Auto Email Report` | `/desk/automation/auto-email-report` |
| Menu Utama | `Reminder` | **Reminder** | `DocType` | `Reminder` | `/desk/automation/reminder` |

### 3.4 Sidebar: **Pengembang & Sistem** (`Build` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Build` | `/desk/build` |
| Menu Utama | `DocType` | **Definisi Entitas (DocType)** | `DocType` | `DocType` | `/desk/build/doctype` |
| **Grup Submenu** | `Customization` | **Customization** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Customize Form` | Customize Form | `DocType` | `Customize Form` | `/desk/build/customize-form/Customize Form` |
| &nbsp;&nbsp;↳ Sub-submenu | `DocType Layout` | DocType Layout | `DocType` | `DocType Layout` | `/desk/build/doctype-layout` |
| &nbsp;&nbsp;↳ Sub-submenu | `Custom Field` | Field Kustom | `DocType` | `Custom Field` | `/desk/build/custom-field` |
| &nbsp;&nbsp;↳ Sub-submenu | `Property Setter` | Pengaturan Properti Field | `DocType` | `Property Setter` | `/desk/build/property-setter` |
| &nbsp;&nbsp;↳ Sub-submenu | `Custom Translation` | Custom Translation | `DocType` | `Translation` | `/desk/build/translation` |
| &nbsp;&nbsp;↳ Sub-submenu | `Navbar Settings` | Navbar Pengaturan | `DocType` | `Navbar Settings` | `/desk/build/navbar-settings/Navbar Settings` |
| **Grup Submenu** | `Scripting` | **Scripting** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Server Script` | Skrip Server | `DocType` | `Server Script` | `/desk/build/server-script` |
| &nbsp;&nbsp;↳ Sub-submenu | `Client Script` | Skrip Antarmuka | `DocType` | `Client Script` | `/desk/build/client-script` |
| **Grup Submenu** | `Views` | **Views** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Report` | Laporan | `DocType` | `Report` | `/desk/build/report` |
| &nbsp;&nbsp;↳ Sub-submenu | `Dashboard` | Dasbor | `DocType` | `Dashboard` | `/desk/build/dashboard` |
| &nbsp;&nbsp;↳ Sub-submenu | `Dashboard Chart` | Dashboard Chart | `DocType` | `Dashboard Chart` | `/desk/build/dashboard-chart` |
| &nbsp;&nbsp;↳ Sub-submenu | `Dashboard Chart Source` | Dashboard Chart Source | `DocType` | `Dashboard Chart Source` | `/desk/build/dashboard-chart-source` |
| &nbsp;&nbsp;↳ Sub-submenu | `Kanban Board` | Kanban Board | `DocType` | `Kanban Board` | `/desk/build/kanban-board` |
| &nbsp;&nbsp;↳ Sub-submenu | `Calendar View` | Calendar View | `DocType` | `Calendar View` | `/desk/build/calendar-view` |
| &nbsp;&nbsp;↳ Sub-submenu | `List Filter` | Daftar Filter | `DocType` | `List Filter` | `/desk/build/list-filter` |
| &nbsp;&nbsp;↳ Sub-submenu | `Page` | Halaman Khusus | `DocType` | `Page` | `/desk/build/page` |
| &nbsp;&nbsp;↳ Sub-submenu | `Workspace` | Ruang Kerja (Workspace) | `DocType` | `Workspace` | `/desk/build/workspace` |
| **Grup Submenu** | `Desk` | **Ruang Kerja** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `ToDo` | ToDo | `DocType` | `ToDo` | `/desk/build/todo` |
| &nbsp;&nbsp;↳ Sub-submenu | `Event` | Event | `DocType` | `Event` | `/desk/build/event` |
| &nbsp;&nbsp;↳ Sub-submenu | `Tag` | Tag | `DocType` | `Tag` | `/desk/build/tag` |
| &nbsp;&nbsp;↳ Sub-submenu | `Bulk Update` | Bulk Update | `DocType` | `Bulk Update` | `/desk/build/bulk-update/Bulk Update` |
| &nbsp;&nbsp;↳ Sub-submenu | `Desktop Icon` | Desktop Icon | `DocType` | `Desktop Icon` | `/desk/build/desktop-icon` |
| &nbsp;&nbsp;↳ Sub-submenu | `Route History` | Route Riwayat | `DocType` | `Route History` | `/desk/build/route-history` |
| &nbsp;&nbsp;↳ Sub-submenu | `Notification Log` | Notification Log | `DocType` | `Notification Log` | `/desk/build/notification-log` |
| **Grup Submenu** | `Modules` | **Modules** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Module Def` | Module Def | `DocType` | `Module Def` | `/desk/build/module-def` |
| &nbsp;&nbsp;↳ Sub-submenu | `Module Onboarding` | Module Onboarding | `DocType` | `Module Onboarding` | `/desk/build/module-onboarding` |
| **Grup Submenu** | `Packages` | **Packages** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Package` | Package | `DocType` | `Package` | `/desk/build/package` |
| &nbsp;&nbsp;↳ Sub-submenu | `Package Import` | Package Import | `DocType` | `Package Import` | `/desk/build/package-import` |
| **Grup Submenu** | `Settings` | **Pengaturan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Global Search Settings` | Global Search Pengaturan | `DocType` | `Global Search Settings` | `/desk/build/global-search-settings/Global Search Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Notification Settings` | Notification Pengaturan | `DocType` | `Notification Settings` | `/desk/build/notification-settings` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Audit System Hooks` | Audit System Hooks | `Report` | `Audit System Hooks` | `/desk/build/query-report/Audit System Hooks` |

### 3.5 Sidebar: **Pembelian** (`Buying` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Buying` | `/desk/buying` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Buying` | `/desk/buying/dashboard-view/Buying` |
| Menu Utama | `Supplier` | **Pemasok** | `DocType` | `Supplier` | `/desk/buying/supplier` |
| Menu Utama | `Material Request` | **Permintaan Material** | `DocType` | `Material Request` | `/desk/buying/material-request` |
| Menu Utama | `Request for Quotation` | **Permintaan Penawaran (RFQ)** | `DocType` | `Request for Quotation` | `/desk/buying/request-for-quotation` |
| Menu Utama | `Supplier Quotation` | **Penawaran Pemasok** | `DocType` | `Supplier Quotation` | `/desk/buying/supplier-quotation` |
| Menu Utama | `Purchase Order` | **Pesanan Pembelian** | `DocType` | `Purchase Order` | `/desk/buying/purchase-order` |
| Menu Utama | `Purchase Receipt` | **Penerimaan Barang** | `DocType` | `Purchase Receipt` | `/desk/buying/purchase-receipt` |
| Menu Utama | `Purchase Invoice` | **Faktur Pembelian** | `DocType` | `Purchase Invoice` | `/desk/buying/purchase-invoice` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Purchase Analytics` | Pembelian Analitik | `Report` | `Purchase Analytics` | `/desk/buying/query-report/Purchase Analytics` |
| &nbsp;&nbsp;↳ Sub-submenu | `Purchase Order Analysis` | Pembelian Pesanan Analysis | `Report` | `Purchase Order Analysis` | `/desk/buying/query-report/Purchase Order Analysis` |
| &nbsp;&nbsp;↳ Sub-submenu | `Purchase Register` | Pembelian Daftar | `Report` | `Purchase Register` | `/desk/buying/query-report/Purchase Register` |
| &nbsp;&nbsp;↳ Sub-submenu | `Supplier Quotation Comparison` | Pemasok Quotation Comparison | `Report` | `Supplier Quotation Comparison` | `/desk/buying/query-report/Supplier Quotation Comparison` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Payable` | Utang Usaha | `Report` | `Accounts Payable` | `/desk/buying/query-report/Accounts Payable` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Payable Summary` | Accounts Payable Ringkasan | `Report` | `Accounts Payable Summary` | `/desk/buying/query-report/Accounts Payable Summary` |
| **Grup Submenu** | `Items` | **Items** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Item` | Barang / Produk | `DocType` | `Item` | `/desk/buying/item` |
| &nbsp;&nbsp;↳ Sub-submenu | `Item Group` | Grup Barang | `DocType` | `Item Group` | `/desk/buying/item-group` |
| &nbsp;&nbsp;↳ Sub-submenu | `Price List` | Daftar Harga | `DocType` | `Price List` | `/desk/buying/price-list` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Supplier Group` | Grup Pemasok | `DocType` | `Supplier Group` | `/desk/buying/supplier-group` |
| &nbsp;&nbsp;↳ Sub-submenu | `Supplier Scorecard` | Pemasok Scorecard | `DocType` | `Supplier Scorecard` | `/desk/buying/supplier-scorecard` |
| &nbsp;&nbsp;↳ Sub-submenu | `Buying Settings` | Pengaturan Pembelian | `DocType` | `Buying Settings` | `/desk/buying/buying-settings/Buying Settings` |

### 3.6 Sidebar: **CRM & Pelanggan** (`CRM` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Dashboard` | `CRM` | `/desk/crm/dashboard-view/CRM` |
| Menu Utama | `Lead` | **Prospek (Lead)** | `DocType` | `Lead` | `/desk/crm/lead` |
| Menu Utama | `Opportunity` | **Peluang Penjualan** | `DocType` | `Opportunity` | `/desk/crm/opportunity` |
| Menu Utama | `Customer` | **Pelanggan** | `DocType` | `Customer` | `/desk/crm/customer` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Analytics` | Analitik Penjualan | `Report` | `Sales Analytics` | `/desk/crm/query-report/Sales Analytics` |
| &nbsp;&nbsp;↳ Sub-submenu | `Lead Details` | Lead Rincian | `Report` | `Lead Details` | `/desk/crm/query-report/Lead Details` |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Pipeline Analytics` | Penjualan Pipeline Analitik | `Report` | `Sales Pipeline Analytics` | `/desk/crm/query-report/Sales Pipeline Analytics` |
| &nbsp;&nbsp;↳ Sub-submenu | `Opportunity Summary by Sales Stage` | Opportunity Ringkasan by Penjualan Stage | `Report` | `Opportunity Summary by Sales Stage` | `/desk/crm/query-report/Opportunity Summary by Sales Stage` |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Funnel` | Penjualan Funnel | `Page` | `sales-funnel` | `/desk/crm/sales-funnel` |
| &nbsp;&nbsp;↳ Sub-submenu | `Prospects Engaged But Not Converted` | Prospects Engaged But Not Converted | `Report` | `Prospects Engaged But Not Converted` | `/desk/crm/query-report/Prospects Engaged But Not Converted` |
| &nbsp;&nbsp;↳ Sub-submenu | `First Response Time for Opportunity` | First Response Time for Opportunity | `Report` | `First Response Time for Opportunity` | `/desk/crm/query-report/First Response Time for Opportunity` |
| &nbsp;&nbsp;↳ Sub-submenu | `Campaign Efficiency` | Campaign Efficiency | `Report` | `Campaign Efficiency` | `/desk/crm/query-report/Campaign Efficiency` |
| &nbsp;&nbsp;↳ Sub-submenu | `Lead Owner Efficiency` | Lead Owner Efficiency | `Report` | `Lead Owner Efficiency` | `/desk/crm/query-report/Lead Owner Efficiency` |
| **Grup Submenu** | `Maintenance` | **Pemeliharaan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Maintenance Schedule` | Jadwal Pemeliharaan | `DocType` | `Maintenance Schedule` | `/desk/crm/maintenance-schedule` |
| &nbsp;&nbsp;↳ Sub-submenu | `Maintenance Visit` | Kunjungan Pemeliharaan | `DocType` | `Maintenance Visit` | `/desk/crm/maintenance-visit` |
| &nbsp;&nbsp;↳ Sub-submenu | `Warranty Claim` | Klaim Garansi | `DocType` | `Warranty Claim` | `/desk/crm/warranty-claim` |
| **Grup Submenu** | `Sales Pipeline` | **Penjualan Pipeline** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Contract` | Kontrak | `DocType` | `Contract` | `/desk/crm/contract` |
| &nbsp;&nbsp;↳ Sub-submenu | `Appointment` | Appointment | `DocType` | `Appointment` | `/desk/crm/appointment` |
| &nbsp;&nbsp;↳ Sub-submenu | `Communication` | Communication | `DocType` | `Communication` | `/desk/crm/communication` |
| **Grup Submenu** | `Campaign` | **Kampanye Pemasaran** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Campaign` | Kampanye Pemasaran | `DocType` | `Campaign` | `/desk/crm/campaign` |
| &nbsp;&nbsp;↳ Sub-submenu | `Email Campaign` | Email Campaign | `DocType` | `Email Campaign` | `/desk/crm/email-campaign` |
| &nbsp;&nbsp;↳ Sub-submenu | `SMS Center` | SMS Center | `DocType` | `SMS Center` | `/desk/crm/sms-center/SMS Center` |
| &nbsp;&nbsp;↳ Sub-submenu | `SMS Log` | SMS Log | `DocType` | `SMS Log` | `/desk/crm/sms-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Email Group` | Email Grup | `DocType` | `Email Group` | `/desk/crm/email-group` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Territory` | Wilayah Pemasaran | `DocType` | `Territory` | `/desk/crm/territory` |
| &nbsp;&nbsp;↳ Sub-submenu | `Customer Group` | Grup Pelanggan | `DocType` | `Customer Group` | `/desk/crm/customer-group` |
| &nbsp;&nbsp;↳ Sub-submenu | `Contact` | Kontak | `DocType` | `Contact` | `/desk/crm/contact` |
| &nbsp;&nbsp;↳ Sub-submenu | `Prospect` | Calon Pelanggan | `DocType` | `Prospect` | `/desk/crm/prospect` |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Person` | Tenaga Penjual (Sales) | `DocType` | `Sales Person` | `/desk/crm/sales-person` |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Stage` | Penjualan Stage | `DocType` | `Sales Stage` | `/desk/crm/sales-stage` |
| &nbsp;&nbsp;↳ Sub-submenu | `Lead Source` | Lead Source | `DocType` | `UTM Source` | `/desk/crm/utm-source` |
| **Grup Submenu** | `Settings` | **Pengaturan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `CRM Settings` | Pengaturan CRM | `DocType` | `CRM Settings` | `/desk/crm/crm-settings/CRM Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `SMS Settings` | SMS Pengaturan | `DocType` | `SMS Settings` | `/desk/crm/sms-settings/SMS Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Appointment Booking Settings` | Appointment Booking Pengaturan | `DocType` | `Appointment Booking Settings` | `/desk/crm/appointment-booking-settings/Appointment Booking Settings` |

### 3.7 Sidebar: **Kontak & Alamat** (`Contacts` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Address` | **Alamat** | `DocType` | `Address` | `/desk/contacts/address` |
| Menu Utama | `Contact` | **Kontak** | `DocType` | `Contact` | `/desk/contacts/contact` |
| Menu Utama | `Address Template` | **Address Templat** | `DocType` | `Address Template` | `/desk/contacts/address-template` |
| Menu Utama | `Gender` | **Gender** | `DocType` | `Gender` | `/desk/contacts/gender` |
| Menu Utama | `Salutation` | **Salutation** | `DocType` | `Salutation` | `/desk/contacts/salutation` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Addresses And Contacts` | Addresses And Contacts | `Report` | `Addresses And Contacts` | `/desk/contacts/query-report/Addresses And Contacts` |

### 3.8 Sidebar: **Manajemen Data** (`Data` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Data Import` | **Impor Data** | `DocType` | `Data Import` | `/desk/data/data-import` |
| Menu Utama | `Data Export` | **Ekspor Data** | `DocType` | `Data Export` | `/desk/data/data-export/Data Export` |
| Menu Utama | `File` | **Berkas & Lampiran** | `DocType` | `File` | `/desk/data/file` |
| Menu Utama | `DuckDB Sync` | **DuckDB Sync** | `DocType` | `DuckDB Sync` | `/desk/data/duckdb-sync` |
| **Grup Submenu** | `Naming` | **Naming** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Document Naming Rule` | Aturan Penomoran Dokumen | `DocType` | `Document Naming Rule` | `/desk/data/document-naming-rule` |
| &nbsp;&nbsp;↳ Sub-submenu | `Document Naming Settings` | Document Naming Pengaturan | `DocType` | `Document Naming Settings` | `/desk/data/document-naming-settings/Document Naming Settings` |
| **Grup Submenu** | `Logs` | **Logs** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Data Import Log` | Data Import Log | `DocType` | `Data Import Log` | `/desk/data/data-import-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Prepared Report` | Prepared Laporan | `DocType` | `Prepared Report` | `/desk/data/prepared-report` |

### 3.9 Sidebar: **Lokalisasi Pajak Indonesia** (`ERPNext Indonesia Localisation` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Indonesia Localisation` | **Lokalisasi Indonesia** | `Workspace` | `Indonesia Localisation` | `/desk/erpnext-indonesia-localisation/indonesia-localisation` |
| Menu Utama | `Indonesia CoreTax` | **CoreTax Indonesia (DJP)** | `Workspace` | `Indonesia CoreTax` | `/desk/erpnext-indonesia-localisation/indonesia-coretax` |
| Menu Utama | `Indonesia Localisation Settings` | **Pengaturan Pajak Indonesia** | `DocType` | `Indonesia Localisation Settings` | `/desk/erpnext-indonesia-localisation/indonesia-localisation-settings/Indonesia Localisation Settings` |
| Menu Utama | `Tax Invoice Number` | **Nomor Seri Faktur Pajak** | `DocType` | `Tax Invoice Number` | `/desk/erpnext-indonesia-localisation/tax-invoice-number` |
| Menu Utama | `Tax Invoice Number Importer` | **Impor Nomor Faktur Pajak** | `DocType` | `Tax Invoice Number Importer` | `/desk/erpnext-indonesia-localisation/tax-invoice-number-importer/Tax Invoice Number Importer` |
| Menu Utama | `Tax Invoice Exporter` | **Ekspor Faktur Pajak** | `DocType` | `Tax Invoice Exporter` | `/desk/erpnext-indonesia-localisation/tax-invoice-exporter` |
| Menu Utama | `VAT Output Metadata` | **Metadata PPN Keluaran** | `DocType` | `VAT Output Metadata` | `/desk/erpnext-indonesia-localisation/vat-output-metadata` |
| Menu Utama | `CoreTax Unit Ref` | **Ref. Satuan CoreTax** | `DocType` | `CoreTax Unit Ref` | `/desk/erpnext-indonesia-localisation/coretax-unit-ref` |
| Menu Utama | `CoreTax Barang Jasa Ref` | **Ref. Barang & Jasa CoreTax** | `DocType` | `CoreTax Barang Jasa Ref` | `/desk/erpnext-indonesia-localisation/coretax-barang-jasa-ref` |
| Menu Utama | `CoreTax Additional Info Ref` | **Ref. Info Tambahan CoreTax** | `DocType` | `CoreTax Additional Info Ref` | `/desk/erpnext-indonesia-localisation/coretax-additional-info-ref` |
| Menu Utama | `CoreTax Facility Stamp Ref` | **Ref. Cap Fasilitas CoreTax** | `DocType` | `CoreTax Facility Stamp Ref` | `/desk/erpnext-indonesia-localisation/coretax-facility-stamp-ref` |
| Menu Utama | `Coretax XML Exporter` | **Ekspor XML CoreTax DJP** | `DocType` | `Coretax XML Exporter` | `/desk/erpnext-indonesia-localisation/coretax-xml-exporter` |
| Menu Utama | `CoreTax Importer` | **Impor Referensi CoreTax** | `DocType` | `CoreTax Importer` | `/desk/erpnext-indonesia-localisation/coretax-importer` |
| Menu Utama | `CoreTax Transaction Code Ref` | **Ref. Kode Transaksi CoreTax** | `DocType` | `CoreTax Transaction Code Ref` | `/desk/erpnext-indonesia-localisation/coretax-transaction-code-ref` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `PPN Keluaran` | PPN Keluaran | `Report` | `PPN Keluaran` | `/desk/erpnext-indonesia-localisation/query-report/PPN Keluaran` |

### 3.10 Sidebar: **Email** (`Email` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Email Account` | **Akun Email** | `DocType` | `Email Account` | `/desk/email/email-account` |
| Menu Utama | `Communication` | **Communication** | `DocType` | `Communication` | `/desk/email/communication` |
| Menu Utama | `Email Domain` | **Email Domain** | `DocType` | `Email Domain` | `/desk/email/email-domain` |
| Menu Utama | `Email Queue` | **Email Queue** | `DocType` | `Email Queue` | `/desk/email/email-queue` |
| Menu Utama | `Email Template` | **Templat Email** | `DocType` | `Email Template` | `/desk/email/email-template` |
| Menu Utama | `Unhandled Email` | **Unhandled Email** | `DocType` | `Unhandled Email` | `/desk/email/unhandled-email` |

### 3.11 Sidebar: **Layanan Email (Adaptasi SMTP)** (`Email Delivery Service` | Status: **Drop/Adaptasi (Adaptasi)**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Email Delivery Analytics` | Email Pengiriman Analitik | `Report` | `Email Delivery Analytics` | `/desk/email-delivery-service/query-report/Email Delivery Analytics` |

### 3.12 Sidebar: **Agen AI (Flow)** (`Flow` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Flow` | `/desk/flow` |
| **Grup Submenu** | `Agents` | **Agents** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Agent` | Agen AI | `DocType` | `Flow Agent` | `/desk/flow/flow-agent` |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Tool` | Alat Agen AI (Tool) | `DocType` | `Flow Tool` | `/desk/flow/flow-tool` |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Trigger` | Pemicu Otomatis AI | `DocType` | `Flow Trigger` | `/desk/flow/flow-trigger` |
| **Grup Submenu** | `Knowledge` | **Knowledge** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Knowledge Base` | Basis Pengetahuan AI | `DocType` | `Flow Knowledge Base` | `/desk/flow/flow-knowledge-base` |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Knowledge Source` | Flow Knowledge Source | `DocType` | `Flow Knowledge Source` | `/desk/flow/flow-knowledge-source` |
| **Grup Submenu** | `Conversations` | **Conversations** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Session` | Sesi Percakapan AI | `DocType` | `Flow Session` | `/desk/flow/flow-session` |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Run` | Log Eksekusi AI | `DocType` | `Flow Run` | `/desk/flow/flow-run` |
| **Grup Submenu** | `Configuration` | **Configuration** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Model` | Model LLM | `DocType` | `Flow Model` | `/desk/flow/flow-model` |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Provider` | Penyedia Model LLM | `DocType` | `Flow Provider` | `/desk/flow/flow-provider` |
| &nbsp;&nbsp;↳ Sub-submenu | `Flow Knowledge Settings` | Flow Knowledge Pengaturan | `DocType` | `Flow Knowledge Settings` | `/desk/flow/flow-knowledge-settings/Flow Knowledge Settings` |

### 3.13 Sidebar: **Wilayah & Negara** (`Geo` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Country` | **Country** | `DocType` | `Country` | `/desk/geo/country` |
| Menu Utama | `Currency` | **Mata Uang** | `DocType` | `Currency` | `/desk/geo/currency` |
| Menu Utama | `Language` | **Language** | `DocType` | `Language` | `/desk/geo/language` |
| Menu Utama | `Translation` | **Translation** | `DocType` | `Translation` | `/desk/geo/translation` |

### 3.14 Sidebar: **Integrasi** (`Integrations` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Connected App` | **Connected App** | `DocType` | `Connected App` | `/desk/integrations/connected-app` |
| Menu Utama | `Push Notification Settings` | **Push Notification Pengaturan** | `DocType` | `Push Notification Settings` | `/desk/integrations/push-notification-settings/Push Notification Settings` |
| Menu Utama | `Webhook` | **Webhook** | `DocType` | `Webhook` | `/desk/integrations/webhook` |
| **Grup Submenu** | `Google` | **Google** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Google Contacts` | Google Contacts | `DocType` | `Google Contacts` | `/desk/integrations/google-contacts` |
| &nbsp;&nbsp;↳ Sub-submenu | `Google Calendar` | Google Calendar | `DocType` | `Google Calendar` | `/desk/integrations/google-calendar` |
| &nbsp;&nbsp;↳ Sub-submenu | `Google Settings` | Google Pengaturan | `DocType` | `Google Settings` | `/desk/integrations/google-settings/Google Settings` |
| **Grup Submenu** | `Authentication` | **Authentication** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Social Login Key` | Social Login Key | `DocType` | `Social Login Key` | `/desk/integrations/social-login-key` |
| &nbsp;&nbsp;↳ Sub-submenu | `LDAP Settings` | LDAP Pengaturan | `DocType` | `LDAP Settings` | `/desk/integrations/ldap-settings/LDAP Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `OAuth Client` | OAuth Client | `DocType` | `OAuth Client` | `/desk/integrations/oauth-client` |
| &nbsp;&nbsp;↳ Sub-submenu | `OAuth Provider Settings` | OAuth Provider Pengaturan | `DocType` | `OAuth Provider Settings` | `/desk/integrations/oauth-provider-settings/OAuth Provider Settings` |

### 3.15 Sidebar: **Manufaktur & Produksi** (`Manufacturing` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Manufacturing` | `/desk/manufacturing` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Manufacturing` | `/desk/manufacturing/dashboard-view/Manufacturing` |
| Menu Utama | `BOM Creator` | **BOM Creator** | `DocType` | `BOM Creator` | `/desk/manufacturing/bom-creator` |
| Menu Utama | `BOM` | **Daftar Bahan Baku (BOM)** | `DocType` | `BOM` | `/desk/manufacturing/bom` |
| Menu Utama | `Production Plan` | **Rencana Produksi** | `DocType` | `Production Plan` | `/desk/manufacturing/production-plan` |
| Menu Utama | `Work Order` | **Perintah Kerja Produksi** | `DocType` | `Work Order` | `/desk/manufacturing/work-order` |
| Menu Utama | `Job Card` | **Kartu Kerja Produksi** | `DocType` | `Job Card` | `/desk/manufacturing/job-card` |
| Menu Utama | `Stock Entry` | **Mutasi Stok** | `DocType` | `Stock Entry` | `/desk/manufacturing/stock-entry` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Production Analytics` | Produksi Analitik | `Report` | `Production Analytics` | `/desk/manufacturing/query-report/Production Analytics` |
| &nbsp;&nbsp;↳ Sub-submenu | `Work Order Summary` | Work Pesanan Ringkasan | `Report` | `Work Order Summary` | `/desk/manufacturing/query-report/Work Order Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Job Card Summary` | Job Card Ringkasan | `Report` | `Job Card Summary` | `/desk/manufacturing/query-report/Job Card Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Production Planning Report` | Produksi Planning Laporan | `Report` | `Production Planning Report` | `/desk/manufacturing/query-report/Production Planning Report` |
| &nbsp;&nbsp;↳ Sub-submenu | `Material Requirements Planning Report` | Material Requirements Planning Laporan | `Report` | `Material Requirements Planning Report` | `/desk/manufacturing/query-report/Material Requirements Planning Report` |
| **Grup Submenu** | `Subcontracting` | **Maklon & Subkontrak** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Subcontracting Order` | Pesanan Maklon Keluar | `DocType` | `Subcontracting Order` | `/desk/manufacturing/subcontracting-order` |
| &nbsp;&nbsp;↳ Sub-submenu | `Subcontracting Receipt` | Penerimaan Maklon | `DocType` | `Subcontracting Receipt` | `/desk/manufacturing/subcontracting-receipt` |
| &nbsp;&nbsp;↳ Sub-submenu | `Subcontracting BOM` | Subcontracting BOM | `DocType` | `Subcontracting BOM` | `/desk/manufacturing/subcontracting-bom` |
| &nbsp;&nbsp;↳ Sub-submenu | `Subcontracting Inward Order` | Pesanan Maklon Masuk | `DocType` | `Subcontracting Inward Order` | `/desk/manufacturing/subcontracting-inward-order` |
| &nbsp;&nbsp;↳ Sub-submenu | `Inward Order Summary` | Inward Pesanan Ringkasan | `Report` | `Subcontracting Inward Order Summary` | `/desk/manufacturing/query-report/Subcontracting Inward Order Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Raw Materials To Be Received` | Raw Materials To Be Received | `Report` | `Subcontracted Raw Materials To Be Received` | `/desk/manufacturing/query-report/Subcontracted Raw Materials To Be Received` |
| &nbsp;&nbsp;↳ Sub-submenu | `Items To Be Delivered` | Items To Be Delivered | `Report` | `Subcontracted Items To Be Delivered` | `/desk/manufacturing/query-report/Subcontracted Items To Be Delivered` |
| **Grup Submenu** | `Tools` | **Alat Bantu** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `BOM Update Tool` | BOM Update Alat | `DocType` | `BOM Update Tool` | `/desk/manufacturing/bom-update-tool/BOM Update Tool` |
| &nbsp;&nbsp;↳ Sub-submenu | `Downtime Entry` | Downtime Entri | `DocType` | `Downtime Entry` | `/desk/manufacturing/downtime-entry` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Workstation` | Stasiun Kerja / Mesin | `DocType` | `Workstation` | `/desk/manufacturing/workstation` |
| &nbsp;&nbsp;↳ Sub-submenu | `Operation` | Operasi Produksi | `DocType` | `Operation` | `/desk/manufacturing/operation` |
| &nbsp;&nbsp;↳ Sub-submenu | `Routing` | Alur Proses (Routing) | `DocType` | `Routing` | `/desk/manufacturing/routing` |
| &nbsp;&nbsp;↳ Sub-submenu | `Plant Floor` | Plant Floor | `DocType` | `Plant Floor` | `/desk/manufacturing/plant-floor` |
| &nbsp;&nbsp;↳ Sub-submenu | `Manufacturing Settings` | Pengaturan Manufaktur | `DocType` | `Manufacturing Settings` | `/desk/manufacturing/manufacturing-settings/Manufacturing Settings` |

### 3.16 Sidebar: **Pencetakan** (`Printing` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Print Format` | **Format Cetak** | `DocType` | `Print Format` | `/desk/printing/print-format` |
| Menu Utama | `Print Heading` | **Print Heading** | `DocType` | `Print Heading` | `/desk/printing/print-heading` |
| Menu Utama | `Letter Head` | **Kop Surat** | `DocType` | `Letter Head` | `/desk/printing/letter-head` |
| Menu Utama | `Print Format Editor` | **Print Format Editor** | `Page` | `print-format-builder-beta` | `/desk/printing/print-format-builder-beta` |
| Menu Utama | `Print Settings` | **Pengaturan Cetak** | `DocType` | `Print Settings` | `/desk/printing/print-settings/Print Settings` |

### 3.17 Sidebar: **Proyek** (`Projects` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Projects` | `/desk/projects` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Project` | `/desk/projects/dashboard-view/Project` |
| Menu Utama | `Project` | **Proyek** | `DocType` | `Project` | `/desk/projects/project` |
| Menu Utama | `Task` | **Tugas** | `DocType` | `Task` | `/desk/projects/task` |
| Menu Utama | `Timesheet` | **Catatan Jam Kerja** | `DocType` | `Timesheet` | `/desk/projects/timesheet` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Project Summary` | Proyek Ringkasan | `Report` | `Project Summary` | `/desk/projects/query-report/Project Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Timesheet Billing Summary` | Timesheet Billing Ringkasan | `Report` | `Timesheet Billing Summary` | `/desk/projects/query-report/Timesheet Billing Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Daily Timesheet Summary` | Daily Timesheet Ringkasan | `Report` | `Daily Timesheet Summary` | `/desk/projects/query-report/Daily Timesheet Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Delayed Tasks Summary` | Delayed Tasks Ringkasan | `Report` | `Delayed Tasks Summary` | `/desk/projects/query-report/Delayed Tasks Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Project wise Stock Tracking` | Proyek wise Stok Tracking | `Report` | `Project wise Stock Tracking` | `/desk/projects/query-report/Project wise Stock Tracking` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Activity Type` | Activity Tipe | `DocType` | `Activity Type` | `/desk/projects/activity-type` |
| &nbsp;&nbsp;↳ Sub-submenu | `Activity Cost` | Activity Cost | `DocType` | `Activity Cost` | `/desk/projects/activity-cost` |
| &nbsp;&nbsp;↳ Sub-submenu | `Project Type` | Proyek Tipe | `DocType` | `Project Type` | `/desk/projects/project-type` |
| &nbsp;&nbsp;↳ Sub-submenu | `Task Type` | Task Tipe | `DocType` | `Task Type` | `/desk/projects/task-type` |
| &nbsp;&nbsp;↳ Sub-submenu | `Project Template` | Proyek Templat | `DocType` | `Project Template` | `/desk/projects/project-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Project Update` | Proyek Update | `DocType` | `Project Update` | `/desk/projects/project-update` |
| &nbsp;&nbsp;↳ Sub-submenu | `Projects Settings` | Pengaturan Proyek | `DocType` | `Projects Settings` | `/desk/projects/projects-settings/Projects Settings` |

### 3.18 Sidebar: **Manajemen Mutu** (`Quality` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Quality` | `/desk/quality` |
| Menu Utama | `Quality Inspection` | **Inspeksi Mutu** | `DocType` | `Quality Inspection` | `/desk/quality/quality-inspection` |
| Menu Utama | `Quality Goal` | **Target Mutu** | `DocType` | `Quality Goal` | `/desk/quality/quality-goal` |
| Menu Utama | `Quality Procedure` | **Prosedur Mutu** | `DocType` | `Quality Procedure` | `/desk/quality/quality-procedure` |
| Menu Utama | `Quality Review` | **Tinjauan Mutu** | `DocType` | `Quality Review` | `/desk/quality/quality-review` |
| Menu Utama | `Non Conformance` | **Ketidaksesuaian Mutu** | `DocType` | `Non Conformance` | `/desk/quality/non-conformance` |
| Menu Utama | `Quality Action` | **Tindakan Mutu** | `DocType` | `Quality Action` | `/desk/quality/quality-action` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Quality Inspection Summary` | Mutu Inspection Ringkasan | `Report` | `Quality Inspection Summary` | `/desk/quality/query-report/Quality Inspection Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Review` | Review | `Report` | `Review` | `/desk/quality/query-report/Review` |
| &nbsp;&nbsp;↳ Sub-submenu | `Maintenance Schedules` | Pemeliharaan Schedules | `Report` | `Maintenance Schedules` | `/desk/quality/query-report/Maintenance Schedules` |
| **Grup Submenu** | `Meetings & Feedback` | **Meetings & Feedback** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Quality Meeting` | Rapat Mutu | `DocType` | `Quality Meeting` | `/desk/quality/quality-meeting` |
| &nbsp;&nbsp;↳ Sub-submenu | `Quality Feedback` | Umpan Balik Mutu | `DocType` | `Quality Feedback` | `/desk/quality/quality-feedback` |
| **Grup Submenu** | `Maintenance` | **Pemeliharaan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Maintenance Schedule` | Jadwal Pemeliharaan | `DocType` | `Maintenance Schedule` | `/desk/quality/maintenance-schedule` |
| &nbsp;&nbsp;↳ Sub-submenu | `Maintenance Visit` | Kunjungan Pemeliharaan | `DocType` | `Maintenance Visit` | `/desk/quality/maintenance-visit` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Quality Inspection Template` | Mutu Inspection Templat | `DocType` | `Quality Inspection Template` | `/desk/quality/quality-inspection-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Feedback Template` | Feedback Templat | `DocType` | `Quality Feedback Template` | `/desk/quality/quality-feedback-template` |

### 3.19 Sidebar: **Penjualan** (`Selling` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Selling` | `/desk/selling` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Selling` | `/desk/selling/dashboard-view/Selling` |
| Menu Utama | `Customer` | **Pelanggan** | `DocType` | `Customer` | `/desk/selling/customer` |
| Menu Utama | `Quotation` | **Penawaran Penjualan** | `DocType` | `Quotation` | `/desk/selling/quotation` |
| Menu Utama | `Sales Order` | **Pesanan Penjualan** | `DocType` | `Sales Order` | `/desk/selling/sales-order` |
| Menu Utama | `Delivery Note` | **Surat Jalan** | `DocType` | `Delivery Note` | `/desk/selling/delivery-note` |
| Menu Utama | `Sales Invoice` | **Faktur Penjualan** | `DocType` | `Sales Invoice` | `/desk/selling/sales-invoice` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Analytics` | Analitik Penjualan | `Report` | `Sales Analytics` | `/desk/selling/query-report/Sales Analytics` |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Register` | Penjualan Daftar | `Report` | `Sales Register` | `/desk/selling/query-report/Sales Register` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Receivable` | Piutang Usaha | `Report` | `Accounts Receivable` | `/desk/selling/query-report/Accounts Receivable` |
| &nbsp;&nbsp;↳ Sub-submenu | `Accounts Receivable Summary` | Accounts Receivable Ringkasan | `Report` | `Accounts Receivable Summary` | `/desk/selling/query-report/Accounts Receivable Summary` |
| &nbsp;&nbsp;↳ Sub-submenu | `Gross Profit` | Gross Profit | `Report` | `Gross Profit` | `/desk/selling/query-report/Gross Profit` |
| **Grup Submenu** | `Items` | **Items** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Item` | Barang / Produk | `DocType` | `Item` | `/desk/selling/item` |
| &nbsp;&nbsp;↳ Sub-submenu | `Price List` | Daftar Harga | `DocType` | `Price List` | `/desk/selling/price-list` |
| &nbsp;&nbsp;↳ Sub-submenu | `Pricing Rule` | Aturan Harga & Diskon | `DocType` | `Pricing Rule` | `/desk/selling/pricing-rule` |
| **Grup Submenu** | `POS` | **POS** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `POS Profile` | Profil Kasir (POS) | `DocType` | `POS Profile` | `/desk/selling/pos-profile` |
| &nbsp;&nbsp;↳ Sub-submenu | `POS Invoice` | Faktur Kasir (POS) | `DocType` | `POS Invoice` | `/desk/selling/pos-invoice` |
| &nbsp;&nbsp;↳ Sub-submenu | `POS Settings` | POS Pengaturan | `DocType` | `POS Settings` | `/desk/selling/pos-settings/POS Settings` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Customer Group` | Grup Pelanggan | `DocType` | `Customer Group` | `/desk/selling/customer-group` |
| &nbsp;&nbsp;↳ Sub-submenu | `Territory` | Wilayah Pemasaran | `DocType` | `Territory` | `/desk/selling/territory` |
| &nbsp;&nbsp;↳ Sub-submenu | `Sales Person` | Tenaga Penjual (Sales) | `DocType` | `Sales Person` | `/desk/selling/sales-person` |
| &nbsp;&nbsp;↳ Sub-submenu | `Selling Settings` | Pengaturan Penjualan | `DocType` | `Selling Settings` | `/desk/selling/selling-settings/Selling Settings` |

### 3.20 Sidebar: **Pengaturan Awal** (`Setup` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Home` | `/desk/setup/home` |
| Menu Utama | `Company` | **Perusahaan** | `DocType` | `Company` | `/desk/setup/company` |
| Menu Utama | `Users` | **Pengguna & Akses** | `DocType` | `User` | `/desk/setup/user` |
| **Grup Submenu** | `Organization` | **Organisasi** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Branch` | Cabang | `DocType` | `Branch` | `/desk/setup/branch` |
| &nbsp;&nbsp;↳ Sub-submenu | `Department` | Departemen | `DocType` | `Department` | `/desk/setup/department` |
| &nbsp;&nbsp;↳ Sub-submenu | `Designation` | Jabatan | `DocType` | `Designation` | `/desk/setup/designation` |
| &nbsp;&nbsp;↳ Sub-submenu | `Holiday List` | Daftar Hari Libur | `DocType` | `Holiday List` | `/desk/setup/holiday-list` |
| **Grup Submenu** | `Access` | **Hak Akses** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Role` | Peran (Role) | `DocType` | `Role` | `/desk/setup/role` |
| &nbsp;&nbsp;↳ Sub-submenu | `Role Permissions` | Izin Peran | `Page` | `permission-manager` | `/desk/setup/permission-manager` |
| &nbsp;&nbsp;↳ Sub-submenu | `User Permissions` | Izin Data Pengguna | `DocType` | `User Permission` | `/desk/setup/user-permission` |
| &nbsp;&nbsp;↳ Sub-submenu | `Authorization Rule` | Aturan Otorisasi | `DocType` | `Authorization Rule` | `/desk/setup/authorization-rule` |
| **Grup Submenu** | `Printing` | **Pencetakan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Letter Head` | Kop Surat | `DocType` | `Letter Head` | `/desk/setup/letter-head` |
| &nbsp;&nbsp;↳ Sub-submenu | `Print Format` | Format Cetak | `DocType` | `Print Format` | `/desk/setup/print-format` |
| &nbsp;&nbsp;↳ Sub-submenu | `Print Settings` | Pengaturan Cetak | `DocType` | `Print Settings` | `/desk/setup/print-settings/Print Settings` |
| **Grup Submenu** | `Email` | **Email** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Email Account` | Akun Email | `DocType` | `Email Account` | `/desk/setup/email-account` |
| &nbsp;&nbsp;↳ Sub-submenu | `Email Template` | Templat Email | `DocType` | `Email Template` | `/desk/setup/email-template` |
| &nbsp;&nbsp;↳ Sub-submenu | `Email Digest` | Email Digest | `DocType` | `Email Digest` | `/desk/setup/email-digest` |
| **Grup Submenu** | `Data` | **Manajemen Data** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Data Import` | Impor Data | `DocType` | `Data Import` | `/desk/setup/data-import` |
| &nbsp;&nbsp;↳ Sub-submenu | `Rename Tool` | Rename Alat | `DocType` | `Rename Tool` | `/desk/setup/rename-tool/Rename Tool` |
| &nbsp;&nbsp;↳ Sub-submenu | `Bulk Transaction Log` | Bulk Transaction Log | `DocType` | `Bulk Transaction Log` | `/desk/setup/bulk-transaction-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Transaction Deletion Record` | Transaction Deletion Record | `DocType` | `Transaction Deletion Record` | `/desk/setup/transaction-deletion-record` |
| **Grup Submenu** | `Integrations` | **Integrasi** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Incoming Call Settings` | Incoming Call Pengaturan | `DocType` | `Incoming Call Settings` | `/desk/setup/incoming-call-settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Voice Call Settings` | Voice Call Pengaturan | `DocType` | `Voice Call Settings` | `/desk/setup/voice-call-settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Call Log` | Call Log | `DocType` | `Call Log` | `/desk/setup/call-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Telephony Call Type` | Telephony Call Tipe | `DocType` | `Telephony Call Type` | `/desk/setup/telephony-call-type` |
| &nbsp;&nbsp;↳ Sub-submenu | `Communication Medium` | Communication Medium | `DocType` | `Communication Medium` | `/desk/setup/communication-medium` |
| &nbsp;&nbsp;↳ Sub-submenu | `Code List` | Code Daftar | `DocType` | `Code List` | `/desk/setup/code-list` |
| &nbsp;&nbsp;↳ Sub-submenu | `Common Code` | Common Code | `DocType` | `Common Code` | `/desk/setup/common-code` |
| Menu Utama | `System Settings` | **Pengaturan Sistem** | `DocType` | `System Settings` | `/desk/setup/system-settings/System Settings` |
| Menu Utama | `Global Defaults` | **Pengaturan Global** | `DocType` | `Global Defaults` | `/desk/setup/global-defaults/Global Defaults` |

### 3.21 Sidebar: **Persediaan & Gudang** (`Stock` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Stock` | `/desk/stock` |
| Menu Utama | `Dashboard` | **Dasbor** | `Dashboard` | `Stock` | `/desk/stock/dashboard-view/Stock` |
| Menu Utama | `Item` | **Barang / Produk** | `DocType` | `Item` | `/desk/stock/item` |
| Menu Utama | `Warehouse` | **Gudang** | `DocType` | `Warehouse` | `/desk/stock/warehouse` |
| Menu Utama | `Material Request` | **Permintaan Material** | `DocType` | `Material Request` | `/desk/stock/material-request` |
| Menu Utama | `Stock Entry` | **Mutasi Stok** | `DocType` | `Stock Entry` | `/desk/stock/stock-entry` |
| Menu Utama | `Stock Reconciliation` | **Penyesuaian / Opname Stok** | `DocType` | `Stock Reconciliation` | `/desk/stock/stock-reconciliation` |
| Menu Utama | `Purchase Receipt` | **Penerimaan Barang** | `DocType` | `Purchase Receipt` | `/desk/stock/purchase-receipt` |
| Menu Utama | `Delivery Note` | **Surat Jalan** | `DocType` | `Delivery Note` | `/desk/stock/delivery-note` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Ledger` | Kartu Stok (Ledger) | `Report` | `Stock Ledger` | `/desk/stock/query-report/Stock Ledger` |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Balance` | Saldo Persediaan | `Report` | `Stock Balance` | `/desk/stock/query-report/Stock Balance` |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Projected Qty` | Stok Projected Qty | `Report` | `Stock Projected Qty` | `/desk/stock/query-report/Stock Projected Qty` |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Ageing` | Stok Ageing | `Report` | `Stock Ageing` | `/desk/stock/query-report/Stock Ageing` |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Analytics` | Stok Analitik | `Report` | `Stock Analytics` | `/desk/stock/query-report/Stock Analytics` |
| **Grup Submenu** | `Tools` | **Alat Bantu** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Pick List` | Daftar Pengambilan (Pick List) | `DocType` | `Pick List` | `/desk/stock/pick-list` |
| &nbsp;&nbsp;↳ Sub-submenu | `Landed Cost Voucher` | Voucher Biaya Tambahan | `DocType` | `Landed Cost Voucher` | `/desk/stock/landed-cost-voucher` |
| &nbsp;&nbsp;↳ Sub-submenu | `Quality Inspection` | Inspeksi Mutu | `DocType` | `Quality Inspection` | `/desk/stock/quality-inspection` |
| &nbsp;&nbsp;↳ Sub-submenu | `Packing Slip` | Slip Pengepakan | `DocType` | `Packing Slip` | `/desk/stock/packing-slip` |
| **Grup Submenu** | `Serial & Batch` | **Serial & Batch** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Serial No` | Nomor Seri | `DocType` | `Serial No` | `/desk/stock/serial-no` |
| &nbsp;&nbsp;↳ Sub-submenu | `Batch No` | Batch No | `DocType` | `Batch` | `/desk/stock/batch` |
| &nbsp;&nbsp;↳ Sub-submenu | `Serial and Batch Bundle` | Bundel Seri & Batch | `DocType` | `Serial and Batch Bundle` | `/desk/stock/serial-and-batch-bundle` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Item Group` | Grup Barang | `DocType` | `Item Group` | `/desk/stock/item-group` |
| &nbsp;&nbsp;↳ Sub-submenu | `Item Attribute` | Barang Attribute | `DocType` | `Item Attribute` | `/desk/stock/item-attribute` |
| &nbsp;&nbsp;↳ Sub-submenu | `Brand` | Brand | `DocType` | `Brand` | `/desk/stock/brand` |
| &nbsp;&nbsp;↳ Sub-submenu | `Unit of Measure (UOM)` | Unit of Measure (UOM) | `DocType` | `UOM` | `/desk/stock/uom` |
| &nbsp;&nbsp;↳ Sub-submenu | `Inventory Dimension` | Inventory Dimension | `DocType` | `Inventory Dimension` | `/desk/stock/inventory-dimension` |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Settings` | Pengaturan Persediaan | `DocType` | `Stock Settings` | `/desk/stock/stock-settings/Stock Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Item Variant Settings` | Barang Variant Pengaturan | `DocType` | `Item Variant Settings` | `/desk/stock/item-variant-settings/Item Variant Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Delivery Settings` | Pengiriman Pengaturan | `DocType` | `Delivery Settings` | `/desk/stock/delivery-settings/Delivery Settings` |
| &nbsp;&nbsp;↳ Sub-submenu | `Stock Reposting Settings` | Stok Reposting Pengaturan | `DocType` | `Stock Reposting Settings` | `/desk/stock/stock-reposting-settings/Stock Reposting Settings` |

### 3.22 Sidebar: **Studio (Drop Desktop)** (`Studio` | Status: **Drop/Adaptasi (Drop)**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Studio App` | **Studio App** | `DocType` | `Studio App` | `/desk/studio/studio-app` |
| Menu Utama | `Editor` | **Editor** | `URL` | `/studio` | `/studio` |
| Menu Utama | `Studio Page` | **Studio Page** | `DocType` | `Studio Page` | `/desk/studio/studio-page` |
| Menu Utama | `Studio Component` | **Studio Component** | `DocType` | `Studio Component` | `/desk/studio/studio-component` |
| Menu Utama | `Studio AI Session` | **Studio AI Session** | `DocType` | `Studio AI Session` | `/desk/studio/studio-ai-session` |
| Menu Utama | `Studio Settings` | **Studio Pengaturan** | `DocType` | `Studio Settings` | `/desk/studio/studio-settings/Studio Settings` |

### 3.23 Sidebar: **Layanan Pelanggan** (`Support` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Support` | `/desk/support` |
| Menu Utama | `Issue` | **Tiket Dukungan** | `DocType` | `Issue` | `/desk/support/issue` |
| Menu Utama | `Maintenance Schedule` | **Jadwal Pemeliharaan** | `DocType` | `Maintenance Schedule` | `/desk/support/maintenance-schedule` |
| Menu Utama | `Maintenance Visit` | **Kunjungan Pemeliharaan** | `DocType` | `Maintenance Visit` | `/desk/support/maintenance-visit` |
| Menu Utama | `Warranty Claim` | **Klaim Garansi** | `DocType` | `Warranty Claim` | `/desk/support/warranty-claim` |
| **Grup Submenu** | `Setup` | **Pengaturan Awal** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Issue Type` | Issue Tipe | `DocType` | `Issue Type` | `/desk/support/issue-type` |
| &nbsp;&nbsp;↳ Sub-submenu | `Issue Priority` | Issue Priority | `DocType` | `Issue Priority` | `/desk/support/issue-priority` |
| &nbsp;&nbsp;↳ Sub-submenu | `Service Level Agreement` | Perjanjian SLA | `DocType` | `Service Level Agreement` | `/desk/support/service-level-agreement` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `First Response Time for Issues` | First Response Time for Issues | `Report` | `First Response Time for Issues` | `/desk/support/query-report/First Response Time for Issues` |
| Menu Utama | `Support Settings` | **Pengaturan Dukungan** | `DocType` | `Support Settings` | `/desk/support/support-settings/Support Settings` |

### 3.24 Sidebar: **Administrasi Sistem** (`System` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `System Health Report` | **System Health Laporan** | `DocType` | `System Health Report` | `/desk/system/system-health-report/System Health Report` |
| Menu Utama | `System Settings` | **Pengaturan Sistem** | `DocType` | `System Settings` | `/desk/system/system-settings/System Settings` |
| Menu Utama | `Patch Log` | **Patch Log** | `DocType` | `Patch Log` | `/desk/system/patch-log` |
| Menu Utama | `Version` | **Version** | `DocType` | `Version` | `/desk/system/version` |
| **Grup Submenu** | `Jobs` | **Jobs** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Scheduled Job Type` | Penjadwalan Tugas Latar | `DocType` | `Scheduled Job Type` | `/desk/system/scheduled-job-type` |
| &nbsp;&nbsp;↳ Sub-submenu | `Scheduled Job Log` | Scheduled Job Log | `DocType` | `Scheduled Job Log` | `/desk/system/scheduled-job-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `RQ Job` | RQ Job | `DocType` | `RQ Job` | `/desk/system/rq-job` |
| &nbsp;&nbsp;↳ Sub-submenu | `RQ Worker` | RQ Worker | `DocType` | `RQ Worker` | `/desk/system/rq-worker` |
| **Grup Submenu** | `Logs` | **Logs** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Error Log` | Log Kesalahan | `DocType` | `Error Log` | `/desk/system/error-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Activity Log` | Log Aktivitas | `DocType` | `Activity Log` | `/desk/system/activity-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Access Log` | Access Log | `DocType` | `Access Log` | `/desk/system/access-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `API Request Log` | API Permintaan Log | `DocType` | `API Request Log` | `/desk/system/api-request-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `View Log` | View Log | `DocType` | `View Log` | `/desk/system/view-log` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Database Storage Usage By Tables` | Database Storage Usage By Tables | `Report` | `Database Storage Usage By Tables` | `/desk/system/query-report/Database Storage Usage By Tables` |
| &nbsp;&nbsp;↳ Sub-submenu | `Prepared Report Analytics` | Prepared Laporan Analitik | `Report` | `Prepared Report Analytics` | `/desk/system/query-report/Prepared Report Analytics` |

### 3.25 Sidebar: **Pengguna & Akses** (`Users` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Users` | `/desk/users` |
| Menu Utama | `User` | **Pengguna** | `DocType` | `User` | `/desk/users/user` |
| Menu Utama | `Role` | **Peran (Role)** | `DocType` | `Role` | `/desk/users/role` |
| Menu Utama | `User Group` | **Pengguna Grup** | `DocType` | `User Group` | `/desk/users/user-group` |
| Menu Utama | `User Invitation` | **Pengguna Invitation** | `DocType` | `User Invitation` | `/desk/users/user-invitation` |
| **Grup Submenu** | `Profiles` | **Profiles** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Role Profile` | Profil Peran | `DocType` | `Role Profile` | `/desk/users/role-profile` |
| &nbsp;&nbsp;↳ Sub-submenu | `Module Profile` | Profil Modul | `DocType` | `Module Profile` | `/desk/users/module-profile` |
| &nbsp;&nbsp;↳ Sub-submenu | `User Type` | Pengguna Tipe | `DocType` | `User Type` | `/desk/users/user-type` |
| **Grup Submenu** | `Permissions` | **Permissions** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Role Permissions Manager` | Role Permissions Manajer | `Page` | `permission-manager` | `/desk/users/permission-manager` |
| &nbsp;&nbsp;↳ Sub-submenu | `User Permission` | Pengguna Permission | `DocType` | `User Permission` | `/desk/users/user-permission` |
| &nbsp;&nbsp;↳ Sub-submenu | `Role Permission for Page and Report` | Role Permission for Page and Laporan | `DocType` | `Role Permission for Page and Report` | `/desk/users/role-permission-for-page-and-report/Role Permission for Page and Report` |
| &nbsp;&nbsp;↳ Sub-submenu | `Permission Inspector` | Permission Inspector | `DocType` | `Permission Inspector` | `/desk/users/permission-inspector/Permission Inspector` |
| **Grup Submenu** | `Logs` | **Logs** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Activity Log` | Log Aktivitas | `DocType` | `Activity Log` | `/desk/users/activity-log` |
| &nbsp;&nbsp;↳ Sub-submenu | `Access Log` | Access Log | `DocType` | `Access Log` | `/desk/users/access-log` |
| **Grup Submenu** | `Reports` | **Laporan** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Permitted Documents For User` | Permitted Documents For Pengguna | `Report` | `Permitted Documents For User` | `/desk/users/query-report/Permitted Documents For User` |
| &nbsp;&nbsp;↳ Sub-submenu | `Document Share Report` | Document Share Laporan | `Report` | `Document Share Report` | `/desk/users/docshare/view/report/Document Share Report` |
| &nbsp;&nbsp;↳ Sub-submenu | `User Doctype Permissions` | Pengguna Doctype Permissions | `Report` | `User Doctype Permissions` | `/desk/users/query-report/User Doctype Permissions` |

### 3.26 Sidebar: **Situs Web (Drop Desktop)** (`Website` | Status: **Drop/Adaptasi (Drop)**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Home` | **Beranda** | `Workspace` | `Website` | `/desk/website` |
| Menu Utama | `Web Page` | **Web Page** | `DocType` | `Web Page` | `/desk/website/web-page` |
| Menu Utama | `Web Form` | **Web Form** | `DocType` | `Web Form` | `/desk/website/web-form` |
| Menu Utama | `Website Settings` | **Website Pengaturan** | `DocType` | `Website Settings` | `/desk/website/website-settings/Website Settings` |
| Menu Utama | `Portal Settings` | **Portal Pengaturan** | `DocType` | `Portal Settings` | `/desk/website/portal-settings/Portal Settings` |
| **Grup Submenu** | `Customize` | **Customize** | `Section Break` | - | - |
| &nbsp;&nbsp;↳ Sub-submenu | `Website Script` | Website Script | `DocType` | `Website Script` | `/desk/website/website-script/Website Script` |
| &nbsp;&nbsp;↳ Sub-submenu | `Website Theme` | Website Theme | `DocType` | `Website Theme` | `/desk/website/website-theme` |

### 3.27 Sidebar: **Alur Persetujuan** (`Workflow` | Status: **Aktif**)

| Tingkat | Label ERPNext | Label Bahasa Indonesia Countimo | Tipe Target | Target (`link_to`) | Rute Referensi |
|---|---|---|---|---|---|
| Menu Utama | `Workflow` | **Alur Persetujuan** | `DocType` | `Workflow` | `/desk/workflow` |
| Menu Utama | `Workflow State` | **Status Alur Persetujuan** | `DocType` | `Workflow State` | `/desk/workflow-state` |
| Menu Utama | `Workflow Action Master` | **Aksi Alur Persetujuan** | `DocType` | `Workflow Action Master` | `/desk/workflow-action-master` |
| Menu Utama | `Workflow Action` | **Workflow Action** | `DocType` | `Workflow Action` | `/desk/workflow-action` |
| Menu Utama | `Workflow Transition Tasks` | **Workflow Transition Tasks** | `DocType` | `Workflow Transition Tasks` | `/desk/workflow-transition-tasks` |
| Menu Utama | `Workflow Builder` | **Workflow Builder** | `Page` | `workflow-builder` | `/desk/workflow-builder` |

---

## 4. Pemetaan Lengkap Seluruh `27` Workspaces (`33` Shortcut, `59` Kartu Submenu, `335` Tautan Sub-submenu)

> **Sumber**: `erpnext-harvest/raw/workspaces/*.json` & `erpnext-harvest/ui/desktop_pages/*.json`.

### 4.1 Ruang Kerja: **Akuntansi** (`Accounting` | Modul: `Accounts` | Status: **Aktif** | Rute: `/desk/accounting`)
- **Komponen**: Shortcut=0 | Kartu=11 | Tautan Kartu=81 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Financial Statements** (`Financial Statements`, `9` tautan):
  - **Laba Rugi** (`Profit and Loss`) -> `Report`: `Profit and Loss Statement`
  - **Neraca Keuangan** (`Balance Sheet`) -> `Report`: `Balance Sheet`
  - **Laporan Arus Kas** (`Cash Flow`) -> `Report`: `Cash Flow`
  - **Neraca Saldo** (`Trial Balance`) -> `Report`: `Trial Balance`
  - **Buku Besar** (`General Ledger`) -> `Report`: `General Ledger`
  - **Laporan Konsolidasi** (`Consolidated Report`) -> `Report`: `Consolidated Financial Statement`
  - **Custom Financial Statement** (`Custom Financial Statement`) -> `Report`: `Custom Financial Statement`
  - **Consolidated Trial Balance** (`Consolidated Trial Balance`) -> `Report`: `Consolidated Trial Balance`
  - **Financial Ratios** (`Financial Ratios`) -> `Report`: `Financial Ratios`
- **Kartu Submenu — Receivables & Payables** (`Receivables & Payables`, `9` tautan):
  - **Piutang Usaha** (`Accounts Receivable`) -> `Report`: `Accounts Receivable`
  - **Accounts Receivable Ringkasan** (`Accounts Receivable Summary`) -> `Report`: `Accounts Receivable Summary`
  - **Utang Usaha** (`Accounts Payable`) -> `Report`: `Accounts Payable`
  - **Accounts Payable Ringkasan** (`Accounts Payable Summary`) -> `Report`: `Accounts Payable Summary`
  - **Pelanggan Ledger Ringkasan** (`Customer Ledger Summary`) -> `Report`: `Customer Ledger Summary`
  - **Pemasok Ledger Ringkasan** (`Supplier Ledger Summary`) -> `Report`: `Supplier Ledger Summary`
  - **Neraca Saldo per Pihak** (`Trial Balance for Party`) -> `Report`: `Trial Balance for Party`
  - **Pelanggan Credit Balance** (`Customer Credit Balance`) -> `Report`: `Customer Credit Balance`
  - **Pembayaran Period Based On Faktur Date** (`Payment Period Based On Invoice Date`) -> `Report`: `Payment Period Based On Invoice Date`
- **Kartu Submenu — Registers & Profitability** (`Registers & Profitability`, `11` tautan):
  - **Penjualan Daftar** (`Sales Register`) -> `Report`: `Sales Register`
  - **Pembelian Daftar** (`Purchase Register`) -> `Report`: `Purchase Register`
  - **Barang-wise Penjualan Daftar** (`Item-wise Sales Register`) -> `Report`: `Item-wise Sales Register`
  - **Barang-wise Pembelian Daftar** (`Item-wise Purchase Register`) -> `Report`: `Item-wise Purchase Register`
  - **Gross Profit** (`Gross Profit`) -> `Report`: `Gross Profit`
  - **Analisis Profitabilitas** (`Profitability Analysis`) -> `Report`: `Profitability Analysis`
  - **Gross and Net Profit Laporan** (`Gross and Net Profit Report`) -> `Report`: `Gross and Net Profit Report`
  - **Deferred Revenue and Expense** (`Deferred Revenue and Expense`) -> `Report`: `Deferred Revenue and Expense`
  - **Penjualan Faktur Trends** (`Sales Invoice Trends`) -> `Report`: `Sales Invoice Trends`
  - **Pembelian Faktur Trends** (`Purchase Invoice Trends`) -> `Report`: `Purchase Invoice Trends`
  - **Penjualan Pembayaran Ringkasan** (`Sales Payment Summary`) -> `Report`: `Sales Payment Summary`
- **Kartu Submenu — Pajak & Compliance** (`Tax & Compliance`, `7` tautan):
  - **TDS Computation Ringkasan** (`TDS Computation Summary`) -> `Report`: `TDS Computation Summary`
  - **Pajak Withholding Rincian** (`Tax Withholding Details`) -> `Report`: `Tax Withholding Details`
  - **UAE VAT 201** (`UAE VAT 201`) -> `Report`: `UAE VAT 201`
  - **VAT Audit Laporan** (`VAT Audit Report`) -> `Report`: `VAT Audit Report`
  - **South Africa VAT Pengaturan** (`South Africa VAT Settings`) -> `DocType`: `South Africa VAT Settings`
  - **IRS 1099** (`IRS 1099`) -> `Report`: `IRS 1099`
  - **Electronic Faktur Daftar** (`Electronic Invoice Register`) -> `Report`: `Electronic Invoice Register`
- **Kartu Submenu — Invoicing & Payments** (`Invoicing & Payments`, `6` tautan):
  - **Permintaan Pembayaran** (`Payment Request`) -> `DocType`: `Payment Request`
  - **Pembayaran Pesanan** (`Payment Order`) -> `DocType`: `Payment Order`
  - **Penagihan Keterlambatan** (`Dunning`) -> `DocType`: `Dunning`
  - **Faktur Discounting** (`Invoice Discounting`) -> `DocType`: `Invoice Discounting`
  - **Subscription** (`Subscription`) -> `DocType`: `Subscription`
  - **Subscription Plan** (`Subscription Plan`) -> `DocType`: `Subscription Plan`
- **Kartu Submenu — Perbankan** (`Banking`, `10` tautan):
  - **Bank Reconciliation (old)** (`Bank Reconciliation (old)`) -> `DocType`: `Bank Reconciliation Tool`
  - **Mutasi Bank** (`Bank Transaction`) -> `DocType`: `Bank Transaction`
  - **Bank Statement Import** (`Bank Statement Import`) -> `DocType`: `Bank Statement Import`
  - **Bank** (`Bank`) -> `DocType`: `Bank`
  - **Bank Akun Tipe** (`Bank Account Type`) -> `DocType`: `Bank Account Type`
  - **Bank Akun Subtype** (`Bank Account Subtype`) -> `DocType`: `Bank Account Subtype`
  - **Bank Guarantee** (`Bank Guarantee`) -> `DocType`: `Bank Guarantee`
  - **Plaid Pengaturan** (`Plaid Settings`) -> `DocType`: `Plaid Settings`
  - **Bank Reconciliation Statement** (`Bank Reconciliation Statement`) -> `Report`: `Bank Reconciliation Statement`
  - **Bank Clearance Ringkasan** (`Bank Clearance Summary`) -> `Report`: `Bank Clearance Summary`
- **Kartu Submenu — Reconciliation** (`Reconciliation`, `3` tautan):
  - **Rekonsiliasi Pembayaran** (`Payment Reconciliation`) -> `DocType`: `Payment Reconciliation`
  - **Process Pembayaran Reconciliation** (`Process Payment Reconciliation`) -> `DocType`: `Process Payment Reconciliation`
  - **Batalkan Rekonsiliasi Pembayaran** (`Unreconcile Payment`) -> `DocType`: `Unreconcile Payment`
- **Kartu Submenu — Opening & Closing** (`Opening & Closing`, `6` tautan):
  - **COA Importer** (`COA Importer`) -> `DocType`: `Chart of Accounts Importer`
  - **Opening Faktur Alat** (`Opening Invoice Tool`) -> `DocType`: `Opening Invoice Creation Tool`
  - **Accounting Period** (`Accounting Period`) -> `DocType`: `Accounting Period`
  - **FX Revaluation** (`FX Revaluation`) -> `DocType`: `Exchange Rate Revaluation`
  - **Voucher Tutup Buku** (`Period Closing Voucher`) -> `DocType`: `Period Closing Voucher`
  - **Process Deferred Accounting** (`Process Deferred Accounting`) -> `DocType`: `Process Deferred Accounting`
- **Kartu Submenu — Ledger Tools** (`Ledger Tools`, `5` tautan):
  - **Repost Accounting Ledger** (`Repost Accounting Ledger`) -> `DocType`: `Repost Accounting Ledger`
  - **Repost Pembayaran Ledger** (`Repost Payment Ledger`) -> `DocType`: `Repost Payment Ledger`
  - **Ledger Merge** (`Ledger Merge`) -> `DocType`: `Ledger Merge`
  - **Ledger Health Monitor** (`Ledger Health Monitor`) -> `DocType`: `Ledger Health Monitor`
  - **Process Statement Of Accounts** (`Process Statement Of Accounts`) -> `DocType`: `Process Statement Of Accounts`
- **Kartu Submenu — Share Management** (`Share Management`, `5` tautan):
  - **Shareholder** (`Shareholder`) -> `DocType`: `Shareholder`
  - **Share Transfer** (`Share Transfer`) -> `DocType`: `Share Transfer`
  - **Share Tipe** (`Share Type`) -> `DocType`: `Share Type`
  - **Share Ledger** (`Share Ledger`) -> `Report`: `Share Ledger`
  - **Share Balance** (`Share Balance`) -> `Report`: `Share Balance`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `10` tautan):
  - **Mata Uang** (`Currency`) -> `DocType`: `Currency`
  - **Finance Book** (`Finance Book`) -> `DocType`: `Finance Book`
  - **Journal Entri Templat** (`Journal Entry Template`) -> `DocType`: `Journal Entry Template`
  - **Kategori Pajak** (`Tax Category`) -> `DocType`: `Tax Category`
  - **Pajak Withholding Grup** (`Tax Withholding Group`) -> `DocType`: `Tax Withholding Group`
  - **Deduction Certificate** (`Deduction Certificate`) -> `DocType`: `Lower Deduction Certificate`
  - **Dunning Tipe** (`Dunning Type`) -> `DocType`: `Dunning Type`
  - **Cheque Print Templat** (`Cheque Print Template`) -> `DocType`: `Cheque Print Template`
  - **Currency Exchange Pengaturan** (`Currency Exchange Settings`) -> `DocType`: `Currency Exchange Settings`
  - **Subscription Pengaturan** (`Subscription Settings`) -> `DocType`: `Subscription Settings`

### 4.2 Ruang Kerja: **Laporan Keuangan** (`Financial Reports` | Modul: `Accounts` | Status: **Aktif** | Rute: `/desk/financial-reports`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0

### 4.3 Ruang Kerja: **Faktur & Penagihan** (`Invoicing` | Modul: `Accounts` | Status: **Aktif** | Rute: `/desk/invoicing`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0

### 4.4 Ruang Kerja: **Pembayaran** (`Payments` | Modul: `Accounts` | Status: **Aktif** | Rute: `/desk/payments`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0

### 4.5 Ruang Kerja: **Aset Tetap** (`Assets` | Modul: `Assets` | Status: **Aktif** | Rute: `/desk/assets`)
- **Komponen**: Shortcut=0 | Kartu=2 | Tautan Kartu=8 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Aset Laporan** (`Asset Reports`, `5` tautan):
  - **Fixed Aset Daftar** (`Fixed Asset Register`) -> `Report`: `Fixed Asset Register`
  - **Aset Depreciation Ledger** (`Asset Depreciation Ledger`) -> `Report`: `Asset Depreciation Ledger`
  - **Aset Depreciations and Balances** (`Asset Depreciations and Balances`) -> `Report`: `Asset Depreciations and Balances`
  - **Aset Activity** (`Asset Activity`) -> `Report`: `Asset Activity`
  - **Aset Pemeliharaan Laporan** (`Asset Maintenance Report`) -> `Report`: `Asset Maintenance`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `3` tautan):
  - **Barang / Produk** (`Item`) -> `DocType`: `Item`
  - **Aset Shift Factor** (`Asset Shift Factor`) -> `DocType`: `Asset Shift Factor`
  - **Aset Shift Allocation** (`Asset Shift Allocation`) -> `DocType`: `Asset Shift Allocation`

### 4.6 Ruang Kerja: **Otomasi** (`Automation` | Modul: `Automation` | Status: **Aktif** | Rute: `/desk/automation`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0

### 4.7 Ruang Kerja: **Pengembang & Sistem** (`Build` | Modul: `Build` | Status: **Aktif** | Rute: `/desk/build`)
- **Komponen**: Shortcut=2 | Kartu=6 | Tautan Kartu=23 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0
- **Pintasan (Shortcuts)**: **Definisi Entitas (DocType)** (`DocType` -> `DocType:DocType`), **Module Def** (`Module Def` -> `DocType:Module Def`)
- **Kartu Submenu — Customization** (`Customization`, `4` tautan):
  - **Customize Form** (`Customize Form`) -> `DocType`: `Customize Form`
  - **Field Kustom** (`Custom Field`) -> `DocType`: `Custom Field`
  - **Custom Translation** (`Custom Translation`) -> `DocType`: `Translation`
  - **Navbar Pengaturan** (`Navbar Settings`) -> `DocType`: `Navbar Settings`
- **Kartu Submenu — Modules** (`Modules`, `2` tautan):
  - **Module Def** (`Module Def`) -> `DocType`: `Module Def`
  - **Module Onboarding** (`Module Onboarding`) -> `DocType`: `Module Onboarding`
- **Kartu Submenu — Packages** (`Packages`, `2` tautan):
  - **Package** (`Package`) -> `DocType`: `Package`
  - **Package Import** (`Package Import`) -> `DocType`: `Package Import`
- **Kartu Submenu — Scripting** (`Scripting`, `3` tautan):
  - **Skrip Server** (`Server Script`) -> `DocType`: `Server Script`
  - **Skrip Antarmuka** (`Client Script`) -> `DocType`: `Client Script`
  - **Penjadwalan Tugas Latar** (`Scheduled Job Type`) -> `DocType`: `Scheduled Job Type`
- **Kartu Submenu — Views** (`Views`, `6` tautan):
  - **Laporan** (`Report`) -> `DocType`: `Report`
  - **Dasbor** (`Dashboard`) -> `DocType`: `Dashboard`
  - **Format Cetak** (`Print Format`) -> `DocType`: `Print Format`
  - **Halaman Khusus** (`Page`) -> `DocType`: `Page`
  - **Ruang Kerja (Workspace)** (`Workspace`) -> `DocType`: `Workspace`
  - **Dashboard Chart** (`Dashboard Chart`) -> `DocType`: `Dashboard Chart`
- **Kartu Submenu — System Logs** (`System Logs`, `6` tautan):
  - **Background Jobs** (`Background Jobs`) -> `DocType`: `RQ Job`
  - **Scheduled Jobs Logs** (`Scheduled Jobs Logs`) -> `DocType`: `Scheduled Job Log`
  - **Error Logs** (`Error Logs`) -> `DocType`: `Error Log`
  - **Log Aktivitas** (`Activity Log`) -> `DocType`: `Activity Log`
  - **Communication Logs** (`Communication Logs`) -> `DocType`: `Communication`
  - **Webhook Permintaan Log** (`Webhook Request Log`) -> `DocType`: `Webhook Request Log`

### 4.8 Ruang Kerja: **Pembelian** (`Buying` | Modul: `Buying` | Status: **Aktif** | Rute: `/desk/buying`)
- **Komponen**: Shortcut=0 | Kartu=5 | Tautan Kartu=29 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Pembelian Laporan** (`Purchase Reports`, `11` tautan):
  - **Pembelian Analitik** (`Purchase Analytics`) -> `Report`: `Purchase Analytics`
  - **Pembelian Pesanan Analysis** (`Purchase Order Analysis`) -> `Report`: `Purchase Order Analysis`
  - **Pembelian Daftar** (`Purchase Register`) -> `Report`: `Purchase Register`
  - **Barang-wise Pembelian Daftar** (`Item-wise Purchase Register`) -> `Report`: `Item-wise Purchase Register`
  - **Barang-wise Pembelian Riwayat** (`Item-wise Purchase History`) -> `Report`: `Item-wise Purchase History`
  - **Pembelian Pesanan Trends** (`Purchase Order Trends`) -> `Report`: `Purchase Order Trends`
  - **Pembelian Penerimaan Trends** (`Purchase Receipt Trends`) -> `Report`: `Purchase Receipt Trends`
  - **Pembelian Faktur Trends** (`Purchase Invoice Trends`) -> `Report`: `Purchase Invoice Trends`
  - **Pemasok Quotation Comparison** (`Supplier Quotation Comparison`) -> `Report`: `Supplier Quotation Comparison`
  - **Procurement Tracker** (`Procurement Tracker`) -> `Report`: `Procurement Tracker`
  - **Barang Wise Consumption** (`Item Wise Consumption`) -> `Report`: `Item Wise Consumption`
- **Kartu Submenu — Pesanan Status Laporan** (`Order Status Reports`, `4` tautan):
  - **Requested Items to Pesanan and Receive** (`Requested Items to Order and Receive`) -> `Report`: `Requested Items to Order and Receive`
  - **Items To Be Requested** (`Items To Be Requested`) -> `Report`: `Items To Be Requested`
  - **Received Items To Be Billed** (`Received Items To Be Billed`) -> `Report`: `Received Items To Be Billed`
  - **Billed Items To Be Received** (`Billed Items To Be Received`) -> `Report`: `Billed Items To Be Received`
- **Kartu Submenu — Pemasok Laporan** (`Supplier Reports`, `4` tautan):
  - **Utang Usaha** (`Accounts Payable`) -> `Report`: `Accounts Payable`
  - **Accounts Payable Ringkasan** (`Accounts Payable Summary`) -> `Report`: `Accounts Payable Summary`
  - **Pemasok Ledger Ringkasan** (`Supplier Ledger Summary`) -> `Report`: `Supplier Ledger Summary`
  - **Pemasok Addresses And Contacts** (`Supplier Addresses And Contacts`) -> `Report`: `Address And Contacts`
- **Kartu Submenu — Subcontracting Laporan** (`Subcontracting Reports`, `3` tautan):
  - **Subcontract Pesanan Ringkasan** (`Subcontract Order Summary`) -> `Report`: `Subcontract Order Summary`
  - **Materials To Be Transferred** (`Materials To Be Transferred`) -> `Report`: `Subcontracted Raw Materials To Be Transferred`
  - **Items To Be Received** (`Items To Be Received`) -> `Report`: `Subcontracted Item To Be Received`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `7` tautan):
  - **Pajak Templat** (`Tax Template`) -> `DocType`: `Purchase Taxes and Charges Template`
  - **Terms Templat** (`Terms Template`) -> `DocType`: `Terms and Conditions`
  - **Aturan Harga & Diskon** (`Pricing Rule`) -> `DocType`: `Pricing Rule`
  - **Pesanan Kontrak (Blanket)** (`Blanket Order`) -> `DocType`: `Blanket Order`
  - **Pemasok Scorecard Criteria** (`Supplier Scorecard Criteria`) -> `DocType`: `Supplier Scorecard Criteria`
  - **Pemasok Scorecard Variable** (`Supplier Scorecard Variable`) -> `DocType`: `Supplier Scorecard Variable`
  - **Pemasok Scorecard Standing** (`Supplier Scorecard Standing`) -> `DocType`: `Supplier Scorecard Standing`

### 4.9 Ruang Kerja: **CRM & Pelanggan** (`CRM` | Modul: `CRM` | Status: **Aktif** | Rute: `/desk/crm`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0

### 4.10 Ruang Kerja: **CoreTax Indonesia (DJP)** (`Indonesia CoreTax` | Modul: `ERPNext Indonesia Localisation` | Status: **Aktif** | Rute: `/desk/indonesia-coretax`)
- **Komponen**: Shortcut=6 | Kartu=2 | Tautan Kartu=7 | Grafik=0 | Kartu Angka=3 | Daftar Cepat=0
- **Pintasan (Shortcuts)**: **Ekspor Data XML** (`Ekspor Data XML` -> `DocType:Coretax XML Exporter`), **Lihat Faktur** (`Lihat Invoice` -> `DocType:Sales Invoice`), **Perbarui Nomor Faktur Pajak** (`Perbarui Nomor Faktur Pajak` -> `DocType:CoreTax Importer`), **Panduan Penggunaan (IDN)** (`Panduan Penggunaan (IDN)` -> `URL:https://github.com/agile-technica/erpnext-indonesia-localisation/blob/develop/User%20Manual%20Coretax%20EIL%20-%20ID.pdf`), **Lihat Pelanggan** (`Lihat Customer` -> `DocType:Customer`), **Pengguna Manual (ENG)** (`User Manual (ENG)` -> `URL:https://github.com/agile-technica/erpnext-indonesia-localisation/blob/develop/User%20Manual%20Coretax%20EIL%20-%20ENG.pdf`)
- **Kartu Submenu — Dokumen Perpajakan** (`Dokumen Perpajakan`, `2` tautan):
  - **CoreTax XML Exporter** (`CoreTax XML Exporter`) -> `DocType`: `Coretax XML Exporter`
  - **Impor Referensi CoreTax** (`CoreTax Importer`) -> `DocType`: `CoreTax Importer`
- **Kartu Submenu — Master Data** (`Master Data`, `5` tautan):
  - **Kode Transaksi** (`Kode Transaksi`) -> `DocType`: `CoreTax Transaction Code Ref`
  - **Informasi Tambahan** (`Informasi Tambahan`) -> `DocType`: `CoreTax Additional Info Ref`
  - **Facility Stamp** (`Facility Stamp`) -> `DocType`: `CoreTax Facility Stamp Ref`
  - **Referensi Unit** (`Referensi Unit`) -> `DocType`: `CoreTax Unit Ref`
  - **Referensi Barang atau Jasa** (`Referensi Barang atau Jasa`) -> `DocType`: `CoreTax Barang Jasa Ref`

### 4.11 Ruang Kerja: **Lokalisasi Indonesia** (`Indonesia Localisation` | Modul: `ERPNext Indonesia Localisation` | Status: **Aktif** | Rute: `/desk/indonesia-localisation`)
- **Komponen**: Shortcut=8 | Kartu=1 | Tautan Kartu=4 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0
- **Pintasan (Shortcuts)**: **Panduan Penggunaan (IDN)** (`Panduan Penggunaan (IDN)` -> `URL:https://github.com/agile-technica/`), **Unggah Nomor Faktur** (`Unggah Nomor Faktur` -> `DocType:Tax Invoice Number Importer`), **Pengguna Manual (ENG)** (`User Manual (ENG)` -> `URL:https://github.com/agile-technica/erpnext-indonesia-localisation?tab=readme-ov-file`), **Unduh Faktur Pajak** (`Unduh Faktur Pajak` -> `DocType:Tax Invoice Exporter`), **Lihat Pelanggan** (`Lihat Customer` -> `DocType:Customer`), **Lihat Faktur** (`Lihat Invoice` -> `DocType:Sales Invoice`), **Buat Faktur Pajak** (`Buat Faktur Pajak` -> `DocType:Tax Invoice Exporter`), **Nomor Faktur** (`Nomor Faktur` -> `DocType:Tax Invoice Number`)
- **Kartu Submenu — Dokumen Perpajakan** (`Dokumen Perpajakan`, `4` tautan):
  - **Pengunggah Nomor Faktur** (`Pengunggah Nomor Faktur`) -> `DocType`: `Tax Invoice Number Importer`
  - **Daftar Nomor Faktur** (`Daftar Nomor Faktur`) -> `DocType`: `Tax Invoice Number`
  - **Daftar Faktur Pajak** (`Daftar Faktur Pajak`) -> `DocType`: `Tax Invoice Exporter`
  - **Pengaturan Faktur Pajak** (`Pengaturan Faktur Pajak`) -> `DocType`: `Indonesia Localisation Settings`

### 4.12 Ruang Kerja: **Pajak & Pungutan** (`Taxes and Charges` | Modul: `ERPNext Indonesia Localisation` | Status: **Aktif** | Rute: `/desk/private/taxes-and-charges`)
- **Komponen**: Shortcut=4 | Kartu=0 | Tautan Kartu=0 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0
- **Pintasan (Shortcuts)**: **Nomor Seri Faktur Pajak** (`Tax Invoice Number` -> `DocType:Tax Invoice Number`), **Impor Nomor Faktur Pajak** (`Tax Invoice Number Importer` -> `DocType:Tax Invoice Number Importer`), **Ekspor Faktur Pajak** (`Tax Invoice Exporter` -> `DocType:Tax Invoice Exporter`), **Taxes and Charges Pengaturan** (`Taxes and Charges Settings` -> `DocType:ITC Settings`)

### 4.13 Ruang Kerja: **Email** (`Email` | Modul: `Email` | Status: **Aktif** | Rute: `/desk/email`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0

### 4.14 Ruang Kerja: **Agen AI (Flow)** (`Flow` | Modul: `Flow` | Status: **Aktif** | Rute: `/desk/flow`)
- **Komponen**: Shortcut=5 | Kartu=4 | Tautan Kartu=11 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0
- **Pintasan (Shortcuts)**: **Chat** (`Chat` -> `URL:/flow`), **Agen AI** (`Flow Agent` -> `DocType:Flow Agent`), **Basis Pengetahuan AI** (`Flow Knowledge Base` -> `DocType:Flow Knowledge Base`), **Sesi Percakapan AI** (`Flow Session` -> `DocType:Flow Session`), **Model LLM** (`Flow Model` -> `DocType:Flow Model`)
- **Kartu Submenu — Agents** (`Agents`, `4` tautan):
  - **Agen AI** (`Flow Agent`) -> `DocType`: `Flow Agent`
  - **Alat Agen AI (Tool)** (`Flow Tool`) -> `DocType`: `Flow Tool`
  - **Keterampilan AI (Skill)** (`Flow Skill`) -> `DocType`: `Flow Skill`
  - **Pemicu Otomatis AI** (`Flow Trigger`) -> `DocType`: `Flow Trigger`
- **Kartu Submenu — Knowledge** (`Knowledge`, `2` tautan):
  - **Basis Pengetahuan AI** (`Flow Knowledge Base`) -> `DocType`: `Flow Knowledge Base`
  - **Flow Knowledge Source** (`Flow Knowledge Source`) -> `DocType`: `Flow Knowledge Source`
- **Kartu Submenu — Conversations** (`Conversations`, `2` tautan):
  - **Sesi Percakapan AI** (`Flow Session`) -> `DocType`: `Flow Session`
  - **Log Eksekusi AI** (`Flow Run`) -> `DocType`: `Flow Run`
- **Kartu Submenu — Configuration** (`Configuration`, `3` tautan):
  - **Model LLM** (`Flow Model`) -> `DocType`: `Flow Model`
  - **Penyedia Model LLM** (`Flow Provider`) -> `DocType`: `Flow Provider`
  - **Flow Knowledge Pengaturan** (`Flow Knowledge Settings`) -> `DocType`: `Flow Knowledge Settings`

### 4.15 Ruang Kerja: **Integrasi** (`Integrations` | Modul: `Integrations` | Status: **Aktif** | Rute: `/desk/integrations`)
- **Komponen**: Shortcut=2 | Kartu=4 | Tautan Kartu=11 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0
- **Pintasan (Shortcuts)**: **Google Pengaturan** (`Google Settings` -> `DocType:Google Settings`), **Webhook** (`Webhook` -> `DocType:Webhook`)
- **Kartu Submenu — Google Services** (`Google Services`, `3` tautan):
  - **Google Pengaturan** (`Google Settings`) -> `DocType`: `Google Settings`
  - **Google Contacts** (`Google Contacts`) -> `DocType`: `Google Contacts`
  - **Google Calendar** (`Google Calendar`) -> `DocType`: `Google Calendar`
- **Kartu Submenu — Pengaturan** (`Settings`, `3` tautan):
  - **Webhook** (`Webhook`) -> `DocType`: `Webhook`
  - **Slack Webhook URL** (`Slack Webhook URL`) -> `DocType`: `Slack Webhook URL`
  - **SMS Pengaturan** (`SMS Settings`) -> `DocType`: `SMS Settings`
- **Kartu Submenu — Authentication** (`Authentication`, `4` tautan):
  - **Social Login Key** (`Social Login Key`) -> `DocType`: `Social Login Key`
  - **LDAP Pengaturan** (`LDAP Settings`) -> `DocType`: `LDAP Settings`
  - **OAuth Client** (`OAuth Client`) -> `DocType`: `OAuth Client`
  - **OAuth Provider Pengaturan** (`OAuth Provider Settings`) -> `DocType`: `OAuth Provider Settings`
- **Kartu Submenu — Push Notifications** (`Push Notifications`, `1` tautan):
  - **Push Notification Pengaturan** (`Push Notification Settings`) -> `DocType`: `Push Notification Settings`

### 4.16 Ruang Kerja: **Manufaktur & Produksi** (`Manufacturing` | Modul: `Manufacturing` | Status: **Aktif** | Rute: `/desk/manufacturing`)
- **Komponen**: Shortcut=0 | Kartu=6 | Tautan Kartu=28 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Produksi Laporan** (`Production Reports`, `13` tautan):
  - **Produksi Analitik** (`Production Analytics`) -> `Report`: `Production Analytics`
  - **Work Pesanan Ringkasan** (`Work Order Summary`) -> `Report`: `Work Order Summary`
  - **Open Work Orders** (`Open Work Orders`) -> `Report`: `Open Work Orders`
  - **Work Orders in Progress** (`Work Orders in Progress`) -> `Report`: `Work Orders in Progress`
  - **Completed Work Orders** (`Completed Work Orders`) -> `Report`: `Completed Work Orders`
  - **Work Pesanan Consumed Materials** (`Work Order Consumed Materials`) -> `Report`: `Work Order Consumed Materials`
  - **Work Pesanan Stok Laporan** (`Work Order Stock Report`) -> `Report`: `Work Order Stock Report`
  - **Issued Items Against Work Pesanan** (`Issued Items Against Work Order`) -> `Report`: `Issued Items Against Work Order`
  - **Job Card Ringkasan** (`Job Card Summary`) -> `Report`: `Job Card Summary`
  - **Downtime Analysis** (`Downtime Analysis`) -> `Report`: `Downtime Analysis`
  - **Process Loss Laporan** (`Process Loss Report`) -> `Report`: `Process Loss Report`
  - **Cost of Poor Mutu Laporan** (`Cost of Poor Quality Report`) -> `Report`: `Cost of Poor Quality Report`
  - **Mutu Inspection Ringkasan** (`Quality Inspection Summary`) -> `Report`: `Quality Inspection Summary`
- **Kartu Submenu — Planning Laporan** (`Planning Reports`, `4` tautan):
  - **Produksi Planning Laporan** (`Production Planning Report`) -> `Report`: `Production Planning Report`
  - **Produksi Plan Ringkasan** (`Production Plan Summary`) -> `Report`: `Production Plan Summary`
  - **Material Requirements Planning Laporan** (`Material Requirements Planning Report`) -> `Report`: `Material Requirements Planning Report`
  - **Forecasting** (`Forecasting`) -> `Report`: `Exponential Smoothing Forecasting`
- **Kartu Submenu — BOM Laporan** (`BOM Reports`, `5` tautan):
  - **BOM Search** (`BOM Search`) -> `Report`: `BOM Search`
  - **BOM Explorer** (`BOM Explorer`) -> `Report`: `BOM Explorer`
  - **BOM Stok Analysis** (`BOM Stock Analysis`) -> `Report`: `BOM Stock Analysis`
  - **BOM Variance Laporan** (`BOM Variance Report`) -> `Report`: `BOM Variance Report`
  - **BOM Operations Time** (`BOM Operations Time`) -> `Report`: `BOM Operations Time`
- **Kartu Submenu — Planning** (`Planning`, `2` tautan):
  - **Master Produksi Jadwal** (`Master Production Schedule`) -> `DocType`: `Master Production Schedule`
  - **Penjualan Forecast** (`Sales Forecast`) -> `DocType`: `Sales Forecast`
- **Kartu Submenu — Alat Bantu** (`Tools`, `1` tautan):
  - **Visual Plant Floor** (`Visual Plant Floor`) -> `Page`: `visual-plant-floor`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `3` tautan):
  - **Workstation Tipe** (`Workstation Type`) -> `DocType`: `Workstation Type`
  - **Barang / Produk** (`Item`) -> `DocType`: `Item`
  - **Gudang** (`Warehouse`) -> `DocType`: `Warehouse`

### 4.17 Ruang Kerja: **Pencetakan** (`Printing` | Modul: `Printing` | Status: **Aktif** | Rute: `/desk/printing`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=0 | Kartu Angka=0 | Daftar Cepat=0

### 4.18 Ruang Kerja: **Proyek** (`Projects` | Modul: `Projects` | Status: **Aktif** | Rute: `/desk/projects`)
- **Komponen**: Shortcut=0 | Kartu=1 | Tautan Kartu=5 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Proyek Laporan** (`Project Reports`, `5` tautan):
  - **Proyek Ringkasan** (`Project Summary`) -> `Report`: `Project Summary`
  - **Timesheet Billing Ringkasan** (`Timesheet Billing Summary`) -> `Report`: `Timesheet Billing Summary`
  - **Daily Timesheet Ringkasan** (`Daily Timesheet Summary`) -> `Report`: `Daily Timesheet Summary`
  - **Delayed Tasks Ringkasan** (`Delayed Tasks Summary`) -> `Report`: `Delayed Tasks Summary`
  - **Proyek wise Stok Tracking** (`Project wise Stock Tracking`) -> `Report`: `Project wise Stock Tracking`

### 4.19 Ruang Kerja: **Manajemen Mutu** (`Quality` | Modul: `Quality Management` | Status: **Aktif** | Rute: `/desk/quality`)
- **Komponen**: Shortcut=0 | Kartu=2 | Tautan Kartu=5 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Mutu Laporan** (`Quality Reports`, `3` tautan):
  - **Mutu Inspection Ringkasan** (`Quality Inspection Summary`) -> `Report`: `Quality Inspection Summary`
  - **Review** (`Review`) -> `Report`: `Review`
  - **Pemeliharaan Schedules** (`Maintenance Schedules`) -> `Report`: `Maintenance Schedules`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `2` tautan):
  - **Mutu Inspection Parameter** (`Quality Inspection Parameter`) -> `DocType`: `Quality Inspection Parameter`
  - **Mutu Inspection Parameter Grup** (`Quality Inspection Parameter Group`) -> `DocType`: `Quality Inspection Parameter Group`

### 4.20 Ruang Kerja: **Penjualan** (`Selling` | Modul: `Selling` | Status: **Aktif** | Rute: `/desk/selling`)
- **Komponen**: Shortcut=0 | Kartu=6 | Tautan Kartu=39 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Penjualan Laporan** (`Sales Reports`, `11` tautan):
  - **Analitik Penjualan** (`Sales Analytics`) -> `Report`: `Sales Analytics`
  - **Penjualan Daftar** (`Sales Register`) -> `Report`: `Sales Register`
  - **Gross Profit** (`Gross Profit`) -> `Report`: `Gross Profit`
  - **Barang-wise Penjualan Daftar** (`Item-wise Sales Register`) -> `Report`: `Item-wise Sales Register`
  - **Barang-wise Penjualan Riwayat** (`Item-wise Sales History`) -> `Report`: `Item-wise Sales History`
  - **Penjualan Pesanan Analysis** (`Sales Order Analysis`) -> `Report`: `Sales Order Analysis`
  - **Penjualan Pesanan Trends** (`Sales Order Trends`) -> `Report`: `Sales Order Trends`
  - **Quotation Trends** (`Quotation Trends`) -> `Report`: `Quotation Trends`
  - **Penjualan Faktur Trends** (`Sales Invoice Trends`) -> `Report`: `Sales Invoice Trends`
  - **Territory-wise Penjualan** (`Territory-wise Sales`) -> `Report`: `Territory-wise Sales`
  - **Lost Quotations** (`Lost Quotations`) -> `Report`: `Lost Quotations`
- **Kartu Submenu — Pelanggan Laporan** (`Customer Reports`, `8` tautan):
  - **Piutang Usaha** (`Accounts Receivable`) -> `Report`: `Accounts Receivable`
  - **Accounts Receivable Ringkasan** (`Accounts Receivable Summary`) -> `Report`: `Accounts Receivable Summary`
  - **Pelanggan Credit Balance** (`Customer Credit Balance`) -> `Report`: `Customer Credit Balance`
  - **Inactive Customers** (`Inactive Customers`) -> `Report`: `Inactive Customers`
  - **Customers Without Any Penjualan Transactions** (`Customers Without Any Sales Transactions`) -> `Report`: `Customers Without Any Sales Transactions`
  - **Pelanggan Acquisition and Loyalty** (`Customer Acquisition and Loyalty`) -> `Report`: `Customer Acquisition and Loyalty`
  - **Pembayaran Terms Status for Penjualan Pesanan** (`Payment Terms Status for Sales Order`) -> `Report`: `Payment Terms Status for Sales Order`
  - **Pelanggan-wise Barang Price** (`Customer-wise Item Price`) -> `Report`: `Customer-wise Item Price`
- **Kartu Submenu — Penjualan Team Laporan** (`Sales Team Reports`, `8` tautan):
  - **Penjualan Person-wise Transaction Ringkasan** (`Sales Person-wise Transaction Summary`) -> `Report`: `Sales Person-wise Transaction Summary`
  - **Penjualan Person Commission Ringkasan** (`Sales Person Commission Summary`) -> `Report`: `Sales Person Commission Summary`
  - **Penjualan Partners Commission** (`Sales Partners Commission`) -> `Report`: `Sales Partners Commission`
  - **Penjualan Partner Commission Ringkasan** (`Sales Partner Commission Summary`) -> `Report`: `Sales Partner Commission Summary`
  - **Penjualan Partner Transaction Ringkasan** (`Sales Partner Transaction Summary`) -> `Report`: `Sales Partner Transaction Summary`
  - **Penjualan Person Target Variance Based On Barang Grup** (`Sales Person Target Variance Based On Item Group`) -> `Report`: `Sales Person Target Variance Based On Item Group`
  - **Territory Target Variance Based On Barang Grup** (`Territory Target Variance Based On Item Group`) -> `Report`: `Territory Target Variance Based On Item Group`
  - **Penjualan Partner Target Variance based on Barang Grup** (`Sales Partner Target Variance based on Item Group`) -> `Report`: `Sales Partner Target Variance based on Item Group`
- **Kartu Submenu — Pricing** (`Pricing`, `4` tautan):
  - **Promotional Scheme** (`Promotional Scheme`) -> `DocType`: `Promotional Scheme`
  - **Coupon Code** (`Coupon Code`) -> `DocType`: `Coupon Code`
  - **Product Bundle** (`Product Bundle`) -> `DocType`: `Product Bundle`
  - **Pesanan Kontrak (Blanket)** (`Blanket Order`) -> `DocType`: `Blanket Order`
- **Kartu Submenu — Kasir (Point of Sale)** (`Point of Sale`, `4` tautan):
  - **Buka Shift Kasir** (`POS Opening Entry`) -> `DocType`: `POS Opening Entry`
  - **Tutup Shift Kasir** (`POS Closing Entry`) -> `DocType`: `POS Closing Entry`
  - **Loyalty Program** (`Loyalty Program`) -> `DocType`: `Loyalty Program`
  - **POS Pengaturan** (`POS Settings`) -> `DocType`: `POS Settings`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `4` tautan):
  - **Pajak Templat** (`Tax Template`) -> `DocType`: `Sales Taxes and Charges Template`
  - **Terms Templat** (`Terms Template`) -> `DocType`: `Terms and Conditions`
  - **Shipping Aturan** (`Shipping Rule`) -> `DocType`: `Shipping Rule`
  - **Mitra Penjualan** (`Sales Partner`) -> `DocType`: `Sales Partner`

### 4.21 Ruang Kerja: **Pengaturan ERP** (`ERPNext Settings` | Modul: `Setup` | Status: **Aktif** | Rute: `/desk/erpnext-settings`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0

### 4.22 Ruang Kerja: **Beranda** (`Home` | Modul: `Setup` | Status: **Aktif** | Rute: `/desk/home`)
- **Komponen**: Shortcut=6 | Kartu=0 | Tautan Kartu=0 | Grafik=2 | Kartu Angka=15 | Daftar Cepat=2
- **Pintasan (Shortcuts)**: **New Penjualan Faktur** (`New Sales Invoice` -> `DocType:Sales Invoice`), **New Pembelian Faktur** (`New Purchase Invoice` -> `DocType:Purchase Invoice`), **New Pembayaran Entri** (`New Payment Entry` -> `DocType:Payment Entry`), **New Journal Entri** (`New Journal Entry` -> `DocType:Journal Entry`), **New Pelanggan** (`New Customer` -> `DocType:Customer`), **New Barang** (`New Item` -> `DocType:Item`)

### 4.23 Ruang Kerja: **Persediaan & Gudang** (`Stock` | Modul: `Stock` | Status: **Aktif** | Rute: `/desk/stock`)
- **Komponen**: Shortcut=0 | Kartu=7 | Tautan Kartu=70 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — Stok Laporan** (`Stock Reports`, `14` tautan):
  - **Kartu Stok (Ledger)** (`Stock Ledger`) -> `Report`: `Stock Ledger`
  - **Saldo Persediaan** (`Stock Balance`) -> `Report`: `Stock Balance`
  - **Stok Projected Qty** (`Stock Projected Qty`) -> `Report`: `Stock Projected Qty`
  - **Stok Analitik** (`Stock Analytics`) -> `Report`: `Stock Analytics`
  - **Stok Ageing** (`Stock Ageing`) -> `Report`: `Stock Ageing`
  - **Gudang Wise Stok Balance** (`Warehouse Wise Stock Balance`) -> `Report`: `Warehouse Wise Stock Balance`
  - **Gudang wise Barang Balance Age and Value** (`Warehouse wise Item Balance Age and Value`) -> `Report`: `Warehouse wise Item Balance Age and Value`
  - **Total Stok Ringkasan** (`Total Stock Summary`) -> `Report`: `Total Stock Summary`
  - **Barang Shortage Laporan** (`Item Shortage Report`) -> `Report`: `Item Shortage Report`
  - **Itemwise Recommended Reorder Level** (`Itemwise Recommended Reorder Level`) -> `Report`: `Itemwise Recommended Reorder Level`
  - **Reserved Stok** (`Reserved Stock`) -> `Report`: `Reserved Stock`
  - **Product Bundle Balance** (`Product Bundle Balance`) -> `Report`: `Product Bundle Balance`
  - **Stok Ringkasan** (`Stock Summary`) -> `Page`: `stock-balance`
  - **Gudang Capacity Ringkasan** (`Warehouse Capacity Summary`) -> `Page`: `warehouse-capacity-summary`
- **Kartu Submenu — Serial & Batch Laporan** (`Serial & Batch Reports`, `10` tautan):
  - **Serial No and Batch Traceability** (`Serial No and Batch Traceability`) -> `Report`: `Serial No and Batch Traceability`
  - **Serial and Batch Ringkasan** (`Serial and Batch Summary`) -> `Report`: `Serial and Batch Summary`
  - **Serial No Status** (`Serial No Status`) -> `Report`: `Serial No Status`
  - **Serial No Ledger** (`Serial No Ledger`) -> `Report`: `Serial No Ledger`
  - **Serial No Warranty Expiry** (`Serial No Warranty Expiry`) -> `Report`: `Serial No Warranty Expiry`
  - **Serial No Service Contract Expiry** (`Serial No Service Contract Expiry`) -> `Report`: `Serial No Service Contract Expiry`
  - **Batch-Wise Balance Riwayat** (`Batch-Wise Balance History`) -> `Report`: `Batch-Wise Balance History`
  - **Batch Barang Expiry Status** (`Batch Item Expiry Status`) -> `Report`: `Batch Item Expiry Status`
  - **Available Batch Laporan** (`Available Batch Report`) -> `Report`: `Available Batch Report`
  - **Available Serial No** (`Available Serial No`) -> `Report`: `Available Serial No`
- **Kartu Submenu — Movement Laporan** (`Movement Reports`, `9` tautan):
  - **Pembelian Penerimaan Trends** (`Purchase Receipt Trends`) -> `Report`: `Purchase Receipt Trends`
  - **Pengiriman Note Trends** (`Delivery Note Trends`) -> `Report`: `Delivery Note Trends`
  - **Requested Items To Be Transferred** (`Requested Items To Be Transferred`) -> `Report`: `Requested Items To Be Transferred`
  - **Items To Be Requested** (`Items To Be Requested`) -> `Report`: `Items To Be Requested`
  - **Delayed Barang Laporan** (`Delayed Item Report`) -> `Report`: `Delayed Item Report`
  - **Delayed Pesanan Laporan** (`Delayed Order Report`) -> `Report`: `Delayed Order Report`
  - **Landed Cost Laporan** (`Landed Cost Report`) -> `Report`: `Landed Cost Report`
  - **Barang Wise Consumption** (`Item Wise Consumption`) -> `Report`: `Item Wise Consumption`
  - **COGS By Barang Grup** (`COGS By Item Group`) -> `Report`: `COGS By Item Group`
- **Kartu Submenu — Barang Laporan** (`Item Reports`, `5` tautan):
  - **Barang Prices** (`Item Prices`) -> `Report`: `Item Prices`
  - **Barang Price Stok** (`Item Price Stock`) -> `Report`: `Item Price Stock`
  - **Barang-wise Price Daftar Rate** (`Item-wise Price List Rate`) -> `Report`: `Item-wise Price List Rate`
  - **Barang Variant Rincian** (`Item Variant Details`) -> `Report`: `Item Variant Details`
  - **Barang Where Used** (`Item Where Used`) -> `Report`: `Item Where Used`
- **Kartu Submenu — Audit Laporan** (`Audit Reports`, `11` tautan):
  - **Stok and Akun Value Comparison** (`Stock and Account Value Comparison`) -> `Report`: `Stock and Account Value Comparison`
  - **Stok Ledger Variance** (`Stock Ledger Variance`) -> `Report`: `Stock Ledger Variance`
  - **Stok Ledger Invariant Check** (`Stock Ledger Invariant Check`) -> `Report`: `Stock Ledger Invariant Check`
  - **Incorrect Balance Qty After Transaction** (`Incorrect Balance Qty After Transaction`) -> `Report`: `Incorrect Balance Qty After Transaction`
  - **Incorrect Stok Value Laporan** (`Incorrect Stock Value Report`) -> `Report`: `Incorrect Stock Value Report`
  - **Incorrect Serial No Valuation** (`Incorrect Serial No Valuation`) -> `Report`: `Incorrect Serial No Valuation`
  - **Incorrect Serial and Batch Bundle** (`Incorrect Serial and Batch Bundle`) -> `Report`: `Incorrect Serial and Batch Bundle`
  - **FIFO Queue vs Qty After Transaction Comparison** (`FIFO Queue vs Qty After Transaction Comparison`) -> `Report`: `FIFO Queue vs Qty After Transaction Comparison`
  - **Stok Qty vs Batch Qty** (`Stock Qty vs Batch Qty`) -> `Report`: `Stock Qty vs Batch Qty`
  - **Stok Qty vs Serial No Count** (`Stock Qty vs Serial No Count`) -> `Report`: `Stock Qty vs Serial No Count`
  - **Negative Batch Laporan** (`Negative Batch Report`) -> `Report`: `Negative Batch Report`
- **Kartu Submenu — Alat Bantu** (`Tools`, `7` tautan):
  - **Repost Barang Valuation** (`Repost Item Valuation`) -> `DocType`: `Repost Item Valuation`
  - **Stok Closing Entri** (`Stock Closing Entry`) -> `DocType`: `Stock Closing Entry`
  - **Stok Reservation Entri** (`Stock Reservation Entry`) -> `DocType`: `Stock Reservation Entry`
  - **Putaway Aturan** (`Putaway Rule`) -> `DocType`: `Putaway Rule`
  - **Rute Pengiriman** (`Delivery Trip`) -> `DocType`: `Delivery Trip`
  - **Pengiriman Ekspedisi** (`Shipment`) -> `DocType`: `Shipment`
  - **Quick Stok Balance** (`Quick Stock Balance`) -> `DocType`: `Quick Stock Balance`
- **Kartu Submenu — Pengaturan Awal** (`Setup`, `14` tautan):
  - **Barang Alternative** (`Item Alternative`) -> `DocType`: `Item Alternative`
  - **UOM Conversion Factor** (`UOM Conversion Factor`) -> `DocType`: `UOM Conversion Factor`
  - **UOM Kategori** (`UOM Category`) -> `DocType`: `UOM Category`
  - **Gudang Tipe** (`Warehouse Type`) -> `DocType`: `Warehouse Type`
  - **Stok Entri Tipe** (`Stock Entry Type`) -> `DocType`: `Stock Entry Type`
  - **Manufacturer** (`Manufacturer`) -> `DocType`: `Manufacturer`
  - **Customs Tariff Number** (`Customs Tariff Number`) -> `DocType`: `Customs Tariff Number`
  - **Mutu Inspection Templat** (`Quality Inspection Template`) -> `DocType`: `Quality Inspection Template`
  - **Mutu Inspection Parameter** (`Quality Inspection Parameter`) -> `DocType`: `Quality Inspection Parameter`
  - **Shipping Aturan** (`Shipping Rule`) -> `DocType`: `Shipping Rule`
  - **Shipment Parcel Templat** (`Shipment Parcel Template`) -> `DocType`: `Shipment Parcel Template`
  - **Barang Variant Pengaturan** (`Item Variant Settings`) -> `DocType`: `Item Variant Settings`
  - **Stok Reposting Pengaturan** (`Stock Reposting Settings`) -> `DocType`: `Stock Reposting Settings`
  - **Pengiriman Pengaturan** (`Delivery Settings`) -> `DocType`: `Delivery Settings`

### 4.24 Ruang Kerja: **Layanan Pelanggan** (`Support` | Modul: `Support` | Status: **Aktif** | Rute: `/desk/support`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0

### 4.25 Ruang Kerja: **Administrasi Sistem** (`System` | Modul: `System` | Status: **Aktif** | Rute: `/desk/system`)
- **Komponen**: Shortcut=0 | Kartu=0 | Tautan Kartu=0 | Grafik=2 | Kartu Angka=3 | Daftar Cepat=0

### 4.26 Ruang Kerja: **Pengguna & Akses** (`Users` | Modul: `Users` | Status: **Aktif** | Rute: `/desk/users`)
- **Komponen**: Shortcut=0 | Kartu=1 | Tautan Kartu=7 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — _Ungrouped** (`_Ungrouped`, `7` tautan):
  - **Log Aktivitas** (`Activity Log`) -> `DocType`: `Activity Log`
  - **Access Log** (`Access Log`) -> `DocType`: `Access Log`
  - **Role Permissions Manajer** (`Role Permissions Manager`) -> `Page`: `permission-manager`
  - **Izin Data Pengguna** (`User Permissions`) -> `DocType`: `User Permission`
  - **Role Permission for Page and Laporan** (`Role Permission for Page and Report`) -> `DocType`: `Role Permission for Page and Report`
  - **Permitted Documents For Pengguna** (`Permitted Documents For User`) -> `Report`: `Permitted Documents For User`
  - **Document Share Laporan** (`Document Share Report`) -> `Report`: `Document Share Report`

### 4.27 Ruang Kerja: **Situs Web (Drop Desktop)** (`Website` | Modul: `Website` | Status: **Drop (Drop)** | Rute: `/desk/website`)
- **Komponen**: Shortcut=0 | Kartu=1 | Tautan Kartu=7 | Grafik=1 | Kartu Angka=3 | Daftar Cepat=0
- **Kartu Submenu — _Ungrouped** (`_Ungrouped`, `7` tautan):
  - **Website Pengaturan** (`Website Settings`) -> `DocType`: `Website Settings`
  - **Website Theme** (`Website Theme`) -> `DocType`: `Website Theme`
  - **Website Script** (`Website Script`) -> `DocType`: `Website Script`
  - **About Us Pengaturan** (`About Us Settings`) -> `DocType`: `About Us Settings`
  - **Contact Us Pengaturan** (`Contact Us Settings`) -> `DocType`: `Contact Us Settings`
  - **Help Kategori** (`Help Category`) -> `DocType`: `Help Category`
  - **Help Article** (`Help Article`) -> `DocType`: `Help Article`

---

## 5. Panduan Onboarding Bahasa Indonesia (`9` Modul, `69` Langkah)

> **Sumber**: `erpnext-harvest/raw/lists/Module Onboarding.json` & `erpnext-harvest/raw/lists/Onboarding Step.json`.

| # | Module Onboarding | Modul | Terjemahan Judul Countimo |
|---:|---|---|---|
| 1 | `Accounting Onboarding` | `Accounts` | **Panduan Awal Get your books ready** |
| 2 | `Asset Onboarding` | `Assets` | **Panduan Awal Track what your business owns** |
| 3 | `Buying Onboarding` | `Buying` | **Panduan Awal Pesanan from your suppliers** |
| 4 | `Manufacturing Onboarding` | `Manufacturing` | **Panduan Awal Plan and run production** |
| 5 | `Organization Onboarding` | `Setup` | **Panduan Awal Get to know ERPNext** |
| 6 | `Projects Onboarding` | `Projects` | **Panduan Awal Plan and deliver projects** |
| 7 | `Quality Onboarding` | `Quality Management` | **Panduan Awal Keep quality in check** |
| 8 | `Selling Onboarding` | `Selling` | **Panduan Awal Make your first sale** |
| 9 | `Stock Onboarding` | `Stock` | **Panduan Awal Keep track of your stock** |
