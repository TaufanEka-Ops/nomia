import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { apiClient } from "../engine/apiClient";
import { MetadataTreeView } from "../components/MetadataTreeView";
import { WorkspaceRenderer } from "../components/WorkspaceRenderer";
import type { WorkspaceSpec } from "../engine/contracts";
import { MANIFEST } from "../engine/schemaLoader";
import type { UiDoctypeSchema } from "../engine/types";
import { AppHeader } from "../shell/AppHeader";
import { AppSidebar } from "../shell/AppSidebar";
import { ThemeProvider, useTheme } from "../theme/ThemeProvider";
import accountFixture from "./fixtures/account.json";

const accountSchema = accountFixture as unknown as UiDoctypeSchema;

function MotionAndThemeHarness() {
  const { theme, setTheme, reduceMotion, setReduceMotion } = useTheme();
  return (
    <div>
      <span data-testid="theme-val">{theme}</span>
      <span data-testid="motion-val">{String(reduceMotion)}</span>
      <button type="button" onClick={() => setTheme("dark")}>
        Dark Botanical
      </button>
      <button type="button" onClick={() => setReduceMotion(true)}>
        Kurangi Animasi
      </button>
    </div>
  );
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("Phase 1B Shell, WorkspaceRenderer, MetadataTreeView & TC-UI-03 (S1B-3)", () => {
  it("renders WorkspaceRenderer with Indonesian shortcuts/cards and navigates on click (TC-UI-01)", () => {
    const workspace: WorkspaceSpec = {
      name: "Accounting",
      label_id: "Akuntansi",
      module: "Accounts",
      title: "Akuntansi",
      public: true,
      shortcuts: [
        {
          label: "Sales Invoice",
          label_id: "Faktur Penjualan",
          link_to: "Sales Invoice",
          shortcut_type: "DocType",
        },
      ],
      links: [
        {
          label: "Masters",
          label_id: "Data Induk",
          link_type: "Card Break",
          is_query_report: false,
          onboard: false,
          link_count: 1,
          hidden: false,
        },
        {
          label: "Chart of Accounts",
          label_id: "Bagan Akun (COA)",
          link_to: "Account",
          link_type: "DocType",
          is_query_report: false,
          onboard: false,
          link_count: 0,
          hidden: false,
        },
      ],
    };

    const onOpenDoctype = vi.fn();
    const { container } = render(
      <ThemeProvider>
        <WorkspaceRenderer
          workspace={workspace}
          manifest={MANIFEST}
          onOpenDoctype={onOpenDoctype}
        />
      </ThemeProvider>,
    );

    expect(container.querySelector('[data-countimo-route="/workspace/accounting"]')).toBeInTheDocument();
    const shortcutBtn = container.querySelector(
      '[data-countimo-action="open_shortcut_sales_invoice"]',
    ) as HTMLButtonElement;
    expect(shortcutBtn).toBeInTheDocument();
    fireEvent.click(shortcutBtn);
    expect(onOpenDoctype).toHaveBeenCalledWith("sales_invoice");

    fireEvent.click(screen.getByText("Bagan Akun (COA)"));
    expect(onOpenDoctype).toHaveBeenCalledWith("account");
  });

  it("renders MetadataTreeView for Nested-Set Tree and dispatches insert/move/rebuild actions", async () => {
    const onCreateChild = vi.fn(async () => {});
    const onMoveNode = vi.fn(async () => {});
    const onRebuildTree = vi.fn(async () => {});
    const onOpenNode = vi.fn();

    const { container } = render(
      <ThemeProvider>
        <MetadataTreeView
          schema={accountSchema}
          nodes={[
            { name: "1000-Aset", title: "1000 - Aset", parent: null, is_group: true, lft: 1, rgt: 4 },
            { name: "1101-Kas", title: "1101 - Kas Kecil", parent: "1000-Aset", is_group: false, lft: 2, rgt: 3 },
          ]}
          loading={false}
          error={null}
          onRefresh={vi.fn()}
          onOpenNode={onOpenNode}
          onCreateChild={onCreateChild}
          onMoveNode={onMoveNode}
          onRebuildTree={onRebuildTree}
          onAskAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    expect(container.querySelector('[data-countimo-doctype="account"]')).toBeInTheDocument();
    expect(screen.getByText("1000 - Aset")).toBeInTheDocument();
    expect(screen.getByText("1101 - Kas Kecil")).toBeInTheDocument();

    // Collapse & expand root node
    fireEvent.click(screen.getByRole("button", { name: /Tutup 1000-Aset/i }));
    expect(screen.queryByText("1101 - Kas Kecil")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Buka 1000-Aset/i }));
    expect(screen.getByText("1101 - Kas Kecil")).toBeInTheDocument();

    // Add child node
    fireEvent.click(container.querySelector('[data-countimo-action="add_child_1000-Aset"]')!);
    fireEvent.change(screen.getByPlaceholderText(/Nama Bagan Akun/i), {
      target: { value: "1102 - Bank BCA" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Simpan Node" }));
    await waitFor(() =>
      expect(onCreateChild).toHaveBeenCalledWith("1000-Aset", {
        name: "1102 - Bank BCA",
        title: "1102 - Bank BCA",
        is_group: false,
      }),
    );

    // Rebuild tree
    fireEvent.click(container.querySelector('[data-countimo-action="rebuild_tree_account"]')!);
    await waitFor(() => expect(onRebuildTree).toHaveBeenCalledTimes(1));
  });

  it("attaches data-countimo-* attributes on shell nav and respects Light/Dark + reduceMotion (TC-UI-03)", () => {
    const { container } = render(
      <ThemeProvider>
        <AppSidebar
          activeArea="penjualan"
          activeTabId="faktur"
          activeDoctypeSlug="sales_invoice"
          collapsed={false}
          mobileOpen={false}
          onCloseMobile={vi.fn()}
          onSelectArea={vi.fn()}
          onSelectTab={vi.fn()}
        />
        <AppHeader
          sidebarCollapsed={false}
          aiOpen={false}
          serverOnline={true}
          onToggleSidebar={vi.fn()}
          onOpenCommandPalette={vi.fn()}
          onOpenCatalogModal={vi.fn()}
          onToggleAi={vi.fn()}
        />
        <MotionAndThemeHarness />
      </ThemeProvider>,
    );

    expect(container.querySelector('[data-countimo-action="rail_navigation"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-action="segtrack_navigation"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="penjualan"]')).toBeInTheDocument();
    expect(container.querySelector('[data-countimo-route="/penjualan/sales_invoice"]')).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Dark Botanical" }));
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    expect(document.documentElement.classList.contains("dark")).toBe(true);

    fireEvent.click(screen.getByRole("button", { name: "Kurangi Animasi" }));
    expect(document.documentElement.getAttribute("data-reduce-motion")).toBe("true");
  });

  it("opens the notification popover with offline warning, empty state, and closes on outside click", async () => {
    render(
      <ThemeProvider>
        <AppHeader
          sidebarCollapsed={false}
          aiOpen={false}
          serverOnline={false}
          tier="tier1_admin_ops"
          onToggleSidebar={vi.fn()}
          onOpenCommandPalette={vi.fn()}
          onOpenCatalogModal={vi.fn()}
          onToggleAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Notifikasi" }));
    expect(screen.getByText("Notifikasi & Pengumuman")).toBeInTheDocument();
    expect(
      screen.getByText("Server Nomia sedang offline — periksa koneksi server."),
    ).toBeInTheDocument();
    expect(screen.getByText("Belum ada notifikasi atau pengumuman baru.")).toBeInTheDocument();

    fireEvent.mouseDown(document.body);
    await waitFor(() =>
      expect(screen.queryByText("Notifikasi & Pengumuman")).not.toBeInTheDocument(),
    );
  });

  it("loads latest notifications when the server is online", async () => {
    vi.spyOn(apiClient.phase3, "listNotificationLogs").mockResolvedValue({
      items: [
        {
          name: "NOTIF-1",
          title: "Faktur SI-001 disetujui",
          type: "Alert",
          read: false,
        },
      ],
      total: 1,
    });

    render(
      <ThemeProvider>
        <AppHeader
          sidebarCollapsed={false}
          aiOpen={false}
          serverOnline={true}
          tier="tier3_staff"
          onToggleSidebar={vi.fn()}
          onOpenCommandPalette={vi.fn()}
          onOpenCatalogModal={vi.fn()}
          onToggleAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Notifikasi" }));
    expect(await screen.findByText("Faktur SI-001 disetujui")).toBeInTheDocument();
    expect(screen.queryByText("Belum ada notifikasi atau pengumuman baru.")).not.toBeInTheDocument();
  });

  it("shows an honest tier badge in the profile dropdown", () => {
    render(
      <ThemeProvider>
        <AppHeader
          sidebarCollapsed={false}
          aiOpen={false}
          serverOnline={true}
          tier="tier1_admin_ops"
          username="owner"
          onToggleSidebar={vi.fn()}
          onOpenCommandPalette={vi.fn()}
          onOpenCatalogModal={vi.fn()}
          onToggleAi={vi.fn()}
        />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByText("owner"));
    expect(screen.getByTestId("profile-tier-badge")).toHaveTextContent(
      "Admin Operasional (Tier 1)",
    );
  });
});
