# 12 — Sistem Desain Visual, Warna, Navigasi & Animasi **Countimo** (TailAdmin React v2)

> **Catatan Revisi (2026-12-23)**: Sistem desain Countimo telah dirombak penuh dari *Botanical Sage* (`FloatingLeftRail` + `TopSegTrack` + `Montserrat`) ke arsitektur **TailAdmin React v2** (`https://react-demo.tailadmin.com/`) berdasarkan keputusan produk untuk keterbacaan enterprise, kerapian tabel/formulir UMKM, dan konsistensi komponen.

---

## 1. Filosofi Desain Visual: *TailAdmin Clean Enterprise*

1. **Kanvas Netral Tenang**: Latar utama `#F9FAFB` (Light) dan Slate-Navy `#101828` (Dark) agar angka, tabel, dan grafik menonjol tanpa lelah mata.
2. **Kartu Berbatas Halus (*Border-Defined Cards*)**: Permukaan `#FFFFFF` (`dark:bg-white/[0.03]`) dengan `border: 1px solid #E4E7EC` (`dark:border-gray-800`) dan `border-radius: 16px` tanpa bayangan berat.
3. **Aksen Brand Biru Tegas (`#465FFF`)**: Digunakan konsisten untuk logo, item navigasi aktif, tombol CTA primer, tautan ID dokumen, dan seri utama grafik. Hijau (`#039855` / `#12B76A`), amber (`#DC6803` / `#FB923C`), dan merah (`#D92D20` / `#F04438`) dipakai murni untuk semantik status.
4. **Sidebar Akordeon Collapsible + Top Header Bersih**: Menggantikan rail gelap melayang dan pill horizontal yang membatasi lebar tab.

---

## 2. Token Warna Utama (`apps/desktop/src/theme/tokens.css`)

| Peran Semantik | Token CSS | Light Mode | Dark Mode (`data-theme="dark"` & `.dark`) |
|---|---|---|---|
| **Kanvas Utama** | `--bg-canvas` | `#F9FAFB` | `#101828` |
| **Permukaan Kartu** | `--bg-surface` | `#FFFFFF` | `#161F30` |
| **Permukaan Input / Subtle** | `--bg-subtle` | `#F2F4F7` | `#1D2939` |
| **Border Default** | `--border-default` | `#E4E7EC` | `#263246` |
| **Border Kuat (Input/Btn)** | `--border-strong` | `#D0D5DD` | `#344054` |
| **Brand Primary** | `--brand-primary` | `#465FFF` | `#465FFF` |
| **Brand Hover** | `--brand-primary-hover` | `#3641F5` | `#5B72FF` |
| **Brand Soft (Active Nav)** | `--brand-soft` | `#ECF3FF` | `rgba(70, 95, 255, 0.14)` |
| **Teks Utama** | `--text-primary` | `#101828` | `rgba(255, 255, 255, 0.92)` |
| **Teks Sekunder** | `--text-secondary` | `#667085` | `#98A2B3` |
| **Teks Redup** | `--text-muted` | `#98A2B3` | `#667085` |
| **Sukses / Disubmit** | `--status-success` / `-soft` | `#039855` / `#ECFDF3` | `#12B76A` / `rgba(18,183,106,0.15)` |
| **Peringatan / Draf** | `--status-warn` / `-soft` | `#DC6803` / `#FFFAEB` | `#FB923C` / `rgba(247,144,9,0.15)` |
| **Bahaya / Dibatalkan** | `--status-danger` / `-soft` | `#D92D20` / `#FEF3F2` | `#F04438` / `rgba(240,68,56,0.15)` |

---

## 3. Arsitektur Shell & Navigasi (`src/shell/`)

- **`AppSidebar.tsx`**: Persistent collapsible sidebar (`276px` ↔ `80px` icon-only pada desktop, slide-in drawer pada `< 1280px`). Grup navigasi kapital: `UTAMA` (`Beranda`), `OPERASIONAL` (`Penjualan`, `Pembelian`, `Persediaan`, `Manufaktur`), `KEUANGAN & PAJAK` (`Kas & Bank`, `Buku Besar`, `Aset Tetap`, `Pajak & CoreTax`), `SISTEM` (`Modul Lain`, `Setelan`). Menyertakan kartu promo *Asisten AI Countimo* di bagian bawah.
- **`AppHeader.tsx`**: Sticky `72px` top bar berisi tombol toggle sidebar, command search (`Cari atau ketik perintah...` + `⌘ K`), pill status server, `Kelola data`, `Admin Server` (Tier 0), `Panduan Pemula`, toggle Light/Dark, notifikasi, `AI Assistant`, dan dropdown profil + keluar.
- **`DocTabRow.tsx`**: Strip tab tipis di bawah header yang muncul saat dokumen dibuka dalam mode layar penuh.
- **Kompatibilitas Uji**: Atribut semantik `data-countimo-route` dan `data-countimo-action` tetap dipertahankan di seluruh elemen navigasi dan form untuk AI Computer Use & automated testing. `FloatingLeftRail.tsx` dan `TopSegTrack.tsx` tetap dipertahankan untuk kompatibilitas tes lama dengan token TailAdmin.

---

## 4. Tipografi & Grafik

- **Font Utama**: **`Outfit`** (`@fontsource/outfit` bobot `400`, `500`, `600`, `700`), fallback `"Inter", system-ui, sans-serif`.
- **Angka Finansial**: selalu memakai `tabular-nums`.
- **Density Mode**: `comfortable` (default `14px`) dan `compact` (`12.5px`) di `Setelan -> Experience`.
- **Visualisasi Dashboard (`BerandaDashboard.tsx`)**: Menggunakan **`recharts`** untuk:
  - *Penjualan Bulanan* (`BarChart` rounded pill caps `#465FFF`),
  - *Rasio Penyelesaian Faktur* (`RadialBarChart` semi-circular gauge + footer 3 kolom),
  - *Statistik Arus Transaksi* (`AreaChart` dual-series dengan segmented control `Ringkasan / Penjualan / Pembelian`),
  - Tabel *Faktur Penjualan Terbaru* & kartu *Akses Cepat*.

---

## 5. Auth, Core Engine & Domain Views

- **Auth (`LoginView.tsx`, `BootstrapWizard.tsx`)**: Split-screen layout 50/50 dengan panel brand indigo gelap (`#161950`) di kanan dan form bersih di kiri (`rounded-lg`, tinggi input `44px`, ring fokus `#465FFF/14`).
- **Core Engine**: `MetadataListView`, `MetadataFormView`, `EditableChildGrid`, `MetadataTreeView`, `WorkspaceRenderer`, `TermHint` memakai primitif `.countimo-card`, `.countimo-btn-primary`, `.countimo-btn-secondary`, dan `.countimo-input`.
- **Domain & Phase 3 Views**: `Phase3Shared.tsx`, `AdminServerConsole`, `PosView`, `BankReconcileView`, `ManufacturingProgressView`, `ReportViewer`, `PrintPreview`, `UpdaterPanel`, dan `AiPanelOverlay` diselaraskan ke palet, border, dan radius TailAdmin.
- **Aksesibilitas Gerak**: `ThemeProvider` menyinkronkan `data-theme`, class `.dark`, `data-density`, dan `data-reduce-motion` (`MotionConfig` `reducedMotion`).
