import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { MetadataTreeView } from "../components/MetadataTreeView";
import { MetadataListView } from "../engine/MetadataListView";
import type { UiDoctypeSchema } from "../engine/types";
import { NAV_AREAS } from "../shell/navConfig";
import { ThemeProvider } from "../theme/ThemeProvider";
import accountFixture from "./fixtures/account.json";

const accountSchema = accountFixture as unknown as UiDoctypeSchema;

function schemaFor(slug: string, labelId: string): UiDoctypeSchema {
  return {
    ...accountSchema,
    slug,
    name: slug,
    label_id: labelId,
    area_nav: "setelan",
    summary_hint_id: `Ringkasan ${labelId}`,
    glossary_key: null,
  };
}

describe("Pajak & CoreTax navigation and Organisasi tree UX (Wave 3)", () => {
  it("exposes every tax DocType and the tax template dropdown in Pajak & CoreTax", () => {
    const area = NAV_AREAS.find((item) => item.id === "laporan_pajak");
    expect(area).toBeDefined();
    expect(area?.label).toBe("Pajak & CoreTax");

    const tabs = area!.tabs;
    expect(tabs.map((t) => t.label)).toEqual([
      "CoreTax XML",
      "PPN Keluaran",
      "Impor CoreTax / Masukan",
      "Nomor Faktur Pajak (NSFP)",
      "PPh (Potong/Pungut)",
      "Templat & Kategori Pajak",
      "Setelan Pajak ID",
    ]);

    const byLabel = (label: string) => tabs.find((t) => t.label === label)!;
    expect(byLabel("CoreTax XML").slug).toBe("coretax_xml_exporter");
    expect(byLabel("PPN Keluaran").slug).toBe("vat_output_metadata");
    expect(byLabel("Impor CoreTax / Masukan").slug).toBe("coretax_importer");
    expect(byLabel("Nomor Faktur Pajak (NSFP)").slug).toBe("tax_invoice_number");
    expect(byLabel("PPh (Potong/Pungut)").slug).toBe("tax_withholding_category");
    expect(byLabel("Setelan Pajak ID").slug).toBe("indonesia_localisation_settings");

    expect(byLabel("Templat & Kategori Pajak").dropdown).toEqual([
      { label: "Templat Pajak Penjualan", slug: "sales_taxes_and_charges_template" },
      { label: "Templat Pajak Pembelian", slug: "purchase_taxes_and_charges_template" },
      { label: "Templat Pajak Barang", slug: "item_tax_template" },
      { label: "Kategori Pajak", slug: "tax_category" },
    ]);
  });

  it("uses human-friendly employee labels, subtitle, add button, and empty state in MetadataTreeView", () => {
    const onSwitchToList = vi.fn();
    render(
      <ThemeProvider>
        <MetadataTreeView
          schema={schemaFor("employee", "Karyawan")}
          nodes={[]}
          loading={false}
          error={null}
          onRefresh={vi.fn()}
          onOpenNode={vi.fn()}
          onCreateChild={vi.fn(async () => {})}
          onMoveNode={vi.fn(async () => {})}
          onRebuildTree={vi.fn(async () => {})}
          onSwitchToList={onSwitchToList}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    expect(
      screen.getByRole("heading", { name: "Struktur & Daftar Karyawan" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText("Kelola data karyawan dan struktur atasan-bawahan (opsional)."),
    ).toBeInTheDocument();
    const addButton = screen.getByRole("button", { name: /\+ Tambah Karyawan/i });
    expect(addButton).toBeInTheDocument();
    expect(
      screen.getByText(
        "Belum ada data karyawan. Klik '+ Tambah Karyawan' untuk menambahkan karyawan pertama.",
      ),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Pohon Hierarki/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/Tambah Induk Baru/i)).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /Tampilan Daftar/i }));
    expect(onSwitchToList).toHaveBeenCalledTimes(1);

    fireEvent.click(addButton);
    expect(screen.getByText(/Tambah Karyawan Baru/i)).toBeInTheDocument();
  });

  it("uses contextual titles and add buttons for department, account, and cost center trees", () => {
    const cases = [
      {
        slug: "department",
        label: "Departemen",
        title: "Struktur Departemen",
        addButton: "+ Tambah Departemen",
      },
      {
        slug: "account",
        label: "Bagan Akun (COA)",
        title: "Bagan Akun (COA)",
        addButton: "+ Tambah Akun Induk",
      },
      {
        slug: "cost_center",
        label: "Pusat Biaya",
        title: "Pusat Biaya",
        addButton: "+ Tambah Pusat Biaya",
      },
    ];

    for (const c of cases) {
      const { unmount } = render(
        <ThemeProvider>
          <MetadataTreeView
            schema={schemaFor(c.slug, c.label)}
            nodes={[]}
            loading={false}
            error={null}
            onRefresh={vi.fn()}
            onOpenNode={vi.fn()}
            onCreateChild={vi.fn(async () => {})}
            onMoveNode={vi.fn(async () => {})}
            onRebuildTree={vi.fn(async () => {})}
            onAskAi={vi.fn()}
          />
        </ThemeProvider>,
      );
      expect(screen.getByRole("heading", { name: c.title })).toBeInTheDocument();
      expect(screen.getByRole("button", { name: new RegExp(c.addButton.replace("+", "\\+")) })).toBeInTheDocument();
      unmount();
    }
  });

  it("provides the quick Tampilan Struktur toggle in MetadataListView for tree doctypes", () => {
    const onSwitchToTree = vi.fn();
    render(
      <ThemeProvider>
        <MetadataListView
          schema={accountSchema}
          rows={[]}
          total={0}
          loading={false}
          error={null}
          searchQuery=""
          aiOpen={false}
          isNarrowViewport={false}
          onSearchChange={vi.fn()}
          onRefresh={vi.fn()}
          onCreateNew={vi.fn()}
          onOpenRow={vi.fn()}
          onSwitchToTree={onSwitchToTree}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    const button = screen.getByRole("button", { name: /Tampilan Struktur/i });
    fireEvent.click(button);
    expect(onSwitchToTree).toHaveBeenCalledTimes(1);
  });
});
