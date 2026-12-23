import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AuthProvider } from "../auth";
import { MetadataFormView } from "../components/MetadataFormView";
import { MetadataListView } from "../engine/MetadataListView";
import {
  GLOSSARY,
  LruSchemaCache,
  MANIFEST,
  SCHEMA_CACHE_MAX_ENTRIES,
  clearSchemaCache,
  fetchSchema,
  getSchema,
  registerSchemaFixture,
} from "../engine/schemaLoader";
import type { UiDoctypeSchema } from "../engine/types";
import { ThemeProvider } from "../theme/ThemeProvider";
import accountFixture from "./fixtures/account.json";
import flowSettingsFixture from "./fixtures/flow_settings.json";
import salesInvoiceFixture from "./fixtures/sales_invoice.json";
import salesInvoiceItemFixture from "./fixtures/sales_invoice_item.json";

const siSchema = salesInvoiceFixture as unknown as UiDoctypeSchema;
const siItemSchema = salesInvoiceItemFixture as unknown as UiDoctypeSchema;
const flowSchema = flowSettingsFixture as unknown as UiDoctypeSchema;
const accountSchema = accountFixture as unknown as UiDoctypeSchema;

describe("Metadata UI Engine & Lazy LRU Loader (S1B-3)", () => {
  beforeEach(() => {
    clearSchemaCache();
  });

  it("loads 826 DocType manifest entries and full Indonesian glossary (TC-UI-02)", () => {
    expect(MANIFEST).toHaveLength(826);
    expect(GLOSSARY.length).toBeGreaterThanOrEqual(71);
    for (const term of GLOSSARY) {
      expect(term.hint_awam.trim().length).toBeGreaterThan(0);
    }
    for (const requiredKey of [
      "bom",
      "wip",
      "fifo",
      "sku",
      "coa",
      "rfq",
      "pos",
      "routing",
      "coretax",
    ]) {
      expect(GLOSSARY.some((t) => t.glossary_key === requiredKey)).toBe(true);
    }
  });

  it("evicts least-recently-used schemas at capacity 64 and reuses ETag 304 responses", async () => {
    const cache = new LruSchemaCache(SCHEMA_CACHE_MAX_ENTRIES);
    expect(SCHEMA_CACHE_MAX_ENTRIES).toBe(64);

    // Populate 64 schemas
    for (let i = 0; i < 64; i++) {
      cache.set(`dt_${i}`, { ...accountSchema, slug: `dt_${i}`, name: `DT ${i}` }, `"etag-${i}"`);
    }
    expect(cache.size).toBe(64);

    // Touch dt_0 so dt_1 becomes the least-recently-used entry
    expect(cache.get("dt_0")?.etag).toBe('"etag-0"');

    // Insert 65th schema -> dt_1 must be evicted while dt_0 stays cached
    cache.set("dt_64", { ...accountSchema, slug: "dt_64", name: "DT 64" }, '"etag-64"');
    expect(cache.size).toBe(64);
    expect(cache.has("dt_1")).toBe(false);
    expect(cache.has("dt_0")).toBe(true);
    expect(cache.has("dt_64")).toBe(true);

    // Server ETag 304 reuse via fetchSchema
    const fetcher = vi
      .fn()
      .mockResolvedValueOnce({ status: 200, schema: siSchema, etag: '"si-v1"' })
      .mockResolvedValueOnce({ status: 304 });

    const first = await fetchSchema("sales_invoice", fetcher);
    expect(first.slug).toBe("sales_invoice");
    expect(getSchema("sales_invoice")?.label_id).toBe("Faktur Penjualan");

    const second = await fetchSchema("sales_invoice", fetcher);
    expect(second.slug).toBe("sales_invoice");
    expect(fetcher).toHaveBeenNthCalledWith(2, "sales_invoice", '"si-v1"');
  });

  it("renders MetadataFormView with EditableChildGrid, permlevel read-only, and resolve-fetch preview", async () => {
    registerSchemaFixture(siSchema);
    registerSchemaFixture(siItemSchema);
    registerSchemaFixture(flowSchema);
    const taxesStub: UiDoctypeSchema = {
      ...siItemSchema,
      slug: "sales_taxes_and_charges",
      name: "Sales Taxes and Charges",
      label_id: "Pajak Penjualan",
    };
    registerSchemaFixture(taxesStub);

    const resolveFetchMock = vi.fn(async (_dt: string, doc: Record<string, unknown>) => ({
      ...doc,
      customer_name: "PT Sumber Rejeki Jaya",
    }));

    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={siSchema}
          initialDoc={{ items: [{ item_code: "KAYU-01", qty: "2" }] }}
          isNew={true}
          mode="modal"
          saving={false}
          error={null}
          maxWritablePermlevel={0}
          onClose={vi.fn()}
          onSave={vi.fn(async () => {})}
          onAskAi={vi.fn()}
          onResolveFetch={resolveFetchMock}
        />
      </ThemeProvider>,
    );

    expect(screen.getByText("Buat Faktur Penjualan")).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-table="items"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-table="taxes"]')).toBeInTheDocument();

    // permlevel=1 field must be read-only when maxWritablePermlevel=0
    const marginInput = container.querySelector(
      '[data-countimo-field="internal_margin_note"]',
    ) as HTMLInputElement;
    expect(marginInput).toBeDisabled();

    // Changing fetch_from source field triggers resolve-fetch preview
    const custInput = container.querySelector('[data-countimo-field="customer"]') as HTMLInputElement;
    fireEvent.change(custInput, { target: { value: "CUST-001" } });
    await waitFor(() => expect(resolveFetchMock).toHaveBeenCalledTimes(1));
    const custNameInput = container.querySelector(
      '[data-countimo-field="customer_name"]',
    ) as HTMLInputElement;
    await waitFor(() => expect(custNameInput.value).toBe("PT Sumber Rejeki Jaya"));

    // Child table row add
    const addRowBtn = container.querySelector('[data-countimo-action="add_row_items"]') as HTMLButtonElement;
    fireEvent.click(addRowBtn);
    expect(screen.getByText(/Daftar Barang \(2 baris\)/i)).toBeInTheDocument();

    // Render Single (`flow_settings`)
    render(
      <ThemeProvider>
        <MetadataFormView
          schema={flowSchema}
          initialDoc={{ search_provider: "DuckDuckGo" }}
          isNew={false}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={vi.fn(async () => {})}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );
    expect(screen.getByRole("button", { name: /Simpan Pengaturan/i })).toBeInTheDocument();
    await act(async () => {
      await Promise.resolve();
    });
  });

  it("reads currentUser from AuthProvider instead of hardcoding admin@umkm.id in MetadataFormView", () => {
    const userGatedSchema: UiDoctypeSchema = {
      ...accountSchema,
      slug: "user_gated_test",
      tabs: [
        {
          id: "t1",
          label_id: "Utama",
          depends_on: null,
          hidden: false,
          sections: [
            {
              id: "s1",
              label_id: "Utama",
              glossary_key: null,
              depends_on: null,
              hidden: false,
              columns: [
                {
                  id: "c1",
                  fields: [
                    {
                      fieldname: "secret_owner_field",
                      fieldtype: "Data",
                      widget: "text",
                      label_id: "Kolom Pemilik",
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
                      depends_on: {
                        op: "eq",
                        left: { kind: "session_user" },
                        right: { kind: "lit", value: "staf.gudang@umkm.id" },
                      },
                      mandatory_depends_on: null,
                      read_only_depends_on: null,
                    },
                  ],
                },
              ],
            },
          ],
        },
      ],
    };

    const { container } = render(
      <ThemeProvider>
        <AuthProvider
          initialStatus={{
            status: "authenticated",
            principal: {
              auth_account_id: "acc-gudang",
              user_id: "staf.gudang@umkm.id",
              username: "staf_gudang",
              tier: "tier3_staff",
              device_id: "dev-1",
              session_id: "sess-1",
              roles: ["Stock User"],
              module_profile: null,
              allowed_companies: ["PT A"],
              ai_policy: {
                ai_enabled: true,
                ai_mode: "draft_only",
                allowed_llm_providers: ["ollama"],
                max_transaction_amount_ai: "1000000",
                blocked_tools: [],
              },
            },
            access_token: "tok",
            expires_at: "2099-01-01T00:00:00Z",
          }}
        >
          <MetadataFormView
            schema={userGatedSchema}
            initialDoc={{}}
            isNew={true}
            mode="fullscreen"
            saving={false}
            error={null}
            onClose={vi.fn()}
            onSave={vi.fn(async () => {})}
            onAskAi={vi.fn()}
          />
        </AuthProvider>
      </ThemeProvider>,
    );

    expect(
      container.querySelector('[data-countimo-field="secret_owner_field"]'),
    ).toBeInTheDocument();
  });

  it("renders TermHint tooltip and hides Right Insight Card when AI panel opens below 1360px (TC-UI-02/03)", () => {
    const { rerender } = render(
      <ThemeProvider>
        <MetadataListView
          schema={accountSchema}
          rows={[{ name: "1101-Kas", account_name: "Kas Kecil", is_group: false }]}
          total={1}
          loading={false}
          error={null}
          searchQuery=""
          aiOpen={false}
          isNarrowViewport={true}
          onSearchChange={vi.fn()}
          onRefresh={vi.fn()}
          onCreateNew={vi.fn()}
          onOpenRow={vi.fn()}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    expect(screen.getByTestId("right-insight-card")).toBeInTheDocument();
    const hintBtns = screen.getAllByRole("button", {
      name: /Penjelasan istilah Bagan Akun \(COA\)/i,
    });
    expect(hintBtns.length).toBeGreaterThanOrEqual(1);
    fireEvent.click(hintBtns[0]);
    expect(screen.getByRole("tooltip")).toHaveTextContent(/rekening|pos keuangan/i);

    rerender(
      <ThemeProvider>
        <MetadataListView
          schema={accountSchema}
          rows={[{ name: "1101-Kas", account_name: "Kas Kecil", is_group: false }]}
          total={1}
          loading={false}
          error={null}
          searchQuery=""
          aiOpen={true}
          isNarrowViewport={true}
          onSearchChange={vi.fn()}
          onRefresh={vi.fn()}
          onCreateNew={vi.fn()}
          onOpenRow={vi.fn()}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );
    expect(screen.queryByTestId("right-insight-card")).not.toBeInTheDocument();
  });

  it("auto-computes item amount + PPN 11% grand_total and switches footer actions across Draft -> Submitted -> Cancelled", async () => {
    registerSchemaFixture(siSchema);
    registerSchemaFixture({
      ...siItemSchema,
      list_columns: [
        ...siItemSchema.list_columns,
        { fieldname: "amount", label_id: "Nominal", fieldtype: "Currency", glossary_key: null },
      ],
    });
    const taxesStub: UiDoctypeSchema = {
      ...siItemSchema,
      slug: "sales_taxes_and_charges",
      name: "Sales Taxes and Charges",
      label_id: "Pajak Penjualan",
      list_columns: [
        { fieldname: "charge_type", label_id: "Tipe", fieldtype: "Data", glossary_key: null },
        { fieldname: "account_head", label_id: "Akun", fieldtype: "Link", glossary_key: null },
        { fieldname: "rate", label_id: "Tarif", fieldtype: "Percent", glossary_key: null },
        { fieldname: "tax_amount", label_id: "Nominal", fieldtype: "Currency", glossary_key: null },
      ],
    };
    registerSchemaFixture(taxesStub);

    const onSave = vi.fn(async () => {});
    const onCancelDoc = vi.fn(async () => {});
    const onAmendDoc = vi.fn(async () => {});

    const { container, rerender } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={siSchema}
          initialDoc={{
            docstatus: 0,
            items: [{ item_code: "Kopi Bubuk 250g", qty: "3", rate: "0" }],
            taxes: [{ charge_type: "On Net Total", account_head: "PPN Keluaran", rate: "11" }],
          }}
          isNew={true}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={onSave}
          onCancelDoc={onCancelDoc}
          onAmendDoc={onAmendDoc}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    const rateInput = container.querySelector(
      '[data-countimo-field="items.0.rate"]',
    ) as HTMLInputElement;
    fireEvent.change(rateInput, { target: { value: "35000" } });

    const amountInput = container.querySelector(
      '[data-countimo-field="items.0.amount"]',
    ) as HTMLInputElement;
    expect(amountInput.value).toBe("105000.00");

    fireEvent.click(screen.getByRole("button", { name: /Simpan & Submit/i }));
    await waitFor(() => expect(onSave).toHaveBeenCalledTimes(1));
    const savedDoc = (onSave.mock.calls[0] as unknown as [Record<string, unknown>, boolean])[0];
    expect(savedDoc.grand_total).toBe("116550.00");

    // Submitted (docstatus = 1): Simpan Draf hidden, Batalkan Dokumen shown
    rerender(
      <ThemeProvider>
        <MetadataFormView
          schema={siSchema}
          initialDoc={{ name: "SINV-0001", docstatus: 1, items: [] }}
          isNew={false}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={onSave}
          onCancelDoc={onCancelDoc}
          onAmendDoc={onAmendDoc}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );
    expect(screen.queryByRole("button", { name: /Simpan Draf/i })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Simpan & Submit/i })).not.toBeInTheDocument();
    const cancelBtn = screen.getByRole("button", { name: /Batalkan Dokumen/i });
    fireEvent.click(cancelBtn);
    await waitFor(() => expect(onCancelDoc).toHaveBeenCalledTimes(1));

    // Cancelled (docstatus = 2): Buat Revisi (Amend) shown
    rerender(
      <ThemeProvider>
        <MetadataFormView
          schema={siSchema}
          initialDoc={{ name: "SINV-0001", docstatus: 2, items: [] }}
          isNew={false}
          mode="fullscreen"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={onSave}
          onCancelDoc={onCancelDoc}
          onAmendDoc={onAmendDoc}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );
    const amendBtn = screen.getByRole("button", { name: /Buat Revisi \(Amend\)/i });
    fireEvent.click(amendBtn);
    await waitFor(() => expect(onAmendDoc).toHaveBeenCalledTimes(1));
  });
});
