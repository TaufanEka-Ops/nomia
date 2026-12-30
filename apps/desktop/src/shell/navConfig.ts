import type { AreaNavId } from "../engine/types";

export interface NavSubTab {
  id: string;
  label: string;
  /** Target DocType slug, or special view (`overview` | `experience` | domain views) */
  targetType:
    | "doctype"
    | "overview"
    | "experience"
    | "llm_settings"
    | "report"
    | "print"
    | "print_designer"
    | "bank_reconcile"
    | "manufacturing"
    | "production_tracking"
    | "pos"
    | "assets"
    | "subcontracting"
    | "operations"
    | "quality"
    | "automation"
    | "messaging"
    | "contacts"
    | "analytics"
    | "knowledge"
    | "company_setup";
  slug?: string;
  /** Hide technical tabs from the default business sidebar while keeping the route testable */
  hidden?: boolean;
  /** Restrict sidebar visibility to specific user tiers (omit to allow all tiers) */
  allowedTiers?: string[];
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
      { id: "tracking_produksi", label: "Tracking Produksi", targetType: "production_tracking" },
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
      { id: "kontak", label: "Kontak", targetType: "contacts" },
      { id: "pos", label: "Kasir (POS)", targetType: "pos" },
      { id: "cetak", label: "Cetak Dokumen", targetType: "print" },
      {
        id: "penjualan_lainnya",
        label: "Lainnya",
        targetType: "doctype",
        slug: "sales_taxes_and_charges_template",
        dropdown: [{ label: "Templat Pajak Jual", slug: "sales_taxes_and_charges_template" }],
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
      { id: "tracking_produksi", label: "Tracking Produksi", targetType: "production_tracking" },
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
      {
        id: "impor_coretax",
        label: "Impor CoreTax / Masukan",
        targetType: "doctype",
        slug: "coretax_importer",
      },
      {
        id: "nsfp",
        label: "Nomor Faktur Pajak (NSFP)",
        targetType: "doctype",
        slug: "tax_invoice_number",
      },
      {
        id: "pph_potong_pungut",
        label: "PPh (Potong/Pungut)",
        targetType: "doctype",
        slug: "tax_withholding_category",
      },
      {
        id: "templat_kategori_pajak",
        label: "Templat & Kategori Pajak",
        targetType: "doctype",
        slug: "sales_taxes_and_charges_template",
        dropdown: [
          { label: "Templat Pajak Penjualan", slug: "sales_taxes_and_charges_template" },
          { label: "Templat Pajak Pembelian", slug: "purchase_taxes_and_charges_template" },
          { label: "Templat Pajak Barang", slug: "item_tax_template" },
          { label: "Kategori Pajak", slug: "tax_category" },
        ],
      },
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
    label: "CRM & Proyek",
    group: "SISTEM",
    icon: "grid",
    tabs: [
      { id: "operasional_fase3", label: "CRM & Proyek", targetType: "operations" },
      {
        id: "otomasi_fase3",
        label: "Workflow & Otomasi",
        targetType: "automation",
        allowedTiers: ["tier0_admin_server", "tier1_admin_ops", "tier2_head"],
      },
      { id: "pesan_fase3", label: "Email & Webhook", targetType: "messaging", hidden: true },
      { id: "kontak_fase3", label: "Kontak & EDI", targetType: "contacts", hidden: true },
      { id: "analitik_fase3", label: "Dasbor & Onboarding", targetType: "analytics", hidden: true },
      { id: "pengetahuan_fase3", label: "Pengetahuan Flow", targetType: "knowledge", hidden: true },
    ],
  },
  {
    id: "setelan",
    label: "Setelan",
    group: "SISTEM",
    icon: "settings",
    tabs: [
      { id: "setup_perusahaan", label: "Setup Perusahaan", targetType: "company_setup" },
      { id: "experience", label: "Experience", targetType: "experience" },
      { id: "format_dokumen", label: "Format Dokumen", targetType: "print_designer" },
      { id: "integrasi_email", label: "Integrasi & Email", targetType: "messaging" },
      { id: "model_ai", label: "Model & AI", targetType: "llm_settings" },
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
