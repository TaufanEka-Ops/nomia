# GitHub Issues Log & Backlog — `TaufanEka-Ops/countimo` (Nomia)

> [!NOTE]
> GitHub API tidak mendukung *backdating* timestamp pembuatan issue; oleh karena itu setiap issue historis mencantumkan **tanggal pengerjaan aktual & commit hash** secara jujur di judul dan isi, lalu ditandai `closed` setelah dipublikasikan, sementara milestone aktif dibiarkan `open`.

---

## A. Issues Historis Terverifikasi (Untuk Dibuat & Langsung Ditutup / `closed`)

### Issue 1 — `[2026-12-20] Phase 3 Operational Parity & Phase 4 Packaging, Signed Updater, dan Stock Serial/Batch`
- **Labels**: `milestone`, `backend`, `packaging`, `verified`
- **Status**: `closed`
- **Commits**: `6eff600`, `6963517`, `a363c42`, `4bf1aa8`, `21358af`, `7328c80`, `17a579d`, `70b356e`, `6f1b934`, `f9b95f7`, `f907e91`, `fa65f28`
- **Ringkasan**:
  - Menutup audit paritas Gate 3 dengan 0 backlog, mesin laporan terkelompok PG16, preset cetak operasional, dan tampilan desktop Fase 3 berbahasa Indonesia.
  - Membangun runtime server aman (pre-backup sebelum migrasi, CLI backup/restore SHA-256), paket `.deb` Linux + provisioning PostgreSQL lokal, bundle desktop offline Linux, penegakan serial/batch sebelum posting stok, serta signed auto-updater.

### Issue 2 — `[2026-12-23] TailAdmin v2 UI Overhaul & Atomic Ed25519 Device Registration Code Hardening`
- **Labels**: `security`, `auth`, `ui`, `verified`
- **Status**: `closed`
- **Commits**: `2feadaf`, `150cbd7`
- **Ringkasan**:
  - Overhaul UI shell ke TailAdmin React v2 (`AppSidebar` + `AppHeader` + sinkronisasi light/dark mode Tailwind v4).
  - Memperbaiki 4 Stage-2 QA blockers & mengamankan alur kode registrasi `CT-XXXX-XXXX` secara atomik (`PgAuthStore::complete_registration_with_code`), rate-limiting per IP, verifikasi bukti Ed25519 Device Key, pencocokan profil perangkat, dan kebijakan password ≥ 8 karakter.

### Issue 3 — `[2026-12-24] 6-Digit Security PIN, SetupRoleWizard (Server/Klien), & Overhaul Pengaturan LLM`
- **Labels**: `auth`, `ai`, `ui`, `verified`
- **Status**: `closed`
- **Commits**: `a712032`, `7a5a600`, `c1021a4`, `2b1fb88`
- **Ringkasan**:
  - Menambahkan 6-digit Security PIN dengan proteksi lockout dan wizard pemilihan peran perangkat awal (`SetupRoleWizard`: PC Server vs PC Klien).
  - Overhaul modal pengaturan LLM provider & pemindaian model lokal/cloud.
  - Membersihkan komponen shell legacy dan menambah `AGENTS.md` + `scripts/release-readiness.sh`.

### Issue 4 — `[2026-12-25] Rebrand Countimo → Nomia & Live Demo Remediation (Wave 1–3)`
- **Labels**: `rebrand`, `bug`, `ux`, `rbac`, `verified`
- **Status**: `closed`
- **Commit**: `e5a519b`
- **Plan**: `docs/superpowers/plans/2026-12-25-nomia-live-demo-remediation.md`
- **Root Cause & Perbaikan**:
  - Rebrand seluruh tampilan & tagline menjadi **Nomia — ERP Software for Your Business** (`migrations/0047_rebrand_nomia_labels.sql`).
  - **RBAC**: Fix `403` pada `Asset`, `Project`, 10 DocType pajak, dan `child_table` untuk Tier 1 (`migrations/0048_rbac_tier1_operational_roles.sql` + fallback `EntityKind::ChildTable` di `policy_gate.rs`).
  - **Print Format Designer**: Fix glitch drag-and-drop (rAF draft + commit sekali saat `pointerup`), floating inspector, dan modal `+ Tambah Field` berkategori.
  - **Header & Sidebar**: Aktifkan popover Lonceng Notifikasi, badge Tier jujur, dan sembunyikan tab teknis Fase 3 dari sidebar default.
  - **AI Panel & Beranda**: Resizable AI panel (`300..640px`), dropdown Provider/Model + Thinking Effort (`low/medium/high/xhigh`) dengan retry 400, Beranda 4-tab (`Ringkasan | Penjualan | Pembelian | Persediaan`), Pajak & CoreTax 7-tab, dan UX ramah *Organisasi → Karyawan*.

### Issue 5 — `[2026-12-25] Bug Kritis Input Child Table Kehilangan Fokus, Link Autocomplete, Mode Form Ringkas Indonesia, & Uji E2E Manufaktur`
- **Labels**: `bug`, `p0`, `ux`, `e2e`, `verified`
- **Status**: `closed`
- **Commit**: `e5a519b`
- **Root Cause & Perbaikan**:
  - **P0 Focus Loss (`EditableChildGrid.tsx`)**: `createColumnHelper()` di body render + `rows` pada dependency `useMemo(columns)` menyebabkan TanStack Table me-remount `<input>` di setiap 1 karakter ketikan → diperbaiki dengan module-level `columnHelper` & `useRef`.
  - **Link Autocomplete (`LinkSearchInput.tsx`)**: Endpoint `/api/v1/docs/{slug}/link-search` sudah ada di backend namun belum terpasang di UI → dibuat combobox portal bebas clipping + *Quick Create* (`customer`, `supplier`, `item`, `warehouse`, `uom`).
  - **Auto-Default & Auto-Hydrate**: Fallback `company` pertama di `App.tsx` untuk admin Tier 0/1; auto-fill `item_name`, `uom`, `stock_uom`, `rate`, `received_qty`, dan konversi UOM saat memilih barang.
  - **Mode Ringkas Indonesia (`formProfiles.ts`, `MetadataFormView.tsx`)**: 10 DocType inti tampil ringkas (Daftar Barang langsung di viewport pertama, Surat Jalan tanpa clutter harga/pajak, Penerimaan Barang menonjolkan *No. Surat Jalan Pemasok*, panel lipat *Opsi Lanjutan*), pembersihan 117 label patah pada 21 `specs/doctypes/*.json`, serta kalkulator konversi roll `KG ↔ Meter`.
  - **Verifikasi**: 16/16 file Vitest (91/91 lulus), Rust fmt/clippy/tests lulus, dev DB dibersihkan dari 2.216 perusahaan tes otomatis, dan E2E PG16 `m4b_packaging_e2e_pg16.rs` lulus (GL seimbang `99.768.297,20 == 99.768.297,20`).

---

## B. Issues Aktif / Roadmap Berikutnya (`open`)

### Issue 6 — `[Feature] Studio Setup Perusahaan (PC Server): Quick Preset, Penomoran Dokumen Kustom, Kolom Form, & Rollback`
- **Labels**: `enhancement`, `setup-studio`, `backend`, `frontend`
- **Status**: `open`
- **Plan**: `docs/superpowers/plans/2026-12-25-nomia-company-setup-studio-and-client-sync.md` (Wave 1–2)
- **Checklist**:
  - [ ] `migrations/0049_company_setup_blueprint.sql` (`sys_company_blueprint` + `sys_company_blueprint_snapshot`) + registrasi `NON_CODEGEN_MIGRATIONS`
  - [ ] Perluas `autoname.rs` untuk pola `{YYYY}`, `{MM}`, `{ROMAN_MM}`, `{####}` & opsi nomor manual
  - [ ] `blueprint_routes.rs` (5 Quick Preset industri + CRUD + live preview + snapshot rollback)
  - [ ] UI 5 langkah `CompanySetupStudio.tsx` di `Setelan → Setup Perusahaan`

### Issue 7 — `[Feature] Live Sync Konfigurasi Server → PC Klien via Kode Unik (CT-XXXX-XXXX) & Filter Modul/Form Dinamis`
- **Labels**: `enhancement`, `setup-studio`, `client-sync`
- **Status**: `open`
- **Plan**: `docs/superpowers/plans/2026-12-25-nomia-company-setup-studio-and-client-sync.md` (Wave 3–4)
- **Checklist**:
  - [ ] Sertakan `company_blueprint` di `GET /api/v1/boot`
  - [ ] Terapkan blueprint ke `formProfiles.ts`, `MetadataFormView.tsx`, `AppSidebar.tsx`, dan `BerandaDashboard.tsx`
  - [ ] Tambah layar sinkronisasi 3 tahap pasca registrasi kode unik di PC Klien
  - [ ] Tes PG16 `m4c_company_blueprint_pg16.rs` & Vitest `companySetupStudio.test.tsx`

### Issue 8 — `[Backlog] Opsional AI Vision Print Format Helper & Manual Book Visual PDF`
- **Labels**: `backlog`, `ai`, `documentation`
- **Status**: `open`
- **Catatan**: Dikerjakan setelah Studio Setup Perusahaan & seluruh UI inti final dan stabil.
