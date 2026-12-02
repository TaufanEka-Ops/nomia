import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { MetadataFormView } from "../engine/MetadataFormView";
import { MetadataListView } from "../engine/MetadataListView";
import { GLOSSARY, MANIFEST, getSchema } from "../engine/schemaLoader";
import { ThemeProvider } from "../theme/ThemeProvider";

describe("Metadata UI Engine & Botanical Shell (Seam 5)", () => {
  it("loads all 50 generated Spike DocTypes and 71 glossary terms", () => {
    expect(MANIFEST).toHaveLength(50);
    expect(GLOSSARY).toHaveLength(71);
    for (const entry of MANIFEST) {
      const schema = getSchema(entry.slug);
      expect(schema, `schema missing for ${entry.slug}`).toBeDefined();
      expect(schema?.label_id.length).toBeGreaterThan(0);
    }
  });

  it("renders MetadataFormView for sales_invoice with TanStack EditableChildGrid, flow_settings Single, and account Tree", () => {
    const siSchema = getSchema("sales_invoice")!;
    const { container } = render(
      <ThemeProvider>
        <MetadataFormView
          schema={siSchema}
          initialDoc={{ items: [{ item_code: "KAYU-01", qty: "2" }] }}
          isNew={true}
          mode="modal"
          saving={false}
          error={null}
          onClose={vi.fn()}
          onSave={vi.fn(async () => {})}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    expect(screen.getByText("Buat Faktur Penjualan")).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-table="items"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-table="taxes"]')).toBeInTheDocument();
    expect(screen.getByText(/Daftar Barang \(1 baris\)/i)).toBeInTheDocument();
    const addRowBtn = container.querySelector('[data-countimo-action="add_row_items"]') as HTMLButtonElement;
    expect(addRowBtn).toBeInTheDocument();
    fireEvent.click(addRowBtn);
    expect(screen.getByText(/Daftar Barang \(2 baris\)/i)).toBeInTheDocument();

    // Render Single (`flow_settings`)
    const flowSchema = getSchema("flow_settings")!;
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
  });

  it("renders TermHint tooltip from glossary and hides Right Insight Card when AI panel opens below 1360px", () => {
    const accountSchema = getSchema("account")!;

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

    // When AI panel opens on < 1360px viewport, Right Insight Card hides automatically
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
});
