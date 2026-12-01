# 07 — Spesifikasi Domain Kritis: Akuntansi, Stok, Manufaktur UMKM, & CoreTax Indonesia

> **Ketertelusuran Sumber**: `erpnext-harvest/index/CROSS_MODULE_INTEGRATIONS.md`, `erpnext-harvest/index/er_and_module_integrations.json`, `erpnext-harvest/index/ARCHITECTURE_AND_REBUILD_ANALYSIS.md`, `erpnext-harvest/raw/lists/Stock Entry Type.json`, `erpnext-harvest/raw/lists/Party Type.json`, `erpnext-harvest/raw/lists/Custom Field.json`, `erpnext-harvest/raw/lists/Property Setter.json`.

---

## 1. Arsitektur Alur Bisnis End-to-End Lintas Modul

Kekuatan ERPNext berasal dari integrasi ketat lintas modul (`3.054` relasi statis ER, `118` `Dynamic Link`, `415` `fetch_from`, dan **`177` fungsi pemetaan dokumen `make_*`/`create_*`**). Berikut alur menyeluruh yang wajib diimplementasikan secara *clean-room* pada crate domain Rust Countimo:

```mermaid
flowchart LR
    subgraph CRM_Sales["CRM & Penjualan (Order-to-Cash)"]
        Lead["Prospek / Lead"] --> Opp["Peluang / Opportunity"]
        Opp --> Quot["Penawaran / Quotation"]
        Quot --> SO["Pesanan Penjualan / Sales Order"]
        SO --> Proforma["Faktur Proforma (v16)"]
        SO --> Pick["Daftar Ambil / Pick List"]
        Pick --> DN["Surat Jalan / Delivery Note"]
        SO --> SINV["Faktur Penjualan / Sales Invoice"]
        DN --> SINV
    end

    subgraph Mfg["Manufaktur UMKM (Plan-to-Produce)"]
        BOM["Daftar Bahan Baku (BOM) + Routing"] --> PP["Rencana Produksi / Production Plan"]
        SO --> PP
        PP --> WO["Perintah Kerja / Work Order"]
        WO --> JC["Kartu Kerja / Job Card"]
        WO --> SE_Mfg["Mutasi Stok (Transfer & Produksi)"]
    end

    subgraph Buy_Stock["Pembelian & Persediaan (Procure-to-Pay)"]
        PP --> MR["Permintaan Material / Material Request"]
        MR --> RFQ["Permintaan Penawaran / RFQ"]
        RFQ --> SQ["Penawaran Pemasok / Supplier Quotation"]
        SQ --> PO["Pesanan Pembelian / Purchase Order"]
        PO --> PR["Penerimaan Barang / Purchase Receipt"]
        PR --> LCV["Voucher Biaya Tambahan / Landed Cost"]
        PR --> PINV["Faktur Pembelian / Purchase Invoice"]
    end

    subgraph Acc_Tax["Akuntansi & Pajak CoreTax Indonesia"]
        SINV --> CoreTax["VAT Output Metadata -> Coretax XML Exporter (DJP)"]
        SINV --> PE["Bukti Pembayaran / Payment Entry"]
        PINV --> PE
        SINV --> GL[("Buku Besar / GL Entry & Payment Ledger")]
        PINV --> GL
        PE --> GL
        SE_Mfg --> SLE[("Buku Stok / Stock Ledger Entry")]
        DN --> SLE
        PR --> SLE
        SLE -->|"Valuasi Perpetual Inventory"| GL
    end
```

---

## 2. Invarian Mesin Akuntansi (`crates/countimo-ledger`)

1. **Keseimbangan Mutlak Double-Entry**:
   - Setiap transaksi yang memposting ke `GL Entry` wajib memenuhi:
     $$\sum \text{debit\_base} = \sum \text{credit\_base} \quad \text{dan} \quad \sum \text{debit\_trx} = \sum \text{credit\_trx}$$
     dihitung dengan `rust_decimal::Decimal` (`NUMERIC(21,9)`). Jika terdapat selisih sekecil `0.000000001` di luar toleransi *round-off* terkonfigurasi (`Accounts Settings`), transaksi PostgreSQL langsung di-`ROLLBACK`.
2. **Imutabilitas & Jurnal Balik Simetris**:
   - Baris `GL Entry` tidak pernah dihapus atau diubah secara permanen. Pembatalan (`Cancel`, `docstatus = 2`) menandai `is_cancelled = true` dan/atau membuat entri pembalik simetris dalam transaksi ACID yang sama.
3. **Dual Ledger: `GL Entry` + `Payment Ledger Entry`**:
   - Seperti ERPNext v16, setiap transaksi piutang/utang (`Sales Invoice`, `Purchase Invoice`, `Payment Entry`, `Journal Entry`, `Credit/Debit Note`) memposting **sekaligus** ke `GL Entry` (untuk Neraca, Laba Rugi, Arus Kas) dan `Payment Ledger Entry` (terindeks berdasarkan `(party_type, party, against_voucher_type, against_voucher_no)`) agar kalkulasi *outstanding* faktur dan laporan Aging AR/AP (`30/60/90/120+` hari) berjalan dalam milidetik.
4. **Bagan Akun Pohon (`Account` — Tree) & Multi-Dimensi**:
   - Struktur pohon `Asset`, `Liability`, `Equity`, `Income`, `Expense` berbasis Nested-Set (`lft`, `rgt`) mengikuti standar **PSAK Indonesia**, mendukung `Cost Center` (Tree), `Project`, dan `Accounting Dimension` kustom untuk laporan laba rugi per cabang/lini produksi.
5. **Tutup Buku & Pembekuan Periode**:
   - `Accounts Settings.acc_frozen_upto` mencegah posting mundur oleh peran non-berwenang; `Period Closing Voucher` menutup akun Laba/Rugi ke Laba Ditahan pada akhir tahun fiskal.

---

## 3. Invarian Mesin Persediaan & Valuasi (`crates/countimo-stock`)

1. **Valuasi Stok (`FIFO` & `Moving Average`)**:
   - Setiap mutasi fisik barang (`Purchase Receipt`, `Delivery Note`, `Stock Entry`, `Stock Reconciliation`, `Sales/Purchase Invoice` dengan `update_stock = 1`) menulis ke `Stock Ledger Entry` berurutan menurut `(posting_date, posting_time, creation)`.
   - **FIFO**: Memelihara antrean lapisan stok (`stock_queue`: `[qty, rate]`) secara deterministik dalam `Decimal`.
   - **Moving Average**: Menghitung ulang `valuation_rate = (nilai_stok_lama + nilai_masuk) / (qty_lama + qty_masuk)`.
2. **Perpetual Inventory (Integrasi Stok -> Akuntansi)**:
   - Saat diaktifkan pada `Company`, setiap `Stock Ledger Entry` secara otomatis membangkitkan pasangan jurnal `GL Entry` (mis. `Persediaan Barang` vs `Hutang Belum Ditagih / SRNB`, `HPP / COGS` vs `Persediaan Barang`, `Barang Dalam Proses / WIP` vs `Persediaan Bahan Baku`).
3. **Pelacakan Modern (`Serial and Batch Bundle`) & Reservasi (`Stock Reservation Entry`)**:
   - Mengikuti desain ERPNext v16: pemilihan nomor seri dan nomor batch/kedaluwarsa (*expiry date*) disimpan terpisah pada entitas `Serial and Batch Bundle` untuk menjaga kecepatan tabel transaksi utama, ditambah `Stock Reservation Entry` untuk mengunci stok bagi `Sales Order` atau `Work Order` tertentu.
4. **Penanganan Transaksi Backdated (`Repost Item Valuation`)**:
   - Jika ada penerimaan/koreksi stok bertanggal mundur atau `Landed Cost Voucher` (alokasi ongkir/bea masuk ke HPP barang diterima), antrean background Tokio menjalankan `Repost Item Valuation` secara serial per `(item_code, warehouse)` untuk menghitung ulang valuasi & jurnal penyesuaian secara konsisten.

---

## 4. Invarian Mesin Manufaktur UMKM (`crates/countimo-manufacturing` — Prioritas Fase 2)

Dirancang khusus untuk kebutuhan pabrik/bengkel/produksi UMKM Indonesia:

1. **Daftar Bahan Baku (`BOM` — Multi-Level & Costing)**:
   - Mendukung BOM bertingkat (*raw material* -> *sub-assembly* -> *finished good*), komponen *scrap*/sisa produksi, serta biaya operasi berbasis `Operation`, `Workstation`, dan `Routing` (tarif per jam listrik, sewa, upah tenaga kerja langsung, overhead).
   - Mendukung `BOM Creator` & `BOM Update Log` untuk pembaruan massal harga bahan baku ke seluruh BOM aktif.
2. **Perencanaan & Eksekusi Produksi (`Production Plan` -> `Work Order` -> `Job Card`)**:
   - `Production Plan` menggabungkan beberapa `Sales Order` dan/atau `Material Request`, menghitung kekurangan bahan baku berdasarkan stok gudang aktual + stok dalam pesanan, lalu membangkitkan `Material Request` (ke Pembelian) dan `Work Order` (ke Produksi) sekaligus.
   - `Work Order` mengunci target produksi, gudang bahan baku (*Source Warehouse*), gudang barang dalam proses (*WIP Warehouse*), dan gudang barang jadi (*Target Warehouse*).
   - `Job Card` mencatat waktu mulai/selesai, operator, workstation, jumlah lolos kualitas, dan jumlah cacat (*process loss*) per operasi.
3. **Alur Mutasi Stok & Perhitungan HPP Barang Jadi**:
   - **Langkah 1**: `Stock Entry` bertipe `Material Transfer for Manufacture` memindahkan bahan baku dari Gudang Bahan ke Gudang WIP (`Dr. Persediaan WIP / Cr. Persediaan Bahan Baku`).
   - **Langkah 2**: `Stock Entry` bertipe `Manufacture` mengonsumsi bahan WIP + membebankan biaya operasi & overhead -> menghasilkan Barang Jadi di Gudang Barang Jadi dengan HPP otomatis:
     $$\text{HPP per Unit} = \frac{\sum(\text{Biaya Bahan Baku Terpakai}) + \sum(\text{Biaya Operasi/Workstation}) + \text{Biaya Tambahan} - \text{Nilai Scrap}}{\text{Qty Barang Jadi}}$$
4. **Dukungan Maklon / Subkontrak (`Subcontracting` v16 — Fase 3)**:
   - Mendukung maklon keluar (`Purchase Order` -> `Subcontracting Order` -> `Send to Subcontractor` -> `Subcontracting Receipt`) maupun maklon masuk v16 (`Sales Order` -> `Subcontracting Inward Order` -> `Receive from Customer` -> `Subcontracting Delivery`).

---

## 5. Invarian Lokalisasi Pajak Indonesia & DJP CoreTax (`crates/countimo-coretax` — Prioritas Fase 2)

Dipetakan penuh dari `erpnext_indonesia_localisation v1.2.0` (`16` DocType, `80` Custom Field, `201` Property Setter):
1. **Pengaturan Wajib Pajak (`Indonesia Localisation Settings`)**: NPWP 16 digit / NITKU perusahaan, penanda tangan faktur, prefix kode transaksi default, akun PPN Keluaran/Masukan, dan preferensi DPP Nilai Lain.
2. **Ekstensi Entitas Utama (`80` Custom Field)**:
   - `Customer` (`12` field): NPWP/NIK, ID TKU Pembeli, jenis identitas pajak, status PKP/Non-PKP, alamat pajak.
   - `Sales Invoice` (`22` field) & `Sales Invoice Item` (`9` field): kode transaksi faktur (`01`..`09`), status pengganti, nomor seri faktur pajak, referensi jenis barang/jasa CoreTax (`CoreTax Barang Jasa Ref`), satuan CoreTax (`CoreTax Unit Ref`), cap fasilitas (`CoreTax Facility Stamp Ref`), info tambahan (`CoreTax Additional Info Ref`), serta kalkulasi otomatis DPP, DPP Nilai Lain (`11/12`), dan PPN.
   - `Purchase Invoice` (`5` field), `Item` (`4` field), `Company` (`2` field), `Sales Taxes and Charges Template` (`4` field).
3. **Alur Ekspor XML CoreTax DJP**:
   - `Sales Invoice` (Disubmit) -> pengisian/validasi `VAT Output Metadata` (atau konsolidasi pada `Coretax XML Exporter`) -> validasi skema XML DJP (NPWP 16 digit, format tanggal ISO, konsistensi total DPP & PPN dalam `Decimal`, anti-duplikasi nomor faktur) -> unduh berkas `.xml` siap unggah ke portal **CoreTax DJP** oleh peran `Pajak Admin`.

---

## 6. Inventaris Terprogram Domain Kritis (`79` Submittable, `13` Stock Entry Type, `16` CoreTax, `80` Custom Field, & `177` Mapper Pipelines)

<!-- AUTO-GENERATED-SECTION:DOMAIN-TABLES -->
### 6.1 Seluruh `79` Transaksi Submittable (`docstatus`: 0 -> 1 -> 2) per Modul

| Modul | Jumlah | Status Countimo | Daftar DocType Submittable (`erpnext-harvest/index/doctypes_index.json`) |
|---|---:|---|---|
| **Accounts** | 27 | Wajib Fase 2 | `Bank Guarantee`, `Bank Transaction`, `Budget`, `Cashier Closing`, `Cost Center Allocation`, `Dunning`, `Exchange Rate Revaluation`, `Invoice Discounting`, `Journal Entry`, `POS Closing Entry`, `POS Invoice`, `POS Invoice Merge Log`, `POS Opening Entry`, `Payment Entry`, `Payment Order`, `Payment Request`, `Period Closing Voucher`, `Process Deferred Accounting`, `Process Payment Reconciliation`, `Process Period Closing Voucher`, `Process Subscription`, `Purchase Invoice`, `Repost Accounting Ledger`, `Repost Payment Ledger`, `Sales Invoice`, `Share Transfer`, `Unreconcile Payment` |
| **Stock** | 15 | Wajib Fase 2 | `Delivery Note`, `Delivery Trip`, `Landed Cost Voucher`, `Material Request`, `Packing Slip`, `Pick List`, `Purchase Receipt`, `Quality Inspection`, `Repost Item Valuation`, `Serial and Batch Bundle`, `Shipment`, `Stock Closing Entry`, `Stock Entry`, `Stock Reconciliation`, `Stock Reservation Entry` |
| **Assets** | 8 | Wajib Fase 3 | `Asset`, `Asset Capitalization`, `Asset Depreciation Schedule`, `Asset Maintenance Log`, `Asset Movement`, `Asset Repair`, `Asset Shift Allocation`, `Asset Value Adjustment` |
| **Manufacturing** | 8 | Wajib Fase 2 | `BOM`, `BOM Creator`, `BOM Update Log`, `Blanket Order`, `Job Card`, `Production Plan`, `Sales Forecast`, `Work Order` |
| **Buying** | 4 | Wajib Fase 2 | `Purchase Order`, `Request for Quotation`, `Supplier Quotation`, `Supplier Scorecard Period` |
| **Selling** | 4 | Wajib Fase 2 | `Installation Note`, `Proforma Invoice`, `Quotation`, `Sales Order` |
| **Subcontracting** | 3 | Wajib Fase 3 | `Subcontracting Inward Order`, `Subcontracting Order`, `Subcontracting Receipt` |
| **ERPNext Indonesia Localisation** | 2 | Wajib Fase 2 | `Coretax XML Exporter`, `Tax Invoice Exporter` |
| **Maintenance** | 2 | Wajib Fase 3 | `Maintenance Schedule`, `Maintenance Visit` |
| **Projects** | 2 | Wajib Fase 3 | `Project Update`, `Timesheet` |
| **CRM** | 1 | Wajib Fase 3 | `Contract` |
| **Core** | 1 | Wajib Fase 1 | `DuckDB Sync` |
| **Setup** | 1 | Wajib Fase 2 | `Transaction Deletion Record` |
| **Telephony** | 1 | Drop v1.0 | `Telephony Call Type` |

### 6.2 Seluruh `13` Tipe Mutasi Stok (`Stock Entry Type`) & `4` Tipe Pihak (`Party Type`)

- **`Stock Entry Type` (`erpnext-harvest/raw/lists/Stock Entry Type.json`)**: `Disassemble` (Disassemble), `Manufacture` (Manufacture), `Material Consumption for Manufacture` (Material Consumption for Manufacture), `Material Issue` (Material Issue), `Material Receipt` (Material Penerimaan), `Material Transfer` (Material Transfer), `Material Transfer for Manufacture` (Material Transfer for Manufacture), `Receive from Customer` (Receive from Pelanggan), `Repack` (Repack), `Return Raw Material to Customer` (Retur Raw Material to Pelanggan), `Send to Subcontractor` (Send to Subcontractor), `Subcontracting Delivery` (Subcontracting Pengiriman), `Subcontracting Return` (Subcontracting Retur)
- **`Party Type` (`erpnext-harvest/raw/lists/Party Type.json`)**: `Customer` -> `Receivable`, `Employee` -> `Payable`, `Shareholder` -> `Payable`, `Supplier` -> `Payable`

### 6.3 Seluruh `16` DocType Lokalisasi Pajak Indonesia / CoreTax DJP (`erpnext_indonesia_localisation v1.2.0`)

| # | DocType | Padanan Bahasa Indonesia | Jenis | Field | Sumber `erpnext-harvest/` |
|---:|---|---|---|---:|---|
| 1 | `CoreTax Additional Info Ref` | **Ref. Info Tambahan CoreTax** | Document | 3 | `erpnext-harvest/raw/doctypes/CoreTax Additional Info Ref.json` |
| 2 | `CoreTax Barang Jasa Ref` | **Ref. Barang & Jasa CoreTax** | Document | 3 | `erpnext-harvest/raw/doctypes/CoreTax Barang Jasa Ref.json` |
| 3 | `CoreTax Facility Stamp Ref` | **Ref. Cap Fasilitas CoreTax** | Document | 3 | `erpnext-harvest/raw/doctypes/CoreTax Facility Stamp Ref.json` |
| 4 | `CoreTax Importer` | **Impor Referensi CoreTax** | Document | 9 | `erpnext-harvest/raw/doctypes/CoreTax Importer.json` |
| 5 | `CoreTax Transaction Code Ref` | **Ref. Kode Transaksi CoreTax** | Document | 5 | `erpnext-harvest/raw/doctypes/CoreTax Transaction Code Ref.json` |
| 6 | `CoreTax Unit Ref` | **Ref. Satuan CoreTax** | Document | 2 | `erpnext-harvest/raw/doctypes/CoreTax Unit Ref.json` |
| 7 | `Coretax XML Exporter` | **Ekspor XML CoreTax DJP** | Submittable | 12 | `erpnext-harvest/raw/doctypes/Coretax XML Exporter.json` |
| 8 | `Indonesia Localisation Settings` | **Pengaturan Pajak Indonesia** | Single | 38 | `erpnext-harvest/raw/doctypes/Indonesia Localisation Settings.json` |
| 9 | `List of Sales Invoice` | **Daftar of Penjualan Faktur** | Child Table | 2 | `erpnext-harvest/raw/doctypes/List of Sales Invoice.json` |
| 10 | `Tax Invoice Exporter` | **Ekspor Faktur Pajak** | Submittable | 16 | `erpnext-harvest/raw/doctypes/Tax Invoice Exporter.json` |
| 11 | `Tax Invoice Exporter Item` | **Pajak Faktur Exporter Barang** | Child Table | 11 | `erpnext-harvest/raw/doctypes/Tax Invoice Exporter Item.json` |
| 12 | `Tax Invoice Number` | **Nomor Seri Faktur Pajak** | Document | 10 | `erpnext-harvest/raw/doctypes/Tax Invoice Number.json` |
| 13 | `Tax Invoice Number Importer` | **Impor Nomor Faktur Pajak** | Single | 12 | `erpnext-harvest/raw/doctypes/Tax Invoice Number Importer.json` |
| 14 | `Tax Prefix Code` | **Pajak Prefix Code** | Child Table | 3 | `erpnext-harvest/raw/doctypes/Tax Prefix Code.json` |
| 15 | `VAT Output Metadata` | **Metadata PPN Keluaran** | Document | 46 | `erpnext-harvest/raw/doctypes/VAT Output Metadata.json` |
| 16 | `VOM barangjasa item` | **VOM barangjasa item** | Child Table | 8 | `erpnext-harvest/raw/doctypes/VOM barangjasa item.json` |

### 6.4 Distribusi `80` `Custom Field` Terpasang (`erpnext-harvest/raw/lists/Custom Field.json`)

| Target DocType | Jumlah Custom Field | Contoh Field Utama |
|---|---:|---|
| `Sales Invoice` | 22 | `column_break_acrkf`, `coretax`, `coretax_status`, `coretax_tab`, `coretax_xml_exporter`, `customer_pkp`, ... (+16) |
| `Customer` | 12 | `company_address_tax_id`, `company_name_tax_id`, `custom_column_break_cd8gi`, `section_break_coretax`, `coretax_country`, `customer_email_as_per_tax_id`, ... (+6) |
| `Sales Invoice Item` | 9 | `custom_column_break_tuznn`, `coretax`, `kode_barang_jasa_opt`, `kode_barang_jasa_ref`, `luxury_goods_tax_amount`, `luxury_goods_tax_rate`, ... (+3) |
| `Purchase Invoice` | 5 | `invoice_received_date`, `kode_objek_pajak`, `no_bukti_potong`, `nomor_faktur_pajak`, `tanggal_faktur_pajak` |
| `Item` | 4 | `barang_jasa_opt`, `barang_jasa_ref`, `coretax`, `unit_ref` |
| `Sales Taxes and Charges Template` | 4 | `custom_coretax`, `tax_additional_info`, `tax_facility_stamp`, `transaction_code` |
| `Print Settings` | 3 | `compact_item_print`, `print_taxes_with_zero_amount`, `print_uom_after_quantity` |
| `Sales Taxes and Charges` | 3 | `column_break_kla2o`, `temporary_rate`, `use_temporary_rate` |
| `Address` | 2 | `is_your_company_address`, `tax_category` |
| `Company` | 2 | `companys_nitku`, `use_company_nitku` |
| `Country` | 2 | `coretax`, `custom_coretax_countryref` |
| `Customer Group` | 2 | `customer_tax_code`, `kode_pajak` |
| `UOM` | 2 | `coretax`, `unit_ref` |
| `Branch` | 1 | `branchs_nitku` |
| `Communication` | 1 | `company` |
| `Contact` | 1 | `is_billing_contact` |
| `Custom DocPerm` | 1 | `impersonate` |
| `DocPerm` | 1 | `impersonate` |
| `DocShare` | 1 | `impersonate` |
| `Email Account` | 1 | `company` |
| `UTM Campaign` | 1 | `crm_campaign` |

### 6.5 Ringkasan `177` Pipeline Transformasi Dokumen Lintas Modul (`make_*` / `create_*`)

> Daftar rinci ke-177 pemetaan bersumber dari `erpnext-harvest/index/CROSS_MODULE_INTEGRATIONS.md` & `erpnext-harvest/index/er_and_module_integrations.json` (diekstrak dari `505` file `raw/form_load/*.json`).

| Modul Sumber | Jumlah Mapper | Daftar DocType Sumber & Contoh Transformasi |
|---|---:|---|
| **Stock** | 41 | `Batch` -> `make_stock_entry`; `Delivery Note` -> `create_dn_for_pick_lists`, `make_delivery_note`, `make_delivery_trip`, `make_installation_note`; `Delivery Trip` -> `make_delivery_trip`; `Item` -> `create_variant`, `make_dashboard`, `make_opening_stock_entry`; `Material Request` -> `create_pick_list`, `make_in_transit_stock_entry`, `make_material_request`, `make_purchase_order`; `Packing Slip` -> `make_packing_slip`; `Pick List` -> `create_delivery`, `create_pick_list`, `create_stock_entry`; `Purchase Receipt` -> `make_inter_company_delivery_note`, `make_lcv`, `make_purchase_invoice`, `make_purchase_receipt`; `Stock Entry` -> `make_new_doc_and_get_name`, `make_stock_entry`, `make_stock_in_entry` |
| **Accounts** | 26 | `Cheque Print Template` -> `create_or_update_cheque_print_format`; `Dunning` -> `create_dunning`; `Journal Entry` -> `make_inter_company_journal_entry`, `make_reverse_journal_entry`; `POS Invoice` -> `make_sales_return`; `Payment Order` -> `make_payment_order`, `make_payment_records`; `Payment Request` -> `make_payment_entry`; `Purchase Invoice` -> `make_debit_note`, `make_inter_company_sales_invoice`, `make_lcv`, `make_purchase_invoice`; `Sales Invoice` -> `create_dunning`, `create_invoice_discounting`, `make_delivery_note`, `make_inter_company_purchase_invoice`; `Share Transfer` -> `make_jv`, `make_jv_entry` |
| **Selling** | 23 | `Customer` -> `create_party_link`, `make_bank_account`, `make_opportunity`, `make_payment_entry`; `Installation Note` -> `make_installation_note`; `Quotation` -> `make_quotation`, `make_sales_order`; `Sales Order` -> `create_pick_list`, `make_delivery_note`, `make_inter_company_purchase_order`, `make_inter_company_sales_order` |
| **Manufacturing** | 22 | `BOM` -> `make_quality_inspection`, `make_variant_bom`, `make_work_order`; `Blanket Order` -> `make_order`; `Job Card` -> `make_corrective_job_card`, `make_material_request`, `make_stock_entry`, `make_subcontracting_po`; `Production Plan` -> `make_entries`; `Sales Forecast` -> `create_mps`; `Work Order` -> `create_pick_list`, `make_consumption_se`, `make_entries`, `make_job_card`; `Workstation` -> `make_stock_entry` |
| **Buying** | 16 | `Purchase Order` -> `make_inter_company_sales_order`, `make_purchase_invoice`, `make_purchase_order`, `make_purchase_receipt`; `Request for Quotation` -> `make_request_for_quotation`, `make_supplier_quotation_from_rfq`; `Supplier` -> `create_party_link`, `make_bank_account`; `Supplier Quotation` -> `make_purchase_order`, `make_quotation`, `make_supplier_quotation`, `make_supplier_quotation_from_rfq` |
| **CRM** | 10 | `Lead` -> `make_customer`, `make_opportunity`, `make_quotation`; `Opportunity` -> `make_customer`, `make_opportunity`, `make_quotation`, `make_request_for_quotation`; `Prospect` -> `make_customer`, `make_opportunity` |
| **Subcontracting** | 9 | `Subcontracting Inward Order` -> `make_subcontracting_inward_order`; `Subcontracting Order` -> `get_materials_from_supplier`, `make_rm_stock_entry`, `make_subcontracting_order`, `make_subcontracting_receipt`; `Subcontracting Receipt` -> `make_purchase_receipt`, `make_subcontract_return`, `make_subcontract_return_against_rejected_warehouse`, `make_subcontracting_receipt` |
| **Assets** | 8 | `Asset` -> `create_asset_capitalization`, `create_asset_maintenance`, `create_asset_repair`, `create_asset_value_adjustment`; `Asset Depreciation Schedule` -> `make_depreciation_entry` |
| **Core** | 5 | `Communication` -> `create_email_flag_queue`, `make_issue_from_communication`, `make_lead_from_communication`, `make_opportunity_from_communication`; `User` -> `create_user_account` |
| **Maintenance** | 5 | `Maintenance Schedule` -> `make_maintenance_schedule`, `make_maintenance_visit`; `Maintenance Visit` -> `make_maintenance_visit` |
| **Projects** | 4 | `Project` -> `create_duplicate_project`, `create_kanban_board_if_not_exists`; `Task` -> `make_timesheet`; `Timesheet` -> `make_sales_invoice` |
| **Setup** | 4 | `Company` -> `create_indonesia_localisation_tax_template`, `create_transaction_deletion_request`; `Employee` -> `create_user`, `make_bank_account` |
| **Support** | 2 | `Issue` -> `make_task`; `Warranty Claim` -> `make_maintenance_visit` |
| **ERPNext Indonesia Localisation** | 1 | `VAT Output Metadata` -> `create_vat_output_js` |
| **Printing** | 1 | `Print Format` -> `make_default` |
<!-- END-AUTO-GENERATED-SECTION:DOMAIN-TABLES -->
