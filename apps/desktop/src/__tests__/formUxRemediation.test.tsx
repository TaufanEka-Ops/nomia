import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MetadataFormView } from "../components/MetadataFormView";
import { apiClient } from "../engine/apiClient";
import {
  computeRollLengthMeters,
  computeRollWeightKg,
} from "../engine/EditableChildGrid";
import { clearSchemaCache, registerSchemaFixture } from "../engine/schemaLoader";
import type { UiDoctypeSchema, UiFieldSchema } from "../engine/types";
import { ThemeProvider } from "../theme/ThemeProvider";

function makeField(
  fieldname: string,
  overrides: Partial<UiFieldSchema> = {},
): UiFieldSchema {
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
  label_id: string,
  childSlug: string,
  extraFields: UiFieldSchema[] = [],
): UiDoctypeSchema {
  const baseFields: UiFieldSchema[] = [
    makeField("company", { fieldtype: "Link", options: { link_target: "Company" } }),
    makeField("naming_series", { fieldtype: "Select", widget: "select", options: { select_options: ["DN-.YYYY.-"] } }),
    makeField("customer", { fieldtype: "Link", options: { link_target: "Customer" } }),
    makeField("customer_name", { read_only: true, fetch_from: { source_field: "customer", target_field: "customer_name", if_empty: false } }),
    makeField("supplier", { fieldtype: "Link", options: { link_target: "Supplier" } }),
    makeField("supplier_name", { read_only: true }),
    makeField("supplier_delivery_note"),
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
    ...extraFields,
  ];

  return {
    slug,
    name: label_id,
    label_id,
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
            columns: [{ id: "col_1", fields: baseFields }],
          },
        ],
      },
    ],
  };
}

function makeItemChildSchema(slug: string): UiDoctypeSchema {
  const fields: UiFieldSchema[] = [
    makeField("item_code", { label_id: "Kode Barang", fieldtype: "Link", options: { link_target: "Item" } }),
    makeField("item_name", { label_id: "Nama Barang" }),
    makeField("qty", { label_id: "Qty", fieldtype: "Float", widget: "decimal" }),
    makeField("received_qty", { label_id: "Total Qty Diterima", fieldtype: "Float", widget: "decimal" }),
    makeField("uom", { label_id: "Satuan", fieldtype: "Link", options: { link_target: "UOM" } }),
    makeField("stock_uom", { label_id: "Satuan Dasar", fieldtype: "Link", options: { link_target: "UOM" } }),
    makeField("conversion_factor", { label_id: "Konversi", fieldtype: "Float", widget: "decimal" }),
    makeField("rate", { label_id: "Harga Satuan", fieldtype: "Currency", widget: "currency" }),
    makeField("amount", { label_id: "Jumlah", fieldtype: "Currency", widget: "currency" }),
    makeField("warehouse", { label_id: "Gudang", fieldtype: "Link", options: { link_target: "Warehouse" } }),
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
    list_columns: fields
      .filter((f) => ["item_code", "item_name", "qty", "uom", "rate", "amount", "warehouse"].includes(f.fieldname))
      .map((f) => ({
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

describe("Form UX Remediation (Wave A-C)", () => {
  beforeEach(() => {
    clearSchemaCache();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("keeps exact input DOM node and focus across every keystroke in EditableChildGrid", () => {
    const childSchema = makeItemChildSchema("sales_order_item");
    const soSchema = makeRealisticSchema("sales_order", "Pesanan Penjualan", "sales_order_item");
    registerSchemaFixture(childSchema);
    registerSchemaFixture(soSchema);

    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={soSchema}
          initialDoc={{
            company: "PT Nomia Kemasan",
            items: [{ item_code: "IVO-230", qty: "", rate: "500" }],
          }}
          isNew={true}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={vi.fn(async () => {})}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    const qtyInput = container.querySelector(
      '[data-countimo-field="items.0.qty"]',
    ) as HTMLInputElement;
    expect(qtyInput).toBeTruthy();
    qtyInput.focus();
    expect(document.activeElement).toBe(qtyInput);

    for (const typed of ["1", "10", "100", "1000", "10000", "100000"]) {
      fireEvent.change(qtyInput, { target: { value: typed } });
      const currentInput = container.querySelector(
        '[data-countimo-field="items.0.qty"]',
      ) as HTMLInputElement;
      expect(currentInput).toBe(qtyInput);
      expect(document.activeElement).toBe(qtyInput);
      expect(currentInput.value).toBe(typed);
    }
  });

  it("renders Delivery Note in clean Indonesian operational mode without financial clutter", () => {
    const childSchema = makeItemChildSchema("delivery_note_item");
    const dnSchema = makeRealisticSchema("delivery_note", "Surat Jalan", "delivery_note_item");
    registerSchemaFixture(childSchema);
    registerSchemaFixture(dnSchema);

    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={dnSchema}
          initialDoc={{
            company: "PT Nomia Kemasan",
            items: [{ item_code: "ETK-01", qty: "5000", uom: "Pcs" }],
          }}
          isNew={true}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={vi.fn(async () => {})}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    expect(container.querySelector('[data-countimo-form-mode="compact"]')).toBeInTheDocument();
    expect(screen.getByTestId("form-company-badge")).toHaveTextContent("PT Nomia Kemasan");

    // Operational item columns present, financial rate/amount hidden by default on Surat Jalan
    expect(container.querySelector('[data-countimo-field="items.0.item_code"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-field="items.0.qty"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-field="items.0.rate"]')).not.toBeInTheDocument();
    expect(container.querySelector('[data-countimo-field="grand_total"]')).not.toBeInTheDocument();

    // Expanding Opsi Lanjutan reveals financial/currency fields on demand
    fireEvent.click(container.querySelector('[data-countimo-action="toggle_advanced_options"]')!);
    expect(container.querySelector('[data-countimo-field="grand_total"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-field="currency"]')).toBeInTheDocument();

    // Switching to "Semua Field" switches out of compact mode
    fireEvent.click(container.querySelector('[data-countimo-action="toggle_form_mode"]')!);
    expect(container.querySelector('[data-countimo-form-mode="full"]')).toBeInTheDocument();
  });

  it("supports LinkSearchInput autocomplete, item auto-hydration, and Roll Converter on Purchase Receipt", async () => {
    const childSchema = makeItemChildSchema("purchase_receipt_item");
    const prSchema = makeRealisticSchema("purchase_receipt", "Penerimaan Barang", "purchase_receipt_item");
    registerSchemaFixture(childSchema);
    registerSchemaFixture(prSchema);

    vi.spyOn(apiClient, "linkSearch").mockImplementation(async (slug) => {
      if (slug === "supplier") {
        return {
          results: [{ value: "SUP-2026-0001", label: "PT Kertas Nusantara", description: "Pemasok" }],
        };
      }
      if (slug === "item") {
        return {
          results: [{ value: "IVO-230-2875", label: "Ivory 230gsm Roll 28.75cm", description: "Barang" }],
        };
      }
      return { results: [] };
    });

    vi.spyOn(apiClient, "getDoc").mockImplementation(async (slug, name) => {
      if (slug === "item" && name === "IVO-230-2875") {
        return {
          name: "IVO-230-2875",
          item_name: "Ivory 230gsm Roll 28.75cm",
          stock_uom: "Kg",
          valuation_rate: "19500",
        };
      }
      return { name };
    });

    const onSave = vi.fn(async () => {});
    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={prSchema}
          initialDoc={{
            company: "PT Nomia Kemasan",
            set_warehouse: "Gudang Bahan Baku",
            items: [{}],
          }}
          isNew={true}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={onSave}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    // No. Surat Jalan Pemasok is surfaced at the top header
    expect(screen.getByText("No. Surat Jalan Pemasok")).toBeInTheDocument();
    const sjInput = container.querySelector('[data-countimo-field="supplier_delivery_note"]') as HTMLInputElement;
    fireEvent.change(sjInput, { target: { value: "SJ-SUP-2026-1102" } });

    // Pick supplier via LinkSearchInput dropdown
    const supInput = container.querySelector('[data-countimo-field="supplier"]') as HTMLInputElement;
    fireEvent.focus(supInput);
    const supOption = await screen.findByRole("option", { name: /PT Kertas Nusantara/i });
    fireEvent.mouseDown(supOption);
    expect(supInput.value).toBe("SUP-2026-0001");

    // Pick item in child table -> auto-hydrates item_name, uom, rate, warehouse
    const itemInput = container.querySelector('[data-countimo-field="items.0.item_code"]') as HTMLInputElement;
    fireEvent.focus(itemInput);
    const itemOption = await screen.findByRole("option", { name: /Ivory 230gsm Roll 28.75cm/i });
    fireEvent.mouseDown(itemOption);

    await waitFor(() => {
      const nameCell = container.querySelector('[data-countimo-field="items.0.item_name"]') as HTMLInputElement;
      expect(nameCell.value).toBe("Ivory 230gsm Roll 28.75cm");
    });

    // Roll converter math check + UI trigger
    expect(computeRollLengthMeters(230, 28.75, 169)).toBeCloseTo(2555.76, 1);
    expect(computeRollWeightKg(230, 28.75, 2555.76)).toBeCloseTo(169.0, 1);

    const calcBtn = container.querySelector('[data-countimo-action="roll_calc_items_0"]') as HTMLButtonElement;
    expect(calcBtn).toBeInTheDocument();
    fireEvent.click(calcBtn);
    expect(screen.getByTestId("roll-converter-panel")).toBeInTheDocument();

    // Sync received_qty when saving Purchase Receipt
    const qtyInput = container.querySelector('[data-countimo-field="items.0.qty"]') as HTMLInputElement;
    fireEvent.change(qtyInput, { target: { value: "169" } });
    fireEvent.click(screen.getByRole("button", { name: /Simpan Draf/i }));
    await waitFor(() => expect(onSave).toHaveBeenCalledTimes(1));
    const saved = (onSave.mock.calls[0] as unknown as [Record<string, unknown>, boolean])[0];
    expect(saved.supplier_delivery_note).toBe("SJ-SUP-2026-1102");
    const savedItems = saved.items as Record<string, unknown>[];
    expect(savedItems[0].received_qty).toBe("169");
    expect(savedItems[0].item_name).toBe("Ivory 230gsm Roll 28.75cm");
    expect(savedItems[0].uom).toBe("Kg");
  });
});
