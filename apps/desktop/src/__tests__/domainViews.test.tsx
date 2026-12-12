import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resolveTabViewKind } from "../App";
import { BankReconcileView } from "../components/BankReconcileView";
import { ManufacturingProgressView } from "../components/ManufacturingProgressView";
import { PosView } from "../components/PosView";
import { PrintPreview } from "../components/PrintPreview";
import { ReportViewer } from "../components/ReportViewer";
import { apiClient, clearApiSession, configureApiSession } from "../engine/apiClient";
import { NAV_AREAS } from "../shell/navConfig";
import { TopSegTrack } from "../shell/TopSegTrack";
import { ThemeProvider } from "../theme/ThemeProvider";

function jsonResponse(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function pdfResponse(): Response {
  return new Response(new Blob(["%PDF-1.4"], { type: "application/pdf" }), {
    status: 200,
    headers: { "Content-Type": "application/pdf" },
  });
}

describe("Domain desktop views (P4)", () => {
  const createObjectURL = vi.fn(() => "blob:mock-pdf");
  const revokeObjectURL = vi.fn();

  beforeEach(() => {
    clearApiSession();
    vi.restoreAllMocks();
    createObjectURL.mockClear();
    revokeObjectURL.mockClear();
    Object.defineProperty(URL, "createObjectURL", {
      value: createObjectURL,
      writable: true,
      configurable: true,
    });
    Object.defineProperty(URL, "revokeObjectURL", {
      value: revokeObjectURL,
      writable: true,
      configurable: true,
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("routes each new navigation tab to its domain view kind", () => {
    const expected = [
      { area: "penjualan", tab: "pos", kind: "pos" },
      { area: "penjualan", tab: "cetak", kind: "print" },
      { area: "kas_bank", tab: "rekonsiliasi", kind: "bank_reconcile" },
      { area: "manufaktur", tab: "progres_produksi", kind: "manufacturing" },
      { area: "buku_besar", tab: "laporan_keuangan", kind: "report" },
    ] as const;

    for (const entry of expected) {
      const area = NAV_AREAS.find((item) => item.id === entry.area);
      expect(area, entry.area).toBeDefined();
      const tab = area!.tabs.find((item) => item.id === entry.tab);
      expect(tab, `${entry.area}/${entry.tab}`).toBeDefined();
      expect(resolveTabViewKind(tab!)).toBe(entry.kind);
    }

    // Existing view kinds keep their routing.
    expect(resolveTabViewKind({ id: "x", label: "X", targetType: "doctype" })).toBe("doctype");
    expect(resolveTabViewKind({ id: "x", label: "X", targetType: "overview" })).toBe("overview");
    expect(resolveTabViewKind({ id: "x", label: "X", targetType: "experience" })).toBe(
      "experience",
    );
  });

  it("TopSegTrack dispatches the report tab from the Buku Besar area", () => {
    const onSelectTab = vi.fn();
    const area = NAV_AREAS.find((item) => item.id === "buku_besar")!;
    render(
      <ThemeProvider>
        <TopSegTrack
          area={area}
          activeTabId="jurnal"
          activeDoctypeSlug="journal_entry"
          aiOpen={false}
          serverOnline={true}
          onSelectTab={onSelectTab}
          onOpenCommandPalette={vi.fn()}
          onOpenCatalogModal={vi.fn()}
          onToggleAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Laporan Keuangan" }));
    expect(onSelectTab).toHaveBeenCalledWith(
      expect.objectContaining({ id: "laporan_keuangan", targetType: "report" }),
    );
  });

  it("ReportViewer loads the catalog, runs a report, and renders rows with totals", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL, _init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/reports")) {
        return jsonResponse({
          items: [
            { id: "trial_balance", label: "Neraca Saldo", available: true },
            { id: "profit_and_loss", label: "Laba Rugi", available: true },
          ],
          total: 2,
        });
      }
      if (url.endsWith("/api/v1/docs/company")) {
        return jsonResponse({ items: [{ name: "PT Contoh" }], total: 1 });
      }
      if (url.includes("/api/v1/reports/trial_balance/run")) {
        return jsonResponse({
          report: "trial_balance",
          company: "PT Contoh",
          items: [{ account: "Kas", debit: "1000", credit: "0", balance: "1000" }],
          total_debit: "1000",
          total_credit: "0",
          balanced: false,
        });
      }
      return jsonResponse({}, 404);
    });
    vi.stubGlobal("fetch", fetchMock);

    const { container } = render(<ReportViewer />);
    await waitFor(() =>
      expect(screen.getByRole("option", { name: "Neraca Saldo" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: /Jalankan Laporan/i }));

    expect(await screen.findByText("Kas")).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-table="report"]')).toBeInTheDocument();
    expect(screen.getAllByText("1.000").length).toBeGreaterThan(0);
    expect(screen.getByText("Total Debit")).toBeInTheDocument();

    const runCall = fetchMock.mock.calls.find(([input]) =>
      String(input).includes("/api/v1/reports/trial_balance/run"),
    );
    expect(runCall).toBeDefined();
    expect(String(runCall![1]?.body)).toContain('"company":"PT Contoh"');
  });

  it("ReportViewer shows the empty state when the report has no rows", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        if (url.endsWith("/api/v1/reports")) {
          return jsonResponse({
            items: [{ id: "trial_balance", label: "Neraca Saldo", available: true }],
            total: 1,
          });
        }
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Contoh" }], total: 1 });
        }
        if (url.includes("/api/v1/reports/trial_balance/run")) {
          return jsonResponse({
            report: "trial_balance",
            company: "PT Contoh",
            items: [],
            total_debit: "0",
            total_credit: "0",
            balanced: true,
          });
        }
        return jsonResponse({}, 404);
      }),
    );

    render(<ReportViewer />);
    await waitFor(() =>
      expect(screen.getByRole("option", { name: "Neraca Saldo" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: /Jalankan Laporan/i }));
    expect(await screen.findByText("Tidak ada baris data untuk filter ini.")).toBeInTheDocument();
  });

  it("ReportViewer surfaces server errors", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        if (url.endsWith("/api/v1/reports")) {
          return jsonResponse({
            items: [{ id: "general_ledger", label: "Buku Besar", available: true }],
            total: 1,
          });
        }
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Contoh" }], total: 1 });
        }
        if (url.includes("/api/v1/reports/general_ledger/run")) {
          return jsonResponse({ error: "Laporan gagal dihitung" }, 500);
        }
        return jsonResponse({}, 404);
      }),
    );

    render(<ReportViewer />);
    await waitFor(() =>
      expect(screen.getByRole("option", { name: "Buku Besar" })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: /Jalankan Laporan/i }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Laporan gagal dihitung");
  });

  it("PrintPreview builds the POS receipt URL with the selected paper and renders the blob", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
      const url = String(input);
      if (url.endsWith("/api/v1/print/formats")) {
        return jsonResponse({
          items: [
            {
              name: "Struk Kasir 80",
              doc_type: "POS Invoice",
              paper_size: "80mm",
              standard: "1",
              disabled: false,
            },
          ],
          total: 1,
        });
      }
      if (url.includes("/api/v1/print/pos_invoice/POS-0001/pdf")) {
        return pdfResponse();
      }
      return jsonResponse({}, 404);
    });
    vi.stubGlobal("fetch", fetchMock);

    const { container } = render(<PrintPreview />);
    await screen.findByText(/Struk Kasir 80/);
    fireEvent.change(screen.getByLabelText("Nomor Dokumen"), {
      target: { value: "POS-0001" },
    });
    fireEvent.change(screen.getByLabelText("Ukuran Kertas"), { target: { value: "58" } });
    fireEvent.click(screen.getByRole("button", { name: /Muat Pratinjau PDF/i }));

    await waitFor(() =>
      expect(container.querySelector("[data-countimo-print-preview]")).toBeInTheDocument(),
    );
    const called = fetchMock.mock.calls.some(([input]) =>
      String(input).endsWith("/api/v1/print/pos_invoice/POS-0001/pdf?paper=58"),
    );
    expect(called).toBe(true);
    expect(createObjectURL).toHaveBeenCalledWith(expect.any(Blob));

    // A 404 is surfaced in Indonesian instead of crashing the preview.
    fetchMock.mockImplementation(async () => jsonResponse({ error: "tidak ditemukan" }, 404));
    fireEvent.click(screen.getByRole("button", { name: /Muat Pratinjau PDF/i }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Dokumen tidak ditemukan");
  });

  it("BankReconcileView lists transactions, totals them, and marks one matched", async () => {
    const row = {
      name: "BTN-1",
      date: "2026-12-01",
      status: "Unreconciled",
      bank_account: "BCA Operasional",
      deposit: "150000",
      withdrawal: "0",
      description: "Transfer masuk",
      reference_number: "REF-1",
    };
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/docs/bank_transaction") && (init?.method ?? "GET") === "GET") {
        return jsonResponse({ items: [row], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/bank_transaction/BTN-1") && init?.method === "PUT") {
        return jsonResponse({ ...row, status: "Reconciled" });
      }
      return jsonResponse({}, 404);
    });
    vi.stubGlobal("fetch", fetchMock);

    render(<BankReconcileView />);
    expect(await screen.findByText("Transfer masuk")).toBeInTheDocument();
    expect(screen.getAllByText("Belum Cocok").length).toBeGreaterThan(0);
    expect(screen.getAllByText(/150\.000/).length).toBeGreaterThan(0);

    fireEvent.click(screen.getByRole("button", { name: /Tandai Cocok/i }));
    expect(await screen.findByRole("button", { name: /Batalkan Cocok/i })).toBeInTheDocument();
    expect(screen.getAllByText("Cocok").length).toBeGreaterThan(0);

    const putCall = fetchMock.mock.calls.find(([, init]) => init?.method === "PUT");
    expect(putCall).toBeDefined();
    expect(JSON.parse(String(putCall![1]?.body))).toEqual({ status: "Reconciled" });
  });

  it("BankReconcileView shows an empty state for an empty bank list", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => jsonResponse({ items: [], total: 0 })),
    );
    render(<BankReconcileView />);
    expect(await screen.findByText("Belum ada transaksi bank pada filter ini.")).toBeInTheDocument();
  });

  it("ManufacturingProgressView renders work-order progress rows", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Contoh" }], total: 1 });
        }
        if (url.includes("/api/v1/reports/work_order_progress/run")) {
          return jsonResponse({
            report: "work_order_progress",
            company: "PT Contoh",
            items: [
              {
                work_order: "WO-0001",
                production_item: "Meja Kayu",
                status: "In Process",
                planned_qty: "10",
                produced_qty: "4",
                passed_qty: "6",
                rejected_qty: "0",
                pending_qty: "4",
                progress_percent: "60",
                operation_cost: "120000",
              },
            ],
            total: 1,
          });
        }
        return jsonResponse({}, 404);
      }),
    );

    render(<ManufacturingProgressView />);
    expect(await screen.findByText("WO-0001")).toBeInTheDocument();
    expect(screen.getByText(/Lolos 6 \/ Rencana 10/)).toBeInTheDocument();
    expect(screen.getByRole("progressbar", { name: "Progres WO-0001" })).toHaveAttribute(
      "aria-valuenow",
      "60",
    );
    expect(screen.getByText(/Progres total 60%/)).toBeInTheDocument();
  });

  it("PosView creates and submits a POS invoice, then shows the change", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/docs/customer")) {
        return jsonResponse({ items: [{ name: "CUST-1", customer_name: "Toko A" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/account")) {
        return jsonResponse({
          items: [
            { name: "Kas", account_name: "Kas" },
            { name: "Piutang", account_name: "Piutang" },
            { name: "Pendapatan", account_name: "Pendapatan" },
          ],
          total: 3,
        });
      }
      if (url.endsWith("/api/v1/docs/item")) {
        return jsonResponse({ items: [{ name: "ITEM-1", item_name: "Kopi" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/mode_of_payment")) {
        return jsonResponse({
          items: [{ name: "Cash", mode_of_payment: "Cash" }],
          total: 1,
        });
      }
      if (url.endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST") {
        return jsonResponse({ name: "POS-0001" });
      }
      if (url.endsWith("/api/v1/pos/invoices/POS-0001/submit")) {
        return jsonResponse({
          voucher_no: "POS-0001",
          grand_total: "20000",
          paid_amount: "25000",
          change_amount: "5000",
          gl_entries: 2,
          stock_ledger_entries: 1,
          repost_queued: 0,
        });
      }
      return jsonResponse({}, 404);
    });
    vi.stubGlobal("fetch", fetchMock);

    render(<PosView />);
    await waitFor(() =>
      expect((screen.getByLabelText("Pelanggan") as HTMLSelectElement).value).toBe("CUST-1"),
    );

    fireEvent.change(screen.getByPlaceholderText("Nama perusahaan"), {
      target: { value: "PT Contoh" },
    });
    fireEvent.change(screen.getByLabelText("Barang"), { target: { value: "ITEM-1" } });
    fireEvent.change(screen.getByLabelText("Harga"), { target: { value: "20000" } });
    fireEvent.change(screen.getByLabelText("Nominal Dibayar"), { target: { value: "25000" } });
    fireEvent.click(screen.getByRole("button", { name: /Buat & Bayar/i }));

    expect(await screen.findByText(/POS Invoice POS-0001 berhasil dibayar/)).toBeInTheDocument();
    expect(screen.getAllByText(/Rp\s*5\.000/).length).toBeGreaterThan(0);

    const createCall = fetchMock.mock.calls.find(
      ([input, init]) => String(input).endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST",
    );
    expect(createCall).toBeDefined();
    const body = JSON.parse(String(createCall![1]?.body));
    expect(body.company).toBe("PT Contoh");
    expect(body.customer).toBe("CUST-1");
    expect(body.grand_total).toBe(20000);
    expect(body.items).toEqual([
      expect.objectContaining({ item_code: "ITEM-1", qty: 1, rate: 20000 }),
    ]);
    expect(body.payments).toEqual([
      expect.objectContaining({ mode_of_payment: "Cash", amount: 25000 }),
    ]);
  });

  it("keeps the cached schema when metadata answers 304 (stale-schema case)", async () => {
    configureApiSession({ accessToken: "jwt-meta", refreshToken: null });
    const fetchMock = vi.fn(async (_input: RequestInfo | URL, _init?: RequestInit) =>
      new Response(null, { status: 304 }),
    );
    vi.stubGlobal("fetch", fetchMock);

    const result = await apiClient.getMetaDoctype("sales_invoice", '"etag-1"');
    expect(result).toEqual({ status: 304 });
    const headers = fetchMock.mock.calls[0][1]?.headers as Record<string, string>;
    expect(headers["If-None-Match"]).toBe('"etag-1"');
  });
});
