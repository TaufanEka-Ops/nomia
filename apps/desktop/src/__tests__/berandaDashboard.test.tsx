import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BerandaDashboard } from "../components/BerandaDashboard";
import { apiClient } from "../engine/apiClient";
import { ThemeProvider } from "../theme/ThemeProvider";

const LAZY_SLUGS = [
  "purchase_order",
  "supplier",
  "warehouse",
  "stock_entry",
  "material_request",
];

function renderDashboard(onSelectDoctype = vi.fn()) {
  render(
    <ThemeProvider>
      <BerandaDashboard
        manifestCount={12}
        glossaryCount={5}
        manifestItems={[]}
        serverOnline={true}
        onSelectDoctype={onSelectDoctype}
        onOpenCatalog={vi.fn()}
      />
    </ThemeProvider>,
  );
  return onSelectDoctype;
}

function mockDashboardDocs() {
  return vi.spyOn(apiClient, "listDocs").mockImplementation(async (slug: string) => {
    if (slug === "customer") return { items: [], total: 3 } as never;
    if (slug === "sales_invoice") {
      return {
        items: [
          {
            name: "SI-0001",
            customer_name: "Toko Berkah",
            posting_date: "2026-12-20",
            grand_total: "1500000",
            docstatus: 1,
          },
          {
            name: "SI-0002",
            customer_name: "CV Maju",
            posting_date: "2026-12-21",
            grand_total: "500000",
            docstatus: 0,
          },
        ],
        total: 2,
      } as never;
    }
    if (slug === "sales_order") return { items: [], total: 2 } as never;
    if (slug === "item") {
      return {
        items: [
          {
            name: "ITEM-01",
            item_code: "KOPI-01",
            item_name: "Kopi Arabika",
            item_group: "Minuman",
            stock_uom: "Kg",
          },
        ],
        total: 9,
      } as never;
    }
    if (slug === "purchase_invoice") {
      return {
        items: [
          {
            name: "PI-0001",
            supplier_name: "PT Pemasok Jaya",
            posting_date: "2026-12-18",
            grand_total: "750000",
            docstatus: 1,
          },
        ],
        total: 1,
      } as never;
    }
    if (slug === "purchase_order") return { items: [], total: 4 } as never;
    if (slug === "supplier") return { items: [], total: 7 } as never;
    if (slug === "warehouse") return { items: [], total: 2 } as never;
    if (slug === "stock_entry") {
      return {
        items: [
          {
            name: "SE-0001",
            posting_date: "2026-12-22",
            stock_entry_type: "Material Receipt",
            total_qty: "12",
          },
        ],
        total: 3,
      } as never;
    }
    if (slug === "material_request") return { items: [], total: 5 } as never;
    return { items: [], total: 0 } as never;
  });
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("BerandaDashboard tabbed dashboard", () => {
  it("renders all main tabs, keeps Ringkasan as default, and loads only core data initially", async () => {
    const listDocs = mockDashboardDocs();
    renderDashboard();

    expect(screen.getByRole("tab", { name: "Ringkasan" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    expect(screen.getByRole("tab", { name: "Penjualan (Pemasukan)" })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Pembelian (Pengeluaran)" })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Persediaan (Stok)" })).toBeInTheDocument();

    await waitFor(() => {
      expect(listDocs).toHaveBeenCalledWith("customer", "");
      expect(listDocs).toHaveBeenCalledWith("sales_invoice", "");
      expect(listDocs).toHaveBeenCalledWith("purchase_invoice", "");
    });

    const fetchedSlugs = listDocs.mock.calls.map(([slug]) => slug);
    for (const slug of LAZY_SLUGS) {
      expect(fetchedSlugs).not.toContain(slug);
    }

    await waitFor(() => {
      expect(screen.queryByText(/DocType aktif/i)).not.toBeInTheDocument();
    });
  });

  it("shows the Penjualan tab with plain-language KPI cards, table, and CTAs", async () => {
    mockDashboardDocs();
    const onSelectDoctype = renderDashboard();

    fireEvent.click(screen.getByRole("tab", { name: "Penjualan (Pemasukan)" }));

    expect(screen.getByText("Total Penjualan")).toBeInTheDocument();
    expect(screen.getByText("Faktur Lunas / Disubmit")).toBeInTheDocument();
    expect(screen.getByText("Pesanan Berjalan (SO)")).toBeInTheDocument();
    expect(screen.getByText("Pelanggan Aktif")).toBeInTheDocument();
    expect(screen.getByText("Faktur Penjualan Terbaru")).toBeInTheDocument();
    expect(await screen.findByText("Toko Berkah")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /Buat Faktur Penjualan/i }));
    fireEvent.click(screen.getByRole("button", { name: /Buat Pesanan Penjualan/i }));
    expect(onSelectDoctype).toHaveBeenCalledWith("sales_invoice");
    expect(onSelectDoctype).toHaveBeenCalledWith("sales_order");
  });

  it("lazy-loads Pembelian data with allSettled, shows KPIs/chart/table/CTAs, and caches until reload", async () => {
    const listDocs = mockDashboardDocs();
    listDocs.mockImplementation(async (slug: string) => {
      if (slug === "warehouse") throw new Error("403 Forbidden");
      if (slug === "purchase_invoice") {
        return {
          items: [
            {
              name: "PI-0001",
              supplier_name: "PT Pemasok Jaya",
              posting_date: "2026-12-18",
              grand_total: "750000",
              docstatus: 1,
            },
          ],
          total: 1,
        } as never;
      }
      if (slug === "purchase_order") return { items: [], total: 4 } as never;
      if (slug === "supplier") return { items: [], total: 7 } as never;
      if (slug === "stock_entry") return { items: [], total: 3 } as never;
      if (slug === "material_request") return { items: [], total: 5 } as never;
      return { items: [], total: 0 } as never;
    });
    const onSelectDoctype = renderDashboard();

    fireEvent.click(screen.getByRole("tab", { name: "Pembelian (Pengeluaran)" }));

    expect(screen.getByText("Total Pembelian")).toBeInTheDocument();
    expect(screen.getByText("Faktur Beli Disubmit")).toBeInTheDocument();
    expect(screen.getByText("Pesanan Beli (PO)")).toBeInTheDocument();
    expect(screen.getByText("Pemasok Aktif")).toBeInTheDocument();
    expect(screen.getByText("Faktur Pembelian Terbaru")).toBeInTheDocument();
    expect(await screen.findByText("PT Pemasok Jaya")).toBeInTheDocument();

    await waitFor(() => {
      const slugs = listDocs.mock.calls.map(([slug]) => slug);
      expect(slugs).toContain("purchase_order");
      expect(slugs).toContain("supplier");
      expect(slugs).toContain("warehouse");
      expect(slugs).toContain("stock_entry");
      expect(slugs).toContain("material_request");
    });

    // A failed lazy request (403) must not block the rest of the page.
    expect(screen.getByText("PT Pemasok Jaya")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Pembelian (Pengeluaran)" })).toHaveAttribute(
      "aria-selected",
      "true",
    );

    fireEvent.click(screen.getByRole("button", { name: /Buat Pesanan Pembelian/i }));
    fireEvent.click(screen.getByRole("button", { name: /Buat Faktur Pembelian/i }));
    expect(onSelectDoctype).toHaveBeenCalledWith("purchase_order");
    expect(onSelectDoctype).toHaveBeenCalledWith("purchase_invoice");

    const purchaseOrderCalls = () =>
      listDocs.mock.calls.filter(([slug]) => slug === "purchase_order").length;
    const initialCalls = purchaseOrderCalls();
    fireEvent.click(screen.getByRole("tab", { name: "Ringkasan" }));
    fireEvent.click(screen.getByRole("tab", { name: "Pembelian (Pengeluaran)" }));
    expect(purchaseOrderCalls()).toBe(initialCalls);

    fireEvent.click(screen.getByRole("button", { name: /Muat ulang data Beranda/i }));
    await waitFor(() => expect(purchaseOrderCalls()).toBeGreaterThan(initialCalls));
  });

  it("shows Persediaan tab KPIs, item table, stock mutations table, and CTAs", async () => {
    mockDashboardDocs();
    const onSelectDoctype = renderDashboard();

    fireEvent.click(screen.getByRole("tab", { name: "Persediaan (Stok)" }));

    expect(screen.getByText("Total Master Barang")).toBeInTheDocument();
    expect(screen.getByText("Jumlah Gudang")).toBeInTheDocument();
    expect(screen.getByText("Mutasi Stok Terbaru")).toBeInTheDocument();
    expect(screen.getByText("Permintaan Material")).toBeInTheDocument();
    expect(await screen.findByText("Kopi Arabika")).toBeInTheDocument();
    expect(screen.getByText("KOPI-01")).toBeInTheDocument();
    expect(screen.getByText("Minuman")).toBeInTheDocument();
    expect(screen.getByText("Kg")).toBeInTheDocument();
    expect(await screen.findByText("SE-0001")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /Tambah Barang/i }));
    fireEvent.click(screen.getByRole("button", { name: /Catat Mutasi Stok/i }));
    expect(onSelectDoctype).toHaveBeenCalledWith("item");
    expect(onSelectDoctype).toHaveBeenCalledWith("stock_entry");
  });
});
