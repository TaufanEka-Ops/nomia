import type { CompanyBlueprint } from "./contracts";
import type { UiFieldSchema } from "./types";

export interface IndonesianFormProfile {
  /** Compact header fields shown above the primary item table (max ~6 fields). */
  headerFields: string[];
  /** Primary child tables surfaced immediately below the header (first viewport). */
  primaryTables: string[];
  /** Summary / tax / remarks fields shown below the primary table. */
  summaryFields: string[];
  /** Per-child-table ordered column allowlist for clean Indonesian grid view. */
  childVisibleColumns?: Record<string, string[]>;
  /** Friendly Indonesian label overrides for clarity (e.g. Perusahaan Kita, No. Surat Jalan Pemasok). */
  fieldLabelOverrides?: Record<string, string>;
  /** Enable optional Flexo/roll weight<->meter calculator helper on item rows. */
  enableRollCalculator?: boolean;
  /** Short Indonesian workflow note shown in the form mode banner. */
  workflowNote?: string;
  /** Extra mandatory fields sourced from Company Setup Studio (e.g. supplier_delivery_note). */
  requiredOverrides?: string[];
}

const COMMON_LABEL_OVERRIDES: Record<string, string> = {
  company: "Perusahaan Kita",
  naming_series: "Seri Nomor Dokumen",
  customer: "Pelanggan (PT / CV / Perorangan)",
  customer_name: "Nama Pelanggan",
  supplier: "Pemasok",
  supplier_name: "Nama Pemasok",
  set_warehouse: "Gudang",
  from_warehouse: "Gudang Asal",
  to_warehouse: "Gudang Tujuan",
  po_no: "No. PO Pelanggan / Referensi",
  po_date: "Tanggal PO Pelanggan",
  supplier_delivery_note: "No. Surat Jalan Pemasok",
  transaction_date: "Tanggal Dokumen",
  posting_date: "Tanggal Posting",
  delivery_date: "Tanggal Pengiriman",
  schedule_date: "Tanggal Dibutuhkan",
  due_date: "Jatuh Tempo",
  taxes_and_charges: "Templat Pajak (PPN)",
  total: "Subtotal",
  total_taxes_and_charges: "Total Pajak",
  grand_total: "Total Akhir",
  shipping_address_name: "Alamat Pengiriman",
  shipping_address: "Detail Alamat Kirim",
  transporter_name: "Ekspedisi / Kurir",
  lr_no: "No. Resi / Plat Kendaraan",
  contact_person: "Kontak / PIC",
  contact_mobile: "Nomor HP PIC",
  in_words: "Terbilang",
  ignore_pricing_rule: "Abaikan Aturan Harga",
};

export const INDONESIAN_FORM_PROFILES: Record<string, IndonesianFormProfile> = {
  sales_order: {
    headerFields: [
      "customer",
      "customer_name",
      "transaction_date",
      "delivery_date",
      "po_no",
      "set_warehouse",
    ],
    primaryTables: ["items"],
    summaryFields: [
      "taxes_and_charges",
      "taxes",
      "total",
      "total_taxes_and_charges",
      "grand_total",
    ],
    childVisibleColumns: {
      items: ["item_code", "item_name", "qty", "uom", "rate", "amount", "delivery_date"],
    },
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      transaction_date: "Tanggal Pesanan",
      set_warehouse: "Gudang Pengiriman",
    },
    workflowNote: "Mode Ringkas Indonesia · Isi pelanggan, tanggal, dan daftar barang pesanan.",
  },

  delivery_note: {
    headerFields: [
      "customer",
      "customer_name",
      "posting_date",
      "set_warehouse",
      "shipping_address_name",
      "transporter_name",
      "lr_no",
      "naming_series",
    ],
    primaryTables: ["items"],
    // Surat Jalan operasional Indonesia bebas kolom harga/pajak/pricing rules di layar utama
    summaryFields: ["shipping_address"],
    childVisibleColumns: {
      items: ["item_code", "item_name", "qty", "uom", "warehouse"],
    },
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      posting_date: "Tanggal Surat Jalan",
      set_warehouse: "Gudang Asal",
    },
    workflowNote:
      "Mode Surat Jalan Operasional · Harga & pajak disembunyikan di Opsi Lanjutan agar fokus pada fisik pengiriman.",
  },

  sales_invoice: {
    headerFields: [
      "customer",
      "customer_name",
      "posting_date",
      "due_date",
      "po_no",
      "update_stock",
      "set_warehouse",
    ],
    primaryTables: ["items"],
    summaryFields: [
      "taxes_and_charges",
      "taxes",
      "total",
      "total_taxes_and_charges",
      "grand_total",
    ],
    childVisibleColumns: {
      items: ["item_code", "item_name", "qty", "uom", "rate", "amount", "warehouse"],
    },
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      posting_date: "Tanggal Faktur",
      update_stock: "Potong Stok Langsung",
    },
    workflowNote: "Mode Ringkas Indonesia · Cek item, PPN, dan total faktur sebelum submit.",
  },

  purchase_order: {
    headerFields: [
      "supplier",
      "supplier_name",
      "transaction_date",
      "schedule_date",
      "set_warehouse",
      "naming_series",
    ],
    primaryTables: ["items"],
    summaryFields: [
      "taxes_and_charges",
      "taxes",
      "total",
      "total_taxes_and_charges",
      "grand_total",
    ],
    childVisibleColumns: {
      items: ["item_code", "item_name", "qty", "uom", "rate", "amount", "schedule_date", "warehouse"],
    },
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      transaction_date: "Tanggal PO",
      schedule_date: "Target Tiba",
      set_warehouse: "Gudang Tujuan",
    },
    enableRollCalculator: true,
    workflowNote: "Mode Ringkas Indonesia · Gunakan ikon kalkulator pada baris item bila butuh hitung konversi roll.",
  },

  purchase_receipt: {
    headerFields: [
      "supplier",
      "supplier_name",
      "supplier_delivery_note",
      "posting_date",
      "set_warehouse",
      "naming_series",
    ],
    primaryTables: ["items"],
    summaryFields: [
      "taxes_and_charges",
      "taxes",
      "total",
      "total_taxes_and_charges",
      "grand_total",
    ],
    childVisibleColumns: {
      items: ["item_code", "item_name", "qty", "uom", "rate", "amount", "warehouse"],
    },
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      posting_date: "Tanggal Terima",
      set_warehouse: "Gudang Penerimaan",
    },
    enableRollCalculator: true,
    workflowNote:
      "Mode Penerimaan Barang · Catat No. Surat Jalan Pemasok agar selisih pengiriman mudah diaudit.",
  },

  stock_entry: {
    headerFields: [
      "stock_entry_type",
      "posting_date",
      "from_warehouse",
      "to_warehouse",
      "work_order",
      "naming_series",
    ],
    primaryTables: ["items"],
    summaryFields: ["total_outgoing_value", "total_incoming_value"],
    childVisibleColumns: {
      items: ["item_code", "qty", "uom", "s_warehouse", "t_warehouse", "basic_rate"],
    },
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      stock_entry_type: "Jenis Mutasi Stok",
      work_order: "No. Perintah Kerja (SPK)",
    },
    enableRollCalculator: true,
    workflowNote:
      "Mode Mutasi Stok · Pilih jenis (Penerimaan / Pengeluaran / Transfer / Manufaktur) lalu isi baris barang.",
  },

  work_order: {
    headerFields: [
      "production_item",
      "bom_no",
      "qty",
      "planned_start_date",
      "sales_order",
      "wip_warehouse",
      "fg_warehouse",
    ],
    primaryTables: ["required_items", "operations"],
    summaryFields: ["produced_qty", "process_loss_qty", "description"],
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      production_item: "Barang Jadi / Etiket",
      bom_no: "Formula / BOM",
      qty: "Jumlah Target Produksi",
      sales_order: "Referensi Pesanan Penjualan",
      wip_warehouse: "Gudang Proses (WIP)",
      fg_warehouse: "Gudang Barang Jadi",
      planned_start_date: "Rencana Mulai",
    },
    enableRollCalculator: true,
    workflowNote: "Mode Perintah Kerja (SPK) · Pilih produk, formula BOM, jumlah target, dan gudang.",
  },

  item: {
    headerFields: [
      "item_code",
      "item_name",
      "item_group",
      "stock_uom",
      "standard_rate",
      "valuation_rate",
      "is_stock_item",
      "description",
    ],
    primaryTables: ["uoms"],
    summaryFields: ["valuation_method", "weight_per_unit", "weight_uom", "allow_negative_stock"],
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      item_code: "Kode Barang (SKU)",
      item_name: "Nama Barang",
      item_group: "Kelompok Barang",
      stock_uom: "Satuan Dasar Stok",
      standard_rate: "Harga Jual Standar",
      valuation_rate: "Harga Beli / Valuasi Awal",
      is_stock_item: "Kelola Stok Persediaan",
      uoms: "Konversi Satuan (Multi-UOM)",
    },
    workflowNote:
      "Mode Master Barang · Isi satuan dasar (mis. KG / RIM / PCS) dan tambahkan konversi satuan bila perlu.",
  },

  customer: {
    headerFields: [
      "customer_name",
      "customer_type",
      "customer_group",
      "territory",
      "tax_id",
      "customer_primary_address",
      "customer_primary_contact",
    ],
    primaryTables: [],
    summaryFields: ["payment_terms", "default_currency", "default_price_list"],
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      customer_name: "Nama Pelanggan (PT / CV / Perorangan)",
      customer_type: "Jenis Pelanggan",
      customer_group: "Kelompok Pelanggan",
      territory: "Wilayah",
      tax_id: "NPWP / NIK",
      customer_primary_address: "Alamat Utama",
      customer_primary_contact: "Kontak Utama (PIC)",
    },
  },

  supplier: {
    headerFields: [
      "supplier_name",
      "supplier_type",
      "supplier_group",
      "country",
      "tax_id",
      "supplier_primary_address",
      "supplier_primary_contact",
    ],
    primaryTables: [],
    summaryFields: ["payment_terms", "default_currency", "default_price_list"],
    fieldLabelOverrides: {
      ...COMMON_LABEL_OVERRIDES,
      supplier_name: "Nama Pemasok",
      supplier_type: "Jenis Pemasok",
      supplier_group: "Kelompok Pemasok",
      country: "Negara (Lokal / Impor)",
      tax_id: "NPWP Pemasok",
      supplier_primary_address: "Alamat Utama",
      supplier_primary_contact: "Kontak Utama (PIC)",
    },
  },
};

/**
 * Only activate the compact Indonesian layout on full ERPNext schemas (>= 25 fields)
 * so minimal test fixtures continue rendering their explicit fields untouched.
 */
export function resolveIndonesianFormProfile(
  slug: string,
  totalFieldCount: number,
): IndonesianFormProfile | null {
  if (totalFieldCount < 25) return null;
  return INDONESIAN_FORM_PROFILES[slug] ?? null;
}

export function getFriendlyFieldLabel(
  field: UiFieldSchema,
  profile?: IndonesianFormProfile | null,
): string {
  const override =
    profile?.fieldLabelOverrides?.[field.fieldname] ??
    COMMON_LABEL_OVERRIDES[field.fieldname];
  return override ?? field.label_id;
}

const PRICE_SUMMARY_FIELDS = [
  "taxes_and_charges",
  "taxes",
  "total",
  "total_taxes_and_charges",
  "grand_total",
  "base_total",
  "base_total_taxes_and_charges",
  "base_grand_total",
];

const PRICE_COLUMNS = ["rate", "amount", "basic_rate", "base_rate", "base_amount"];

/**
 * Merges the company setup blueprint's per-document form checklist into the compact
 * Indonesian form profile. Keeps existing defaults when the blueprint/slug is absent.
 */
export function mergeBlueprintIntoProfile(
  slug: string,
  baseProfile: IndonesianFormProfile | null,
  blueprint?: CompanyBlueprint | null,
): IndonesianFormProfile | null {
  if (!blueprint) return baseProfile;
  const cfg = blueprint.form_config_json?.[slug];
  const seed = baseProfile ?? INDONESIAN_FORM_PROFILES[slug] ?? null;
  if (!cfg && !seed) return baseProfile;
  const base: IndonesianFormProfile = seed
    ? {
        ...seed,
        childVisibleColumns: seed.childVisibleColumns
          ? Object.fromEntries(
              Object.entries(seed.childVisibleColumns).map(([key, cols]) => [key, [...cols]]),
            )
          : undefined,
        fieldLabelOverrides: seed.fieldLabelOverrides
          ? { ...seed.fieldLabelOverrides }
          : undefined,
      }
    : { headerFields: [], primaryTables: ["items"], summaryFields: [] };
  if (!cfg) return base;

  if (Array.isArray(cfg.visible_header_fields) && cfg.visible_header_fields.length > 0) {
    base.headerFields = [...cfg.visible_header_fields];
  }
  if (Array.isArray(cfg.summary_fields)) {
    base.summaryFields = [...cfg.summary_fields];
  }
  if (typeof cfg.enable_roll_calculator === "boolean") {
    base.enableRollCalculator = cfg.enable_roll_calculator;
  }
  const required = new Set(cfg.required_fields ?? []);
  if (cfg.require_supplier_delivery_note) {
    required.add("supplier_delivery_note");
  }
  base.requiredOverrides = Array.from(required);

  if (slug === "delivery_note" || typeof cfg.hide_prices === "boolean") {
    const hidePrices = cfg.hide_prices ?? (slug === "delivery_note");
    if (slug === "delivery_note") {
      const currentCols =
        base.childVisibleColumns?.items ??
        ["item_code", "item_name", "qty", "uom", "warehouse"];
      const withoutPrice = currentCols.filter((col) => !PRICE_COLUMNS.includes(col));
      base.childVisibleColumns = {
        ...(base.childVisibleColumns ?? {}),
        items: hidePrices ? withoutPrice : [...withoutPrice, "rate", "amount"],
      };
      if (hidePrices) {
        base.summaryFields = base.summaryFields.filter(
          (field) => !PRICE_SUMMARY_FIELDS.includes(field),
        );
        base.workflowNote =
          "Mode Surat Jalan Operasional · Harga & pajak disembunyikan sesuai Setup Perusahaan.";
      } else {
        base.summaryFields = Array.from(
          new Set([
            ...base.summaryFields,
            "taxes_and_charges",
            "taxes",
            "total",
            "total_taxes_and_charges",
            "grand_total",
          ]),
        );
        base.workflowNote =
          "Mode Surat Jalan Operasional · Harga & pajak ditampilkan sesuai Setup Perusahaan.";
      }
    }
  }
  return base;
}
