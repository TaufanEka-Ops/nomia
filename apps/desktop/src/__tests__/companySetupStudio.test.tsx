import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ClientConfigSyncOverlay } from "../auth/ClientConfigSyncOverlay";
import { AppSidebar } from "../shell/AppSidebar";
import { CompanySetupStudio, previewNumberingPattern } from "../components/CompanySetupStudio";
import { MetadataFormView } from "../components/MetadataFormView";
import { apiClient } from "../engine/apiClient";
import type {
  CompanyBlueprint,
  CompanyBlueprintPreset,
} from "../engine/contracts";
import { clearSchemaCache, registerSchemaFixture } from "../engine/schemaLoader";
import type { UiDoctypeSchema, UiFieldSchema } from "../engine/types";
import { ThemeProvider } from "../theme/ThemeProvider";

function makeField(fieldname: string, overrides: Partial<UiFieldSchema> = {}): UiFieldSchema {
  return {
    fieldname,
    fieldtype: "Data",
    widget: "text",
    label_id: fieldname,
    glossary_key: null,
    hint_awam: null,
    show_inline_helper: false,
    options: {},
    child_status: null,
    child_schema_slug: null,
    default_value: null,
    reqd: false,
    unique: false,
    read_only: false,
    hidden: false,
    allow_on_submit: false,
    is_virtual: false,
    is_custom_overlay: false,
    fetch_from: null,
    depends_on: null,
    mandatory_depends_on: null,
    read_only_depends_on: null,
    ...overrides,
  };
}

function makeRealisticSchema(
  slug: string,
  labelId: string,
  childSlug: string,
): UiDoctypeSchema {
  const fields: UiFieldSchema[] = [
    makeField("company", { fieldtype: "Link", options: { link_target: "Company" } }),
    makeField("naming_series", { fieldtype: "Select", widget: "select", options: { select_options: ["DN-.YYYY.-"] } }),
    makeField("customer", { fieldtype: "Link", options: { link_target: "Customer" } }),
    makeField("customer_name", { read_only: true }),
    makeField("supplier", { fieldtype: "Link", options: { link_target: "Supplier" } }),
    makeField("supplier_name", { read_only: true }),
    makeField("supplier_delivery_note", { label_id: "No. Surat Jalan Pemasok" }),
    makeField("posting_date", { fieldtype: "Date", widget: "date" }),
    makeField("set_warehouse", { fieldtype: "Link", options: { link_target: "Warehouse" } }),
    makeField("shipping_address_name", { fieldtype: "Link", options: { link_target: "Address" } }),
    makeField("shipping_address", { widget: "textarea" }),
    makeField("transporter_name"),
    makeField("lr_no"),
    makeField("items", {
      fieldtype: "Table",
      widget: "editable_grid",
      label_id: "Daftar Barang",
      child_status: "included",
      child_schema_slug: childSlug,
      options: { child_doctype: childSlug },
    }),
    makeField("currency", { fieldtype: "Link", options: { link_target: "Currency" } }),
    makeField("conversion_rate", { fieldtype: "Float", widget: "decimal" }),
    makeField("selling_price_list"),
    makeField("ignore_pricing_rule", { fieldtype: "Check", widget: "checkbox" }),
    makeField("cost_center"),
    makeField("project"),
    makeField("taxes_and_charges"),
    makeField("total", { fieldtype: "Currency", widget: "currency" }),
    makeField("total_taxes_and_charges", { fieldtype: "Currency", widget: "currency" }),
    makeField("grand_total", { fieldtype: "Currency", widget: "currency" }),
    makeField("in_words"),
    makeField("rounding_adjustment"),
  ];
  return {
    slug,
    name: labelId,
    label_id: labelId,
    module: "Stock",
    area_nav: "persediaan",
    kind: "submittable",
    autoname: { mode: "naming_series" },
    tree_parent_field: null,
    title_field: null,
    search_fields: [],
    summary_hint_id: "Ringkasan",
    glossary_key: null,
    list_columns: [],
    standard_filters: [],
    tabs: [
      {
        id: "tab_utama",
        label_id: "Utama",
        depends_on: null,
        hidden: false,
        sections: [
          {
            id: "sec_1",
            label_id: "Detail",
            glossary_key: null,
            depends_on: null,
            hidden: false,
            columns: [{ id: "col_1", fields }],
          },
        ],
      },
    ],
  };
}

function makeChildSchema(slug: string): UiDoctypeSchema {
  const fields = [
    makeField("item_code", { fieldtype: "Link", options: { link_target: "Item" } }),
    makeField("item_name"),
    makeField("qty", { fieldtype: "Float", widget: "decimal" }),
    makeField("uom", { fieldtype: "Link", options: { link_target: "UOM" } }),
    makeField("rate", { fieldtype: "Currency", widget: "currency" }),
    makeField("amount", { fieldtype: "Currency", widget: "currency" }),
    makeField("warehouse", { fieldtype: "Link", options: { link_target: "Warehouse" } }),
  ];
  return {
    slug,
    name: slug,
    label_id: "Baris Barang",
    module: "Stock",
    area_nav: "persediaan",
    kind: "child_table",
    autoname: { mode: "none" },
    tree_parent_field: null,
    title_field: null,
    search_fields: [],
    summary_hint_id: "",
    glossary_key: null,
    list_columns: fields.map((f) => ({
      fieldname: f.fieldname,
      label_id: f.label_id,
      fieldtype: f.fieldtype,
      glossary_key: null,
    })),
    standard_filters: [],
    tabs: [
      {
        id: "t1",
        label_id: "Utama",
        depends_on: null,
        hidden: false,
        sections: [
          {
            id: "s1",
            label_id: "",
            glossary_key: null,
            depends_on: null,
            hidden: false,
            columns: [{ id: "c1", fields }],
          },
        ],
      },
    ],
  };
}

function presetFixture(
  presetId: string,
  label: string,
): CompanyBlueprintPreset {
  return {
    preset_id: presetId,
    label,
    description: `Deskripsi ${label}`,
    company_profile_json: {
      country: "Indonesia",
      currency: "IDR",
      tax_enabled: true,
      ppn_rate: 11,
    },
    enabled_areas_json: [
      "beranda",
      "penjualan",
      "pembelian",
      "persediaan",
      "manufaktur",
      "kas_bank",
      "buku_besar",
      "laporan_pajak",
      "setelan",
    ],
    enabled_dashboard_tabs_json: ["ringkasan", "penjualan", "pembelian", "persediaan"],
    numbering_rules_json: {
      purchase_order: { pattern: "PO/{YYYY}/{MM}/{####}", allow_manual: false },
      purchase_receipt: { pattern: "LPB/{YYYY}/{MM}/{####}", allow_manual: false },
      sales_order: { pattern: "SO/{YYYY}/{MM}/{####}", allow_manual: false },
      delivery_note: { pattern: "SJ/{YYYY}/{MM}/{####}", allow_manual: false },
      sales_invoice: { pattern: "INV/{YYYY}/{ROMAN_MM}/{####}", allow_manual: false },
      work_order: { pattern: "SPK/{YYYY}/{####}", allow_manual: false },
      customer: { pattern: "CUST-{####}", allow_manual: false },
      supplier: { pattern: "SUP-{####}", allow_manual: false },
    },
    form_config_json: {
      delivery_note: {
        visible_header_fields: ["customer", "customer_name", "posting_date", "set_warehouse"],
        optional_fields: ["set_warehouse", "transporter_name"],
        required_fields: ["company", "customer", "posting_date", "items"],
        hide_prices: true,
      },
      purchase_receipt: {
        visible_header_fields: ["supplier", "supplier_name", "supplier_delivery_note", "posting_date"],
        required_fields: ["company", "supplier", "posting_date", "items"],
        require_supplier_delivery_note: true,
        enable_roll_calculator: true,
      },
    },
    workflow_rules_json: {
      sales_flow: ["Pesanan Penjualan", "SPK / Produksi", "Surat Jalan", "Faktur Penjualan", "Pembayaran"],
      purchase_flow: ["Pesanan Pembelian", "Penerimaan Barang", "Faktur Pembelian", "Pembayaran"],
      default_payment_terms_days: 30,
      approval_threshold_amount: "50000000",
      require_delivery_note_before_invoice: true,
      production_stages: [
        { name: "Pracetak", sub_processes: ["Desain & Plat", "Mesin Potong"] },
        { name: "Cetak", sub_processes: ["SM 74", "Mesin Cetak Flexo"] },
        { name: "Finishing", sub_processes: ["Plong", "Hotprint", "Mesin Lem"] },
        { name: "Packing", sub_processes: [] },
      ],
    },
  };
}

function blueprintFixture(company = "PT Demo Cetak"): CompanyBlueprint {
  return {
    company,
    preset_id: "dagang_distribusi",
    company_profile_json: {
      company_name: company,
      npwp: "",
      tax_enabled: true,
      ppn_rate: 11,
    },
    enabled_areas_json: ["beranda", "penjualan", "pembelian", "setelan"],
    enabled_dashboard_tabs_json: ["ringkasan", "penjualan"],
    numbering_rules_json: {
      purchase_order: { pattern: "PO/{YYYY}/{MM}/{####}", allow_manual: false },
      delivery_note: { pattern: "SJ/{YYYY}/{MM}/{####}", allow_manual: true },
      purchase_receipt: { pattern: "LPB/{YYYY}/{MM}/{####}", allow_manual: false },
    },
    form_config_json: {
      delivery_note: {
        visible_header_fields: ["customer", "customer_name", "posting_date", "set_warehouse"],
        required_fields: ["company", "customer", "posting_date", "items"],
        hide_prices: true,
      },
      purchase_receipt: {
        visible_header_fields: ["supplier", "supplier_name", "supplier_delivery_note", "posting_date"],
        required_fields: [
          "company",
          "supplier",
          "posting_date",
          "items",
          "supplier_delivery_note",
        ],
        require_supplier_delivery_note: true,
      },
    },
    workflow_rules_json: {
      sales_flow: ["Pesanan Penjualan", "Surat Jalan", "Faktur Penjualan"],
      purchase_flow: ["Pesanan Pembelian", "Penerimaan Barang", "Faktur Pembelian"],
      default_payment_terms_days: 30,
      approval_threshold_amount: "50000000",
      require_delivery_note_before_invoice: true,
      production_stages: [],
    },
    version: 0,
    setup_completed: false,
  };
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("Studio Setup Perusahaan & dynamic form/sidebar wiring", () => {
  beforeEach(() => {
    clearSchemaCache();
  });

  it("selects Percetakan & Kemasan preset, previews numbering, locks core fields, and saves payload", async () => {
    const presets = [
      presetFixture("percetakan_kemasan", "Percetakan & Kemasan"),
      presetFixture("dagang_distribusi", "Dagang & Distribusi"),
      presetFixture("manufaktur", "Manufaktur Umum"),
      presetFixture("jasa", "Perusahaan Jasa & Proyek"),
      presetFixture("kustom", "Mulai Kustom"),
    ];
    vi.spyOn(apiClient.setupBlueprint, "getPresets").mockResolvedValue({
      items: presets,
      total: presets.length,
    });
    vi.spyOn(apiClient.setupBlueprint, "get").mockResolvedValue({
      item: blueprintFixture(),
    });
    vi.spyOn(apiClient.setupBlueprint, "listSnapshots").mockResolvedValue({
      items: [],
      total: 0,
    });
    const saveSpy = vi
      .spyOn(apiClient.setupBlueprint, "save")
      .mockImplementation(async (payload) => ({
        item: {
          ...payload,
          version: 1,
          setup_completed: true,
        } as CompanyBlueprint,
      }));
    const onBlueprintChanged = vi.fn();

    render(
      <ThemeProvider>
        <CompanySetupStudio
          company="PT Demo Cetak"
          tier="tier1_admin_ops"
          onBlueprintChanged={onBlueprintChanged}
        />
      </ThemeProvider>,
    );

    await waitFor(() =>
      expect(screen.getByTestId("setup-preset-percetakan_kemasan")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByTestId("setup-preset-percetakan_kemasan"));

    // Step 2: numbering pattern + live preview.
    fireEvent.click(screen.getByRole("tab", { name: /2\. Penomoran Surat/i }));
    const patternInput = screen.getByTestId(
      "numbering-input-purchase_order",
    ) as HTMLInputElement;
    expect(patternInput.value).toBe("PO/{YYYY}/{MM}/{####}");
    fireEvent.change(patternInput, {
      target: { value: "PO/CV/{YYYY}/{ROMAN_MM}/{####}" },
    });
    const expectedPreview = previewNumberingPattern("PO/CV/{YYYY}/{ROMAN_MM}/{####}", 1);
    expect(screen.getByTestId("numbering-preview-purchase_order")).toHaveTextContent(
      expectedPreview,
    );

    // Step 3: core fields locked as Wajib Sistem (Terkunci).
    fireEvent.click(screen.getByRole("tab", { name: /3\. Kolom Form/i }));
    const lockedRow = screen.getByTestId("field-locked-purchase_order-company");
    const lockedInput = lockedRow.querySelector("input") as HTMLInputElement;
    expect(lockedInput).toBeDisabled();
    expect(lockedRow).toHaveTextContent("Wajib Sistem (Terkunci)");

    // Step 5: save and verify PUT payload.
    fireEvent.click(screen.getByRole("tab", { name: /5\. Format Cetak/i }));
    fireEvent.click(screen.getByTestId("setup-save-btn"));

    await waitFor(() => expect(saveSpy).toHaveBeenCalledTimes(1));
    const payload = saveSpy.mock.calls[0][0];
    expect(payload.company).toBe("PT Demo Cetak");
    expect(payload.preset_id).toBe("percetakan_kemasan");
    expect(payload.numbering_rules_json.purchase_order.pattern).toBe(
      "PO/CV/{YYYY}/{ROMAN_MM}/{####}",
    );
    expect(payload.enabled_areas_json).toEqual(
      expect.arrayContaining(["beranda", "setelan"]),
    );
    expect(payload.enabled_dashboard_tabs_json).toContain("ringkasan");
    expect(payload.form_config_json.purchase_order.required_fields).toEqual(
      expect.arrayContaining(["company", "items"]),
    );
    expect(payload.apply_production_stages).toBe(true);
    expect(payload.workflow_rules_json.production_stages).toHaveLength(4);
    await waitFor(() => expect(onBlueprintChanged).toHaveBeenCalledTimes(1));
  });

  it("renders MetadataFormView with active numbering, manual input, and hide_prices from blueprint", async () => {
    const childSchema = makeChildSchema("delivery_note_item");
    const dnSchema = makeRealisticSchema("delivery_note", "Surat Jalan", "delivery_note_item");
    registerSchemaFixture(childSchema);
    registerSchemaFixture(dnSchema);
    const onSave = vi.fn(async () => {});

    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={dnSchema}
          initialDoc={{
            company: "PT Demo Cetak",
            customer: "Pelanggan Umum",
            posting_date: "2026-12-25",
            items: [{ item_code: "ETK-01", qty: "100", uom: "Pcs" }],
          }}
          isNew={true}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={onSave}
          onAskAi={vi.fn()}
          companyBlueprint={blueprintFixture()}
        />
      </ThemeProvider>,
    );

    const badge = screen.getByTestId("active-numbering-badge");
    expect(badge.textContent).toMatch(/Nomor otomatis: SJ\//);
    const manualInput = screen.getByTestId("manual-doc-number-input") as HTMLInputElement;
    expect(manualInput).toBeInTheDocument();

    // hide_prices=true hides rate/amount columns and summary grand total.
    expect(container.querySelector('[data-countimo-field="items.0.rate"]')).not.toBeInTheDocument();
    expect(container.querySelector('[data-countimo-field="grand_total"]')).not.toBeInTheDocument();

    fireEvent.change(manualInput, { target: { value: "SJ-KHUSUS-001" } });
    fireEvent.click(screen.getByRole("button", { name: /Simpan Draf/i }));
    await waitFor(() => expect(onSave).toHaveBeenCalledTimes(1));
    const savedDoc = (onSave.mock.calls[0] as unknown as [Record<string, unknown>, boolean])[0];
    expect(savedDoc.name).toBe("SJ-KHUSUS-001");
  });

  it("requires supplier delivery note on Purchase Receipt when blueprint requires it", async () => {
    const childSchema = makeChildSchema("purchase_receipt_item");
    const prSchema = makeRealisticSchema(
      "purchase_receipt",
      "Penerimaan Barang",
      "purchase_receipt_item",
    );
    registerSchemaFixture(childSchema);
    registerSchemaFixture(prSchema);
    const onSave = vi.fn(async () => {});

    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={prSchema}
          initialDoc={{
            company: "PT Demo Cetak",
            supplier: "Pemasok Umum",
            posting_date: "2026-12-25",
            items: [{ item_code: "KRT-01", qty: "50", uom: "Kg" }],
          }}
          isNew={true}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={onSave}
          onAskAi={vi.fn()}
          companyBlueprint={blueprintFixture()}
        />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: /Simpan Draf/i }));
    expect(onSave).not.toHaveBeenCalled();
    expect(screen.getByTestId("form-blueprint-validation-error")).toHaveTextContent(
      /No\. Surat Jalan Pemasok/i,
    );

    const sjInput = container.querySelector(
      '[data-countimo-field="supplier_delivery_note"]',
    ) as HTMLInputElement;
    fireEvent.change(sjInput, { target: { value: "SJ-SUP-001" } });
    fireEvent.click(screen.getByRole("button", { name: /Simpan Draf/i }));
    await waitFor(() => expect(onSave).toHaveBeenCalledTimes(1));
    const savedDoc = (onSave.mock.calls[0] as unknown as [Record<string, unknown>, boolean])[0];
    expect(savedDoc.supplier_delivery_note).toBe("SJ-SUP-001");
  });

  it("shows the 3-step Client Config Sync overlay after client registration and finishes after boot", async () => {
    const onFinished = vi.fn();
    render(
      <ClientConfigSyncOverlay
        bootDone={true}
        companyName="PT Demo Cetak"
        minDurationMs={0}
        onFinished={onFinished}
      />,
    );

    expect(screen.getByTestId("client-config-sync-overlay")).toBeInTheDocument();
    expect(screen.getByText("Perangkat & hak akses jabatan terverifikasi")).toBeInTheDocument();
    expect(
      screen.getByText(
        /Memetakan modul, pola penomoran surat, kolom form, & alur kerja dari server \(PT Demo Cetak\)/,
      ),
    ).toBeInTheDocument();
    expect(screen.getByText("Ruang kerja siap digunakan")).toBeInTheDocument();
    await waitFor(() => expect(onFinished).toHaveBeenCalledTimes(1));
  });

  it("filters AppSidebar modules using enabled_areas_json while always keeping beranda & setelan", () => {
    const { container } = render(
      <ThemeProvider>
        <AppSidebar
          activeArea="penjualan"
          activeTabId="faktur"
          activeDoctypeSlug="sales_invoice"
          collapsed={false}
          mobileOpen={false}
          onCloseMobile={vi.fn()}
          onSelectArea={vi.fn()}
          onSelectTab={vi.fn()}
          enabledAreas={["penjualan", "kas_bank"]}
        />
      </ThemeProvider>,
    );

    expect(container.querySelector('[data-countimo-route="penjualan"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="kas_bank"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="beranda"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="setelan"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="pembelian"]')).not.toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="persediaan"]')).not.toBeInTheDocument();
  });
});
