# 12 — Sistem Desain Visual, Color Theory, Pola Navigasi & Animasi **Countimo**

> **Ketertelusuran Sumber**:
> - Referensi Visual, Warna, Tipografi, Navigasi & Animasi: `/home/taufan/Documents/figcraft/Countimo.figcraft` (`349` frame `1280×800`, `35.183` node, `2.855` interaksi prototipe, termasuk papan spesifikasi `[71727] Navigation Pattern · Neraca`, `[2738] Dashboard`, `[2740] Penjualan · Faktur`, `[37271] AI · Faktur pembelian`, `[70043] Pengaturan · Model & AI`, dan `[26021] form-penjualan-faktur`).
> - Referensi Modul, Sub-menu & Entitas ERP: `erpnext-harvest/index/modules_summary.json` (`35` modul aktif), `erpnext-harvest/index/menu_tree.json` (`27` sidebar, `423` tautan, `27` workspace), dan `docs/08-Spesifikasi-UI-UX-Navigasi-dan-Lokalisasi-ID.md`.

---

## 1. Filosofi Desain Visual: *Botanical Sage & Warm Alabaster*

Gaya visual **Countimo** mengadopsi penuh karakter **tenang, hangat, presisi, dan kontras tinggi namun tidak melelahkan mata** dari `Countimo.figcraft`:

1. **Kanvas Ambien Organik Lembut**: Latar utama jendela bukan putih datar yang menyilaukan atau abu-abu dingin, melainkan gradasi horizontal halus dari hijau mint pucat (**`#D8EBE4`**) menuju krem alabaster hangat (**`#F6F0E4`**).
2. **Kartu Mengambang Bersih (*Elevated White Surfaces*)**: Seluruh tabel data, kartu ringkasan, dan formulir berdiri di atas permukaan putih bersih (**`#FFFFFF`**) dengan sudut membulat lembut (`14–16px`) dan bayangan tipis hangat (`rgba(20, 23, 21, 0.07)`).
3. **Jangkar Navigasi Gelap Berbentuk Pil (*Floating Dark Pill Anchors*)**: Alih-alih sidebar penuh yang memakan lebar layar seperti ERP tradisional, navigasi utama dijangkarkan pada dua elemen pil gelap berkarakter tinggi:
   - **Floating Left Icon Rail** (**`#141715`**, melayang di kiri, `border-radius: 29px`) untuk area modul utama.
   - **Top Horizontal Segmented Track (`segtrack`)** (**`#262B26`**, pil penuh `border-radius: 999px`) untuk sub-menu & sub-submenu di bagian atas dengan **pil aktif putih (`#FFFFFF`) yang bergeser mulus**.
4. **Kepadatan Informasi Terkendali & Ramah UMKM**: Angka finansial ditampilkan tegas dengan *tabular numerals*, status memakai pil warna pastel harmonis, dan setiap istilah teknis dibantu **4 Posisi Hint Ramah Awam** (`docs/08`) tanpa merusak kebersihan visual.

---

## 2. Teori Warna (*Color Theory*) & Sistem Token CSS / Tailwind

### 2.1 Landasan Color Theory (`60 – 30 – 10` Organik-Harmonis)
- **Harmoni Analogous Hijau-Botanical + Netral Hangat**: Seluruh warna netral gelap (`#141715`, `#262B26`, `#2A2F2B`) dan netral terang (`#F7F7F3`, `#EFEFE8`, `#ECECE6`, `#D7E2D9`, `#9BA39C`) memiliki *undertone* hijau sage/hangat (bukan abu-abu kebiruan dingin), sehingga menyatu alami dengan aksen primer **Botanical Emerald (`#087050`)**.
- **Proporsi Visual**:
  - **60% Netral Hangat & Permukaan**: Gradasi kanvas `#D8EBE4 → #F6F0E4` + Kartu `#FFFFFF` + Permukaan input `#F7F7F3`.
  - **30% Struktur & Jangkar Gelap**: Teks utama & Rail `#141715`, Track Tab `#262B26`, Teks sekunder `#6B6B66` / `#8B8B84`.
  - **10% Aksen Merek & Semantik Status**: Hijau Zamrud `#087050` (positif/lunas/aktif), Amber Emas `#E8B038` / `#F6EFD9` (chip dokumen terbuka/menunggu), Merah Terakota `#C03830` (jatuh tempo/bahaya), Biru Tenang `#5B8DEF` (info/AI).

### 2.2 Tabel Token Warna Lengkap (Terukur dari `Countimo.figcraft` + Adaptasi Dark Mode)

| Peran Semantik | Token CSS | Light Botanical (Default `Countimo.figcraft`) | Dark Botanical (Opsi `Pengaturan -> Experience`) | Rasio Kontras & Catatan Pemakaian |
|---|---|---|---|---|
| **Kanvas Ambien** | `--bg-canvas` | `linear-gradient(90deg, #D8EBE4 0%, #F6F0E4 100%)` | `linear-gradient(90deg, #101412 0%, #161816 100%)` | Latar belakang utama jendela desktop (`112` layar di FigCraft) |
| **Permukaan Kartu** | `--bg-surface` | `#FFFFFF` | `#1A1E1C` | Kartu tabel, kartu insight, modal form, panel AI |
| **Permukaan Input / Baris Hover** | `--bg-subtle` | `#F7F7F3` | `#222724` | Input form, area catatan, latar hover tabel (`629x` di FigCraft) |
| **Permukaan Netral Sekunder** | `--bg-muted` | `#F1F1EE` | `#272C29` | Badge netral, latar chip filter pasif |
| **Garis Pemisah Baris** | `--border-hairline` | `#EFEFE8` | `#2B312D` | Garis 1px antar baris tabel & subtotal (`1.990x` di FigCraft) |
| **Border Kartu / Panel** | `--border-default` | `#ECECE6` | `#313833` | Border tipis kartu, pemisah kiri `panel-ai` (`783x` di FigCraft) |
| **Border Fokus / Kuat** | `--border-strong` | `#C9CFC9` | `#465049` | Border input aktif/dropdown |
| **Rail Kiri Gelap** | `--nav-rail-bg` | `#141715` | `#0E110F` | Floating left icon rail (`radius 29px`, `1.247x` di FigCraft) |
| **Indikator Aktif Rail** | `--nav-rail-active` | `#2A2F2B` | `#25332B` | Kotak/lingkaran highlight di belakang ikon aktif rail |
| **Ikon Rail Pasif / Aktif** | `--nav-rail-icon` / `-active` | `#9BA39C` / `#FFFFFF` | `#879189` / `#FFFFFF` | Kontras tinggi & lembut |
| **Label Teks Rail** | `--nav-rail-label` | `#D7E2D9` | `#D7E2D9` | Label permanen di bawah ikon rail (`999x` di FigCraft) |
| **Track Sub-menu Atas (`segtrack`)** | `--nav-segtrack-bg` | `#262B26` | `#1F2521` | Pil horizontal gelap di baris atas |
| **Pil Aktif Sub-menu Atas** | `--nav-seg-active-bg` / `-fg` | `#FFFFFF` / `#141715` | `#087050` / `#FFFFFF` | Pil putih bergeser mulus (*sliding pill*) di atas `#262B26` |
| **Chip Dokumen Terbuka (Baris 2)** | `--doc-chip-bg` / `-fg` / `-x` | `#F6EFD9` / `#6B5520` / `#8A6D1F` | `#2E2818` / `#F0CB6B` / `#D6A93B` | Chip dokumen aktif (`INV-1135 ×`, `radius 6px`) |
| **Teks Utama** | `--text-primary` | `#141715` | `#EDF2EE` | Judul, isi tabel, angka nominal (`7.565x` di FigCraft; >14:1) |
| **Teks Sekunder** | `--text-secondary` | `#6B6B66` | `#B2B9B4` | Subjudul halaman, label subtotal (`705x`; >5.1:1 WCAG AA) |
| **Teks Redup / Helper Hint** | `--text-muted` | `#8B8B84` | `#879189` | Label KPI, placeholder, teks bantu 1 baris (`5.379x`) |
| **Tombol CTA Primer** | `--cta-primary-bg` / `-fg` | `#141715` / `#FFFFFF` | `#087050` / `#FFFFFF` | `Simpan & posting`, `+ Buat ...` (`radius 999px`) |
| **Aksen Merek / Positif / Lunas** | `--accent-emerald` / `-soft` | `#087050` / `#E9F2EC` | `#2FB383` / `#133326` | Badge lunas, status disubmit, sorotan fokus (`615x` / `662x`) |
| **Peringatan / Menunggu / Draf** | `--status-warn` / `-soft` | `#8A6D1F` (`#E8B038`) / `#FBF3DE` | `#F0BC4A` / `#332914` | Badge draf, mendekati jatuh tempo, peringatan validasi |
| **Bahaya / Jatuh Tempo / Batal** | `--status-danger` / `-soft` | `#C03830` / `#F9E9E7` | `#E86860` / `#381918` | Badge lewat jatuh tempo, error validasi, aksi hapus/batal |
| **Informasi / AI Highlight** | `--status-info` / `-soft` | `#5B8DEF` / `#E8EEFB` | `#7AA5F8` / `#18243B` | Badge info, sorotan *In-App Computer Use* AI pada field form |
| **Scrim Backdrop Modal** | `--backdrop-modal` | `rgba(8, 8, 8, 0.58)` | `rgba(4, 5, 4, 0.72)` | Backdrop gelap saat Modal Formulir (`#080808` di FigCraft) |

### 2.3 Elevasi, Bayangan (*Shadows*) & Radius Sudut (*Border Radius*)
- **Bayangan Kartu Standar**: `0px 4px 14px rgba(20, 23, 21, 0.07)` (`484x` di `Countimo.figcraft`).
- **Bayangan Dropdown / Popover / Toast**: `0px 4px 14px rgba(0, 0, 0, 0.10)`.
- **Bayangan Modal Formulir & Panel AI**: `0px 8px 24px rgba(0, 0, 0, 0.12)`.
- **Skala Radius Sudut**:
  - `999px` (Full Pill): `segtrack`, pil tab aktif, tombol CTA primer/sekunder, badge status, tombol ikon bulat atas (`Bell`, `Profile`, `AI Assistant`).
  - `29px`: Kontainer Floating Left Dark Rail.
  - `16px` / `14px`: Kartu utama tabel/insight, kartu dashboard area, Modal Formulir (`940×640`).
  - `12px` / `14px`: Indikator aktif di dalam rail kiri (`#2A2F2B`).
  - `10px`: Kotak input formulir, kotak pencarian `finder`, kartu pesan chat AI.
  - `6px`: Chip dokumen terbuka baris 2 (`doc-chip`).

---

## 3. Arsitektur Navigasi: Floating Left Icon Rail + Top Pill Sub-menu & Sub-submenu

Sesuai ketentuan desain Anda dan papan `[71727] Navigation Pattern · Neraca` pada `Countimo.figcraft`, Countimo **menggantikan sidebar vertikal panjang ERPNext** dengan arsitektur navigasi 3 tingkat yang bersih dan proporsional untuk seluruh **35 modul aktif** (`erpnext-harvest/index/modules_summary.json`):

```mermaid
flowchart TD
    subgraph TopShell["Bilah Atas (Top Navigation Chrome)"]
        Brand["Logo Countimo (Kiri Atas)"]
        SegTrack["Baris 1: Top Dark Pill segtrack (#262B26) — Maks. 6-8 Tab Sub-menu + Indikator Dropdown Sub-submenu"]
        RightTools["Kanan Atas: [Kelola data] | [Panduan Pemula] | [Bell] | [Profil] | [AI Assistant]"]
        DocRow["Baris 2 (doc-tab-row): Dropdown Sub-submenu Aktif (jika ada) + Chip Dokumen Terbuka (#F6EFD9: INV-1135 x)"]
    end

    subgraph BodyShell["Area Kerja Utama (Gradasi #D8EBE4 -> #F6F0E4)"]
        LeftRail["Kiri: Floating Dark Icon Rail (#141715, 64px, radius 29px) — 11 Area Ikon + Label Permanen (#D7E2D9)"]
        HeaderKPI["Header Konten: Judul Halaman + Subjudul + 4 Stat KPI Ringkas + Tombol Primer (+ Buat ...)"]
        MainTable["Kartu Kiri/Utama (#FFFFFF, r=16px): Tabel Data / Form Multi-Tab / Laporan"]
        RightInsight["Kartu Kanan Insight (#FFFFFF, r=16px) — Sembunyi otomatis jika Panel AI aktif pada layar < 1360px"]
        AIPanel["Overlay Kanan: Panel AI Agent (#FFFFFF, border #ECECE6) — Chat, Sitasi Query, Konfirmasi, Computer Use"]
    end

    LeftRail -->|"Pilih Area Modul (Smart Animate)"| SegTrack
    SegTrack -->|"Pilih Sub-menu / Sub-submenu"| MainTable
    MainTable -->|"Klik baris / Ekspansi Modal"| DocRow
    RightTools -->|"Toggle AI (Ctrl+Shift+A)"| AIPanel
```

### 3.1 Pemetaan Proporsional `35` Modul Aktif `erpnext-harvest/` ke `11` Area Floating Left Rail & Top `segtrack`

Semua item di bawah ini **otomatis disaring oleh Server Rust** berdasarkan `Module Profile` dan `DocPerm` milik akun karyawan yang diatur oleh `Admin Server` (`docs/04`).

| # | Area Floating Left Rail (`#141715`) | Ikon | Baris 1 — Tab Sub-menu di Top Pill `segtrack` (`#262B26`) | Akses Sub-submenu Tingkat 3 (Dropdown pada Tab / Overflow `Kelola data`) | Modul `erpnext-harvest/` Tercakup |
|---:|---|---|---|---|---|
| **1** | **Beranda** | `home` | `Dasbor`, `Ringkasan Area`, `Panduan Awal` | Ringkasan lintas area & daftar `9` Module Onboarding (`69` langkah) | `Desk`, `Setup` (Home) |
| **2** | **Penjualan** | `cart` | `Dasbor`, `Penawaran`, `Pesanan`, `Pengiriman`, `Faktur`, `Kasir (POS)`, `Pelanggan`, `Lainnya ▾` | `Lainnya ▾`: Faktur Proforma, Penerimaan Pembayaran, Daftar Harga, Aturan Diskon, Analitik & Laporan Penjualan (`23` report) | `Selling`, `Accounts` (Invoicing/POS) |
| **3** | **Pembelian** | `bag` | `Dasbor`, `Permintaan`, `RFQ & Penawaran`, `Pesanan Beli`, `Penerimaan`, `Faktur Beli`, `Pemasok`, `Lainnya ▾` | `Lainnya ▾`: Retur Pembelian, Pembayaran Pemasok, Biaya Tambahan (Landed Cost), Laporan Pembelian (`10` report) | `Buying`, `Accounts` (AP) |
| **4** | **Persediaan** | `boxes` | `Dasbor`, `Barang`, `Mutasi Stok`, `Opname Stok`, `Gudang`, `Pick & Pack`, `Seri & Batch`, `Laporan ▾` | `Laporan ▾`: Kartu Stok, Saldo Persediaan, Valuasi, Inspeksi Mutu, Pengiriman, Pengaturan Stok (`52` report) | `Stock` |
| **5** | **Manufaktur** *(Prioritas Fase 2)* | `factory` | `Dasbor`, `BOM`, `Rencana Produksi`, `Perintah Kerja`, `Kartu Kerja`, `Stasiun & Operasi`, `Maklon ▾`, `Laporan ▾` | `Maklon ▾`: Pesanan/Penerimaan Maklon Keluar & Masuk v16; `Laporan ▾`: Analisis BOM, Progres & HPP Produksi (`21` report) | `Manufacturing`, `Subcontracting` |
| **6** | **Kas & Bank** | `wallet` | `Dasbor`, `Rekening & Saldo`, `Pembayaran`, `Mutasi Bank`, `Rekonsiliasi`, `Pembayaran Massal` | Dropdown: Permintaan Pembayaran, Pembatalan Rekonsiliasi, Mode Pembayaran, Laporan Arus Kas | `Accounts` (Payments & Banking) |
| **7** | **Buku Besar** | `book` | `Dasbor`, `Jurnal Umum`, `Bagan Akun (COA)`, `Pusat Biaya`, `Anggaran`, `Tutup Buku`, `Lainnya ▾` | `Lainnya ▾`: Saldo Awal, Tahun Fiskal, Mata Uang & Kurs, Penilaian Ulang Kurs, Dimensi Akuntansi | `Accounts` (GL & Accounting) |
| **8** | **Aset Tetap** | `building` | `Dasbor`, `Daftar Aset`, `Kategori`, `Perpindahan`, `Penyusutan`, `Pemeliharaan & Perbaikan` | Dropdown: Kapitalisasi Aset, Penyesuaian Nilai Aset, Laporan Penyusutan (`3` report) | `Assets` |
| **9** | **Laporan & Pajak** | `chart` | `Laba Rugi & Neraca`, `Buku Besar & Saldo`, `Piutang & Utang`, `CoreTax DJP`, `Faktur Pajak`, `Tarif Pajak`, `Semua Laporan ▾` | `CoreTax DJP`: Ekspor XML CoreTax, Metadata PPN Keluaran, Impor Nomor & Referensi CoreTax; `Semua Laporan ▾`: katalog `205` laporan | `Accounts` (Financial Reports), `ERPNext Indonesia Localisation`, `Regional` |
| **10** | **Modul Lain** | `grid` | `CRM`, `Proyek`, `Dukungan`, `Mutu`, `Pemeliharaan`, `Otomasi`, `Kontak & Wilayah` | Memilih salah satu tab memunculkan sub-pill baris 2 khusus modul tersebut (Prospek/Peluang, Tugas/Timesheet, Tiket/SLA, Prosedur Mutu, Alur Persetujuan, Notifikasi/Webhook) | `CRM`, `Projects`, `Support`, `Quality Management`, `Maintenance`, `Automation`, `Workflow`, `Contacts`, `Geo`, `Communication`, `Bulk Transaction`, `EDI`, `Integrations`, `Email`, `Utilities` |
| **11** | **Setelan** | `settings` | `Model & AI`, `Administrasi` *(Admin Server)*, `Akun & RBAC`, `Profil & Templat`, `Impor Data`, `Experience` | Pencarian pengaturan `finder` (`⌘K / Ctrl+K`), Pengaturan Modul (`Accounts/Stock/Mfg/CoreTax Settings`), Format Cetak (`72`), Basis Pengetahuan AI (`Flow`), & Backup DB (khusus Tier 0) | `Core`, `Users`, `System`, `Data`, `Build`, `Printing`, `Custom`, `Flow`, `Setup` |

> **Keterlacakan Mutlak**: Seluruh `24` Sidebar aktif, `26` Workspace aktif, `423` tautan, dan `826` DocType dari `erpnext-harvest/` tetap 100% dapat dijangkau maksimal dalam **2 klik** dari Rail + `segtrack` (atau instan 1 detik melalui `Ctrl+K` Command Palette!).

---

## 4. Sistem Tipografi (`Montserrat` — Kalibrasi Keterbacaan Monitor Desktop UMKM)

`Countimo.figcraft` menggunakan **`Montserrat`** pada `17.163` dari `17.273` node teks (`99,4%`, dengan fallback `Inter` pada `110` node). Pada kanvas desain `1280×800`, font disusun sangat padat (`8,5–10px` isi tabel & `6,5px` label rail). Untuk kenyamanan mata staf UMKM bekerja 8 jam sehari di monitor `1366×768` hingga `1920×1080`, Countimo mempertahankan **proporsi hierarki dan bobot `Montserrat`** yang sama dengan kalibrasi ukuran keterbacaan desktop (dan menyediakan opsi kepadatan *Ringkas / Nyaman* di `Setelan -> Experience`):

| Peran Tipografi | Ukuran di FigCraft (`1280×800`) | Skala Produksi Desktop Countimo (Nyaman / Ringkas) | Bobot (`Montserrat`) | Letter-Spacing & Properti Khusus |
|---|---|---|---|---|
| **Judul Halaman (`H1`)** | `22–28px` | **`24px`** / `22px` | `SemiBold (600)` | `-0.01em`, warna `#141715` |
| **Angka KPI Header** | `20px` | **`22px`** / `20px` | `SemiBold (600)` | `font-variant-numeric: tabular-nums`, `#141715` |
| **Judul Kartu / Modal (`H2`)** | `14–16px` | **`15px`** / `14px` | `SemiBold (600)` | `#141715` |
| **Isi Tabel, Input Form & Chat AI** | `9.5–10.5px` | **`13px`** / `12px` | `Regular (400)` & `Medium (500)` | `line-height: 1.45`, angka nominal `tabular-nums SemiBold` |
| **Tab Sub-menu Atas (`segtrack`) & Tombol Pill** | `10px` | **`12px`** / `11px` | `Medium (500)` | `white-space: nowrap` |
| **Header Kolom Tabel (`FAKTUR`, `PELANGGAN`)** | `8–8.5px` | **`10.5px`** / `10px` | `SemiBold (600)` | `text-transform: uppercase`, `letter-spacing: 0.06em`, `#8B8B84` |
| **Subjudul, Label KPI & Helper Hint 1 Baris** | `8–9px` | **`11.5px`** / `11px` | `Regular (400)` | `#6B6B66` / `#8B8B84` |
| **Chip Dokumen Baris 2 (`INV-1135`)** | `8px` | **`11px`** / `10px` | `Bold (700)` | `#6B5520` di atas `#F6EFD9` |
| **Label Ikon Floating Left Rail** | `6.5px` | **`9.5px`** / `9px` | `Medium (500)` | `#D7E2D9`, rata tengah di bawah ikon `20px` |

---

## 5. Spesifikasi Komponen Kunci & Perilaku Adaptif

1. **Hybrid Formulir Entri (Modal Overlay + Ekspansi Tab Layar Penuh)**:
   - **Entri Cepat (Modal Overlay)**: Mengikuti `[26021] form-penjualan-faktur` (`940×640`, kartu `#FFFFFF` `r=16px` di atas scrim `#080808/58`), memuat field inti, tabel item, ringkasan subtotal & PPN live, teks bantu 1 baris di footer (*"Faktur memotong stok dan membuat piutang otomatis."*), serta tombol pil `Batal` (`#FFFFFF`) & `Simpan Draf` / `Simpan & posting` (`#141715`).
   - **Ekspansi ke Tab Dokumen Layar Penuh**: Untuk dokumen kompleks ERPNext (`Sales Invoice` 233 field + pajak CoreTax, `BOM` multi-level, `Work Order`), tersedia tombol ikon **↗ Buka Layar Penuh** di sudut kanan atas modal (atau klik dua kali baris dokumen) yang membukanya ke **Baris 2 (`doc-tab-row`)** sebagai chip `#F6EFD9` (`INV-1135 ×`) dengan seluruh tab lengkap.
2. **Panel AI Agent Overlay Kanan (`panel-ai`) & Responsivitas `< 1360px`**:
   - Dibuka/tutup lewat tombol bulat **AI Assistant** di kanan atas atau pintasan `Ctrl+Shift+A`.
   - Lebar `300–340px` (`261px` pada skala 1280 FigCraft), latar `#FFFFFF`, batas kiri `1px solid #ECECE6`, shadow lembut.
   - **Aturan Responsif FigCraft**: Pada lebar jendela **`< 1360px`**, saat `panel-ai` dibuka, **kartu insight kanan otomatis disembunyikan mulus** agar tabel utama tetap luas dan tidak terhimpit; pada layar lebar (`≥ 1600px`), keduanya dapat tampil berdampingan.
   - **Aturan Sitasi Data AI (dari `[71727] Navigation Pattern`)**: Setiap jawaban AI yang memuat angka keuangan/stok/pajak wajib menampilkan **chip sumber terverifikasi** (nama laporan/query/ID dokumen) yang bisa diklik langsung untuk membuka buktinya.
   - **Sorotan In-App Computer Use**: Field/baris tabel yang sedang diisi AI ditandai ring biru lembut (`2px solid #5B8DEF` + latar `#E8EEFB/40`) dan badge *"Diisi AI — Perlu Tinjau"*.
3. **Integrasi Gaya Visual untuk 4 Posisi Hint Ramah Awam (`docs/08`)**:
   - Ikon `(?)` memakai warna `#9BA39C` (hover `#087050`); popover tooltip memakai kartu gelap `#141715` teks `#D7E2D9` (atau putih `#FFFFFF` dengan border `#ECECE6` & shadow `0 4px 14px rgba(0,0,0,0.10)`) berisi penjelasan awam + contoh UMKM + tautan `"Tanya AI →"` berwarna `#087050`.
   - *Inline Helper Text* memakai `#8B8B84` (`11.5px`) persis seperti footer hint pada `[26021] form-penjualan-faktur`.

---

## 6. Sistem Gerak & Animasi (*Motion Design System* — Terukur dari `2.855` Interaksi `Countimo.figcraft`)

Seluruh `2.855` interaksi di `Countimo.figcraft` dianalisis dan dikalibrasi agar terasa **halus & premium (*silky*)** namun tetap **gesit untuk input data harian UMKM** serta aman bagi PC spesifikasi ringan (hanya menganimasikan properti GPU-composited: `transform` dan `opacity`):

| Pola Gerak di `Countimo.figcraft` | Jumlah di FigCraft | Spesifikasi Asli FigCraft | Spesifikasi Implementasi Produksi (React / Framer Motion / CSS) | Target Komponen UI |
|---|---:|---|---|---|
| **1. Navigasi & Morph Utama (`Smart Animate`)** | `2.077` (`2.041` klik + `36` `Escape`) | `450 ms`, `easeInOut` | **`280–380 ms`** (*default* responsif) / `450 ms` (*mode ekspresif*), kurva **`cubic-bezier(0.4, 0, 0.2, 1)`** + `layoutId` shared element | **Sliding white active pill** di top `segtrack`, **sliding active indicator** di floating left rail, pergeseran lebar tabel saat `panel-ai` buka/tutup, & transisi kartu KPI |
| **2. Modal, Popover & Overlay (`Dissolve`)** | `417` (`168` switch + `128` open `180ms` + `121` open `200ms`) | `180–200 ms`, `easeOut` | **`180–200 ms`**, kurva **`cubic-bezier(0, 0, 0.2, 1)`**, `opacity: 0 → 1` + `scale: 0.98 → 1` | Modal Formulir backdrop `#080808`, dropdown `Kelola data`, dropdown sub-submenu tingkat 3, popover `Bell`, `Command Palette (Ctrl+K)`, tooltip `(?)`, & Toast Notifikasi |
| **3. Penutupan Overlay (`closeOverlay`)** | `330` | `instant` / `300 ms easeOut` | **`150 ms`**, `easeOut`, `opacity: 1 → 0` (mendukung tombol **`Escape`** secara global) | Tutup modal, tutup dropdown, tutup panel notifikasi |
| **4. Drill-Down / Geser Samping (`Push Left`)** | `2` | `250 ms`, `easeOut` | **`250 ms`**, `easeOut`, `translateX(16px → 0)` + `opacity` | Membuka detail dokumen dari baris tabel atau pindah langkah wizard Onboarding |
| **5. Mikro-Interaksi Komponen (Tambahan Produksi)** | - | - | **`120 ms`**, `easeOut` (`scale(0.98)` saat tekan, highlight baris `#F7F7F3`) | Klik tombol pil CTA, tambah baris tabel anak, sorotan field oleh AI Computer Use |

### Kebijakan Performa & Aksesibilitas Gerak (PC UMKM Spek Ringan)
- **GPU-Only Rule**: Dilarang menganimasikan `width`/`height`/`top`/`left` mentah pada tabel ratusan baris; gunakan `transform` dan `opacity` (atau `Framer Motion` `layout="position"` terbatas pada chrome navigasi).
- **Sakelar *Kurangi Animasi***: Tersedia di **`Setelan -> Experience`** (dan otomatis menghormati preferensi OS `prefers-reduced-motion: reduce`), menurunkan seluruh transisi menjadi fade instan `0–80 ms` bagi pengguna PC spek sangat rendah atau sensitif gerak.
