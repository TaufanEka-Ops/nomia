# Spesifikasi Pemulihan & Prompt OpenCode (DeepSeek V4.1 Flash) — Fase 3 Countimo

> [!IMPORTANT]
> **Kabar baik hasil audit Git:** LLM lokal **tidak merusak satu pun file yang sudah di-commit (`0` tracked diff)** dan tidak mengotori histori `main` ([CHANGELOG.md](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/CHANGELOG.md#L7) tetap bersih di `141aa3a`).
> Seluruh "kerusakan" terisolasi pada:
> 1. Dua file *untracked* cacat yang tidak bisa dikompilasi dan salah nama tabel SQL: [workflow_transition_routes.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/workflow_transition_routes.rs) dan [automation_runner.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/automation_runner.rs).
> 2. Posisi branch aktif yang tertinggal di `main` sementara branch `feat/phase-3-expansion` masih kosong (`0` commit di atas `141aa3a`), artinya Tahap **3-A, 3-B, 3-C, dan 3-D** yang diklaim selesai sebenarnya belum terimplementasi sama sekali.

---

## 1. Draft Kebutuhan Teknis (Requirements Spec)

### 1.1 Inventaris Kerusakan yang Wajib Dibersihkan (Step 0)
| Artefak / State | Kondisi Saat Ini | Tindakan Pemulihan |
|---|---|---|
| Branch Git | Aktif di `main` (`141aa3a`), `feat/phase-3-expansion` sudah ada di `141aa3a` | Checkout ke `feat/phase-3-expansion` (tanpa `-b`) |
| [workflow_transition_routes.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/workflow_transition_routes.rs) | 100% `// TODO`, `StdError` tak terdefinisi, signature Axum salah (`transition_id: &str`), tanpa `ApiV1Principal`/`AuthorizedTx`, salah nama tabel (`workflow_transition` tanpa prefix `doc_`) | Hapus & tulis ulang total sesuai DDL [0040_mod_workflow.sql](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/migrations/0040_mod_workflow.sql) + mount di [lib.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/lib.rs#L136-L150) |
| [automation_runner.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/automation_runner.rs) | 100% `// TODO`, return private local `struct JobEntry` dari `pub fn` (gagal compile), salah nama tabel (`scheduled_job_log` tanpa prefix `doc_`) | Hapus & tulis ulang total sesuai DDL [0017_mod_core.sql](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/migrations/0017_mod_core.sql#L1704-L1760) & [0012_mod_automation.sql](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/migrations/0012_mod_automation.sql#L5-L135) + mount di [lib.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/lib.rs#L136-L150) |

### 1.2 Arsitektur & Invarians Wajib Countimo (Harus Dipatuhi Agen)
1. **Prefix Tabel Fisik:** Semua tabel bisnis hasil `countimo-codegen` menggunakan prefix `"doc_<slug>"` (jangan pernah edit manual berkas SQL `0001..0040` hasil generator).
2. **Keamanan & Multi-Company RLS:**
   - Semua route `/api/v1/*` wajib mengekstrak `ApiV1Principal` (`crate::auth_routes::ApiV1Principal`).
   - Semua transaksi tulis wajib berjalan di dalam `AuthorizedTx::begin(&state.pool, &principal.0)` + pemeriksaaan izin `authz::authorize_doctype_action` / `ensure_policy` + validasi `allowed_companies`.
3. **Presisi Moneter & Ekspresi Aman:**
   - Dilarang keras memakai `f64`/`f32` untuk uang atau kuantitas; wajib `rust_decimal::Decimal` (`Money` / `Quantity` dari `countimo-types`).
   - Evaluasi kondisi dinamis (`condition` pada Workflow / Assignment Rule) wajib memakai `countimo_metadata::{SafeExpr, EvalContext}` — tanpa scripting `eval` tidak aman.
4. **Bahasa & Lisensi:**
   - Seluruh pesan validasi/error API dalam **Bahasa Indonesia**.
   - Clean-Room `ADR-008`: dilarang menyalin kode GPL/AGPL ERPNext; gunakan mode `--offline` pada Cargo.

### 1.3 Ruang Lingkup Penuh Pemulihan & Ekspansi Fase 3
- **Tahap 3-D (Perbaikan Langsung Area yang Dirusak LLM Lokal — Workflow & Automation):**
  - **Workflow Engine & Routes (`workflow_transition_routes.rs`)**:
    - Tabel: `"doc_workflow"`, `"doc_workflow_document_state"`, `"doc_workflow_transition"`, `"doc_workflow_action"`, `"doc_workflow_action_permitted_role"`.
    - Endpoint:
      - `GET /api/v1/workflows/{slug}/{name}/transitions` — daftar transisi valid dari state dokumen saat ini yang diizinkan bagi `principal.roles`, termasuk cek `allow_self_approval` (`owner != principal.user_id` bila `false`) dan evaluasi `condition` via `SafeExpr`.
      - `POST /api/v1/workflows/{slug}/{name}/apply` — kunci baris dokumen target `FOR UPDATE` dalam `AuthorizedTx`, validasi transisi & role, mutakhirkan kolom state dokumen (`workflow_state_field` atau `update_field`/`update_value`), sinkronkan `docstatus` bila `doc_status` state target menuntut `'1'`/`'2'` melalui `lifecycle::submit_generic_document` / `cancel`, dan catat `"doc_workflow_action"` (`Completed`).
  - **Automation Runner & Routes (`automation_runner.rs`)**:
    - Tabel: `"doc_scheduled_job_type"`, `"doc_scheduled_job_log"`, `"doc_auto_repeat"`, `"doc_assignment_rule"`, `"doc_assignment_rule_user"`, `"doc_assignment_rule_day"`, `"doc_todo"`.
    - Fitur:
      - `drain_scheduled_jobs_once` dengan `FOR UPDATE SKIP LOCKED` pada `"doc_scheduled_job_type"` (`stopped = FALSE`), kalkulasi jatuh tempo frekuensi (`All`, `Hourly`, `Daily`, `Weekly`, `Monthly`, `Yearly`, `Cron`), penulisan log `"doc_scheduled_job_log"` (`Complete`/`Failed`), dan update `last_execution`.
      - Eksekutor built-in nyata: generator dokumen jatuh tempo `"doc_auto_repeat"` (memajukan `next_schedule_date` & opsional `submit_on_creation`) serta evaluator `"doc_assignment_rule"` (`Round Robin`, `Load Balancing`, `Based on Field` menggunakan `SafeExpr` untuk `assign_condition`/`close_condition`).
      - Endpoint admin/ops terotorisasi (`POST /api/v1/automation/jobs/drain`, `GET /api/v1/automation/jobs/pending`).
- **Tahap 3-0 (Penutupan Handoff Lifecycle Posting Fase 2 → 3):**
  - Sambungkan `POST /api/v1/docs/{slug}/{name}/submit` dan `/cancel` di [lifecycle.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/lifecycle.rs#L669-L695) ke engine domain yang sudah matang:
    - `countimo-ledger` (`LedgerEngine::plan_submit` / `plan_cancel`): `journal_entry`, `payment_entry`, `sales_invoice`, `purchase_invoice`, `period_closing_voucher`.
    - `countimo-manufacturing` (`ManufacturingEngine::plan_work_order` / `plan_job_card`): `work_order`, `job_card`.
- **Tahap 3-A (`Assets` — Aset Tetap & Penyusutan):**
  - Engine jadwal penyusutan (`Straight Line`, `Double Declining Balance`, prorata hari) + lifecycle submit/cancel `asset`, `asset_movement`, `asset_value_adjustment`, `asset_capitalization`, `asset_repair` → jurnal `doc_gl_entry` seimbang (`Debit == Kredit`).
- **Tahap 3-B (`Subcontracting` / Maklon):**
  - Alur `purchase_order` maklon → `subcontracting_order` → transfer bahan baku ke gudang vendor → `subcontracting_receipt` (konsumsi bahan baku + penerimaan barang jadi tervaluasi FIFO/MA via `StockEngine` + `LedgerEngine`).
- **Tahap 3-C (`CRM`, `Projects`, `Support`, `Quality`, `Maintenance`):**
  - Ekspansi tabel deklaratif `MapperSpec` di [mappers_routes.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/src/mappers_routes.rs) (`lead` → `opportunity` → `quotation`, `opportunity` → `supplier_quotation`, `issue` → `maintenance_visit`, `project`/`timesheet` costing summary) + pengayaan payload di [m2_submittable_smoke_pg16.rs](file:///home/cyclone/Documents/Antigravity/Countimo%20Project/crates/countimo-server/tests/m2_submittable_smoke_pg16.rs).

---

## 2. Prompt A — Fokus Bedah & Tuntaskan Tahap 3-D Dulu (Recommended Langkah Pertama di OpenCode)

> [!TIP]
> Gunakan **Prompt A** ini terlebih dahulu di OpenCode (DeepSeek V4.1 Flash) untuk membereskan total kerusakan LLM lokal pada **Tahap 3-D (`Workflow` & `Automation`)** hingga ter-commit bersih dengan tes PostgreSQL 16 nyata. Setelah ini hijau, lanjutkan dengan **Prompt B**.

```markdown
Kamu bekerja di repository Rust + PostgreSQL 16 + Tauri/React **Countimo** (`/home/cyclone/Documents/Antigravity/Countimo Project`).
Sebelumnya sebuah LLM lokal gagal mengerjakan **Tahap 3-D (Workflow & Automation)**: ia hanya meninggalkan dua file untracked cacat yang tidak bisa compile, penuh `// TODO`, salah nama tabel SQL, dan belum dipasang di `crates/countimo-server/src/lib.rs`:
1. `crates/countimo-server/src/workflow_transition_routes.rs`
2. `crates/countimo-server/src/automation_runner.rs`

### TUGAS UTAMA
Bersihkan kedua file rusak tersebut dan implementasikan **Tahap 3-D (Workflow State Machine + Automation & Scheduled Job Runner)** secara **end-to-end, production-grade, 0 `TODO`, ter-mount di router Axum, dan terverifikasi penuh terhadap PostgreSQL 16 live (`127.0.0.1:5433`)**.

### LANGKAH PERSIAPAN WAJIB
1. Pastikan bekerja di branch `feat/phase-3-expansion` (branch sudah ada di commit `141aa3a`, JANGAN gunakan `-b`):
   - `git checkout feat/phase-3-expansion`
   - Pastikan container DB hidup: `podman start countimo-pg16 && pg_isready -h 127.0.0.1 -p 5433`
2. Baca dan pelajari kontrak kode serta DDL asli berikut SEBELUM menulis kode:
   - `crates/countimo-server/src/lib.rs` (struktur `AppState` & `build_app_with_state`)
   - `crates/countimo-server/src/setup_routes.rs` & `crates/countimo-server/src/repost_worker.rs` (pola `ApiV1Principal`, `AuthorizedTx`, `authz`, dan background worker PG16)
   - `crates/countimo-server/src/lifecycle.rs` (pola `verify_doc_authz_in_tx`, `ensure_company_allowed`, `submit_generic_document`, `cancel_generic_document`)
   - `crates/countimo-metadata/src/safe_expr.rs` (`SafeExpr` & `EvalContext` untuk evaluasi ekspresi kondisi tanpa `eval` tidak aman)
   - `migrations/0040_mod_workflow.sql` (kolom eksak `"doc_workflow"`, `"doc_workflow_document_state"`, `"doc_workflow_transition"`, `"doc_workflow_action"`, `"doc_workflow_action_permitted_role"`)
   - `migrations/0017_mod_core.sql` baris 1703–1760 (kolom eksak `"doc_scheduled_job_type"`, `"doc_scheduled_job_log"`)
   - `migrations/0012_mod_automation.sql` baris 1–160 (kolom eksak `"doc_assignment_rule"`, `"doc_assignment_rule_day"`, `"doc_assignment_rule_user"`, `"doc_auto_repeat"`, `"doc_auto_repeat_day"`)

### ATURAN ARSITEKTUR KERAS (DILARANG DILANGGAR)
- **Nol `TODO` / Nol Stub:** Dilarang menulis fungsi kosong, komentar `TODO`, atau nilai kembalian palsu.
- **Prefix Tabel `"doc_"`:** Semua query wajib memakai nama tabel fisik sesuai `migrations/*.sql` (contoh: `"doc_workflow_transition"`, BUKAN `workflow_transition`). Jangan mengedit file migrasi `0001..0042` yang sudah ada.
- **Zero-Trust RBAC & RLS:** Semua route `/api/v1/*` wajib memakai `principal: ApiV1Principal`, memeriksa izin via `authz::authorize_doctype_action` / policy gate, memvalidasi `company` terhadap `principal.0.allowed_companies` (jika dokumen memiliki kolom `company`), dan menjalankan mutasi di dalam `AuthorizedTx::begin(&state.pool, &principal.0)`.
- **Presisi & Keamanan:** Jangan gunakan `f64` untuk uang (`rust_decimal::Decimal`). Evaluasi `condition` wajib memakai `SafeExpr` dari `countimo-metadata`. Semua pesan error dalam Bahasa Indonesia.
- **Offline Cargo:** Selalu jalankan perintah cargo dengan flag `--offline`.

### SPESIFIKASI IMPLEMENTASI
#### Bagian 1: `crates/countimo-server/src/workflow_transition_routes.rs`
Tulis ulang penuh modul ini dan ekspos `pub fn router() -> Router<AppState>`:
1. `GET /api/v1/workflows/{slug}/{name}/transitions`:
   - Validasi `slug` terhadap `state.registry` dan baca dokumen target dengan pemeriksaan RLS & `Read` permission.
   - Cari workflow aktif di `"doc_workflow"` (`document_type = spec.name` dan `is_active = TRUE`). Jika tidak ada workflow aktif, kembalikan list kosong `200 OK`.
   - Tentukan state saat ini dari kolom `workflow_state_field` (default `"workflow_state"`, fallback ke state awal pada `"doc_workflow_document_state"` urutan `idx` terkecil).
   - Filter baris `"doc_workflow_transition"` (`parent = workflow.name` AND `state = current_state`):
     - Cocokkan role `allowed` dengan `principal.0.roles` (Admin Server Tier 0 tetap tunduk pada role kecuali memiliki role yang diminta atau `System Manager` sesuai pola `authz.rs`).
     - Jika `allow_self_approval == false` dan `doc.owner == principal.0.user_id`, kecualikan transisi tersebut.
     - Jika `condition` terisi (tidak kosong), evaluasi terhadap field dokumen memakai `SafeExpr`; hanya sertakan bila bernilai truthy.
2. `POST /api/v1/workflows/{slug}/{name}/apply` (payload `{ "action": String }`):
   - Buka `AuthorizedTx`, kunci baris dokumen target `SELECT ... FOR UPDATE`, verifikasi RLS & `Write` permission.
   - Validasi ulang bahwa `action` valid dari `current_state` pada `"doc_workflow_transition"` (cek role, `allow_self_approval`, dan `condition` — tolak `403` bila role/self-approval gagal, `422` bila state/action/condition tidak terpenuhi).
   - Ambil konfigurasi `next_state` dari `"doc_workflow_document_state"` (`parent = workflow.name` AND `state = transition.next_state`).
   - Update kolom `workflow_state_field` (jika kolom tersebut ada pada tabel `"doc_{slug}"`) serta `update_field = update_value` (jika `update_field` valid pada `spec.fields` dan bukan kolom sistem terlarang), beserta `modified = NOW(), modified_by = principal.user_id`.
   - Tandai `"doc_workflow_action"` lama yang `status = 'Open'` untuk `(reference_doctype, reference_name)` menjadi `'Completed'` (`completed_by`, `completed_by_role`), dan buat `"doc_workflow_action"` `'Open'` baru jika ada transisi lanjutan dari `next_state`.

#### Bagian 2: `crates/countimo-server/src/automation_runner.rs`
Tulis ulang penuh modul ini dan ekspos `pub fn router() -> Router<AppState>` + fungsi worker publik:
1. Scheduler Queue Drain (`drain_due_scheduled_jobs`):
   - Pilih baris `"doc_scheduled_job_type"` dengan `stopped = FALSE` yang sudah jatuh tempo berdasarkan `frequency` (`All`, `Hourly`, `Daily`, `Weekly`, `Monthly`, `Yearly`) dan `last_execution` menggunakan `FOR UPDATE SKIP LOCKED`.
   - Eksekusi handler internal berdasarkan `method`:
     - `"countimo.automation.process_auto_repeat"`: proses `"doc_auto_repeat"` aktif (`disabled = FALSE`, `status = 'Active'`, `next_schedule_date <= current_date`, belum melewati `end_date`), duplikasi dokumen referensi `"doc_{slug}"` beserta child tables sebagai draft baru (`docstatus = 0`), majukan `next_schedule_date` sesuai `frequency` (atau set `status = 'Completed'` bila melewati `end_date`).
     - `"countimo.automation.apply_assignment_rules"`: evaluasi `"doc_assignment_rule"` (`disabled = FALSE`) dengan `Round Robin` / `Load Balancing` / `Based on Field` memakai child `"doc_assignment_rule_user"` dan kondisi `SafeExpr`, mutakhirkan `last_user` & `current_index` serta catat penugasan di `"doc_todo"` bila belum ada penugasan aktif untuk dokumen target.
   - Mutakhirkan `"doc_scheduled_job_type"."last_execution" = NOW()` dan bila `create_log = TRUE` simpan baris hasil eksekusi (`'Complete'` atau `'Failed'`) ke `"doc_scheduled_job_log"`.
2. HTTP Endpoints (wajib `ApiV1Principal` + `ensure_policy` pada `scheduled_job_type` / `auto_repeat`):
   - `GET /api/v1/automation/jobs` — daftar job terjadwal & status jatuh temponya.
   - `POST /api/v1/automation/jobs/drain` — jalankan satu siklus `drain_due_scheduled_jobs` secara deterministik dan kembalikan ringkasan jumlah job sukses/gagal.

#### Bagian 3: Wiring & Integrasi Pengujian PG16
1. Daftarkan `pub mod workflow_transition_routes;` dan `pub mod automation_runner;` di `crates/countimo-server/src/lib.rs`, serta `.merge(workflow_transition_routes::router())` dan `.merge(automation_runner::router())` di `build_app_with_state`.
2. Buat tes integrasi PostgreSQL 16 nyata `crates/countimo-server/tests/m3d_workflow_automation_pg16.rs` yang menguji:
   - Alur positif transisi workflow multi-step + blokir `allow_self_approval = false` (`403`) + blokir role tak berwenang (`403`) + blokir `condition` gagal (`422`) + isolasi lintas company (`404`/`403`).
   - Alur positif `drain` job `auto_repeat` (dokumen duplikat terbuat & `next_schedule_date` maju) + `assignment_rule` (`Round Robin` berputar antar user di `"doc_assignment_rule_user"` & membuat `"doc_todo"`) + pencatatan `"doc_scheduled_job_log"`.

### GERBANG VERIFIKASI AKHIR (WAJIB LULUS SEMUA SEBELUM COMMIT)
Jalankan perintah berikut dan pastikan semuanya `exit 0`:
1. `grep -rn "TODO" crates/countimo-server/src/workflow_transition_routes.rs crates/countimo-server/src/automation_runner.rs` (harus kosong / 0 match)
2. `cargo fmt --all -- --check`
3. `cargo clippy --offline --workspace --all-targets -- -D warnings`
4. `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump COUNTIMO_PG_RESTORE_BIN=/nonexistent/pg_restore cargo test --offline -p countimo-server --test m3d_workflow_automation_pg16`
5. `DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump COUNTIMO_PG_RESTORE_BIN=/nonexistent/pg_restore cargo test --offline --workspace`
6. Jalankan `graphify update .` bila CLI `graphify` tersedia, lalu buat commit bersih di `feat/phase-3-expansion`: `feat(phase3-d): implement workflow transitions and scheduled automation runner`.
```

---

## 3. Prompt B — Master Prompt Penyelesaian Seluruh Fase 3 (`3-0` s.d. `3-C` + Penutupan Paritas)

> [!NOTE]
> Gunakan **Prompt B** ini di OpenCode setelah Prompt A selesai (atau jadikan instruksi berantai sub-tahap demi sub-tahap) untuk menuntaskan seluruh bagian Fase 3 yang dilewati oleh LLM lokal.

```markdown
Kamu bekerja di branch `feat/phase-3-expansion` pada proyek **Countimo** (`/home/cyclone/Documents/Antigravity/Countimo Project`) dengan PostgreSQL 16 aktif di `postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev`.

Baca terlebih dahulu:
1. `docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md` (ruang lingkup Fase 3)
2. `docs/09-Matriks-Paritas-dan-Ketertelusuran.md` (apendiks status 61 Submittable & matriks 35 modul aktif)
3. `crates/countimo-ledger/src/lib.rs`, `crates/countimo-stock/src/lib.rs`, `crates/countimo-manufacturing/src/lib.rs`
4. `crates/countimo-server/src/lifecycle.rs`, `crates/countimo-server/src/pos_routes.rs`, `crates/countimo-server/src/mappers_routes.rs`

### ATURAN WAJIB
- Kerjakan **satu sub-tahap pada satu waktu** dengan TDD terhadap PostgreSQL 16 nyata, dan lakukan **1 commit bersih per sub-tahap** hanya setelah `cargo fmt --check`, `cargo clippy --offline --workspace --all-targets -- -D warnings`, dan `cargo test --offline --workspace` lulus 100%.
- Dilarang menulis stub `// TODO`, dilarang memakai `f64` untuk uang/qty (`rust_decimal::Decimal`), dilarang mengedit berkas SQL generator `migrations/0001..0040`, dan semua akses DB tulis wajib melalui `AuthorizedTx` + `ApiV1Principal` + pemeriksaan `allowed_companies`.
- Semua pesan error dalam Bahasa Indonesia; gunakan `--offline` untuk Cargo.

### URUTAN EKSEKUSI SUB-TAHAP

#### Tahap 3-0: Penyambungan HTTP Lifecycle Submit/Cancel Voucher Buku Besar & Manufaktur
- Buat modul `crates/countimo-server/src/ledger_lifecycle_routes.rs` dan `crates/countimo-server/src/manufacturing_lifecycle_routes.rs`, lalu sambungkan ke `lifecycle::submit_generic_document` dan `cancel_generic_document`:
  1. Voucher `countimo-ledger` (`LedgerEngine::plan_submit` & `plan_cancel`): `journal_entry`, `payment_entry`, `sales_invoice`, `purchase_invoice`, `period_closing_voucher` (tulis/batalkan `"doc_gl_entry"` dan `"doc_payment_ledger_entry"` secara atomik dalam satu `AuthorizedTx`; untuk `sales_invoice`/`purchase_invoice` dengan `update_stock = true`, koordinasikan mutasi stok dengan `StockEngine` seperti di `pos_routes.rs`).
  2. Voucher `countimo-manufacturing` (`ManufacturingEngine::plan_work_order` & `plan_job_card`): `work_order` dan `job_card`.
- Tambahkan tes PG16 `crates/countimo-server/tests/m3_0_posting_lifecycle_pg16.rs` (uji `Debit == Kredit`, RLS lintas company `404`/`403`, dan dual-mark cancel).
- Commit: `feat(phase3-0): wire ledger and manufacturing posting vouchers into generic lifecycle`.

#### Tahap 3-A: Modul `Assets` (Aset Tetap & Jadwal Penyusutan Otomatis)
- Periksa skema `migrations/0011_mod_assets.sql` (`"doc_asset"`, `"doc_asset_category"`, `"doc_asset_category_account"`, `"doc_asset_finance_book"`, `"doc_asset_depreciation_schedule"`, `"doc_depreciation_schedule"`, `"doc_asset_movement"`, `"doc_asset_value_adjustment"`, `"doc_asset_repair"`, `"doc_asset_capitalization"`).
- Implementasikan kalkulasi jadwal penyusutan murni berbasis `Decimal` (`Straight Line` & `Double Declining Balance`, prorata hari, nilai residu) dan sambungkan lifecycle submit/cancel `asset`, `asset_movement`, `asset_value_adjustment`, serta posting jurnal penyusutan jatuh tempo ke `"doc_gl_entry"` lewat `LedgerEngine` (serta daftarkan handler scheduled job penyusutan harian di `automation_runner.rs`).
- Tambahkan tes PG16 `crates/countimo-server/tests/m3a_assets_depreciation_pg16.rs`.
- Commit: `feat(phase3-a): implement fixed assets lifecycle and automated depreciation posting`.

#### Tahap 3-B: Modul `Subcontracting` (Maklon Keluar & Masuk)
- Periksa skema `migrations/0037_mod_subcontracting.sql` (`"doc_subcontracting_order"`, `"doc_subcontracting_order_item"`, `"doc_subcontracting_order_supplied_item"`, `"doc_subcontracting_receipt"`, `"doc_subcontracting_receipt_item"`, `"doc_subcontracting_receipt_supplied_item"`).
- Implementasikan mapper `purchase_order` → `subcontracting_order` → `subcontracting_receipt`, transfer bahan baku ke gudang supplier, serta lifecycle submit/cancel `subcontracting_order` & `subcontracting_receipt` yang mem-posting konsumsi bahan baku di gudang vendor + penerimaan barang jadi maklon (biaya jasa + nilai bahan baku FIFO/MA) lewat `StockEngine` & `LedgerEngine`.
- Tambahkan tes PG16 `crates/countimo-server/tests/m3b_subcontracting_pg16.rs`.
- Commit: `feat(phase3-b): implement subcontracting order, material transfer, and receipt valuation`.

#### Tahap 3-C: Ekspansi Operasional (`CRM`, `Projects`, `Support`, `Quality`, `Maintenance`) & Smoke Paritas
- Perluas `MapperSpec` deklaratif di `crates/countimo-server/src/mappers_routes.rs` + ekspos di `domain_provider.rs`:
  - `lead` → `opportunity`, `opportunity` → `quotation`, `opportunity` → `supplier_quotation` (`0018_mod_crm.sql`)
  - `project` / `task` / `timesheet` ringkasan biaya jam kerja (`0031_mod_projects.sql`)
  - `issue` → `maintenance_visit`, lifecycle `maintenance_visit` & `maintenance_schedule` (`0038_mod_support.sql`, `0028_mod_maintenance.sql`)
- Perbarui payload domain pada `crates/countimo-server/tests/m2_submittable_smoke_pg16.rs` agar seluruh DocType yang sudah memiliki engine lifecycle terbukti lulus `ok` (`create -> submit -> cancel`, `0 unexpected`), dan perbarui apendiks status di `docs/09-Matriks-Paritas-dan-Ketertelusuran.md`.
- Tambahkan tes PG16 `crates/countimo-server/tests/m3c_operational_modules_pg16.rs`.
- Commit: `feat(phase3-c): add CRM/Projects/Maintenance flows and expand submittable smoke coverage`.
```
