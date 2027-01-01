import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App, resolveTabViewKind } from "../App";
import { BankReconcileView } from "../components/BankReconcileView";
import {
  addDecimal,
  compareDecimal,
  formatCurrency,
  formatNumber,
  multiplyDecimal,
  percentageDecimal,
  subtractDecimal,
} from "../components/domainViewUtils";
import { ManufacturingProgressView } from "../components/ManufacturingProgressView";
import { PosView } from "../components/PosView";
import { PrintPreview } from "../components/PrintPreview";
import { ReportViewer } from "../components/ReportViewer";
import { apiClient, clearApiSession, configureApiSession } from "../engine/apiClient";
import { AppSidebar } from "../shell/AppSidebar";
import { NAV_AREAS } from "../shell/navConfig";
import { ThemeProvider } from "../theme/ThemeProvider";
import salesInvoiceFixture from "./fixtures/sales_invoice.json";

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

  it("computes money exactly with scaled decimals (3 × 33333.33)", () => {
    expect(multiplyDecimal("3", "33333.33")).toBe("99999.99");
    expect(addDecimal(["99999.99", "0.01"])).toBe("100000.00");
    expect(subtractDecimal("100000", "99999.99")).toBe("0.01");
    expect(compareDecimal("99999.99", "100000")).toBe(-1);
    expect(compareDecimal("100000.00", "100000")).toBe(0);
    expect(compareDecimal("1.001", "1.002")).toBe(-1);
    expect(compareDecimal("0.0001", "0")).toBe(1);
    expect(compareDecimal("-1.005", "-1.0050")).toBe(0);
  });

  it("formats money without a float round-trip", () => {
    expect(formatNumber("9007199254740993")).toBe("9.007.199.254.740.993");
    expect(formatNumber("0.10")).toBe("0,1");
    expect(formatNumber("0.001")).toBe("0,001");
    expect(formatCurrency("0.30")).toBe("Rp 0,30");
    expect(percentageDecimal("20000", "11")).toBe("2200.00");
    expect(percentageDecimal("0.1", "50")).toBe("0.05");
  });

  it("routes each new navigation tab to its domain view kind", () => {
    const expected = [
      { area: "penjualan", tab: "pos", kind: "pos" },
      { area: "penjualan", tab: "cetak", kind: "print" },
      { area: "kas_bank", tab: "rekonsiliasi", kind: "bank_reconcile" },
      { area: "manufaktur", tab: "progres_produksi", kind: "manufacturing" },
      { area: "buku_besar", tab: "laporan_keuangan", kind: "report" },
      { area: "setelan", tab: "model_ai", kind: "llm_settings" },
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

  it("AppSidebar dispatches the report tab from the Buku Besar area", () => {
    const onSelectTab = vi.fn();
    render(
      <ThemeProvider>
        <AppSidebar
          activeArea="buku_besar"
          activeTabId="jurnal"
          activeDoctypeSlug="journal_entry"
          collapsed={false}
          mobileOpen={false}
          onCloseMobile={vi.fn()}
          onSelectArea={vi.fn()}
          onSelectTab={onSelectTab}
        />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Laporan Keuangan" }));
    expect(onSelectTab).toHaveBeenCalledWith(
      "buku_besar",
      expect.objectContaining({ id: "laporan_keuangan", targetType: "report" }),
    );
  });

  it("drives the shell into the POS, print, bank, manufacturing and report views", async () => {
    const principal = {
      auth_account_id: "t0-acc",
      user_id: "Administrator",
      username: "admin_server",
      tier: "tier0_admin_server",
      device_id: "srv-dev",
      session_id: "sess-t0",
      roles: ["Administrator", "System Manager"],
      module_profile: null,
      allowed_companies: [],
      ai_policy: {
        ai_enabled: true,
        ai_mode: "full_with_confirmation",
        allowed_llm_providers: ["ollama"],
        max_transaction_amount_ai: "999999999",
        blocked_tools: [],
      },
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input);
        if (url.endsWith("/api/v1/auth/bootstrap/status")) {
          return jsonResponse({
            locked: true,
            tier0_exists: true,
            setup_token_issued: false,
            is_loopback: true,
            has_proxy_headers: false,
          });
        }
        if (url.endsWith("/api/v1/auth/challenge")) {
          return jsonResponse({
            challenge: "nomia-login:test-nonce",
            purpose: "login",
            expires_in_seconds: 60,
          });
        }
        if (url.endsWith("/api/v1/auth/login")) {
          return jsonResponse({
            principal,
            tokens: { access_token: "jwt-t0", refresh_token: "ref-t0", expires_in_seconds: 900 },
          });
        }
        if (url.endsWith("/api/v1/boot")) {
          return jsonResponse({
            principal,
            manifest: [],
            glossary: [],
            sidebars: [],
            workspaces: [],
            allowed_modules: [],
            kill_switch: { global_disabled: false, disabled_accounts: [], reason: null },
          });
        }
        if (url.includes("/api/v1/meta/doctypes/")) {
          return jsonResponse(salesInvoiceFixture);
        }
        if (url.includes("/api/v1/docs/")) {
          return jsonResponse({ items: [], total: 0 });
        }
        if (url.endsWith("/api/v1/reports")) {
          return jsonResponse({ items: [], total: 0 });
        }
        if (url.includes("/api/v1/reports/")) {
          return jsonResponse({ items: [], total: 0 });
        }
        if (url.endsWith("/api/v1/print/formats")) {
          return jsonResponse({ items: [], total: 0 });
        }
        void init;
        return jsonResponse({});
      }),
    );

    render(<App />);
    await waitFor(() =>
      expect(screen.getByTestId("choose-role-server")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByTestId("choose-role-server"));
    await waitFor(() =>
      expect(screen.getByRole("heading", { name: /Masuk ke Nomia/i })).toBeInTheDocument(),
    );
    fireEvent.change(screen.getByLabelText(/Nama Pengguna/i), {
      target: { value: "admin_server" },
    });
    fireEvent.change(screen.getByLabelText(/Kata Sandi/i), {
      target: { value: "AdminServer!2026" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Masuk$/i }));

    await waitFor(() =>
      expect(document.querySelector('[data-countimo-route="penjualan"]')).toBeInTheDocument(),
    );
    fireEvent.click(document.querySelector('[data-countimo-route="penjualan"]') as HTMLElement);
    await waitFor(() => expect(screen.getByRole("button", { name: "Kasir (POS)" })).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "Kasir (POS)" }));
    expect(await screen.findByRole("heading", { name: "Kasir (POS)" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Cetak Dokumen" }));
    expect(await screen.findByRole("heading", { name: "Cetak Dokumen" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Kas & Bank" }));
    fireEvent.click(await screen.findByRole("button", { name: "Rekonsiliasi Bank" }));
    expect(await screen.findByRole("heading", { name: "Rekonsiliasi Bank" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Manufaktur" }));
    fireEvent.click(await screen.findByRole("button", { name: "Progres Produksi" }));
    expect(await screen.findByRole("heading", { name: "Progres Produksi" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Buku Besar" }));
    fireEvent.click(await screen.findByRole("button", { name: "Laporan Keuangan" }));
    expect(await screen.findByRole("heading", { name: "Laporan Keuangan" })).toBeInTheDocument();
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

  it("ReportViewer totals large decimal strings exactly", async () => {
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
            items: [
              { account: "Kas", debit: "9007199254740993", credit: "0" },
              { account: "Bank", debit: "1", credit: "0" },
            ],
            balanced: false,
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

    expect(
      await screen.findByText("9.007.199.254.740.994"),
    ).toBeInTheDocument();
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
    await screen.findAllByText(/Struk Kasir 80/);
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
      if (url.includes("/api/v1/docs/bank_transaction?") && (init?.method ?? "GET") === "GET") {
        return jsonResponse({ items: [row], total: 1 });
      }
      if (
        url.endsWith("/api/v1/bank-transactions/BTN-1/reconcile") &&
        init?.method === "POST"
      ) {
        return jsonResponse({ ...row, status: "Reconciled" });
      }
      return jsonResponse({}, 404);
    });
    vi.stubGlobal("fetch", fetchMock);

    render(<BankReconcileView />);
    expect(await screen.findByText("Transfer masuk")).toBeInTheDocument();
    expect(screen.getAllByText("Belum Cocok").length).toBeGreaterThan(0);
    expect(screen.getAllByText(/150\.000/).length).toBeGreaterThan(0);
    const listCall = fetchMock.mock.calls.find(([input]) =>
      String(input).includes("/api/v1/docs/bank_transaction?"),
    );
    expect(String(listCall![0])).toContain("limit=200");

    fireEvent.click(screen.getByRole("button", { name: /Tandai Cocok/i }));
    expect(await screen.findByRole("button", { name: /Batalkan Cocok/i })).toBeInTheDocument();
    expect(screen.getAllByText("Cocok").length).toBeGreaterThan(0);

    const reconcileCall = fetchMock.mock.calls.find(
      ([input, init]) =>
        String(input).endsWith("/api/v1/bank-transactions/BTN-1/reconcile") &&
        init?.method === "POST",
    );
    expect(reconcileCall).toBeDefined();
    expect(JSON.parse(String(reconcileCall![1]?.body))).toEqual({ status: "Reconciled" });
  });

  it("BankReconcileView shows an empty state for an empty bank list", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => jsonResponse({ items: [], total: 0 })),
    );
    render(<BankReconcileView />);
    expect(await screen.findByText("Belum ada transaksi bank pada filter ini.")).toBeInTheDocument();
  });

  it("BankReconcileView totals decimal strings exactly", async () => {
    const rows = [
      { name: "BTN-A", status: "Unreconciled", description: "Setoran A", deposit: "0.1", withdrawal: "0" },
      { name: "BTN-B", status: "Unreconciled", description: "Setoran B", deposit: "0.2", withdrawal: "0" },
    ];
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => jsonResponse({ items: rows, total: rows.length })),
    );

    render(<BankReconcileView />);
    expect(await screen.findByText("Setoran A")).toBeInTheDocument();
    expect(screen.getAllByText("Rp 0,30").length).toBeGreaterThanOrEqual(2);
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

  it("ManufacturingProgressView sums quantities and costs exactly", async () => {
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
                work_order: "WO-A",
                production_item: "Meja",
                status: "In Process",
                planned_qty: "0.1",
                produced_qty: "0",
                passed_qty: "0.1",
                rejected_qty: "0",
                pending_qty: "0",
                progress_percent: "100",
                operation_cost: "0.10",
              },
              {
                work_order: "WO-B",
                production_item: "Kursi",
                status: "In Process",
                planned_qty: "0.2",
                produced_qty: "0",
                passed_qty: "0.2",
                rejected_qty: "0",
                pending_qty: "0",
                progress_percent: "100",
                operation_cost: "0.20",
              },
            ],
            total: 2,
          });
        }
        return jsonResponse({}, 404);
      }),
    );

    render(<ManufacturingProgressView />);
    expect(await screen.findByText("WO-A")).toBeInTheDocument();
    expect(screen.getByText(/Qty Rencana/).parentElement).toHaveTextContent("0,3");
    expect(screen.getByText(/Biaya Operasi/).parentElement).toHaveTextContent("Rp 0,30");
  });

  it("ManufacturingProgressView shows an empty state when no work orders match", async () => {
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
            items: [],
            total: 0,
          });
        }
        return jsonResponse({}, 404);
      }),
    );

    render(<ManufacturingProgressView />);
    expect(
      await screen.findByText("Belum ada Perintah Kerja pada filter ini."),
    ).toBeInTheDocument();
  });

  it("ManufacturingProgressView surfaces report errors", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Contoh" }], total: 1 });
        }
        if (url.includes("/api/v1/reports/work_order_progress/run")) {
          return jsonResponse({ error: "Gagal menghitung progres" }, 500);
        }
        return jsonResponse({}, 404);
      }),
    );

    render(<ManufacturingProgressView />);
    expect(await screen.findByRole("alert")).toHaveTextContent("Gagal menghitung progres");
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
            { name: "Piutang", account_name: "Piutang", account_type: "Receivable", root_type: "Asset" },
            { name: "Kas", account_name: "Kas", account_type: "Cash", root_type: "Asset" },
            { name: "Pendapatan", account_name: "Pendapatan", account_type: "Income Account", root_type: "Income" },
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
    fireEvent.change(screen.getByLabelText("Gudang"), { target: { value: "Gudang Utama" } });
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
    expect(body.grand_total).toBe("20000.00");
    expect(body.debit_to).toBe("Piutang");
    expect(body.cash_bank_account).toBe("Kas");
    expect(body.update_stock).toBe(true);
    expect(body.items).toEqual([
      expect.objectContaining({
        item_code: "ITEM-1",
        qty: "1",
        rate: "20000",
        income_account: "Pendapatan",
        warehouse: "Gudang Utama",
      }),
    ]);
    expect(body.payments).toEqual([
      expect.objectContaining({ mode_of_payment: "Cash", account: "Kas", amount: "25000" }),
    ]);
  });

  it("PosView blocks underpayment and retries submit without duplicating the draft", async () => {
    let submitCalls = 0;
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/docs/customer")) {
        return jsonResponse({ items: [{ name: "CUST-1", customer_name: "Toko A" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/account")) {
        return jsonResponse({
          items: [
            { name: "Piutang", account_name: "Piutang", account_type: "Receivable", root_type: "Asset" },
            { name: "Kas", account_name: "Kas", account_type: "Cash", root_type: "Asset" },
            { name: "Pendapatan", account_name: "Pendapatan", account_type: "Income Account", root_type: "Income" },
          ],
          total: 3,
        });
      }
      if (url.endsWith("/api/v1/docs/item")) {
        return jsonResponse({ items: [{ name: "ITEM-1", item_name: "Kopi" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/mode_of_payment")) {
        return jsonResponse({ items: [{ name: "Cash", mode_of_payment: "Cash" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST") {
        return jsonResponse({ name: "POS-RETRY" });
      }
      if (url.endsWith("/api/v1/docs/pos_invoice/POS-RETRY") && init?.method === "PUT") {
        return jsonResponse({ name: "POS-RETRY" });
      }
      if (url.endsWith("/api/v1/pos/invoices/POS-RETRY/submit")) {
        submitCalls += 1;
        if (submitCalls === 1) {
          return jsonResponse({ error: "stok tidak cukup" }, 500);
        }
        return jsonResponse({
          voucher_no: "POS-RETRY",
          grand_total: "20000",
          paid_amount: "20000",
          change_amount: "0",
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
    fireEvent.change(screen.getByLabelText("Gudang"), { target: { value: "Gudang Utama" } });
    fireEvent.change(screen.getByLabelText("Barang"), { target: { value: "ITEM-1" } });
    fireEvent.change(screen.getByLabelText("Harga"), { target: { value: "20000" } });

    // No amount yet: the pay button is blocked instead of creating an underpaid draft.
    expect(screen.getByRole("button", { name: /Buat & Bayar/i })).toBeDisabled();
    fireEvent.change(screen.getByLabelText("Nominal Dibayar"), { target: { value: "20000" } });
    expect(screen.getByRole("button", { name: /Buat & Bayar/i })).toBeEnabled();
    fireEvent.click(screen.getByRole("button", { name: /Buat & Bayar/i }));

    expect(await screen.findByText(/sudah dibuat tetapi gagal dibayar/)).toBeInTheDocument();
    // Edit warehouse before retry and prove updateDoc syncs the draft prior to re-submitting
    fireEvent.change(screen.getByLabelText("Gudang"), { target: { value: "Gudang Cadangan" } });
    const retry = await screen.findByRole("button", { name: /Coba submit lagi \(POS-RETRY\)/i });
    fireEvent.click(retry);

    expect(await screen.findByText(/POS Invoice POS-RETRY berhasil dibayar/)).toBeInTheDocument();
    const createCalls = fetchMock.mock.calls.filter(
      ([input, init]) =>
        String(input).endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST",
    );
    expect(createCalls).toHaveLength(1);
    const updateCalls = fetchMock.mock.calls.filter(
      ([input, init]) =>
        String(input).endsWith("/api/v1/docs/pos_invoice/POS-RETRY") && init?.method === "PUT",
    );
    expect(updateCalls).toHaveLength(1);
    expect(JSON.parse(String(updateCalls[0][1]?.body)).items[0].warehouse).toBe("Gudang Cadangan");
    expect(submitCalls).toBe(2);
  });

  it("PosView can turn off stock update and then does not require a warehouse", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/docs/customer")) {
        return jsonResponse({ items: [{ name: "CUST-1", customer_name: "Toko A" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/account")) {
        return jsonResponse({
          items: [
            { name: "Piutang", account_name: "Piutang", account_type: "Receivable", root_type: "Asset" },
            { name: "Kas", account_name: "Kas", account_type: "Cash", root_type: "Asset" },
            { name: "Pendapatan", account_name: "Pendapatan", account_type: "Income Account", root_type: "Income" },
          ],
          total: 3,
        });
      }
      if (url.endsWith("/api/v1/docs/item")) {
        return jsonResponse({ items: [{ name: "ITEM-1", item_name: "Jasa" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/mode_of_payment")) {
        return jsonResponse({ items: [{ name: "Cash", mode_of_payment: "Cash" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST") {
        return jsonResponse({ name: "POS-JASA" });
      }
      if (url.endsWith("/api/v1/pos/invoices/POS-JASA/submit")) {
        return jsonResponse({
          voucher_no: "POS-JASA",
          grand_total: "50000",
          paid_amount: "50000",
          change_amount: "0",
          gl_entries: 2,
          stock_ledger_entries: 0,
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
    fireEvent.change(screen.getByLabelText("Harga"), { target: { value: "50000" } });
    fireEvent.change(screen.getByLabelText("Nominal Dibayar"), { target: { value: "50000" } });
    fireEvent.click(screen.getByLabelText("Kurangi stok"));
    fireEvent.click(screen.getByRole("button", { name: /Buat & Bayar/i }));

    expect(await screen.findByText(/POS Invoice POS-JASA berhasil dibayar/)).toBeInTheDocument();
    const createCall = fetchMock.mock.calls.find(
      ([input, init]) =>
        String(input).endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST",
    );
    const body = JSON.parse(String(createCall![1]?.body));
    expect(body.update_stock).toBe(false);
    expect(body.items[0].warehouse).toBeUndefined();
  });

  it("PosView supports split payments and sends the change account", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/docs/customer")) {
        return jsonResponse({ items: [{ name: "CUST-1", customer_name: "Toko A" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/account")) {
        return jsonResponse({
          items: [
            { name: "Piutang", account_name: "Piutang", account_type: "Receivable", root_type: "Asset" },
            { name: "Kas", account_name: "Kas", account_type: "Cash", root_type: "Asset" },
            { name: "Pendapatan", account_name: "Pendapatan", account_type: "Income Account", root_type: "Income" },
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
        return jsonResponse({ name: "POS-SPLIT" });
      }
      if (url.endsWith("/api/v1/pos/invoices/POS-SPLIT/submit")) {
        return jsonResponse({
          voucher_no: "POS-SPLIT",
          grand_total: "20000",
          paid_amount: "25000",
          change_amount: "5000",
          gl_entries: 4,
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
    fireEvent.change(screen.getByLabelText("Gudang"), { target: { value: "Gudang Utama" } });
    fireEvent.change(screen.getByLabelText("Barang"), { target: { value: "ITEM-1" } });
    fireEvent.change(screen.getByLabelText("Harga"), { target: { value: "20000" } });
    fireEvent.click(screen.getByRole("button", { name: /Tambah Pembayaran/i }));
    const amounts = await screen.findAllByLabelText("Nominal Dibayar");
    expect(amounts).toHaveLength(2);
    fireEvent.change(amounts[0], { target: { value: "15000" } });
    fireEvent.change(amounts[1], { target: { value: "10000" } });
    fireEvent.click(screen.getByRole("button", { name: /Buat & Bayar/i }));

    expect(await screen.findByText(/POS Invoice POS-SPLIT berhasil dibayar/)).toBeInTheDocument();
    const createCall = fetchMock.mock.calls.find(
      ([input, init]) =>
        String(input).endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST",
    );
    const body = JSON.parse(String(createCall![1]?.body));
    expect(body.payments).toHaveLength(2);
    expect(body.payments[0]).toEqual(
      expect.objectContaining({ mode_of_payment: "Cash", account: "Kas", amount: "15000" }),
    );
    expect(body.payments[1]).toEqual(
      expect.objectContaining({ mode_of_payment: "Cash", account: "Kas", amount: "10000" }),
    );
    expect(body.account_for_change_amount).toBe("Kas");
  });

  it("PosView adds a tax row and includes it in the recomputed total", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/docs/customer")) {
        return jsonResponse({ items: [{ name: "CUST-1", customer_name: "Toko A" }], total: 1 });
      }
      if (url.endsWith("/api/v1/docs/account")) {
        return jsonResponse({
          items: [
            { name: "Piutang", account_name: "Piutang", account_type: "Receivable", root_type: "Asset" },
            { name: "Kas", account_name: "Kas", account_type: "Cash", root_type: "Asset" },
            { name: "Pendapatan", account_name: "Pendapatan", account_type: "Income Account", root_type: "Income" },
            { name: "Pajak", account_name: "Pajak", account_type: "Tax", root_type: "Liability" },
          ],
          total: 4,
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
        return jsonResponse({ name: "POS-TAX" });
      }
      if (url.endsWith("/api/v1/pos/invoices/POS-TAX/submit")) {
        return jsonResponse({
          voucher_no: "POS-TAX",
          grand_total: "22200",
          paid_amount: "22200",
          change_amount: "0",
          gl_entries: 3,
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
    fireEvent.change(screen.getByLabelText("Gudang"), { target: { value: "Gudang Utama" } });
    fireEvent.change(screen.getByLabelText("Barang"), { target: { value: "ITEM-1" } });
    fireEvent.change(screen.getByLabelText("Harga"), { target: { value: "20000" } });
    fireEvent.click(screen.getByRole("button", { name: /Tambah Pajak/i }));
    fireEvent.change(await screen.findByLabelText("Akun Pajak"), { target: { value: "Pajak" } });
    fireEvent.change(screen.getByLabelText("Tarif Pajak (%)"), { target: { value: "11" } });
    expect((await screen.findAllByText(/Rp\s*22\.200/)).length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText("Nominal Dibayar"), { target: { value: "22200" } });
    fireEvent.click(screen.getByRole("button", { name: /Buat & Bayar/i }));

    expect(await screen.findByText(/POS Invoice POS-TAX berhasil dibayar/)).toBeInTheDocument();
    const createCall = fetchMock.mock.calls.find(
      ([input, init]) =>
        String(input).endsWith("/api/v1/docs/pos_invoice") && init?.method === "POST",
    );
    const body = JSON.parse(String(createCall![1]?.body));
    expect(body.grand_total).toBe("22200.00");
    expect(body.taxes).toEqual([
      expect.objectContaining({
        charge_type: "On Net Total",
        account_head: "Pajak",
        rate: "11",
        tax_amount: "2200.00",
      }),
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
