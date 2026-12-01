# 06 — Model Data, Mesin Metadata, & Spesifikasi Generator (`countimo-codegen`)

> **Ketertelusuran Sumber**: `erpnext-harvest/index/doctypes_index.json` (`882` DocType), `erpnext-harvest/index/fields_by_doctype.json` (`14.683` field efektif), `erpnext-harvest/index/FIELD_INDEX.md`, `erpnext-harvest/index/er_and_module_integrations.json` (`3.054` ER edges, `118` `Dynamic Link`, `415` `fetch_from`).

---

## 1. Mengapa Mesin Metadata + Generator Wajib Digunakan?

Berdasarkan `erpnext-harvest/LEDGER.md`, cakupan aktif Countimo terdiri atas **`826` DocType aktif** dan **`14.145` field efektif** (`882` DocType / `14.683` field total di instance referensi sebelum eksklusi 5 modul web/cloud). Mengkodekan ratusan tabel SQL, handler CRUD, dan halaman form secara manual akan menciptakan duplikasi masif dan inkonsistensi validasi.

Countimo menggunakan **Arsitektur Hybrid 2-Lapis**:
1. **Lapis Generator Metadata (`countimo-codegen`)**: Membaca spesifikasi entitas bersih (*Clean-Room Spec* di `specs/doctypes/*.toml` atau `*.json`, diturunkan dari analisis perilaku `erpnext-harvest/`) dan membangkitkan secara deterministik:
   - **Migrasi DDL PostgreSQL (`migrations/*.sql`)** lengkap dengan `NUMERIC(21,9)`, Foreign Key, indeks pencarian, kolom sistem, dan indeks Nested-Set (`lft`/`rgt`).
   - **Registry Metadata Runtime (`countimo-metadata`)** untuk engine CRUD generik, validasi wajib/unik, `fetch_from`, `depends_on`, dan penegakan RBAC `permlevel`.
   - **Kontrak UI JSON untuk Frontend React (`apps/desktop/src/generated/schemas/`)** guna merender Form, List View, Filter, dan `377` Child Table Editable Grid tanpa duplikasi kode React — dilengkapi atribut lokalisasi Bahasa Indonesia (`label_id`, `hint_awam`, `glossary_key`, `show_inline_helper`) yang terhubung ke kamus istilah terpusat `specs/i18n/glossary_id.json` (`docs/08`).
2. **Lapis Domain Crate Bertipe Kuat (`crates/countimo-ledger`, `countimo-stock`, `countimo-manufacturing`, `countimo-coretax`)**:
   - Ditulis manual di Rust dengan struct bertipe kuat dan *property-based testing* khusus untuk ~`78` DocType Submittable dan entitas berlogika finansial/stok/manufaktur/pajak.

---

## 2. Arsitektur 6 Subtipe Entitas dalam PostgreSQL

Setiap entitas di PostgreSQL memiliki tabel bernama `doc_<snake_case>` dengan kolom audit standar (`name VARCHAR(140) PRIMARY KEY`, `creation TIMESTAMPTZ`, `modified TIMESTAMPTZ`, `modified_by VARCHAR(140)`, `owner VARCHAR(140)`, `docstatus SMALLINT DEFAULT 0`, `idx INTEGER DEFAULT 0`), ditambah perilaku khusus per subtipe:

| Subtipe Entitas | Jumlah di `erpnext-harvest/` | Representasi PostgreSQL | Perilaku Engine Rust |
|---|---:|---|---|
| **1. Document (Standar)** | `340` | Tabel reguler `doc_<name>` + indeks `search_fields` & `title_field` | CRUD penuh, `autoname`, *versioning/track_changes*, lampiran, komentar |
| **2. Submittable** | `79` (`78` aktif) | Tabel reguler + `amended_from VARCHAR(140) REFERENCES ...` + `CHECK (docstatus IN (0,1,2))` | State machine `0 -> 1 -> 2`; imutabel setelah `1` kecuali `allow_on_submit=1`; memicu hook domain `on_submit` / `on_cancel` dalam 1 transaksi ACID |
| **3. Child Table (`istable=1`)** | `377` | Tabel `doc_<child>` dengan `parent VARCHAR(140) NOT NULL`, `parenttype VARCHAR(140) NOT NULL`, `parentfield VARCHAR(140) NOT NULL`, `idx INTEGER NOT NULL`, indeks komposit `(parenttype, parent, parentfield, idx)` | Selalu dimuat & disimpan atomik bersama induknya; dirender sebagai TanStack Editable Grid |
| **4. Single (`issingle=1`)** | `68` | Tabel key-value terpadu `sys_singles (doctype VARCHAR(140), field VARCHAR(140), value TEXT, PRIMARY KEY (doctype, field))` + cache memori tervalidasi | Konfigurasi per modul (`Accounts Settings`, `Stock Settings`, `Indonesia Localisation Settings`, dll.) |
| **5. Tree (`is_tree=1`)** | `14` | Tabel reguler + `parent_<slug> VARCHAR(140)`, `is_group BOOLEAN DEFAULT FALSE`, `lft INTEGER NOT NULL`, `rgt INTEGER NOT NULL`, indeks `(lft, rgt)` | Operasi *Nested-Set* (`rebuild_tree`, deteksi siklus, kueri sub-pohon $O(1)$ untuk konsolidasi Neraca/Gudang/BOM) |
| **6. Virtual (`is_virtual=1`)** | `4` | Tanpa tabel fisik (disajikan oleh *Rust Virtual Provider*) | Kueri status antrean/worker/kesehatan server secara real-time |

---

## 3. Mesin Relasi Polimorfik, `fetch_from`, `depends_on`, & `autoname`

1. **Relasi Statis (`3.054` ER Edges: `2.578` `Link`, `434` `Table`, `42` `Table MultiSelect`)**:
   - Field `Link` memvalidasi eksistensi dokumen target (dengan indeks B-Tree pada kolom FK) dan menyediakan *server-side link search* cepat (< 30 ms) yang sudah otomatis disaring oleh `User Permission` (RLS).
2. **Relasi Polimorfik (`118` `Dynamic Link`)**:
   - Pola pasangan kolom `(pointer_doctype_col, dynamic_link_col)` — seperti `(party_type, party)` pada `GL Entry`/`Payment Entry` (4 `Party Type`: `Customer`, `Supplier`, `Employee`, `Shareholder`), `(voucher_type, voucher_no)` pada `GL Entry`/`Stock Ledger Entry`, dan `(link_doctype, link_name)` pada `Address`/`Contact`.
   - Validasi integritas referensial ditegakkan oleh Rust Metadata Engine sebelum commit transaksi + indeks komposit PostgreSQL `(pointer_col, link_col)`.
3. **Salin Field Deklaratif (`415` aturan `fetch_from`)**:
   - Format `link_field.target_field` dievaluasi baik secara reaktif di UI (untuk pratinjau instan) **maupun divalidasi ulang di Server Rust** (mencegah manipulasi client terhadap harga/akun/NPWP). Mendukung flag `fetch_if_empty`.
4. **Ekspresi Visibilitas & Validasi Dinamis (`depends_on`, `mandatory_depends_on`, `read_only_depends_on`)**:
   - Di ERPNext, ekspresi ini memakai potongan JS (`eval:...`). Di Countimo (Clean-Room & aman tanpa `eval()` arbitrer!), generator mengonversi ekspresi kondisi tersebut ke **Safe Expression AST** terbatas (`==`, `!=`, `in`, `&&`, `||`, `!`, akses field dokumen) yang dievaluasi identik di TypeScript UI maupun Rust Server!
5. **Seri Penomoran Dokumen (`autoname` & `Document Naming Rule`)**:
   - Mendukung `naming_series:` (mis. `FKT-.YYYY.-.#####`), `field:<fieldname>`, `format:...`, `hash`, `prompt`, dan `autoincrement` melalui tabel `sys_series` dengan `SELECT ... FOR UPDATE` di PostgreSQL agar 100% berurutan dan bebas bentrok saat 25 desktop bekerja bersamaan.
6. **Ekstensi Runtime Terkontrol (`Custom Field` & `Property Setter`)**:
   - `80` `Custom Field` (mayoritas CoreTax Indonesia) dan `201` `Property Setter` dimodelkan sebagai lapisan *schema overlay* yang langsung masuk migrasi terkelola (untuk ekstensi bawaan seperti CoreTax) dan tabel `meta_custom_field` / `meta_property_setter` (untuk kustomisasi UMKM yang dikelola `Admin Server`).

---

## 4. Desain Spike Generator Fase 0 (`50` DocType Perwakilan)

Sebelum menjalankan `countimo-codegen` ke seluruh `826` DocType aktif, **Fase 0** mewajibkan keberhasilan *spike* pada **50 DocType paling representatif dan kompleks** yang mencakup seluruh subtipe (`Document`, `Submittable`, `Child Table`, `Single`, `Tree`), seluruh modul Fase 2 (`Accounts`, `Stock`, `Manufacturing`, `Buying`, `Selling`, `Setup`, `CoreTax`, `Flow`), serta pola tersulit (`Dynamic Link`, multi-level Tree, 200+ field pada `Sales Invoice`, dan 22 `Custom Field` CoreTax).

---

## 5. Tabel Teknis Terprogram (`41` FieldType, `14` Tree, `4` Virtual, & `50` Spike DocType)

<!-- AUTO-GENERATED-SECTION:METADATA-TABLES -->
### 5.1 Pemetaan Lengkap Seluruh `41` Tipe Field (`14.683` Field Efektif)

| # | FieldType (`erpnext-harvest/`) | Jumlah | Tipe PostgreSQL | Tipe Rust | Komponen React UI |
|---:|---|---:|---|---|---|
| 1 | `Link` | 2,578 | `VARCHAR(140) + B-Tree Index (FK)` | `String (LinkRef)` | `AsyncSearchSelect (RLS-filtered)` |
| 2 | `Section Break` | 1,920 | `(Layout Only — Tanpa Kolom SQL)` | `(Metadata UI)` | `FormSection / CollapsibleCard` |
| 3 | `Check` | 1,641 | `BOOLEAN NOT NULL DEFAULT FALSE` | `bool` | `Checkbox` |
| 4 | `Column Break` | 1,634 | `(Layout Only — Tanpa Kolom SQL)` | `(Metadata UI)` | `GridColumnDivider` |
| 5 | `Data` | 1,587 | `VARCHAR(255)` | `String` | `TextInput` |
| 6 | `Select` | 771 | `VARCHAR(140) + CHECK IN (...)` | `Enum / String` | `SelectDropdown` |
| 7 | `Currency` | 768 | `NUMERIC(21,9) NOT NULL DEFAULT 0` | `rust_decimal::Decimal` | `CurrencyDecimalInput (IDR/Multi)` |
| 8 | `Float` | 613 | `NUMERIC(21,9) NOT NULL DEFAULT 0` | `rust_decimal::Decimal` | `DecimalNumberInput` |
| 9 | `Table` | 434 | `Tabel Anak Terpisah (doc_<child>)` | `Vec<ChildRow>` | `TanStack EditableGrid` |
| 10 | `Date` | 346 | `DATE` | `chrono::NaiveDate` | `DatePicker (DD-MM-YYYY ID)` |
| 11 | `Int` | 344 | `BIGINT NOT NULL DEFAULT 0` | `i64` | `IntegerInput` |
| 12 | `Tab Break` | 307 | `(Layout Only — Tanpa Kolom SQL)` | `(Metadata UI)` | `FormTabPanel` |
| 13 | `Small Text` | 262 | `TEXT` | `String` | `TextArea (3 baris)` |
| 14 | `Code` | 195 | `TEXT` | `String` | `MonospaceCodeEditor (Sanitized)` |
| 15 | `Text Editor` | 175 | `TEXT (Sanitized HTML/Markdown)` | `String` | `RichTextEditor (TipTap)` |
| 16 | `HTML` | 167 | `(Layout Only / Widget Render)` | `(Metadata UI)` | `SafeHtmlWidget` |
| 17 | `Dynamic Link` | 118 | `VARCHAR(140) + Composite Index` | `DynamicLinkRef` | `PolymorphicSearchSelect` |
| 18 | `Datetime` | 112 | `TIMESTAMPTZ` | `chrono::DateTime<Utc>` | `DateTimePicker (WIB/WITA/WIT)` |
| 19 | `Button` | 106 | `(Action Only — Tanpa Kolom SQL)` | `(Action Trigger)` | `ActionButton (data-countimo-action)` |
| 20 | `Text` | 92 | `TEXT` | `String` | `TextArea (6 baris)` |
| 21 | `Percent` | 73 | `NUMERIC(9,4) NOT NULL DEFAULT 0` | `rust_decimal::Decimal` | `PercentDecimalInput` |
| 22 | `Read Only` | 52 | `VARCHAR(255) (atau computed)` | `String` | `ReadOnlyBadgeText` |
| 23 | `Long Text` | 50 | `TEXT` | `String` | `ExpandableTextArea` |
| 24 | `Time` | 47 | `TIME` | `chrono::NaiveTime` | `TimePicker (24 Jam)` |
| 25 | `Table MultiSelect` | 42 | `Tabel Anak Link M:N` | `Vec<String>` | `MultiSelectTagGrid` |
| 26 | `Attach` | 41 | `TEXT (ID/Path File Aman Server)` | `Option<FileRef>` | `FileUploadPicker` |
| 27 | `Attach Image` | 37 | `TEXT (ID/Path Gambar Aman)` | `Option<FileRef>` | `ImageUploadPreview` |
| 28 | `JSON` | 32 | `JSONB` | `serde_json::Value` | `StructuredJsonViewer` |
| 29 | `Password` | 27 | `BYTEA / Encrypted Vault Ref` | `SecretString (Zeroize)` | `MaskedPasswordInput (Sensor AI)` |
| 30 | `Autocomplete` | 23 | `VARCHAR(255)` | `String` | `ComboboxInput` |
| 31 | `Image` | 19 | `(Display Bound ke Attach Image)` | `(Metadata UI)` | `ImageDisplay` |
| 32 | `Color` | 16 | `VARCHAR(16)` | `Option<String>` | `ColorSwatchPicker` |
| 33 | `Duration` | 14 | `BIGINT (detik)` | `i64` | `DurationHMSInput` |
| 34 | `Icon` | 12 | `VARCHAR(64)` | `Option<String>` | `LucideIconPicker` |
| 35 | `HTML Editor` | 11 | `TEXT (Sanitized HTML)` | `String` | `HtmlTemplateEditor` |
| 36 | `Heading` | 7 | `(Layout Only — Tanpa Kolom SQL)` | `(Metadata UI)` | `SectionHeading` |
| 37 | `Markdown Editor` | 5 | `TEXT` | `String` | `MarkdownEditor` |
| 38 | `Vue Component` | 2 | `(Adaptasi React Component)` | `(Metadata UI)` | `CustomReactWidget` |
| 39 | `Signature` | 1 | `TEXT (SVG/PNG Terenkode)` | `Option<String>` | `SignaturePadCanvas` |
| 40 | `Barcode` | 1 | `VARCHAR(140)` | `Option<String>` | `BarcodeScannerInput` |
| 41 | `Geolocation` | 1 | `JSONB (GeoJSON)` | `Option<GeoPoint>` | `CoordinateInput` |

### 5.2 Seluruh `14` Entitas Pohon (`is_tree = 1`, Nested-Set `lft`/`rgt`) & `4` Entitas Virtual

| Jenis | DocType | Modul | Field Total | Raw File Sumber |
|---|---|---|---:|---|
| Tree | `Account` | Accounts | 21 | `erpnext-harvest/raw/doctypes/Account.json` |
| Tree | `Company` | Setup | 136 | `erpnext-harvest/raw/doctypes/Company.json` |
| Tree | `Cost Center` | Accounts | 11 | `erpnext-harvest/raw/doctypes/Cost Center.json` |
| Tree | `Customer Group` | Setup | 15 | `erpnext-harvest/raw/doctypes/Customer Group.json` |
| Tree | `Department` | Setup | 9 | `erpnext-harvest/raw/doctypes/Department.json` |
| Tree | `Employee` | Setup | 109 | `erpnext-harvest/raw/doctypes/Employee.json` |
| Tree | `Item Group` | Setup | 13 | `erpnext-harvest/raw/doctypes/Item Group.json` |
| Tree | `Location` | Assets | 17 | `erpnext-harvest/raw/doctypes/Location.json` |
| Tree | `Quality Procedure` | Quality Management | 11 | `erpnext-harvest/raw/doctypes/Quality Procedure.json` |
| Tree | `Sales Person` | Setup | 14 | `erpnext-harvest/raw/doctypes/Sales Person.json` |
| Tree | `Supplier Group` | Setup | 10 | `erpnext-harvest/raw/doctypes/Supplier Group.json` |
| Tree | `Task` | Projects | 51 | `erpnext-harvest/raw/doctypes/Task.json` |
| Tree | `Territory` | Setup | 10 | `erpnext-harvest/raw/doctypes/Territory.json` |
| Tree | `Warehouse` | Stock | 35 | `erpnext-harvest/raw/doctypes/Warehouse.json` |
| Virtual | `Bulk Transaction Log` | Bulk Transaction | 7 | `erpnext-harvest/raw/doctypes/Bulk Transaction Log.json` |
| Virtual | `RQ Job` | Core | 15 | `erpnext-harvest/raw/doctypes/RQ Job.json` |
| Virtual | `RQ Worker` | Core | 16 | `erpnext-harvest/raw/doctypes/RQ Worker.json` |
| Virtual | `Recorder` | Core | 22 | `erpnext-harvest/raw/doctypes/Recorder.json` |

### 5.3 Daftar Lengkap `50` DocType Target **Spike Generator Fase 0**

| # | DocType | Modul | Jenis | Std Field | Custom Field | Total Field | Child Tables | FK Links | Sumber `erpnext-harvest/` |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| 1 | `Company` | Setup | Tree | 134 | 2 | **136** | 0 | 56 | `erpnext-harvest/raw/doctypes/Company.json` |
| 2 | `Branch` | Setup | Document | 1 | 1 | **2** | 0 | 0 | `erpnext-harvest/raw/doctypes/Branch.json` |
| 3 | `Department` | Setup | Tree | 9 | 0 | **9** | 0 | 2 | `erpnext-harvest/raw/doctypes/Department.json` |
| 4 | `Employee` | Setup | Tree | 109 | 0 | **109** | 3 | 10 | `erpnext-harvest/raw/doctypes/Employee.json` |
| 5 | `User` | Core | Document | 113 | 0 | **113** | 7 | 6 | `erpnext-harvest/raw/doctypes/User.json` |
| 6 | `Role` | Core | Document | 20 | 0 | **20** | 0 | 1 | `erpnext-harvest/raw/doctypes/Role.json` |
| 7 | `User Permission` | Core | Document | 10 | 0 | **10** | 0 | 3 | `erpnext-harvest/raw/doctypes/User Permission.json` |
| 8 | `UOM` | Setup | Document | 8 | 2 | **10** | 0 | 2 | `erpnext-harvest/raw/doctypes/UOM.json` |
| 9 | `Account` | Accounts | Tree | 21 | 0 | **21** | 0 | 4 | `erpnext-harvest/raw/doctypes/Account.json` |
| 10 | `Cost Center` | Accounts | Tree | 11 | 0 | **11** | 0 | 3 | `erpnext-harvest/raw/doctypes/Cost Center.json` |
| 11 | `GL Entry` | Accounts | Document | 47 | 0 | **47** | 0 | 11 | `erpnext-harvest/raw/doctypes/GL Entry.json` |
| 12 | `Payment Ledger Entry` | Accounts | Document | 20 | 0 | **20** | 0 | 9 | `erpnext-harvest/raw/doctypes/Payment Ledger Entry.json` |
| 13 | `Sales Invoice` | Accounts | Submittable | 233 | 22 | **255** | 11 | 54 | `erpnext-harvest/raw/doctypes/Sales Invoice.json` |
| 14 | `Sales Invoice Item` | Accounts | Child Table | 120 | 9 | **129** | 0 | 25 | `erpnext-harvest/raw/doctypes/Sales Invoice Item.json` |
| 15 | `Sales Taxes and Charges` | Accounts | Child Table | 27 | 3 | **30** | 0 | 4 | `erpnext-harvest/raw/doctypes/Sales Taxes and Charges.json` |
| 16 | `Purchase Invoice` | Accounts | Submittable | 200 | 5 | **205** | 8 | 39 | `erpnext-harvest/raw/doctypes/Purchase Invoice.json` |
| 17 | `Purchase Invoice Item` | Accounts | Child Table | 116 | 0 | **116** | 0 | 28 | `erpnext-harvest/raw/doctypes/Purchase Invoice Item.json` |
| 18 | `Journal Entry` | Accounts | Submittable | 74 | 0 | **74** | 2 | 18 | `erpnext-harvest/raw/doctypes/Journal Entry.json` |
| 19 | `Journal Entry Account` | Accounts | Child Table | 32 | 0 | **32** | 0 | 7 | `erpnext-harvest/raw/doctypes/Journal Entry Account.json` |
| 20 | `Payment Entry` | Accounts | Submittable | 92 | 0 | **92** | 4 | 21 | `erpnext-harvest/raw/doctypes/Payment Entry.json` |
| 21 | `Item` | Stock | Document | 135 | 4 | **139** | 9 | 17 | `erpnext-harvest/raw/doctypes/Item.json` |
| 22 | `Item Group` | Setup | Tree | 13 | 0 | **13** | 2 | 2 | `erpnext-harvest/raw/doctypes/Item Group.json` |
| 23 | `Warehouse` | Stock | Tree | 35 | 0 | **35** | 0 | 7 | `erpnext-harvest/raw/doctypes/Warehouse.json` |
| 24 | `Stock Ledger Entry` | Stock | Document | 36 | 0 | **36** | 0 | 7 | `erpnext-harvest/raw/doctypes/Stock Ledger Entry.json` |
| 25 | `Stock Entry` | Stock | Submittable | 87 | 0 | **87** | 2 | 27 | `erpnext-harvest/raw/doctypes/Stock Entry.json` |
| 26 | `Stock Entry Detail` | Stock | Child Table | 78 | 0 | **78** | 0 | 21 | `erpnext-harvest/raw/doctypes/Stock Entry Detail.json` |
| 27 | `Delivery Note` | Stock | Submittable | 164 | 0 | **164** | 6 | 37 | `erpnext-harvest/raw/doctypes/Delivery Note.json` |
| 28 | `Purchase Receipt` | Stock | Submittable | 149 | 0 | **149** | 5 | 29 | `erpnext-harvest/raw/doctypes/Purchase Receipt.json` |
| 29 | `Serial and Batch Bundle` | Stock | Submittable | 30 | 0 | **30** | 1 | 6 | `erpnext-harvest/raw/doctypes/Serial and Batch Bundle.json` |
| 30 | `BOM` | Manufacturing | Submittable | 96 | 0 | **96** | 4 | 13 | `erpnext-harvest/raw/doctypes/BOM.json` |
| 31 | `BOM Item` | Manufacturing | Child Table | 38 | 0 | **38** | 0 | 7 | `erpnext-harvest/raw/doctypes/BOM Item.json` |
| 32 | `Operation` | Manufacturing | Document | 13 | 0 | **13** | 1 | 2 | `erpnext-harvest/raw/doctypes/Operation.json` |
| 33 | `Workstation` | Manufacturing | Document | 30 | 0 | **30** | 2 | 4 | `erpnext-harvest/raw/doctypes/Workstation.json` |
| 34 | `Production Plan` | Manufacturing | Submittable | 60 | 0 | **60** | 7 | 9 | `erpnext-harvest/raw/doctypes/Production Plan.json` |
| 35 | `Work Order` | Manufacturing | Submittable | 90 | 0 | **90** | 4 | 16 | `erpnext-harvest/raw/doctypes/Work Order.json` |
| 36 | `Job Card` | Manufacturing | Submittable | 90 | 0 | **90** | 6 | 21 | `erpnext-harvest/raw/doctypes/Job Card.json` |
| 37 | `Customer` | Selling | Document | 101 | 12 | **113** | 7 | 23 | `erpnext-harvest/raw/doctypes/Customer.json` |
| 38 | `Sales Order` | Selling | Submittable | 172 | 0 | **172** | 7 | 35 | `erpnext-harvest/raw/doctypes/Sales Order.json` |
| 39 | `Sales Order Item` | Selling | Child Table | 112 | 0 | **112** | 0 | 18 | `erpnext-harvest/raw/doctypes/Sales Order Item.json` |
| 40 | `Supplier` | Buying | Document | 82 | 0 | **82** | 5 | 14 | `erpnext-harvest/raw/doctypes/Supplier.json` |
| 41 | `Purchase Order` | Buying | Submittable | 158 | 0 | **158** | 6 | 34 | `erpnext-harvest/raw/doctypes/Purchase Order.json` |
| 42 | `Material Request` | Stock | Submittable | 40 | 0 | **40** | 1 | 11 | `erpnext-harvest/raw/doctypes/Material Request.json` |
| 43 | `Indonesia Localisation Settings` | ERPNext Indonesia Localisation | Single | 38 | 0 | **38** | 1 | 0 | `erpnext-harvest/raw/doctypes/Indonesia Localisation Settings.json` |
| 44 | `VAT Output Metadata` | ERPNext Indonesia Localisation | Document | 46 | 0 | **46** | 1 | 1 | `erpnext-harvest/raw/doctypes/VAT Output Metadata.json` |
| 45 | `Coretax XML Exporter` | ERPNext Indonesia Localisation | Submittable | 12 | 0 | **12** | 0 | 3 | `erpnext-harvest/raw/doctypes/Coretax XML Exporter.json` |
| 46 | `Tax Invoice Number` | ERPNext Indonesia Localisation | Document | 10 | 0 | **10** | 1 | 2 | `erpnext-harvest/raw/doctypes/Tax Invoice Number.json` |
| 47 | `Flow Tool` | Flow | Document | 14 | 0 | **14** | 0 | 0 | `erpnext-harvest/raw/doctypes/Flow Tool.json` |
| 48 | `Flow Session` | Flow | Document | 13 | 0 | **13** | 2 | 2 | `erpnext-harvest/raw/doctypes/Flow Session.json` |
| 49 | `Flow Run` | Flow | Document | 24 | 0 | **24** | 0 | 3 | `erpnext-harvest/raw/doctypes/Flow Run.json` |
| 50 | `Flow Settings` | Flow | Single | 6 | 0 | **6** | 0 | 1 | `erpnext-harvest/raw/doctypes/Flow Settings.json` |
<!-- END-AUTO-GENERATED-SECTION:METADATA-TABLES -->
