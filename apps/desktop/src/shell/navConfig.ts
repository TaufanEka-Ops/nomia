import type { AreaNavId } from "../engine/types";

export interface NavSubTab {
  id: string;
  label: string;
  /** Target DocType slug, or special view (`overview` | `experience` | domain views) */
  targetType:
    | "doctype"
    | "overview"
    | "experience"
    | "report"
    | "print"
    | "bank_reconcile"
    | "manufacturing"
    | "pos"
    | "assets"
    | "subcontracting"
    | "operations"
    | "quality"
    | "automation"
    | "messaging"
    | "contacts"
    | "analytics"
    | "knowledge";
  slug?: string;
  /** Optional level-3 dropdown sub-items inside this tab */
  dropdown?: { label: string; slug: string }[];
}

export type NavGroupId = "UTAMA" | "OPERASIONAL" | "KEUANGAN & PAJAK" | "SISTEM";

export interface NavAreaConfig {
  id: AreaNavId;
  label: string;
  group: NavGroupId;
  badge?: string;
  icon:
    | "home"
    | "cart"
    | "bag"
    | "boxes"
    | "factory"
    | "wallet"
    | "book"
    | "building"
    | "chart"
    | "grid"
    | "settings";
  tabs: NavSubTab[];
}

export const NAV_GROUPS: NavGroupId[] = [
  "UTAMA",
  "OPERASIONAL",
  "KEUANGAN & PAJAK",
  "SISTEM",
];

export const NAV_AREAS: NavAreaConfig[] = [
  {
    id: "beranda",
    label: "Beranda",
    group: "UTAMA",
    icon: "home",
    tabs: [
      { id: "dasbor", label: "Dasbor", targetType: "overview" },
      { id: "perusahaan", label: "Perusahaan", targetType: "doctype", slug: "company" },
    ],
  },
  {
    id: "penjualan",
    label: "Penjualan",
    group: "OPERASIONAL",
    icon: "cart",
    tabs: [
      { id: "pesanan", label: "Pesanan", targetType: "doctype", slug: "sales_order" },
      { id: "pengiriman", label: "Pengiriman", targetType: "doctype", slug: "delivery_note" },
      { id: "faktur", label: "Faktur", targetType: "doctype", slug: "sales_invoice" },
      { id: "pelanggan", label: "Pelanggan", targetType: "doctype", slug: "customer" },
      { id: "pos", label: "Kasir (POS)", targetType: "pos" },
      { id: "cetak", label: "Cetak Dokumen", targetType: "print" },
      {
        id: "penjualan_lainnya",
        label: "Lainnya",
        targetType: "doctype",
        slug: "sales_invoice_item",
        dropdown: [
          { label: "Baris Barang Faktur", slug: "sales_invoice_item" },
          { label: "Rincian Pajak Jual", slug: "sales_taxes_and_charges" },
          { label: "Baris Pesanan Jual", slug: "sales_order_item" },
        ],
      },
    ],
  },
  {
    id: "pembelian",
    label: "Pembelian",
    group: "OPERASIONAL",
    icon: "bag",
    tabs: [
      { id: "po", label: "Pesanan Beli", targetType: "doctype", slug: "purchase_order" },
      { id: "penerimaan", label: "Penerimaan", targetType: "doctype", slug: "purchase_receipt" },
      { id: "faktur_beli", label: "Faktur Beli", targetType: "doctype", slug: "purchase_invoice" },
      { id: "pemasok", label: "Pemasok", targetType: "doctype", slug: "supplier" },
      {
        id: "pembelian_lainnya",
        label: "Lainnya",
        targetType: "doctype",
        slug: "purchase_invoice_item",
        dropdown: [{ label: "Baris Barang Faktur Beli", slug: "purchase_invoice_item" }],
      },
    ],
  },
  {
    id: "persediaan",
    label: "Persediaan",
    group: "OPERASIONAL",
    icon: "boxes",
    tabs: [
      { id: "barang", label: "Barang", targetType: "doctype", slug: "item" },
      { id: "mutasi", label: "Mutasi Stok", targetType: "doctype", slug: "stock_entry" },
      { id: "permintaan", label: "Permintaan", targetType: "doctype", slug: "material_request" },
      { id: "gudang", label: "Gudang", targetType: "doctype", slug: "warehouse" },
      { id: "seri_batch", label: "Seri & Batch", targetType: "doctype", slug: "serial_and_batch_bundle" },
      {
        id: "persediaan_lainnya",
        label: "Master & Log",
        targetType: "doctype",
        slug: "stock_ledger_entry",
        dropdown: [
          { label: "Catatan Kartu Stok", slug: "stock_ledger_entry" },
          { label: "Kelompok Barang", slug: "item_group" },
          { label: "Satuan (UOM)", slug: "uom" },
          { label: "Baris Mutasi Stok", slug: "stock_entry_detail" },
        ],
      },
    ],
  },
  {
    id: "manufaktur",
    label: "Manufaktur",
    group: "OPERASIONAL",
    icon: "factory",
    tabs: [
      { id: "bom", label: "BOM", targetType: "doctype", slug: "bom" },
      { id: "rencana", label: "Rencana Produksi", targetType: "doctype", slug: "production_plan" },
      { id: "perintah", label: "Perintah Kerja", targetType: "doctype", slug: "work_order" },
      { id: "kartu_kerja", label: "Kartu Kerja", targetType: "doctype", slug: "job_card" },
      { id: "progres_produksi", label: "Progres Produksi", targetType: "manufacturing" },
      { id: "maklon_subkontrak", label: "Maklon & Subkontrak", targetType: "subcontracting" },
      { id: "mutu_fase3", label: "Manajemen Mutu", targetType: "quality" },
      {
        id: "stasiun_op",
        label: "Stasiun & Operasi",
        targetType: "doctype",
        slug: "workstation",
        dropdown: [
          { label: "Stasiun Kerja / Mesin", slug: "workstation" },
          { label: "Tahap Operasi", slug: "operation" },
          { label: "Baris Bahan Baku BOM", slug: "bom_item" },
        ],
      },
    ],
  },
  {
    id: "kas_bank",
    label: "Kas & Bank",
    group: "KEUANGAN & PAJAK",
    icon: "wallet",
    tabs: [
      { id: "pembayaran", label: "Bukti Pembayaran", targetType: "doctype", slug: "payment_entry" },
      { id: "rekonsiliasi", label: "Rekonsiliasi Bank", targetType: "bank_reconcile" },
    ],
  },
  {
    id: "buku_besar",
    label: "Buku Besar",
    group: "KEUANGAN & PAJAK",
    icon: "book",
    tabs: [
      { id: "jurnal", label: "Jurnal Umum", targetType: "doctype", slug: "journal_entry" },
      { id: "coa", label: "Bagan Akun (COA)", targetType: "doctype", slug: "account" },
      { id: "pusat_biaya", label: "Pusat Biaya", targetType: "doctype", slug: "cost_center" },
      { id: "laporan_keuangan", label: "Laporan Keuangan", targetType: "report" },
      {
        id: "buku_pembantu",
        label: "Buku & Detail",
        targetType: "doctype",
        slug: "gl_entry",
        dropdown: [
          { label: "Catatan Buku Besar (GL)", slug: "gl_entry" },
          { label: "Buku Pembayaran", slug: "payment_ledger_entry" },
          { label: "Baris Akun Jurnal", slug: "journal_entry_account" },
        ],
      },
    ],
  },
  {
    id: "aset_tetap",
    label: "Aset Tetap",
    group: "KEUANGAN & PAJAK",
    icon: "building",
    tabs: [
      { id: "aset_info", label: "Ringkasan Aset", targetType: "overview" },
      { id: "aset_penyusutan", label: "Aset & Penyusutan", targetType: "assets" },
    ],
  },
  {
    id: "laporan_pajak",
    label: "Pajak & CoreTax",
    group: "KEUANGAN & PAJAK",
    badge: "ID",
    icon: "chart",
    tabs: [
      { id: "ekspor_coretax", label: "CoreTax XML", targetType: "doctype", slug: "coretax_xml_exporter" },
      { id: "ppn_keluaran", label: "PPN Keluaran", targetType: "doctype", slug: "vat_output_metadata" },
      { id: "nsfp", label: "Nomor Faktur Pajak", targetType: "doctype", slug: "tax_invoice_number" },
      {
        id: "pengaturan_pajak",
        label: "Setelan Pajak ID",
        targetType: "doctype",
        slug: "indonesia_localisation_settings",
      },
    ],
  },
  {
    id: "modul_lain",
    label: "Modul Lain",
    group: "SISTEM",
    icon: "grid",
    tabs: [
      { id: "modul_fase3", label: "Ekspansi Fase 3", targetType: "overview" },
      { id: "operasional_fase3", label: "CRM & Proyek", targetType: "operations" },
      { id: "otomasi_fase3", label: "Workflow & Otomasi", targetType: "automation" },
      { id: "pesan_fase3", label: "Email & Webhook", targetType: "messaging" },
      { id: "kontak_fase3", label: "Kontak & EDI", targetType: "contacts" },
      { id: "analitik_fase3", label: "Dasbor & Onboarding", targetType: "analytics" },
      { id: "pengetahuan_fase3", label: "Pengetahuan Flow", targetType: "knowledge" },
    ],
  },
  {
    id: "setelan",
    label: "Setelan",
    group: "SISTEM",
    icon: "settings",
    tabs: [
      { id: "experience", label: "Experience", targetType: "experience" },
      {
        id: "model_ai",
        label: "Model & AI",
        targetType: "doctype",
        slug: "flow_settings",
        dropdown: [
          { label: "Pengaturan Asisten AI", slug: "flow_settings" },
          { label: "Katalog Alat AI", slug: "flow_tool" },
          { label: "Sesi Percakapan AI", slug: "flow_session" },
          { label: "Log Eksekusi Alat AI", slug: "flow_run" },
        ],
      },
      {
        id: "akun_rbac",
        label: "Akun & RBAC",
        targetType: "doctype",
        slug: "user",
        dropdown: [
          { label: "Pengguna Sistem", slug: "user" },
          { label: "Peran Akses (Role)", slug: "role" },
          { label: "Batasan Data Pengguna", slug: "user_permission" },
        ],
      },
      {
        id: "organisasi",
        label: "Organisasi",
        targetType: "doctype",
        slug: "branch",
        dropdown: [
          { label: "Cabang", slug: "branch" },
          { label: "Departemen", slug: "department" },
          { label: "Karyawan", slug: "employee" },
        ],
      },
    ],
  },
];
