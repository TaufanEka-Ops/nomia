import { Suspense, lazy, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { CheckCircle2, Layers, X } from "lucide-react";
import { SemanticActionRegistry } from "./ai/SemanticActionRegistry";
import {
  AuthProvider,
  BootstrapWizard,
  ClientConfigSyncOverlay,
  LoginView,
  SetupRoleWizard,
  getStoredDeviceProfile,
  getStoredMachineRole,
  setStoredMachineRole,
  useAuth,
  type MachineRole,
} from "./auth";
import { MetadataFormView } from "./components/MetadataFormView";
import { MetadataTreeView } from "./components/MetadataTreeView";
import { WorkspaceRenderer } from "./components/WorkspaceRenderer";
import { UpdaterPanel } from "./components/UpdaterPanel";

const AdminServerConsole = lazy(() =>
  import("./admin-server").then((m) => ({ default: m.AdminServerConsole })),
);
const AiHubView = lazy(() =>
  import("./ai/AiHubView").then((m) => ({ default: m.AiHubView })),
);
const ReportViewer = lazy(() =>
  import("./components/ReportViewer").then((m) => ({ default: m.ReportViewer })),
);
const PrintPreview = lazy(() =>
  import("./components/PrintPreview").then((m) => ({ default: m.PrintPreview })),
);
const PrintFormatDesigner = lazy(() =>
  import("./components/PrintFormatDesigner").then((m) => ({ default: m.PrintFormatDesigner })),
);
const BankReconcileView = lazy(() =>
  import("./components/BankReconcileView").then((m) => ({ default: m.BankReconcileView })),
);
const ManufacturingProgressView = lazy(() =>
  import("./components/ManufacturingProgressView").then((m) => ({ default: m.ManufacturingProgressView })),
);
const ProductionTrackingView = lazy(() =>
  import("./components/ProductionTrackingView").then((m) => ({ default: m.ProductionTrackingView })),
);
const PosView = lazy(() =>
  import("./components/PosView").then((m) => ({ default: m.PosView })),
);
const CompanySetupStudio = lazy(() =>
  import("./components/CompanySetupStudio").then((m) => ({ default: m.CompanySetupStudio })),
);
const Phase3AssetsView = lazy(() =>
  import("./components/phase3/Phase3AssetsView").then((m) => ({ default: m.Phase3AssetsView })),
);
const Phase3SubcontractingView = lazy(() =>
  import("./components/phase3/Phase3SubcontractingView").then((m) => ({ default: m.Phase3SubcontractingView })),
);
const Phase3OperationsView = lazy(() =>
  import("./components/phase3/Phase3OperationsView").then((m) => ({ default: m.Phase3OperationsView })),
);
const Phase3QualityView = lazy(() =>
  import("./components/phase3/Phase3QualityView").then((m) => ({ default: m.Phase3QualityView })),
);
const Phase3AutomationView = lazy(() =>
  import("./components/phase3/Phase3AutomationView").then((m) => ({ default: m.Phase3AutomationView })),
);
const Phase3MessagingView = lazy(() =>
  import("./components/phase3/Phase3MessagingView").then((m) => ({ default: m.Phase3MessagingView })),
);
const Phase3ContactsView = lazy(() =>
  import("./components/phase3/Phase3ContactsView").then((m) => ({ default: m.Phase3ContactsView })),
);
const Phase3AnalyticsView = lazy(() =>
  import("./components/phase3/Phase3AnalyticsView").then((m) => ({ default: m.Phase3AnalyticsView })),
);
const Phase3KnowledgeView = lazy(() =>
  import("./components/phase3/Phase3KnowledgeView").then((m) => ({ default: m.Phase3KnowledgeView })),
);
import {
  ApiHttpError,
  apiClient,
  getApiAccessToken,
  resolveBaseUrl,
  type TreeNodeItem,
} from "./engine/apiClient";
import type { BootPayload, PreparedChallenge, UiAction, WorkspaceSpec } from "./engine/contracts";
import { MetadataListView } from "./engine/MetadataListView";
import { GLOSSARY, MANIFEST, fetchSchema, getSchema } from "./engine/schemaLoader";
import type { AreaNavId, OpenDocChip, UiDoctypeSchema } from "./engine/types";
import {
  AiPanelOverlay,
  type AiPanelTurnResult,
  type AiSendTurnOptions,
} from "./shell/AiPanelOverlay";
import { AppHeader } from "./shell/AppHeader";
import { AppSidebar, CountimoLogoMark } from "./shell/AppSidebar";
import { CommandPalette } from "./shell/CommandPalette";
import { DocTabRow } from "./shell/DocTabRow";
import { NAV_AREAS, type NavSubTab } from "./shell/navConfig";
import { BerandaDashboard } from "./components/BerandaDashboard";
import { FeedbackModal } from "./components/FeedbackModal";
import { ThemeProvider, useTheme } from "./theme/ThemeProvider";
import { PAGE_TRANSITION } from "./theme/motion";

interface ActiveFormState {
  slug: string;
  docName: string; // "__new__" when creating
  initialDoc: Record<string, unknown>;
  mode: "modal" | "fullscreen";
}

export type ShellViewKind =
  | "doctype"
  | "overview"
  | "experience"
  | "llm_settings"
  | "admin_server"
  | "report"
  | "print"
  | "print_designer"
  | "bank_reconcile"
  | "manufacturing"
  | "production_tracking"
  | "pos"
  | "assets"
  | "subcontracting"
  | "operations"
  | "quality"
  | "automation"
  | "messaging"
  | "contacts"
  | "analytics"
  | "knowledge"
  | "company_setup";

/** Maps a navigation tab to the shell view that renders it. */
export function resolveTabViewKind(tab: NavSubTab): ShellViewKind {
  switch (tab.targetType) {
    case "overview":
      return "overview";
    case "experience":
      return "experience";
    case "llm_settings":
      return "llm_settings";
    case "report":
      return "report";
    case "print":
      return "print";
    case "print_designer":
      return "print_designer";
    case "bank_reconcile":
      return "bank_reconcile";
    case "manufacturing":
      return "manufacturing";
    case "production_tracking":
      return "production_tracking";
    case "pos":
      return "pos";
    case "assets":
      return "assets";
    case "subcontracting":
      return "subcontracting";
    case "operations":
      return "operations";
    case "quality":
      return "quality";
    case "automation":
      return "automation";
    case "messaging":
      return "messaging";
    case "contacts":
      return "contacts";
    case "analytics":
      return "analytics";
    case "knowledge":
      return "knowledge";
    case "company_setup":
      return "company_setup";
    default:
      return "doctype";
  }
}

export const AREA_WORKSPACES: Record<AreaNavId, string[]> = {
  beranda: ["Home"],
  penjualan: ["Selling", "CRM", "Invoicing"],
  pembelian: ["Buying"],
  persediaan: ["Stock"],
  manufaktur: ["Manufacturing", "Quality"],
  kas_bank: ["Payments"],
  buku_besar: ["Accounting", "Financial Reports"],
  aset_tetap: ["Assets"],
  laporan_pajak: [
    "Indonesia CoreTax",
    "Indonesia Localisation",
    "Taxes and Charges",
  ],
  modul_lain: [
    "Projects",
    "Support",
    "Integrations",
    "Flow",
    "Automation",
    "Email",
    "Printing",
    "Build",
  ],
  setelan: ["System", "Users", "ERPNext Settings"],
};

function ExperienceSettingsView() {
  const {
    theme,
    setTheme,
    density,
    setDensity,
    reduceMotion,
    setReduceMotion,
    beginnerGuideMode,
    setBeginnerGuideMode,
  } = useTheme();

  return (
    <div className="space-y-6 max-w-3xl">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="m-0 text-[24px] font-semibold tracking-tight text-gray-900 dark:text-white/90">
            Pengaturan Tampilan &amp; Pengalaman
          </h1>
          <p className="m-0 mt-1 text-[13.5px] text-gray-500 dark:text-gray-400">
            Atur tema terang/gelap, kepadatan tipografi, dan optimasi animasi antarmuka Glassmorphism Nomia.
          </p>
        </div>
        <nav aria-label="breadcrumb" className="text-[13px] text-gray-500 dark:text-gray-400">
          Setelan <span className="mx-1.5 text-gray-300 dark:text-gray-600">&gt;</span>
          <span className="text-gray-800 dark:text-gray-200 font-medium">Experience</span>
        </nav>
      </div>

      <div className="nomia-glass-panel rounded-[24px] divide-y divide-black/[0.06] dark:divide-white/[0.08]">
        <div className="flex flex-wrap items-center justify-between gap-4 p-5 md:p-6">
          <div>
            <div className="font-semibold text-[14.5px] text-gray-900 dark:text-white">Tema Warna Antarmuka</div>
            <div className="text-[13px] text-gray-500 dark:text-gray-400 mt-0.5">
              Pilih Mode Terang (Mist Alabaster Glass) atau Mode Gelap (Deep Fjord Slate Glass) untuk kenyamanan mata.
            </div>
          </div>
          <div className="inline-flex p-1 rounded-lg bg-gray-100 dark:bg-gray-800 border border-gray-200/70 dark:border-gray-700/60 gap-1">
            {(["light", "dark"] as const).map((t) => (
              <button
                key={t}
                type="button"
                onClick={() => setTheme(t)}
                className={`px-3.5 py-1.5 rounded-md border-0 text-[13px] font-medium cursor-pointer transition-all ${
                  theme === t
                    ? "bg-white dark:bg-gray-900 text-brand-600 dark:text-brand-400 shadow-xs"
                    : "bg-transparent text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-white"
                }`}
              >
                {t === "light" ? "Mode Terang" : "Mode Gelap"}
              </button>
            ))}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-4 p-5 md:p-6">
          <div>
            <div className="font-semibold text-[14.5px] text-gray-900 dark:text-white">Kepadatan Tipografi</div>
            <div className="text-[13px] text-gray-500 dark:text-gray-400 mt-0.5">
              Pilih &ldquo;Nyaman&rdquo; (14px) untuk keterbacaan harian atau &ldquo;Ringkas&rdquo; (12.5px) untuk tabel padat.
            </div>
          </div>
          <div className="inline-flex p-1 rounded-lg bg-gray-100 dark:bg-gray-800 border border-gray-200/70 dark:border-gray-700/60 gap-1">
            {(["comfortable", "compact"] as const).map((d) => (
              <button
                key={d}
                type="button"
                onClick={() => setDensity(d)}
                className={`px-3.5 py-1.5 rounded-md border-0 text-[13px] font-medium cursor-pointer transition-all ${
                  density === d
                    ? "bg-white dark:bg-gray-900 text-brand-600 dark:text-brand-400 shadow-xs"
                    : "bg-transparent text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-white"
                }`}
              >
                {d === "comfortable" ? "Nyaman" : "Ringkas"}
              </button>
            ))}
          </div>
        </div>

        <label className="flex items-center justify-between gap-4 p-5 md:p-6 cursor-pointer">
          <div>
            <div className="font-semibold text-[14.5px] text-gray-900 dark:text-white">Kurangi Animasi (PC Spek Ringan)</div>
            <div className="text-[13px] text-gray-500 dark:text-gray-400 mt-0.5">
              Mematikan transisi gerak agar antarmuka berjalan seinstan mungkin.
            </div>
          </div>
          <input
            type="checkbox"
            checked={reduceMotion}
            onChange={(e) => setReduceMotion(e.target.checked)}
            className="w-4 h-4 accent-[#2E6B9E] dark:accent-[#7CC4FA] cursor-pointer"
          />
        </label>

        <label className="flex items-center justify-between gap-4 p-5 md:p-6 cursor-pointer">
          <div>
            <div className="font-semibold text-[14.5px] text-gray-900 dark:text-white">Mode Panduan Pemula</div>
            <div className="text-[13px] text-gray-500 dark:text-gray-400 mt-0.5">
              Menampilkan ikon bantuan (?) dan penjelasan ramah awam di setiap istilah akuntansi/pajak.
            </div>
          </div>
          <input
            type="checkbox"
            checked={beginnerGuideMode}
            onChange={(e) => setBeginnerGuideMode(e.target.checked)}
            className="w-4 h-4 accent-[#2E6B9E] dark:accent-[#7CC4FA] cursor-pointer"
          />
        </label>
      </div>

      <UpdaterPanel />
    </div>
  );
}

function OverviewWorkspace({
  areaLabel,
  manifestCount,
  glossaryCount,
  manifestItems,
  onSelectDoctype,
}: {
  areaLabel: string;
  manifestCount: number;
  glossaryCount: number;
  manifestItems: typeof MANIFEST;
  onSelectDoctype: (slug: string) => void;
}) {
  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
            {areaLabel === "Beranda" ? "Ringkasan Operasional Nomia" : areaLabel}
          </h1>
          <p className="m-0 mt-0.5" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
            Platform Metadata &amp; Generator Penuh: {manifestCount} DocType aktif dimuat dinamis (lazy LRU) dengan PostgreSQL 16 RLS.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        {[
          { label: "DocType Aktif", val: `${manifestCount}`, note: "Lazy loader LRU 64" },
          { label: "Tabel Fisik & Virtual", val: "760 + 62 + 4", note: "Migrasi 31 modul" },
          { label: "Kamus Istilah Awam", val: `${glossaryCount}`, note: "4 posisi hint aktif" },
          { label: "Desain Antarmuka", val: "Glassmorphism", note: "Mode Terang & Gelap" },
        ].map((card) => (
          <div key={card.label} className="countimo-card p-4">
            <div style={{ fontSize: "var(--fs-hint)", color: "var(--text-muted)" }}>
              {card.label}
            </div>
            <div className="tabular-nums font-semibold mt-0.5" style={{ fontSize: "var(--fs-kpi)" }}>
              {card.val}
            </div>
            <div className="text-[11px] mt-1" style={{ color: "var(--accent-emerald)" }}>
              {card.note}
            </div>
          </div>
        ))}
      </div>

      <div className="countimo-card p-4 space-y-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 font-semibold text-[14px]">
            <Layers size={16} style={{ color: "var(--accent-emerald)" }} />
            <span>Akses Cepat Modul Prioritas</span>
          </div>
          <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
            Klik kartu mana saja untuk membuka List &amp; Form UI
          </span>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2.5">
          {manifestItems.slice(0, 18).map((item) => (
            <button
              key={item.slug}
              type="button"
              onClick={() => onSelectDoctype(item.slug)}
              className="text-left p-3 rounded-[12px] cursor-pointer transition-colors hover:bg-[var(--bg-subtle)]"
              style={{
                backgroundColor: "var(--bg-surface)",
                border: "1px solid var(--border-default)",
              }}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="font-semibold text-[13px]" style={{ color: "var(--text-primary)" }}>
                  {item.label_id}
                </span>
                <span
                  className="px-2 py-0.5 rounded-full text-[10px] font-semibold"
                  style={{
                    backgroundColor: "var(--accent-emerald-soft)",
                    color: "var(--accent-emerald)",
                  }}
                >
                  {item.kind}
                </span>
              </div>
              <div className="text-[11px] mt-1" style={{ color: "var(--text-muted)" }}>
                {item.name} • {item.field_count} field
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}

export function CountimoShell({
  onBootSynced,
}: {
  onBootSynced?: (boot: BootPayload | null) => void;
} = {}) {
  const { session, logout } = useAuth();
  const onBootSyncedRef = useRef(onBootSynced);
  onBootSyncedRef.current = onBootSynced;
  const [activeAreaId, setActiveAreaId] = useState<AreaNavId>("beranda");
  const [activeTabId, setActiveTabId] = useState<string>("dasbor");
  const [activeDoctypeSlug, setActiveDoctypeSlug] = useState<string | null>(null);
  const [viewKind, setViewKind] = useState<ShellViewKind>("overview");
  const [treeMode, setTreeMode] = useState(false);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  const [bootPayload, setBootPayload] = useState<BootPayload | null>(null);
  const [loadedSchemas, setLoadedSchemas] = useState<Record<string, UiDoctypeSchema>>({});

  const [rows, setRows] = useState<Record<string, unknown>[]>([]);
  const [total, setTotal] = useState(0);
  const [treeNodes, setTreeNodes] = useState<TreeNodeItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [listError, setListError] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [listOffset, setListOffset] = useState(0);
  const listReqSeqRef = useRef(0);
  const [catalogQuery, setCatalogQuery] = useState("");
  const [serverOnline, setServerOnline] = useState<boolean | null>(null);

  const [activeForm, setActiveForm] = useState<ActiveFormState | null>(null);
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [chips, setChips] = useState<OpenDocChip[]>([]);
  const [activeChipKey, setActiveChipKey] = useState<string | null>(null);

  const [commandOpen, setCommandOpen] = useState(false);
  const [catalogOpen, setCatalogOpen] = useState(false);
  const [feedbackOpen, setFeedbackOpen] = useState(false);
  const [aiOpen, setAiOpen] = useState(false);
  const [selectedWorkspaceName, setSelectedWorkspaceName] = useState<string | null>(null);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const [viewportWidth, setViewportWidth] = useState<number>(() =>
    typeof window !== "undefined" ? window.innerWidth : 1440,
  );
  const aiSessionIdRef = useRef<string | null>(null);
  const isTier0 = session.principal?.tier === "tier0_admin_server";

  useEffect(() => {
    let rafId = 0;
    const onResize = () => {
      if (rafId) return;
      rafId = window.requestAnimationFrame(() => {
        rafId = 0;
        setViewportWidth(window.innerWidth);
      });
    };
    window.addEventListener("resize", onResize, { passive: true });
    return () => {
      window.removeEventListener("resize", onResize);
      if (rafId) window.cancelAnimationFrame(rafId);
    };
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCommandOpen((v) => !v);
      } else if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "a") {
        e.preventDefault();
        setAiOpen((v) => !v);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const refreshBoot = useCallback(async (): Promise<BootPayload | null> => {
    try {
      const boot = await apiClient.getBoot();
      setBootPayload(boot);
      setServerOnline(true);
      onBootSyncedRef.current?.(boot);
      return boot;
    } catch {
      try {
        await apiClient.checkHealth();
        setServerOnline(true);
      } catch {
        setServerOnline(false);
      }
      onBootSyncedRef.current?.(null);
      return null;
    }
  }, []);

  useEffect(() => {
    void refreshBoot();
  }, [refreshBoot]);

  const companyBlueprint = bootPayload?.company_blueprint ?? null;

  const activeManifest = useMemo(
    () => bootPayload?.manifest ?? MANIFEST,
    [bootPayload],
  );
  const activeGlossary = useMemo(
    () => bootPayload?.glossary ?? GLOSSARY,
    [bootPayload],
  );
  const activeWorkspaces = useMemo<WorkspaceSpec[]>(
    () => bootPayload?.workspaces ?? [],
    [bootPayload],
  );

  const currentArea = useMemo(
    () => NAV_AREAS.find((a) => a.id === activeAreaId) ?? NAV_AREAS[0],
    [activeAreaId],
  );

  const ensureSchema = useCallback(async (slug: string): Promise<UiDoctypeSchema | undefined> => {
    const cached = getSchema(slug);
    if (cached) {
      setLoadedSchemas((prev) => (prev[slug] === cached ? prev : { ...prev, [slug]: cached }));
      return cached;
    }
    try {
      const fetched = await fetchSchema(slug);
      setLoadedSchemas((prev) => ({ ...prev, [slug]: fetched }));
      return fetched;
    } catch (err) {
      setListError(err instanceof Error ? err.message : `Gagal memuat skema ${slug}`);
      return undefined;
    }
  }, []);

  useEffect(() => {
    if (viewKind === "doctype" && activeDoctypeSlug) {
      void ensureSchema(activeDoctypeSlug);
    }
  }, [viewKind, activeDoctypeSlug, ensureSchema]);

  const currentSchema = useMemo(
    () =>
      activeDoctypeSlug
        ? (loadedSchemas[activeDoctypeSlug] ?? getSchema(activeDoctypeSlug))
        : undefined,
    [activeDoctypeSlug, loadedSchemas],
  );

  const fetchList = useCallback(async (slug: string, q: string, offset = 0) => {
    const seq = ++listReqSeqRef.current;
    setLoading(true);
    setListError(null);
    try {
      const res = await apiClient.listDocs(slug, q, 50, offset);
      if (seq !== listReqSeqRef.current) return;
      setRows(res.items);
      setTotal(res.total);
      setServerOnline(true);
    } catch (err) {
      if (seq !== listReqSeqRef.current) return;
      setRows([]);
      setTotal(0);
      if (!(err instanceof ApiHttpError)) {
        setServerOnline(false);
      } else {
        setServerOnline(true);
      }
      setListError(err instanceof Error ? err.message : "Gagal menghubungi server");
    } finally {
      if (seq === listReqSeqRef.current) setLoading(false);
    }
  }, []);

  const fetchTree = useCallback(async (slug: string) => {
    setLoading(true);
    setListError(null);
    try {
      const res = await apiClient.getTree(slug);
      setTreeNodes(res.nodes);
      setServerOnline(true);
    } catch (err) {
      setTreeNodes([]);
      setListError(err instanceof Error ? err.message : "Gagal memuat pohon hierarki");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (viewKind !== "doctype" || !activeDoctypeSlug) return;
    if (treeMode && currentSchema?.kind === "tree") {
      void fetchTree(activeDoctypeSlug);
      return;
    }
    const delay = searchQuery.trim() ? 180 : 0;
    const timer = window.setTimeout(() => {
      void fetchList(activeDoctypeSlug, searchQuery, listOffset);
    }, delay);
    return () => window.clearTimeout(timer);
  }, [viewKind, activeDoctypeSlug, searchQuery, listOffset, treeMode, currentSchema?.kind, fetchList, fetchTree]);

  const navigateToDoctype = useCallback(
    (slug: string) => {
      const entry = activeManifest.find((m) => m.slug === slug);
      if (entry) {
        setActiveAreaId(entry.area_nav);
        const area = NAV_AREAS.find((a) => a.id === entry.area_nav);
        const matchedTab = area?.tabs.find(
          (t) => t.slug === slug || t.dropdown?.some((d) => d.slug === slug),
        );
        if (matchedTab) {
          setActiveTabId(matchedTab.id);
        }
      }
      setActiveDoctypeSlug(slug);
      setTreeMode(entry?.kind === "tree");
      setViewKind("doctype");
      setActiveForm(null);
      setActiveChipKey(null);
      setSearchQuery("");
      setListOffset(0);
      void ensureSchema(slug);
    },
    [activeManifest, ensureSchema],
  );

  const handleSelectArea = (areaId: AreaNavId) => {
    setActiveAreaId(areaId);
    setSelectedWorkspaceName(null);
    const area = NAV_AREAS.find((a) => a.id === areaId);
    const firstTab = area?.tabs[0];
    if (firstTab) {
      handleSelectTab(firstTab);
    }
  };

  const handleSelectTab = (tab: NavSubTab, overrideSlug?: string) => {
    setActiveTabId(tab.id);
    setActiveForm(null);
    setActiveChipKey(null);
    setSelectedWorkspaceName(null);
    const kind = overrideSlug ? "doctype" : resolveTabViewKind(tab);
    if (kind !== "doctype") {
      setViewKind(kind);
      setActiveDoctypeSlug(null);
      setTreeMode(false);
    } else {
      const targetSlug = overrideSlug ?? tab.slug ?? "sales_invoice";
      const entry = activeManifest.find((m) => m.slug === targetSlug);
      setActiveDoctypeSlug(targetSlug);
      setTreeMode(entry?.kind === "tree");
      setViewKind("doctype");
      setSearchQuery("");
    }
  };

  const [fallbackCompany, setFallbackCompany] = useState<string>("");

  useEffect(() => {
    if (session.principal?.allowed_companies?.length) {
      setFallbackCompany(session.principal.allowed_companies[0]);
      return;
    }
    let cancelled = false;
    void apiClient
      .listDocs("company", "", 5)
      .then((res) => {
        if (cancelled) return;
        const first = res.items?.[0]?.name;
        if (typeof first === "string" && first.trim()) {
          setFallbackCompany(first.trim());
        }
      })
      .catch(() => {
        // Ignore when offline or before company setup
      });
    return () => {
      cancelled = true;
    };
  }, [session.principal?.allowed_companies]);

  const buildNewFormDefaults = useCallback(
    (schema: UiDoctypeSchema): Record<string, unknown> => {
      const defaults: Record<string, unknown> = {};
      const fieldNames = new Set<string>();
      const todayIso = new Date().toISOString().slice(0, 10);
      const nowTime = new Date().toTimeString().slice(0, 8);
      for (const tab of schema.tabs) {
        for (const sec of tab.sections) {
          for (const col of sec.columns) {
            for (const f of col.fields) {
              fieldNames.add(f.fieldname);
              if (f.default_value != null && f.default_value !== "") {
                if (f.widget === "checkbox") {
                  defaults[f.fieldname] = f.default_value === "1" || f.default_value === "true";
                } else if (f.default_value === "Today") {
                  defaults[f.fieldname] = todayIso;
                } else {
                  defaults[f.fieldname] = f.default_value;
                }
              }
            }
          }
        }
      }
      const defaultCompany = session.principal?.allowed_companies?.[0] || fallbackCompany;
      if (defaultCompany && fieldNames.has("company") && !defaults.company) {
        defaults.company = defaultCompany;
      }
      if (fieldNames.has("transaction_date") && !defaults.transaction_date) {
        defaults.transaction_date = todayIso;
      }
      if (fieldNames.has("posting_date") && !defaults.posting_date) {
        defaults.posting_date = todayIso;
      }
      if (fieldNames.has("posting_time") && !defaults.posting_time) {
        defaults.posting_time = nowTime;
      }
      if (fieldNames.has("order_type") && !defaults.order_type) {
        defaults.order_type = "Sales";
      }
      if (fieldNames.has("status") && !defaults.status && schema.kind === "submittable") {
        defaults.status = "Draft";
      }
      if (fieldNames.has("currency") && !defaults.currency) defaults.currency = "IDR";
      if (fieldNames.has("price_list_currency") && !defaults.price_list_currency) {
        defaults.price_list_currency = "IDR";
      }
      if (fieldNames.has("conversion_rate") && !defaults.conversion_rate) {
        defaults.conversion_rate = "1";
      }
      if (fieldNames.has("plc_conversion_rate") && !defaults.plc_conversion_rate) {
        defaults.plc_conversion_rate = "1";
      }
      if (fieldNames.has("selling_price_list") && !defaults.selling_price_list) {
        defaults.selling_price_list = "Harga Jual Standar";
      }
      if (fieldNames.has("buying_price_list") && !defaults.buying_price_list) {
        defaults.buying_price_list = "Harga Beli Standar";
      }
      return defaults;
    },
    [session.principal?.allowed_companies, fallbackCompany],
  );

  const hydrateCompanyDefaults = useCallback(
    (slug: string, schema: UiDoctypeSchema, companyName: string) => {
      const hasCompanyRefs = schema.tabs.some((t) =>
        t.sections.some((s) =>
          s.columns.some((c) =>
            c.fields.some((f) =>
              ["debit_to", "credit_to", "set_warehouse", "cost_center"].includes(f.fieldname),
            ),
          ),
        ),
      );
      if (!hasCompanyRefs || !companyName) return;
      void apiClient
        .getDoc("company", companyName)
        .then((comp) => {
          setActiveForm((cur) => {
            if (!cur || cur.slug !== slug || cur.docName !== "__new__") return cur;
            const nextDoc = { ...cur.initialDoc };
            if (!nextDoc.debit_to && comp.default_receivable_account) {
              nextDoc.debit_to = comp.default_receivable_account;
            }
            if (!nextDoc.credit_to && comp.default_payable_account) {
              nextDoc.credit_to = comp.default_payable_account;
            }
            if (!nextDoc.set_warehouse && comp.default_warehouse) {
              nextDoc.set_warehouse = comp.default_warehouse;
            }
            if (!nextDoc.cost_center && comp.cost_center) {
              nextDoc.cost_center = comp.cost_center;
            }
            return { ...cur, initialDoc: nextDoc };
          });
        })
        .catch(() => {
          // Abaikan bila perusahaan belum disemai
        });
    },
    [],
  );

  const handleCreateNew = () => {
    if (!currentSchema) return;
    setFormError(null);
    if (currentSchema.kind === "single" && rows[0]) {
      setActiveForm({
        slug: currentSchema.slug,
        docName: String(rows[0].name ?? currentSchema.name),
        initialDoc: rows[0],
        mode: "modal",
      });
      return;
    }
    const defaults = buildNewFormDefaults(currentSchema);
    setActiveForm({
      slug: currentSchema.slug,
      docName: "__new__",
      initialDoc: defaults,
      mode: "modal",
    });
    if (typeof defaults.company === "string" && defaults.company) {
      hydrateCompanyDefaults(currentSchema.slug, currentSchema, defaults.company);
    }
  };

  const handleOpenRow = async (docName: string) => {
    if (!currentSchema || !docName) return;
    setFormError(null);
    try {
      const fullDoc = await apiClient.getDoc(currentSchema.slug, docName);
      setActiveForm({
        slug: currentSchema.slug,
        docName,
        initialDoc: fullDoc,
        mode: "modal",
      });
    } catch (err) {
      setListError(err instanceof Error ? err.message : "Gagal memuat dokumen");
    }
  };

  const handleExpandToChip = () => {
    if (!activeForm || !currentSchema) return;
    const chipKey = `${activeForm.slug}:${activeForm.docName}`;
    const chipLabel =
      activeForm.docName === "__new__"
        ? `Baru · ${currentSchema.label_id}`
        : activeForm.docName;
    setChips((prev) =>
      prev.some((c) => c.key === chipKey)
        ? prev
        : [...prev, { key: chipKey, slug: activeForm.slug, docName: activeForm.docName, label: chipLabel }],
    );
    setActiveChipKey(chipKey);
    setActiveForm((cur) => (cur ? { ...cur, mode: "fullscreen" } : null));
  };

  const handleSaveForm = async (doc: Record<string, unknown>, submit: boolean) => {
    if (!activeForm) return;
    setSaving(true);
    setFormError(null);
    try {
      const payload = { ...doc };
      delete payload.docstatus;
      let saved: Record<string, unknown>;

      if (activeForm.docName === "__new__") {
        saved = await apiClient.createDoc(activeForm.slug, payload);
        const createdName = String(saved.name);
        setActiveForm((cur) =>
          cur ? { ...cur, docName: createdName, initialDoc: saved } : null,
        );
        if (submit) {
          const submitResult =
            activeForm.slug === "pos_invoice"
              ? await apiClient.submitPosInvoice(createdName)
              : await apiClient.submitDoc(activeForm.slug, createdName);
          setToastMsg(
            `Dokumen ${createdName} berhasil disimpan & disubmit (${submitResult.voucher_no}).`,
          );
        } else {
          setToastMsg(`Dokumen ${createdName} berhasil disimpan ke PostgreSQL.`);
        }
      } else {
        saved = await apiClient.updateDoc(activeForm.slug, activeForm.docName, payload);
        const targetName = String(saved.name ?? activeForm.docName);
        if (submit) {
          const submitResult =
            activeForm.slug === "pos_invoice"
              ? await apiClient.submitPosInvoice(targetName)
              : await apiClient.submitDoc(activeForm.slug, targetName);
          setToastMsg(
            `Dokumen ${targetName} berhasil disimpan & disubmit (${submitResult.voucher_no}).`,
          );
        } else {
          setToastMsg(`Dokumen ${targetName} berhasil disimpan ke PostgreSQL.`);
        }
      }
      setTimeout(() => setToastMsg(null), 3500);
      setActiveForm(null);
      setActiveChipKey(null);
      if (activeDoctypeSlug) {
        void fetchList(activeDoctypeSlug, searchQuery);
      }
    } catch (err) {
      setFormError(err instanceof Error ? err.message : "Gagal menyimpan dokumen");
    } finally {
      setSaving(false);
    }
  };

  const handleCancelFormDoc = async () => {
    if (!activeForm || activeForm.docName === "__new__") return;
    setSaving(true);
    setFormError(null);
    try {
      const targetName = activeForm.docName;
      await apiClient.cancelDoc(activeForm.slug, targetName);
      const refreshed = await apiClient.getDoc(activeForm.slug, targetName);
      setActiveForm((cur) => (cur ? { ...cur, initialDoc: refreshed } : null));
      setToastMsg(`Dokumen ${targetName} berhasil dibatalkan.`);
      setTimeout(() => setToastMsg(null), 3500);
      if (activeDoctypeSlug) {
        void fetchList(activeDoctypeSlug, searchQuery);
      }
    } catch (err) {
      setFormError(err instanceof Error ? err.message : "Gagal membatalkan dokumen");
    } finally {
      setSaving(false);
    }
  };

  const handleAmendFormDoc = async () => {
    if (!activeForm || activeForm.docName === "__new__") return;
    setSaving(true);
    setFormError(null);
    try {
      const sourceName = activeForm.docName;
      const amended = await apiClient.amendDoc(activeForm.slug, sourceName);
      const draftDoc = await apiClient.getDoc(activeForm.slug, amended.new_name);
      setActiveForm((cur) =>
        cur
          ? {
              ...cur,
              docName: amended.new_name,
              initialDoc: draftDoc,
            }
          : null,
      );
      setToastMsg(`Draf revisi ${amended.new_name} berhasil dibuat dari ${sourceName}.`);
      setTimeout(() => setToastMsg(null), 3500);
      if (activeDoctypeSlug) {
        void fetchList(activeDoctypeSlug, searchQuery);
      }
    } catch (err) {
      setFormError(err instanceof Error ? err.message : "Gagal membuat revisi dokumen");
    } finally {
      setSaving(false);
    }
  };

  const activeFormSchema = activeForm
    ? (loadedSchemas[activeForm.slug] ?? getSchema(activeForm.slug))
    : undefined;
  const activeWorkspace = useMemo(() => {
    if (viewKind !== "overview" || activeWorkspaces.length === 0) return undefined;
    if (selectedWorkspaceName) {
      const explicit = activeWorkspaces.find((w) => w.name === selectedWorkspaceName);
      if (explicit) return explicit;
    }
    const candidates = AREA_WORKSPACES[activeAreaId] ?? [];
    for (const candidate of candidates) {
      const hit = activeWorkspaces.find((w) => w.name === candidate);
      if (hit) return hit;
    }
    return activeWorkspaces[0];
  }, [viewKind, activeAreaId, activeWorkspaces, selectedWorkspaceName]);
  const filteredCatalog = useMemo(() => {
    const q = catalogQuery.trim().toLowerCase();
    const list = q
      ? activeManifest.filter(
          (item) =>
            item.label_id.toLowerCase().includes(q) ||
            item.name.toLowerCase().includes(q) ||
            item.module.toLowerCase().includes(q) ||
            item.slug.includes(q),
        )
      : activeManifest;
    return list.slice(0, 60);
  }, [activeManifest, catalogQuery]);
  const isNarrowViewport = viewportWidth < 1360;

  const ensureAiSessionId = useCallback(async (): Promise<string> => {
    if (aiSessionIdRef.current) return aiSessionIdRef.current;
    try {
      const created = await apiClient.ai.createSession({
        title: `Sesi Desktop ${session.principal?.username ?? "Pengguna"}`,
      });
      aiSessionIdRef.current = created.name;
      return created.name;
    } catch {
      const fallback = session.principal?.session_id
        ? `sess-${session.principal.session_id}`
        : `sess-${Date.now()}`;
      aiSessionIdRef.current = fallback;
      return fallback;
    }
  }, [session.principal]);

  const openNewFormForDoctype = useCallback(
    async (slug: string) => {
      const schema = await ensureSchema(slug);
      if (!schema) return;
      const defaults = buildNewFormDefaults(schema);
      setActiveDoctypeSlug(slug);
      setViewKind("doctype");
      setTreeMode(false);
      setFormError(null);
      setActiveForm({
        slug,
        docName: "__new__",
        initialDoc: defaults,
        mode: "modal",
      });
      if (typeof defaults.company === "string" && defaults.company) {
        hydrateCompanyDefaults(slug, schema, defaults.company);
      }
    },
    [ensureSchema, buildNewFormDefaults, hydrateCompanyDefaults],
  );

  const semanticRegistryRef = useRef<SemanticActionRegistry | null>(null);
  useEffect(() => {
    semanticRegistryRef.current = new SemanticActionRegistry({
      allowedModules: bootPayload?.allowed_modules,
      onNavigate: (rute) => {
        const clean = rute.replace(/^\/+/, "");
        const parts = clean.split("/").filter(Boolean);
        const maybeSlug = parts[parts.length - 1];
        if (maybeSlug && activeManifest.some((m) => m.slug === maybeSlug)) {
          navigateToDoctype(maybeSlug);
          return;
        }
        const matchedArea = NAV_AREAS.find((a) => a.id === parts[0]);
        if (matchedArea) {
          handleSelectArea(matchedArea.id);
        }
      },
      onOpenNewForm: (doctype) => openNewFormForDoctype(doctype),
      onApplyFilters: (filters) => {
        const q = filters.q ?? filters.search ?? filters.keyword;
        if (typeof q === "string") {
          setSearchQuery(q);
        }
      },
      onPrepareCommit: async ({ kind, doctype, doc_name }) => {
        const sessionId = await ensureAiSessionId();
        return apiClient.ai.prepareTool({
          session_id: sessionId,
          tool_name: kind,
          arguments: {
            doctype,
            doc_name: doc_name ?? activeForm?.docName ?? null,
          },
        });
      },
    });
  }, [
    bootPayload?.allowed_modules,
    activeManifest,
    activeForm?.docName,
    navigateToDoctype,
    openNewFormForDoctype,
    ensureAiSessionId,
  ]);

  useEffect(() => {
    const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
    if (!win.__TAURI_INTERNALS__) return;
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    void (async () => {
      try {
        const { listen } = await import("@tauri-apps/api/event");
        const { invoke } = await import("@tauri-apps/api/core");
        const fn = await listen<{ action_id: string; action: UiAction }>(
          "countimo://ai-ui-action",
          async (event) => {
            const { action_id, action } = event.payload;
            try {
              const result = semanticRegistryRef.current
                ? await semanticRegistryRef.current.execute(action)
                : { ok: false };
              await invoke("ai_submit_ui_action_result", {
                input: { action_id, ok: true, result, error: null },
              });
            } catch (err) {
              await invoke("ai_submit_ui_action_result", {
                input: {
                  action_id,
                  ok: false,
                  result: {},
                  error: err instanceof Error ? err.message : "Eksekusi UI Bridge gagal",
                },
              });
            }
          },
        );
        if (cancelled) {
          fn();
        } else {
          unlisten = fn;
        }
      } catch {
        // Ignore when event API unavailable
      }
    })();
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  const handleAiSendTurn = useCallback(
    async (
      promptText: string,
      files: File[],
      options?: AiSendTurnOptions,
    ): Promise<AiPanelTurnResult> => {
      const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
      if (!win.__TAURI_INTERNALS__) {
        return {
          reply: `Mode browser: aktifkan Tauri desktop untuk mengeksekusi Agen AI lokal (${activeDoctypeSlug ?? currentArea.label}).`,
          citations: [`meta:${activeDoctypeSlug ?? currentArea.id}`],
        };
      }
      const { invoke } = await import("@tauri-apps/api/core");
      const sessionId = await ensureAiSessionId();
      const serverBaseUrl = await resolveBaseUrl();
      const accessToken = getApiAccessToken() ?? session.access_token ?? "";
      const attachments = await Promise.all(
        files.map(async (f) => {
          const buf = await f.arrayBuffer();
          const ext = f.name.includes(".") ? f.name.split(".").pop() ?? "" : "";
          return {
            filename: f.name,
            extension: ext.toLowerCase(),
            bytes: Array.from(new Uint8Array(buf)),
          };
        }),
      );
      return invoke<AiPanelTurnResult>("ai_send_turn", {
        request: {
          session_id: sessionId,
          prompt: promptText,
          provider_id: options?.providerId ?? null,
          model_override: options?.modelOverride ?? null,
          thinking_effort: options?.thinkingEffort ?? null,
          server_base_url: serverBaseUrl,
          access_token: accessToken,
          principal: session.principal,
          attachments,
          history: [],
        },
      });
    },
    [activeDoctypeSlug, currentArea.id, currentArea.label, ensureAiSessionId, session.access_token, session.principal],
  );

  const handleAiConfirmChallenge = useCallback(
    async (
      challenge: PreparedChallenge,
      args: Record<string, unknown>,
      pinOrTotpCode?: string,
    ): Promise<void> => {
      const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
      if (!win.__TAURI_INTERNALS__) {
        throw new Error("Penandatanganan Device Key memerlukan aplikasi desktop Tauri.");
      }
      const { invoke } = await import("@tauri-apps/api/core");
      const serverBaseUrl = await resolveBaseUrl();
      const accessToken = getApiAccessToken() ?? session.access_token ?? "";
      await invoke("ai_confirm_challenge", {
        input: {
          challenge,
          arguments: args,
          device_id: session.principal?.device_id ?? "desktop-default",
          pin_or_totp_code: pinOrTotpCode ?? null,
          server_base_url: serverBaseUrl,
          access_token: accessToken,
        },
      });
      if (activeDoctypeSlug) {
        void fetchList(activeDoctypeSlug, searchQuery);
      }
    },
    [activeDoctypeSlug, fetchList, searchQuery, session.access_token, session.principal?.device_id],
  );

  const handleSelectSidebarTab = (areaId: AreaNavId, tab: NavSubTab, overrideSlug?: string) => {
    setActiveAreaId(areaId);
    handleSelectTab(tab, overrideSlug);
  };

  return (
    <div
      className="nomia-ambient-bg h-screen w-screen overflow-hidden flex xl:p-3 xl:gap-3"
      data-countimo-route={
        viewKind === "admin_server"
          ? "/admin-server"
          : activeDoctypeSlug
            ? `/${activeAreaId}/${activeDoctypeSlug}`
            : `/${activeAreaId}`
      }
    >
      <AppSidebar
        activeArea={activeAreaId}
        activeTabId={activeTabId}
        activeDoctypeSlug={activeDoctypeSlug}
        collapsed={sidebarCollapsed}
        mobileOpen={mobileMenuOpen}
        onCloseMobile={() => setMobileMenuOpen(false)}
        onSelectArea={handleSelectArea}
        onSelectTab={handleSelectSidebarTab}
        onToggleAi={() => setAiOpen((v) => !v)}
        enabledAreas={companyBlueprint?.enabled_areas_json}
        userTier={session.principal?.tier ?? null}
      />

      <div className="flex-1 flex flex-col min-w-0 min-h-0 gap-2 xl:gap-3">
        <AppHeader
          sidebarCollapsed={sidebarCollapsed}
          aiOpen={aiOpen}
          serverOnline={serverOnline}
          isTier0={isTier0}
          tier={session.principal?.tier ?? null}
          adminOpen={viewKind === "admin_server"}
          username={session.principal?.username ?? null}
          userRole={session.principal?.roles?.[0] ?? null}
          onToggleSidebar={() => {
            if (viewportWidth < 1280) {
              setMobileMenuOpen((v) => !v);
            } else {
              setSidebarCollapsed((v) => !v);
            }
          }}
          onOpenCommandPalette={() => setCommandOpen(true)}
          onOpenCatalogModal={() => setCatalogOpen(true)}
          onOpenAdminConsole={() => {
            setActiveForm(null);
            setViewKind((cur) => (cur === "admin_server" ? "overview" : "admin_server"));
          }}
          onOpenSettings={() => {
            setActiveAreaId("setelan");
            setActiveTabId("experience");
            setActiveDoctypeSlug(null);
            setActiveForm(null);
            setViewKind("experience");
          }}
          onOpenFeedback={() => setFeedbackOpen(true)}
          onLogout={() => void logout()}
          onToggleAi={() => setAiOpen((v) => !v)}
        />

        <DocTabRow
          chips={chips}
          activeChipKey={activeChipKey}
          onSelectChip={(key) => {
            const found = chips.find((c) => c.key === key);
            if (!found) return;
            setActiveChipKey(key);
            setActiveDoctypeSlug(found.slug);
            setViewKind("doctype");
            if (found.docName === "__new__") {
              void ensureSchema(found.slug).then((schema) => {
                const defaults = schema ? buildNewFormDefaults(schema) : {};
                setActiveForm({
                  slug: found.slug,
                  docName: "__new__",
                  initialDoc: defaults,
                  mode: "fullscreen",
                });
                if (schema && typeof defaults.company === "string" && defaults.company) {
                  hydrateCompanyDefaults(found.slug, schema, defaults.company);
                }
              });
            } else {
              void apiClient.getDoc(found.slug, found.docName).then((doc) => {
                setActiveForm({
                  slug: found.slug,
                  docName: found.docName,
                  initialDoc: doc,
                  mode: "fullscreen",
                });
              });
            }
          }}
          onCloseChip={(key) => {
            setChips((prev) => prev.filter((c) => c.key !== key));
            if (activeChipKey === key) {
              setActiveChipKey(null);
              setActiveForm(null);
            }
          }}
        />

        <main className="flex-1 flex min-h-0 overflow-hidden gap-2 xl:gap-3">
          <div className="flex-1 min-w-0 min-h-0 overflow-y-auto px-3 pb-3 pt-1 md:px-4 md:pb-4 xl:p-1">
              <motion.div
                key={
                  activeForm && activeForm.mode === "fullscreen" && activeFormSchema
                    ? `form:${activeForm.slug}:${activeForm.docName}`
                    : `${activeAreaId}:${viewKind}:${activeDoctypeSlug ?? activeTabId}`
                }
                initial={{ opacity: 0, y: 5 }}
                animate={{ opacity: 1, y: 0 }}
                transition={PAGE_TRANSITION}
                className={`max-w-[1536px] mx-auto flex flex-col ${
                  viewKind === "print_designer" ? "h-full min-h-[600px]" : "min-h-full"
                }`}
              >
                <Suspense
                  fallback={
                    <div className="nomia-glass-panel rounded-[22px] p-8 text-center text-[13px] text-gray-500 dark:text-gray-400">
                      Memuat modul...
                    </div>
                  }
                >
            {activeForm && activeForm.mode === "fullscreen" && activeFormSchema ? (
              <MetadataFormView
                schema={activeFormSchema}
                initialDoc={activeForm.initialDoc}
                isNew={activeForm.docName === "__new__"}
                mode="fullscreen"
                saving={saving}
                error={formError}
                onClose={() => {
                  setActiveForm(null);
                  setActiveChipKey(null);
                }}
                onSave={handleSaveForm}
                onCancelDoc={handleCancelFormDoc}
                onAmendDoc={handleAmendFormDoc}
                onAskAi={() => setAiOpen(true)}
                companyBlueprint={companyBlueprint}
              />
            ) : viewKind === "admin_server" && isTier0 ? (
              <div className="flex-1 min-h-0">
                <AdminServerConsole />
              </div>
            ) : viewKind === "report" ? (
              <ReportViewer />
            ) : viewKind === "print" ? (
              <PrintPreview
                onOpenDesigner={() => {
                  setActiveAreaId("setelan");
                  setActiveTabId("format_dokumen");
                  setActiveDoctypeSlug(null);
                  setActiveForm(null);
                  setViewKind("print_designer");
                }}
              />
            ) : viewKind === "print_designer" ? (
              <PrintFormatDesigner />
            ) : viewKind === "bank_reconcile" ? (
              <BankReconcileView />
            ) : viewKind === "manufacturing" ? (
              <ManufacturingProgressView />
            ) : viewKind === "production_tracking" ? (
              <ProductionTrackingView />
            ) : viewKind === "pos" ? (
              <PosView />
            ) : viewKind === "assets" ? (
              <Phase3AssetsView />
            ) : viewKind === "subcontracting" ? (
              <Phase3SubcontractingView />
            ) : viewKind === "operations" ? (
              <Phase3OperationsView />
            ) : viewKind === "quality" ? (
              <Phase3QualityView />
            ) : viewKind === "automation" ? (
              ["tier0_admin_server", "tier1_admin_ops", "tier2_head"].includes(
                session.principal?.tier ?? "",
              ) ? (
                <Phase3AutomationView />
              ) : (
                <div className="nomia-glass-panel rounded-[24px] p-8 max-w-lg mx-auto my-8 text-center space-y-2">
                  <h2 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white">
                    Akses Workflow &amp; Otomasi Dibatasi
                  </h2>
                  <p className="m-0 text-[13.5px] text-gray-500 dark:text-gray-400">
                    Menu ini hanya tersedia untuk Admin Server (Tier 0), Admin Operasional (Tier 1), dan Kepala Divisi (Tier 2).
                  </p>
                </div>
              )
            ) : viewKind === "messaging" ? (
              <Phase3MessagingView isTier0={isTier0} />
            ) : viewKind === "contacts" ? (
              <Phase3ContactsView isTier0={isTier0} />
            ) : viewKind === "analytics" ? (
              <Phase3AnalyticsView />
            ) : viewKind === "knowledge" ? (
              <Phase3KnowledgeView />
            ) : viewKind === "experience" ? (
              <ExperienceSettingsView />
            ) : viewKind === "llm_settings" ? (
              <AiHubView />
            ) : viewKind === "company_setup" ? (
              <CompanySetupStudio
                company={fallbackCompany || companyBlueprint?.company}
                tier={session.principal?.tier ?? null}
                onBlueprintChanged={async () => {
                  await refreshBoot();
                }}
                onOpenPrintDesigner={() => {
                  setActiveAreaId("setelan");
                  setActiveTabId("format_dokumen");
                  setActiveDoctypeSlug(null);
                  setActiveForm(null);
                  setViewKind("print_designer");
                }}
              />
            ) : viewKind === "doctype" && currentSchema && treeMode && currentSchema.kind === "tree" ? (
              <MetadataTreeView
                schema={currentSchema}
                nodes={treeNodes}
                loading={loading}
                error={listError}
                onRefresh={() => void fetchTree(currentSchema.slug)}
                onOpenNode={(name) => void handleOpenRow(name)}
                onCreateChild={async (parentName, data) => {
                  const pField =
                    currentSchema.tree_parent_field ?? `parent_${currentSchema.slug}`;
                  await apiClient.insertTreeNode(currentSchema.slug, {
                    name: data.name,
                    [currentSchema.title_field ?? `${currentSchema.slug}_name`]: data.title,
                    [pField]: parentName ?? "",
                    is_group: data.is_group,
                  });
                  await fetchTree(currentSchema.slug);
                }}
                onMoveNode={async (nodeName, newParent) => {
                  await apiClient.moveTreeNode(currentSchema.slug, nodeName, newParent);
                  await fetchTree(currentSchema.slug);
                }}
                onRebuildTree={async () => {
                  await apiClient.rebuildTree(currentSchema.slug);
                  await fetchTree(currentSchema.slug);
                }}
                onSwitchToList={() => setTreeMode(false)}
                onAskAi={() => setAiOpen(true)}
              />
            ) : viewKind === "doctype" && currentSchema ? (
              <MetadataListView
                schema={currentSchema}
                rows={rows}
                total={total}
                loading={loading}
                error={listError}
                searchQuery={searchQuery}
                aiOpen={aiOpen}
                isNarrowViewport={isNarrowViewport}
                offset={listOffset}
                pageSize={50}
                onPageChange={(nextOffset) => setListOffset(nextOffset)}
                onSearchChange={(q) => {
                  setSearchQuery(q);
                  setListOffset(0);
                }}
                onRefresh={() => void fetchList(currentSchema.slug, searchQuery, listOffset)}
                onCreateNew={handleCreateNew}
                onOpenRow={(name) => void handleOpenRow(name)}
                onSwitchToTree={
                  currentSchema.kind === "tree" ? () => setTreeMode(true) : undefined
                }
                onAskAi={() => setAiOpen(true)}
              />
            ) : viewKind === "doctype" && activeDoctypeSlug ? (
              <div className="nomia-glass-panel rounded-[24px] p-8 max-w-xl mx-auto my-8 text-center space-y-3">
                <h2 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white">
                  {listError ? "Gagal Memuat Modul" : "Memuat Skema Modul..."}
                </h2>
                <p className="m-0 text-[13.5px] text-gray-500 dark:text-gray-400">
                  {listError || `Sedang mengambil definisi formulir untuk "${activeDoctypeSlug}".`}
                </p>
                {listError && (
                  <button
                    type="button"
                    onClick={() => {
                      setListError(null);
                      void ensureSchema(activeDoctypeSlug);
                      void fetchList(activeDoctypeSlug, searchQuery);
                    }}
                    className="countimo-btn-primary px-4 h-9 cursor-pointer"
                  >
                    Coba Muat Ulang
                  </button>
                )}
              </div>
            ) : viewKind === "overview" && activeAreaId === "beranda" ? (
              <BerandaDashboard
                manifestCount={activeManifest.length}
                glossaryCount={activeGlossary.length}
                manifestItems={activeManifest}
                serverOnline={serverOnline}
                enabledDashboardTabs={companyBlueprint?.enabled_dashboard_tabs_json}
                onSelectDoctype={navigateToDoctype}
                onOpenCatalog={() => setCatalogOpen(true)}
              />
            ) : activeWorkspace ? (
              <div className="flex flex-col flex-1 min-h-0 gap-4">
                {activeWorkspaces.length > 1 && (
                  <div className="flex items-center gap-1.5 overflow-x-auto pb-1 shrink-0">
                    {activeWorkspaces.map((ws) => {
                      const active = ws.name === activeWorkspace.name;
                      return (
                        <button
                          key={ws.name}
                          type="button"
                          onClick={() => setSelectedWorkspaceName(ws.name)}
                          className={`px-3.5 py-1.5 rounded-lg text-[12.5px] font-medium whitespace-nowrap cursor-pointer border transition-colors ${
                            active
                              ? "bg-brand-500 text-white border-brand-500"
                              : "bg-white dark:bg-gray-900 text-gray-600 dark:text-gray-300 border-gray-200 dark:border-gray-800 hover:bg-gray-50 dark:hover:bg-gray-800"
                          }`}
                        >
                          {ws.label_id}
                        </button>
                      );
                    })}
                  </div>
                )}
                <div className="flex-1 min-h-0">
                  <WorkspaceRenderer
                    workspace={activeWorkspace}
                    manifest={activeManifest}
                    onOpenDoctype={navigateToDoctype}
                    onAskAi={() => setAiOpen(true)}
                  />
                </div>
              </div>
            ) : (
              <OverviewWorkspace
                areaLabel={currentArea.label}
                manifestCount={activeManifest.length}
                glossaryCount={activeGlossary.length}
                manifestItems={activeManifest}
                onSelectDoctype={navigateToDoctype}
              />
            )}
                </Suspense>
              </motion.div>
          </div>

          <AiPanelOverlay
            open={aiOpen}
            activeLabel={currentSchema?.label_id ?? currentArea.label}
            isNarrowViewport={isNarrowViewport}
            onClose={() => setAiOpen(false)}
            onSendTurn={handleAiSendTurn}
            onConfirmChallenge={handleAiConfirmChallenge}
          />
        </main>
      </div>

      {/* Modal Form Overlay */}
      <AnimatePresence>
        {activeForm && activeForm.mode === "modal" && activeFormSchema && (
          <MetadataFormView
            schema={activeFormSchema}
            initialDoc={activeForm.initialDoc}
            isNew={activeForm.docName === "__new__"}
            mode="modal"
            saving={saving}
            error={formError}
            onClose={() => setActiveForm(null)}
            onExpandFullscreen={handleExpandToChip}
            onSave={handleSaveForm}
            onCancelDoc={handleCancelFormDoc}
            onAmendDoc={handleAmendFormDoc}
            onAskAi={() => setAiOpen(true)}
            companyBlueprint={companyBlueprint}
          />
        )}
      </AnimatePresence>

      {/* Catalog Modal for all 826 Active DocTypes */}
      {catalogOpen && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center p-4"
          style={{ backgroundColor: "var(--backdrop-modal)" }}
          onClick={() => setCatalogOpen(false)}
        >
          <div
            className="countimo-card w-full max-w-4xl max-h-[82vh] flex flex-col overflow-hidden"
            onClick={(e) => e.stopPropagation()}
          >
            <div
              className="flex flex-wrap items-center justify-between gap-3 px-5 py-3.5"
              style={{ borderBottom: "1px solid var(--border-hairline)" }}
            >
              <div>
                <div className="font-semibold text-[15px]">
                  Katalog Lengkap {activeManifest.length} DocType Nomia
                </div>
                <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                  Dimuat secara lazy dari server (cache LRU 64 entitas) dan disaring sesuai izin peran Anda.
                </div>
              </div>
              <div className="flex items-center gap-2">
                <input
                  type="text"
                  value={catalogQuery}
                  onChange={(e) => setCatalogQuery(e.target.value)}
                  placeholder="Saring nama atau modul..."
                  className="px-3 py-1.5 rounded-[10px] text-[12px]"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    border: "1px solid var(--border-default)",
                    color: "var(--text-primary)",
                  }}
                />
                <button
                  type="button"
                  onClick={() => setCatalogOpen(false)}
                  className="border-0 bg-transparent cursor-pointer p-1"
                  style={{ color: "var(--text-muted)" }}
                >
                  <X size={16} />
                </button>
              </div>
            </div>
            <div className="p-4 overflow-y-auto grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5">
              {filteredCatalog.map((item) => (
                <button
                  key={item.slug}
                  type="button"
                  onClick={() => {
                    navigateToDoctype(item.slug);
                    setCatalogOpen(false);
                  }}
                  className="text-left p-3 rounded-[10px] cursor-pointer hover:bg-[var(--bg-subtle)]"
                  style={{
                    backgroundColor: "var(--bg-surface)",
                    border: "1px solid var(--border-default)",
                  }}
                >
                  <div className="font-semibold text-[12.5px]" style={{ color: "var(--text-primary)" }}>
                    {item.label_id}
                  </div>
                  <div className="text-[11px] mt-0.5" style={{ color: "var(--text-muted)" }}>
                    {item.name} • {item.module} ({item.field_count} field)
                  </div>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}

      <FeedbackModal
        open={feedbackOpen}
        onClose={() => setFeedbackOpen(false)}
        activeContext={
          activeDoctypeSlug
            ? `${currentArea.label} / ${currentSchema?.label_id ?? activeDoctypeSlug}`
            : `${currentArea.label} (${viewKind})`
        }
        lastError={formError || listError}
      />

      <CommandPalette
        open={commandOpen}
        manifest={activeManifest}
        glossary={activeGlossary}
        onClose={() => setCommandOpen(false)}
        onSelectDoctype={navigateToDoctype}
      />

      {toastMsg && (
        <div
          role="status"
          className="fixed bottom-5 right-5 z-50 flex items-center gap-2.5 px-4 py-3 rounded-xl text-[13px] font-medium bg-gray-900 dark:bg-gray-800 text-white border border-gray-800 dark:border-gray-700"
          style={{ boxShadow: "var(--shadow-popover)" }}
        >
          <CheckCircle2 size={16} className="text-emerald-400 shrink-0" />
          <span>{toastMsg}</span>
        </div>
      )}
    </div>
  );
}

function AuthBrandPanel({
  headline = "Kelola bisnis Anda",
  tagline = "Akuntansi, stok, kasir POS & CoreTax DJP dalam satu ruang.",
}: {
  headline?: string;
  tagline?: string;
}) {
  return (
    <div
      className="hidden lg:flex lg:w-[46%] relative overflow-hidden text-[#EDF3F9] flex-col justify-between p-9 select-none"
      style={{ backgroundColor: "#0D1724" }}
    >
      {/* Full-bleed custom minimalist frosted-glass ERP hero artwork */}
      <img
        src="/assets/nomia-auth-hero.jpg"
        alt="Visual kaca minimalis Nomia ERP"
        className="pointer-events-none absolute inset-0 w-full h-full object-cover object-[50%_58%] scale-[1.03]"
      />
      {/* Seamless deep fjord-slate top & bottom scrim for crisp typography */}
      <div
        className="pointer-events-none absolute inset-0"
        style={{
          background:
            "linear-gradient(180deg, rgba(11,19,30,0.74) 0%, rgba(11,19,30,0.10) 34%, rgba(11,19,30,0.08) 72%, rgba(11,19,30,0.78) 100%)",
        }}
      />

      {/* Minimalist top tagline & editorial headline */}
      <div className="relative z-10 text-center space-y-4 pt-2">
        <p className="m-0 text-[11.5px] tracking-wide text-[#B8CBE0]">
          {tagline}
        </p>
        <h1 className="m-0 text-[40px] leading-[1.06] font-medium tracking-[-0.03em] text-[#F2F7FC] text-balance drop-shadow-xs">
          {headline}
        </h1>
      </div>

      {/* Bottom subtle capability pills */}
      <div className="relative z-10 flex flex-wrap items-center justify-center gap-1.5 pb-1">
        {["826 DocType", "PostgreSQL 16", "CoreTax Ready", "AI Lokal"].map((tag) => (
          <span
            key={tag}
            className="px-2.5 py-1 rounded-full text-[10.5px] font-medium whitespace-nowrap bg-[#0B1420]/35 backdrop-blur-md text-[#D4E3F2] border border-white/[0.15]"
          >
            {tag}
          </span>
        ))}
      </div>
    </div>
  );
}

function AuthGate() {
  const { session, refreshBootstrapStatus } = useAuth();
  const [machineRole, setMachineRole] = useState<MachineRole | null>(() => getStoredMachineRole());
  const [clientSync, setClientSync] = useState<{
    companyName: string;
    bootDone: boolean;
  } | null>(null);
  const handleBootSynced = useCallback((boot: BootPayload | null) => {
    setClientSync((prev) => {
      if (!prev) return prev;
      const blueprint = boot?.company_blueprint;
      const profileName =
        typeof blueprint?.company_profile_json?.company_name === "string"
          ? blueprint.company_profile_json.company_name
          : "";
      const companyName =
        profileName ||
        blueprint?.company ||
        boot?.principal?.allowed_companies?.[0] ||
        prev.companyName;
      return { ...prev, bootDone: true, companyName };
    });
  }, []);

  useEffect(() => {
    void refreshBootstrapStatus().catch(() => {
      // Server offline atau sedang menyala: LoginView tetap tersedia
    });
  }, [refreshBootstrapStatus]);

  const handleSelectRole = useCallback(
    (role: MachineRole) => {
      setStoredMachineRole(role);
      setMachineRole(role);
      if (role === "server") {
        void refreshBootstrapStatus().catch(() => {});
      }
    },
    [refreshBootstrapStatus],
  );

  const handleSwitchRole = useCallback(() => {
    setStoredMachineRole(null);
    setMachineRole(null);
  }, []);

  if (session.status === "authenticated") {
    return (
      <>
        <CountimoShell onBootSynced={handleBootSynced} />
        {clientSync && (
          <ClientConfigSyncOverlay
            bootDone={clientSync.bootDone}
            companyName={clientSync.companyName}
            onFinished={() => setClientSync(null)}
          />
        )}
      </>
    );
  }

  const wrap = (content: React.ReactNode, heroHeadline = "Kelola bisnis Anda") => (
    <div className="nomia-ambient-bg min-h-screen w-full flex items-center justify-center p-4 md:p-8 overflow-y-auto">
      <div className="w-full max-w-[1040px] min-h-[620px] rounded-[30px] overflow-hidden flex flex-col lg:flex-row border border-white/75 dark:border-white/15 shadow-[0_30px_80px_-20px_rgba(11,22,36,0.36)] bg-[#0D1724]">
        <AuthBrandPanel headline={heroHeadline} />

        <div className="w-full lg:w-[54%] bg-[#F4F7FB]/90 dark:bg-[#132030]/88 backdrop-blur-2xl flex flex-col justify-between p-6 md:p-10 lg:rounded-l-[28px] border-l border-white/65 dark:border-white/10">
          {/* Top brand header */}
          <div className="flex items-center justify-between gap-3">
            <div className="flex items-center gap-2.5">
              <CountimoLogoMark size={30} />
              <span className="text-[19px] font-bold tracking-tight text-gray-900 dark:text-white flex items-center gap-1.5">
                Nomia
                <span className="w-1.5 h-1.5 rounded-full bg-[#5CA4E4] dark:bg-[#7CC4FA]" />
              </span>
            </div>
            <span className="px-2.5 py-1 rounded-full text-[11px] font-medium bg-black/[0.05] dark:bg-white/[0.08] text-gray-600 dark:text-gray-300 border border-black/[0.05] dark:border-white/[0.08]">
              ERP · CoreTax ID
            </span>
          </div>

          {/* Main form content */}
          <div className="my-auto py-6">{content}</div>

          {/* Subtle footer row */}
          <div className="flex flex-wrap items-center justify-between gap-2 pt-2 text-[11.5px] text-gray-500 dark:text-gray-400">
            <span>© 2026 Nomia ERP</span>
            <span className="flex items-center gap-3">
              <span>PostgreSQL 16</span>
              <span>Bahasa Indonesia</span>
            </span>
          </div>
        </div>
      </div>
    </div>
  );

  if (!machineRole) {
    return wrap(
      <SetupRoleWizard onSelectRole={handleSelectRole} />,
      "Siapkan ruang kerja",
    );
  }

  if (machineRole === "server" && session.status === "bootstrap_required") {
    return wrap(
      <BootstrapWizard onSwitchRole={handleSwitchRole} />,
      "Aktifkan pusat data",
    );
  }

  const clientDefaultTab =
    machineRole === "client" && getStoredDeviceProfile() !== "client"
      ? "register"
      : "login";

  return wrap(
    <LoginView
      key={`${machineRole}:${clientDefaultTab}`}
      initialTab={clientDefaultTab}
      onSwitchRole={handleSwitchRole}
      onClientRegistered={(principal) =>
        setClientSync({
          companyName: principal?.allowed_companies?.[0] ?? "",
          bootDone: false,
        })
      }
    />,
  );
}

export function App() {
  return (
    <ThemeProvider>
      <AuthProvider>
        <AuthGate />
      </AuthProvider>
    </ThemeProvider>
  );
}

export default App;
