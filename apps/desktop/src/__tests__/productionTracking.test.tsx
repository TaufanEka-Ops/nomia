import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ProductionTrackingView } from "../components/ProductionTrackingView";
import { clearApiSession } from "../engine/apiClient";

function jsonResponse(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

const STAGE_PRODUKSI = {
  id: "stage-produksi",
  name: "Produksi",
  sort_order: 1,
  sub_processes: ["Potong", "Jahit"],
  head_user_id: "kepala@toko.id",
  head_role: "Kepala Produksi",
};

const STAGE_QC = {
  id: "stage-qc",
  name: "QC",
  sort_order: 2,
  sub_processes: ["Inspeksi"],
  head_user_id: null,
  head_role: null,
};

function makeOrder(overrides: Record<string, unknown> = {}) {
  return {
    id: "trk-1",
    queue_no: 1,
    order_no: "SO-001",
    spk_no: "WO-001",
    spk_issued: false,
    customer_name: "CV Maju",
    product_name: "Kaos",
    qty: "100",
    uom: "Pcs",
    due_date: "2026-12-31",
    steps_json: [
      {
        stage_id: "stage-produksi",
        stage_name: "Produksi",
        selected_subprocesses: ["Potong"],
        active_subprocess: null,
        status: "disiapkan",
        note: "",
      },
      {
        stage_id: "stage-qc",
        stage_name: "QC",
        selected_subprocesses: ["Inspeksi"],
        active_subprocess: null,
        status: "berjalan",
        note: "",
      },
    ],
    current_stage_id: "stage-produksi",
    current_stage_name: "Produksi",
    current_subprocess: null,
    status: "disiapkan",
    status_note: "",
    issue_alert: false,
    pending_update_json: null,
    pending_stage_id: null,
    pending_by: null,
    pending_at: null,
    created_at: "2026-12-24T10:00:00Z",
    updated_at: "2026-12-24T10:00:00Z",
    ...overrides,
  };
}

function makeSummary(orders: Array<Record<string, unknown>>) {
  const summary = {
    total: orders.length,
    disiapkan: 0,
    berjalan: 0,
    selesai: 0,
    terkendala: 0,
    pending_confirmation: 0,
  };
  for (const order of orders) {
    const status = String(order.status);
    if (status === "disiapkan") summary.disiapkan += 1;
    else if (status === "berjalan") summary.berjalan += 1;
    else if (status === "selesai") summary.selesai += 1;
    else if (status === "terkendala") summary.terkendala += 1;
    if (order.pending_update_json) summary.pending_confirmation += 1;
  }
  return summary;
}

function stubTrackingFetch(options: {
  stages?: unknown[];
  orders?: Array<Record<string, unknown>>;
  calls?: Array<{ url: string; method: string; body: unknown }>;
  onUpdate?: () => unknown;
}) {
  const stages = options.stages ?? [];
  const orders = options.orders ?? [];
  const calls = options.calls ?? [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      const method = init?.method ?? "GET";
      const rawBody = typeof init?.body === "string" ? init.body : null;
      let body: unknown = null;
      if (rawBody) {
        try {
          body = JSON.parse(rawBody);
        } catch {
          body = rawBody;
        }
      }
      calls.push({ url, method, body });

      if (url.includes("/api/v1/production-tracking/stages") && method === "GET") {
        return jsonResponse({ items: stages, total: stages.length });
      }
      if (url.includes("/api/v1/production-tracking/templates") && method === "GET") {
        return jsonResponse({ items: [], total: 0 });
      }
      if (url.includes("/api/v1/production-tracking/orders") && method === "GET") {
        return jsonResponse({
          items: orders,
          total: orders.length,
          summary: makeSummary(orders),
        });
      }
      if (url.includes("/api/v1/production-tracking/orders/") && url.endsWith("/updates")) {
        return jsonResponse(
          options.onUpdate?.() ?? {
            item: orders[0],
            auto_confirmed: true,
            requires_confirmation: false,
          },
        );
      }
      if (url.includes("/api/v1/production-tracking/orders/") && url.endsWith("/confirm")) {
        return jsonResponse({ item: { ...orders[0], pending_update_json: null }, decision: "approve" });
      }
      return jsonResponse({});
    }),
  );
  return calls;
}

describe("ProductionTrackingView", () => {
  beforeEach(() => {
    clearApiSession();
    vi.restoreAllMocks();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("shows a clean empty state with the manage stages button when master stages are empty", async () => {
    const calls = stubTrackingFetch({ stages: [], orders: [] });

    render(<ProductionTrackingView />);

    expect(await screen.findByTestId("production-empty-state")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /Atur Divisi & Tahapan Kerja/i }),
    ).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Tracking Produksi" })).toBeInTheDocument();

    const urls = calls.map((call) => call.url);
    expect(urls.some((url) => url.endsWith("/api/v1/production-tracking/stages"))).toBe(true);
    expect(urls.some((url) => url.endsWith("/api/v1/production-tracking/orders"))).toBe(true);
    expect(urls.some((url) => url.endsWith("/api/v1/production-tracking/templates"))).toBe(true);
  });

  it("auto-renders the visual stepper from steps_json including sub-processes and status colors", async () => {
    stubTrackingFetch({
      stages: [STAGE_PRODUKSI, STAGE_QC],
      orders: [makeOrder()],
    });

    render(<ProductionTrackingView />);

    expect(await screen.findByTestId("production-stepper")).toBeInTheDocument();
    const step0 = screen.getByTestId("production-step-0");
    const step1 = screen.getByTestId("production-step-1");
    expect(step0).toHaveAttribute("data-status", "disiapkan");
    expect(step0).toHaveTextContent("Produksi");
    expect(step0).toHaveTextContent("Sub-proses: Potong");
    expect(step1).toHaveAttribute("data-status", "berjalan");
    expect(step1).toHaveTextContent("QC");
    expect(screen.getByTestId("production-note-trk-1")).toHaveTextContent(
      /Belum ada keterangan/i,
    );
  });

  it("requires a note when submitting status terkendala", async () => {
    const calls = stubTrackingFetch({
      stages: [STAGE_PRODUKSI, STAGE_QC],
      orders: [makeOrder()],
    });

    render(<ProductionTrackingView />);
    fireEvent.click(await screen.findByTestId("production-update-trk-1"));

    expect(await screen.findByTestId("production-update-modal")).toBeInTheDocument();
    fireEvent.change(screen.getByTestId("production-update-status-select"), {
      target: { value: "terkendala" },
    });
    fireEvent.click(screen.getByTestId("production-update-submit-btn"));

    expect(
      await screen.findByText("Keterangan wajib diisi jika status Terkendala."),
    ).toBeInTheDocument();
    expect(
      calls.filter((call) => call.url.endsWith("/updates") && call.method === "POST"),
    ).toHaveLength(0);

    fireEvent.change(screen.getByTestId("production-update-note-input"), {
      target: { value: "Bahan baku belum datang" },
    });
    fireEvent.click(screen.getByTestId("production-update-submit-btn"));

    await waitFor(() => {
      const updateCall = calls.find(
        (call) => call.url.endsWith("/updates") && call.method === "POST",
      );
      expect(updateCall).toBeDefined();
      expect(updateCall?.body).toMatchObject({
        stage_id: "stage-produksi",
        stage_name: "Produksi",
        status: "terkendala",
        note: "Bahan baku belum datang",
      });
    });
  });

  it("shows pending confirmation and lets the division head confirm the update", async () => {
    const pendingOrder = makeOrder({
      status_note: "Butuh approval",
      pending_update_json: {
        stage_id: "stage-produksi",
        stage_name: "Produksi",
        status: "berjalan",
        note: "Proses berjalan",
        steps_json: [],
      },
      pending_stage_id: "stage-produksi",
      pending_by: "operator@toko.id",
      pending_at: "2026-12-24T11:00:00Z",
    });
    const calls = stubTrackingFetch({
      stages: [STAGE_PRODUKSI, STAGE_QC],
      orders: [pendingOrder],
    });

    render(<ProductionTrackingView />);

    expect(await screen.findByTestId("production-pending-trk-1")).toBeInTheDocument();
    expect(screen.getByTestId("production-pending-trk-1")).toHaveTextContent(
      /Menunggu Konfirmasi Kepala Produksi/i,
    );
    const confirmButton = screen.getByTestId("production-confirm-trk-1");
    expect(confirmButton).toHaveTextContent("Konfirmasi");
    expect(screen.getByTestId("production-reject-trk-1")).toHaveTextContent("Tolak");

    fireEvent.click(confirmButton);

    await waitFor(() => {
      const confirmCall = calls.find(
        (call) =>
          call.url.endsWith("/api/v1/production-tracking/orders/trk-1/confirm") &&
          call.method === "POST",
      );
      expect(confirmCall).toBeDefined();
      expect(confirmCall?.body).toMatchObject({ decision: "approve" });
    });
  });
});
