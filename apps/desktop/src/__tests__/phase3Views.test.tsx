import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resolveTabViewKind } from "../App";
import { Phase3AssetsView } from "../components/phase3/Phase3AssetsView";
import { Phase3SubcontractingView } from "../components/phase3/Phase3SubcontractingView";
import { Phase3OperationsView } from "../components/phase3/Phase3OperationsView";
import { Phase3QualityView } from "../components/phase3/Phase3QualityView";
import { Phase3AutomationView } from "../components/phase3/Phase3AutomationView";
import { Phase3MessagingView } from "../components/phase3/Phase3MessagingView";
import { Phase3ContactsView } from "../components/phase3/Phase3ContactsView";
import { Phase3AnalyticsView } from "../components/phase3/Phase3AnalyticsView";
import { Phase3KnowledgeView } from "../components/phase3/Phase3KnowledgeView";
import { clearApiSession } from "../engine/apiClient";
import { NAV_AREAS } from "../shell/navConfig";

function jsonResponse(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function emptyList() {
  return jsonResponse({ items: [], total: 0 });
}

describe("Phase 3 desktop views", () => {
  beforeEach(() => {
    clearApiSession();
    vi.restoreAllMocks();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("routes all Phase 3 navigation tabs to their dedicated views", () => {
    const expected = [
      { area: "aset_tetap", tab: "aset_penyusutan", kind: "assets" },
      { area: "manufaktur", tab: "maklon_subkontrak", kind: "subcontracting" },
      { area: "manufaktur", tab: "mutu_fase3", kind: "quality" },
      { area: "modul_lain", tab: "operasional_fase3", kind: "operations" },
      { area: "modul_lain", tab: "otomasi_fase3", kind: "automation" },
      { area: "modul_lain", tab: "pesan_fase3", kind: "messaging" },
      { area: "modul_lain", tab: "kontak_fase3", kind: "contacts" },
      { area: "modul_lain", tab: "analitik_fase3", kind: "analytics" },
      { area: "modul_lain", tab: "pengetahuan_fase3", kind: "knowledge" },
    ] as const;
    for (const entry of expected) {
      const area = NAV_AREAS.find((item) => item.id === entry.area);
      const tab = area?.tabs.find((item) => item.id === entry.tab);
      expect(tab, `${entry.area}/${entry.tab}`).toBeDefined();
      expect(resolveTabViewKind(tab!)).toBe(entry.kind);
    }
  });

  it("Assets view loads assets and reports, and submits a draft asset", async () => {
    const calls: Array<{ url: string; method: string }> = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input);
        const method = init?.method ?? "GET";
        calls.push({ url, method });
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Aset" }], total: 1 });
        }
        if (url.includes("/api/v1/docs/asset") && method === "GET") {
          return jsonResponse({
            items: [
              {
                name: "AST-1",
                asset_name: "Mesin Produksi",
                status: "Draft",
                docstatus: 0,
                total_asset_cost: "5000000",
              },
            ],
            total: 1,
          });
        }
        if (url.includes("/api/v1/reports/fixed_asset_register/run")) {
          return jsonResponse({
            items: [{ asset: "AST-1", asset_name: "Mesin Produksi", status: "Draft" }],
          });
        }
        if (url.includes("/api/v1/reports/asset_depreciation_ledger/run")) {
          return jsonResponse({ items: [] });
        }
        if (url.includes("/api/v1/docs/asset/AST-1/submit")) {
          return jsonResponse({ voucher_no: "AST-1" });
        }
        return jsonResponse({});
      }),
    );

    render(<Phase3AssetsView />);
    expect(
      await screen.findByRole("heading", { name: /Aset Tetap & Penyusutan/i }),
    ).toBeInTheDocument();
    expect(await screen.findByText("Mesin Produksi")).toBeInTheDocument();
    fireEvent.click(await screen.findByRole("button", { name: "Submit" }));
    await waitFor(() =>
      expect(
        calls.some(
          (call) => call.url.endsWith("/api/v1/docs/asset/AST-1/submit") && call.method === "POST",
        ),
      ).toBe(true),
    );
  });

  it("Subcontracting view validates input and maps a Purchase Order", async () => {
    const calls: Array<{ url: string; method: string; body?: string }> = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input);
        calls.push({ url, method: init?.method ?? "GET", body: init?.body as string | undefined });
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Maklon" }], total: 1 });
        }
        if (url.includes("/api/v1/mappers/make_subcontracting_order_from_purchase_order")) {
          return jsonResponse({ name: "SCO-1" });
        }
        return emptyList();
      }),
    );

    render(<Phase3SubcontractingView />);
    await screen.findByRole("heading", { name: /Maklon & Subkontrak/i });
    fireEvent.click(screen.getByRole("button", { name: "Buat Pesanan Maklon" }));
    expect(await screen.findByRole("alert")).toHaveTextContent(/Purchase Order wajib diisi/i);
    fireEvent.change(screen.getByPlaceholderText("PO-0001"), { target: { value: "PO-1" } });
    fireEvent.click(screen.getByRole("button", { name: "Buat Pesanan Maklon" }));
    await waitFor(() =>
      expect(
        calls.some((call) =>
          call.url.includes("/api/v1/mappers/make_subcontracting_order_from_purchase_order"),
        ),
      ).toBe(true),
    );
  });

  it("Operations view converts a Lead to an Opportunity", async () => {
    const calls: string[] = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        calls.push(url);
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [{ name: "PT Ops" }], total: 1 });
        }
        if (url.includes("/api/v1/mappers/make_opportunity_from_lead")) {
          return jsonResponse({ name: "OPP-1" });
        }
        return emptyList();
      }),
    );
    render(<Phase3OperationsView />);
    await screen.findByRole("heading", { name: /CRM, Proyek, Timesheet/i });
    await waitFor(() => expect(screen.getByDisplayValue("PT Ops")).toBeInTheDocument());
    fireEvent.change(screen.getByPlaceholderText("LEAD-0001"), { target: { value: "LEAD-1" } });
    fireEvent.click(screen.getByRole("button", { name: "Buat Peluang" }));
    await waitFor(() =>
      expect(calls.some((url) => url.includes("/api/v1/mappers/make_opportunity_from_lead"))).toBe(
        true,
      ),
    );
  });

  it("Quality view loads summary and evaluates an inspection", async () => {
    const calls: string[] = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        calls.push(url);
        if (url.endsWith("/api/v1/quality/summary")) {
          return jsonResponse({
            inspections: { Accepted: 1 },
            non_conformances: { Open: 1 },
            actions: { Open: 2 },
            goals_total: 1,
          });
        }
        if (url.endsWith("/api/v1/quality/procedures")) {
          return jsonResponse({ items: [{ name: "QP-1", quality_procedure_name: "Inspeksi" }] });
        }
        if (url.includes("/api/v1/docs/quality_inspection")) {
          return jsonResponse({
            items: [{ name: "QI-1", item_name: "Kopi", status: "Draft" }],
            total: 1,
          });
        }
        if (url.includes("/api/v1/docs/quality_goal")) {
          return jsonResponse({ items: [{ name: "QG-1", goal: "Cacat < 1%" }], total: 1 });
        }
        if (url.endsWith("/api/v1/quality/inspections/QI-1/evaluate")) {
          return jsonResponse({ name: "QI-1", status: "Accepted" });
        }
        return emptyList();
      }),
    );
    render(<Phase3QualityView />);
    await screen.findByRole("heading", { name: /Manajemen Mutu/i });
    fireEvent.click(screen.getByRole("button", { name: "Inspeksi" }));
    expect(await screen.findByText("Kopi")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Evaluasi Pembacaan" }));
    await waitFor(() =>
      expect(calls.some((url) => url.endsWith("/api/v1/quality/inspections/QI-1/evaluate"))).toBe(
        true,
      ),
    );
  });

  it("Automation view drains jobs and loads workflow transitions", async () => {
    const calls: Array<{ url: string; method: string }> = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input);
        const method = init?.method ?? "GET";
        calls.push({ url, method });
        if (url.endsWith("/api/v1/automation/jobs")) {
          return jsonResponse({
            items: [{ name: "JOB-1", method: "x", frequency: "Daily", due: true }],
            total: 1,
          });
        }
        if (url.endsWith("/api/v1/automation/jobs/pending")) {
          return jsonResponse({ items: [], auto_repeats: [], total: 0 });
        }
        if (url.includes("/api/v1/docs/workflow")) {
          return jsonResponse({ items: [], total: 0 });
        }
        if (url.endsWith("/api/v1/automation/jobs/drain")) {
          return jsonResponse({ succeeded: 1, failed: 0, jobs: [] });
        }
        if (url.includes("/api/v1/workflows/sales_order/SO-1/transitions")) {
          return jsonResponse({
            workflow: "WF-1",
            current_state: "Draft",
            transitions: [{ action: "Approve", next_state: "Approved" }],
          });
        }
        return emptyList();
      }),
    );
    render(<Phase3AutomationView />);
    await screen.findByRole("heading", { name: /Workflow & Otomasi/i });
    expect(await screen.findByText("JOB-1")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Jalankan Drain" }));
    await waitFor(() =>
      expect(
        calls.some(
          (call) =>
            call.url.endsWith("/api/v1/automation/jobs/drain") && call.method === "POST",
        ),
      ).toBe(true),
    );
    fireEvent.change(screen.getByPlaceholderText("SO-0001"), { target: { value: "SO-1" } });
    fireEvent.click(screen.getByRole("button", { name: "Periksa Transisi" }));
    expect(await screen.findByRole("button", { name: /Approve → Approved/ })).toBeInTheDocument();
  });

  it("Messaging view flushes the email queue and reports counts", async () => {
    const calls: string[] = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        calls.push(url);
        if (url.endsWith("/api/v1/email/queue")) {
          return jsonResponse({
            items: [{ name: "EQ-1", sender: "a@b.id", status: "Not Sent" }],
            total: 1,
          });
        }
        if (url.endsWith("/api/v1/email/queue/flush")) {
          return jsonResponse({ sent: 2, failed: 0 });
        }
        return emptyList();
      }),
    );
    render(<Phase3MessagingView />);
    await screen.findByRole("heading", { name: /Email, Notifikasi & Webhook/i });
    expect(await screen.findByText("EQ-1")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Flush Antrean" }));
    expect(await screen.findByText(/2 terkirim, 0 gagal/)).toBeInTheDocument();
    expect(calls.some((url) => url.endsWith("/api/v1/email/queue/flush"))).toBe(true);
  });

  it("Contacts view validates upsert and saves a contact", async () => {
    const calls: Array<{ url: string; body?: string }> = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input);
        calls.push({ url, body: init?.body as string | undefined });
        if (url.includes("/api/v1/contacts/search")) {
          return jsonResponse({ items: [], total: 0 });
        }
        if (url.endsWith("/api/v1/contacts/upsert")) {
          return jsonResponse({ name: "CONTACT-1" });
        }
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [], total: 0 });
        }
        return emptyList();
      }),
    );
    render(<Phase3ContactsView />);
    await screen.findByRole("heading", { name: /Kontak, Bulk Update & EDI/i });
    fireEvent.click(screen.getByRole("button", { name: "Simpan Kontak" }));
    expect(await screen.findByRole("alert")).toHaveTextContent(/Nama lengkap atau email/i);
    const inputs = screen.getAllByRole("textbox");
    fireEvent.change(inputs[1], { target: { value: "Andi" } });
    const emailInput = inputs[2];
    fireEvent.change(emailInput, { target: { value: "andi@example.id" } });
    fireEvent.click(screen.getByRole("button", { name: "Simpan Kontak" }));
    await waitFor(() =>
      expect(calls.some((call) => call.url.endsWith("/api/v1/contacts/upsert"))).toBe(true),
    );
  });

  it("Analytics view loads onboarding and completes a step", async () => {
    const calls: string[] = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        calls.push(url);
        if (url.endsWith("/api/v1/onboarding")) {
          return jsonResponse({
            items: [
              {
                name: "ONBOARDING-SETUP",
                title: "Panduan Memulai",
                completed_steps: 0,
                total_steps: 1,
                steps: [
                  {
                    name: "ONBOARDING-SETUP-01",
                    title: "Isi data perusahaan",
                    description: "Lengkapi data",
                    is_complete: false,
                  },
                ],
              },
            ],
            total: 1,
          });
        }
        if (url.includes("/api/v1/onboarding/ONBOARDING-SETUP/steps/ONBOARDING-SETUP-01/complete")) {
          return jsonResponse({ completed_steps: 1, total_steps: 1 });
        }
        if (url.endsWith("/api/v1/docs/company")) {
          return jsonResponse({ items: [], total: 0 });
        }
        return emptyList();
      }),
    );
    render(<Phase3AnalyticsView />);
    await screen.findByRole("heading", { name: /Dashboard, Chart, Number Card/i });
    fireEvent.click(screen.getByRole("button", { name: "Onboarding Modul" }));
    expect(await screen.findByText("Panduan Memulai")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Tandai Selesai" }));
    await waitFor(() =>
      expect(
        calls.some((url) =>
          url.includes("/api/v1/onboarding/ONBOARDING-SETUP/steps/ONBOARDING-SETUP-01/complete"),
        ),
      ).toBe(true),
    );
  });

  it("Knowledge view ingests text and searches knowledge", async () => {
    const calls: Array<{ url: string; method: string }> = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = String(input);
        calls.push({ url, method: init?.method ?? "GET" });
        if (url.endsWith("/api/v1/knowledge-bases")) {
          return jsonResponse({
            items: [{ name: "SOP", title: "SOP UMKM", sources: 1, chunks: 2 }],
            total: 1,
          });
        }
        if (url.endsWith("/api/v1/knowledge-bases/ingest")) {
          return jsonResponse({ knowledge_base: "SOP", chunk_count: 2 });
        }
        if (url.includes("/api/v1/knowledge/search")) {
          return jsonResponse({
            matches: [{ knowledge_base: "SOP", content: "Prosedur retur barang" }],
            total: 1,
          });
        }
        if (url.includes("/api/v1/knowledge-bases/SOP/sources")) {
          return jsonResponse({ items: [], total: 0 });
        }
        return emptyList();
      }),
    );
    render(<Phase3KnowledgeView />);
    await screen.findByRole("heading", { name: /Flow Knowledge Base/i });
    expect(await screen.findByText("SOP UMKM")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Isi Pengetahuan / SOP"), {
      target: { value: "Prosedur retur barang maksimal 7 hari." },
    });
    fireEvent.click(screen.getByRole("button", { name: "Ingest Pengetahuan" }));
    expect(await screen.findByText(/2 potongan disimpan/)).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Kata Kunci"), { target: { value: "retur" } });
    fireEvent.click(screen.getByRole("button", { name: "Cari" }));
    expect(await screen.findByText("Prosedur retur barang")).toBeInTheDocument();
    expect(calls.some((call) => call.url.includes("/api/v1/knowledge/search"))).toBe(true);
  });
});
