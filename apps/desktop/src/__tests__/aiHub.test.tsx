import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AiHubView } from "../ai/AiHubView";
import { apiClient } from "../engine/apiClient";
import { NAV_AREAS } from "../shell/navConfig";

afterEach(() => {
  vi.restoreAllMocks();
});

describe("AiHubView (Phase 1 & Phase 2)", () => {
  it("removes the 4 legacy dropdown sub-items from Setelan -> Model & AI", () => {
    const setelan = NAV_AREAS.find((a) => a.id === "setelan");
    const modelAi = setelan?.tabs.find((t) => t.id === "model_ai");
    expect(modelAi).toBeTruthy();
    expect(modelAi?.dropdown).toBeUndefined();
  });

  it("renders Skills & Tools tab and Brain/Memory Knowledge Graph with Hermes review", async () => {
    vi.spyOn(apiClient.agentHub, "listSkills").mockResolvedValue({
      items: [
        {
          id: "skill-1",
          slug: "akuntansi-psak",
          name: "Akuntansi & Pembukuan PSAK",
          category: "keuangan",
          summary: "Cek Debit/Kredit",
          content_md: "# PSAK",
          enabled: true,
          is_builtin: true,
          tags: ["akuntansi"],
          updated_at: "2026-12-24T00:00:00Z",
        },
      ],
      total: 1,
    });
    vi.spyOn(apiClient.agentHub, "listMcp").mockResolvedValue({
      items: [
        {
          id: "mcp-countimo-server",
          name: "Countimo MCP Server (Lokal)",
          direction: "server",
          transport: "streamable_http",
          endpoint_or_cmd: "http://127.0.0.1:8443/api/v1/mcp",
          args: [],
          description: "Endpoint MCP Countimo",
          enabled: true,
          status: "ready",
          last_checked_at: null,
          last_error: null,
        },
      ],
      total: 1,
    });
    vi.spyOn(apiClient.agentHub, "listTools").mockResolvedValue({
      tools: [],
      cli_apis: [],
    });
    vi.spyOn(apiClient.agentHub, "listMemories").mockResolvedValue({
      items: [
        {
          id: "mem-1",
          title: "Termin NET 30",
          layer: "company_rule",
          content: "Faktur B2B selalu NET 30",
          status: "pending_review",
          source_session: "s1",
          tags: ["penjualan"],
          created_by: "budi",
          reviewed_by: null,
          updated_at: "2026-12-24T00:00:00Z",
        },
      ],
      total: 1,
      pending_review: 1,
    });
    vi.spyOn(apiClient.agentHub, "getGraph").mockResolvedValue({
      nodes: [
        { id: "skill-1", label: "Akuntansi", kind: "skill", group: "keuangan", active: true },
        { id: "mem-1", label: "Termin NET 30", kind: "memory", group: "company_rule", status: "pending_review", active: false },
      ],
      edges: [{ source: "skill-1", target: "mem-1", relation: "guides" }],
    });
    vi.spyOn(apiClient.agentHub, "listLogs").mockResolvedValue({ items: [], total: 0 });
    const updateSpy = vi.spyOn(apiClient.agentHub, "updateMemory").mockResolvedValue({
      item: {
        id: "mem-1",
        title: "Termin NET 30",
        layer: "company_rule",
        content: "Faktur B2B selalu NET 30",
        status: "approved",
        source_session: "s1",
        tags: ["penjualan"],
        created_by: "budi",
        reviewed_by: "admin",
        updated_at: "2026-12-24T00:00:00Z",
      },
    });

    const { container } = render(<AiHubView />);

    fireEvent.click(screen.getByRole("button", { name: /Skills & Tools/i }));
    await waitFor(() => expect(screen.getByText("Akuntansi & Pembukuan PSAK")).toBeTruthy());
    expect(screen.getByText("Countimo MCP Server (Lokal)")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Brain \/ Memory/i }));
    await waitFor(() => expect(container.querySelector("[data-countimo-knowledge-graph]")).toBeTruthy());
    expect(screen.getAllByText("Termin NET 30").length).toBeGreaterThan(0);

    fireEvent.click(screen.getByRole("button", { name: /Setujui/i }));
    await waitFor(() => expect(updateSpy).toHaveBeenCalledWith("mem-1", { status: "approved" }));
  });
});
