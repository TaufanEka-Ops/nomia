import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence } from "framer-motion";
import { CheckCircle2, Layers, X } from "lucide-react";
import { AdminServerConsole } from "./admin-server";
import { SemanticActionRegistry } from "./ai/SemanticActionRegistry";
import { AuthProvider, BootstrapWizard, LoginView, useAuth } from "./auth";
import { MetadataFormView } from "./components/MetadataFormView";
import { MetadataTreeView } from "./components/MetadataTreeView";
import { WorkspaceRenderer } from "./components/WorkspaceRenderer";
import { ReportViewer } from "./components/ReportViewer";
import { PrintPreview } from "./components/PrintPreview";
import { BankReconcileView } from "./components/BankReconcileView";
import { ManufacturingProgressView } from "./components/ManufacturingProgressView";
import { PosView } from "./components/PosView";
import { UpdaterPanel } from "./components/UpdaterPanel";
import { Phase3AssetsView } from "./components/phase3/Phase3AssetsView";
import { Phase3SubcontractingView } from "./components/phase3/Phase3SubcontractingView";
import { Phase3OperationsView } from "./components/phase3/Phase3OperationsView";
import { Phase3QualityView } from "./components/phase3/Phase3QualityView";
import { Phase3AutomationView } from "./components/phase3/Phase3AutomationView";
import { Phase3MessagingView } from "./components/phase3/Phase3MessagingView";
import { Phase3ContactsView } from "./components/phase3/Phase3ContactsView";
import { Phase3AnalyticsView } from "./components/phase3/Phase3AnalyticsView";
import { Phase3KnowledgeView } from "./components/phase3/Phase3KnowledgeView";
import {
  apiClient,
  getApiAccessToken,
  resolveBaseUrl,
  type TreeNodeItem,
} from "./engine/apiClient";
import type { BootPayload, PreparedChallenge, UiAction, WorkspaceSpec } from "./engine/contracts";
import { MetadataListView } from "./engine/MetadataListView";
import { GLOSSARY, MANIFEST, fetchSchema, getSchema } from "./engine/schemaLoader";
import type { AreaNavId, OpenDocChip, UiDoctypeSchema } from "./engine/types";
import { AiPanelOverlay, type AiPanelTurnResult } from "./shell/AiPanelOverlay";
import { CommandPalette } from "./shell/CommandPalette";
import { DocTabRow } from "./shell/DocTabRow";
import { FloatingLeftRail } from "./shell/FloatingLeftRail";
import { NAV_AREAS, type NavSubTab } from "./shell/navConfig";
import { TopSegTrack } from "./shell/TopSegTrack";
import { ThemeProvider, useTheme } from "./theme/ThemeProvider";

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
  | "admin_server"
  | "report"
  | "print"
  | "bank_reconcile"
  | "manufacturing"
  | "pos"
  | "assets"
  | "subcontracting"
  | "operations"
  | "quality"
  | "automation"
  | "messaging"
  | "contacts"
  | "analytics"
  | "knowledge";

/** Maps a navigation tab to the shell view that renders it. */
export function resolveTabViewKind(tab: NavSubTab): ShellViewKind {
  switch (tab.targetType) {
    case "overview":
      return "overview";
    case "experience":
      return "experience";
    case "report":
      return "report";
    case "print":
      return "print";
    case "bank_reconcile":
      return "bank_reconcile";
    case "manufacturing":
      return "manufacturing";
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
    <div className="space-y-4 max-w-3xl">
      <div>
        <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
          Pengaturan Tampilan &amp; Pengalaman (Experience)
        </h1>
        <p className="m-0 mt-1" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
          Kalibrasi tema Botanical Sage, kepadatan layar UMKM, dan optimasi animasi untuk PC spek ringan.
        </p>
      </div>

      <div className="countimo-card p-5 space-y-4">
        <div className="flex items-center justify-between gap-4">
          <div>
            <div className="font-semibold text-[13.5px]">Tema Warna Botanical Sage</div>
            <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
              Light Botanical (default hangat) atau Dark Botanical untuk kenyamanan malam hari.
            </div>
          </div>
          <div className="flex gap-2">
            {(["light", "dark"] as const).map((t) => (
              <button
                key={t}
                type="button"
                onClick={() => setTheme(t)}
                className="px-3.5 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
                style={{
                  backgroundColor: theme === t ? "var(--accent-emerald)" : "var(--bg-subtle)",
                  color: theme === t ? "#FFFFFF" : "var(--text-primary)",
                  border: "1px solid var(--border-default)",
                }}
              >
                {t === "light" ? "Light Botanical" : "Dark Botanical"}
              </button>
            ))}
          </div>
        </div>

        <div className="flex items-center justify-between gap-4 pt-3" style={{ borderTop: "1px solid var(--border-hairline)" }}>
          <div>
            <div className="font-semibold text-[13.5px]">Kepadatan Tipografi</div>
            <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
              Pilih &ldquo;Nyaman&rdquo; (13px) untuk keterbacaan harian atau &ldquo;Ringkas&rdquo; (12px) untuk banyak kolom.
            </div>
          </div>
          <div className="flex gap-2">
            {(["comfortable", "compact"] as const).map((d) => (
              <button
                key={d}
                type="button"
                onClick={() => setDensity(d)}
                className="px-3.5 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
                style={{
                  backgroundColor: density === d ? "var(--accent-emerald)" : "var(--bg-subtle)",
                  color: density === d ? "#FFFFFF" : "var(--text-primary)",
                  border: "1px solid var(--border-default)",
                }}
              >
                {d === "comfortable" ? "Nyaman" : "Ringkas"}
              </button>
            ))}
          </div>
        </div>

        <label className="flex items-center justify-between gap-4 pt-3 cursor-pointer" style={{ borderTop: "1px solid var(--border-hairline)" }}>
          <div>
            <div className="font-semibold text-[13.5px]">Kurangi Animasi (PC Spek Ringan)</div>
            <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
              Mematikan transisi gerak agar antarmuka berjalan seinstan mungkin.
            </div>
          </div>
          <input
            type="checkbox"
            checked={reduceMotion}
            onChange={(e) => setReduceMotion(e.target.checked)}
          />
        </label>

        <label className="flex items-center justify-between gap-4 pt-3 cursor-pointer" style={{ borderTop: "1px solid var(--border-hairline)" }}>
          <div>
            <div className="font-semibold text-[13.5px]">Mode Panduan Pemula</div>
            <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
              Menampilkan ikon bantuan (?) dan penjelasan ramah awam di setiap istilah akuntansi/pajak.
            </div>
          </div>
          <input
            type="checkbox"
            checked={beginnerGuideMode}
            onChange={(e) => setBeginnerGuideMode(e.target.checked)}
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
            {areaLabel === "Beranda" ? "Ringkasan Operasional Countimo" : areaLabel}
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
          { label: "Tema Visual", val: "Botanical Sage", note: "Light & Dark Mode" },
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

export function CountimoShell() {
  const { session, logout } = useAuth();
  const [activeAreaId, setActiveAreaId] = useState<AreaNavId>("penjualan");
  const [activeTabId, setActiveTabId] = useState<string>("faktur");
  const [activeDoctypeSlug, setActiveDoctypeSlug] = useState<string | null>("sales_invoice");
  const [viewKind, setViewKind] = useState<ShellViewKind>("doctype");
  const [treeMode, setTreeMode] = useState(false);

  const [bootPayload, setBootPayload] = useState<BootPayload | null>(null);
  const [loadedSchemas, setLoadedSchemas] = useState<Record<string, UiDoctypeSchema>>({});

  const [rows, setRows] = useState<Record<string, unknown>[]>([]);
  const [total, setTotal] = useState(0);
  const [treeNodes, setTreeNodes] = useState<TreeNodeItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [listError, setListError] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [catalogQuery, setCatalogQuery] = useState("");
  const [serverOnline, setServerOnline] = useState<boolean | null>(null);

  const [activeForm, setActiveForm] = useState<ActiveFormState | null>(null);
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [chips, setChips] = useState<OpenDocChip[]>([]);
  const [activeChipKey, setActiveChipKey] = useState<string | null>(null);

  const [commandOpen, setCommandOpen] = useState(false);
  const [catalogOpen, setCatalogOpen] = useState(false);
  const [aiOpen, setAiOpen] = useState(false);
  const [selectedWorkspaceName, setSelectedWorkspaceName] = useState<string | null>(null);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const [viewportWidth, setViewportWidth] = useState<number>(() =>
    typeof window !== "undefined" ? window.innerWidth : 1440,
  );
  const aiSessionIdRef = useRef<string | null>(null);
  const isTier0 = session.principal?.tier === "tier0_admin_server";

  useEffect(() => {
    const onResize = () => setViewportWidth(window.innerWidth);
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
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

  useEffect(() => {
    apiClient
      .getBoot()
      .then((boot) => {
        setBootPayload(boot);
        setServerOnline(true);
      })
      .catch(() => {
        apiClient
          .checkHealth()
          .then(() => setServerOnline(true))
          .catch(() => setServerOnline(false));
      });
  }, []);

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

  const fetchList = useCallback(async (slug: string, q: string) => {
    setLoading(true);
    setListError(null);
    try {
      const res = await apiClient.listDocs(slug, q);
      setRows(res.items);
      setTotal(res.total);
      setServerOnline(true);
    } catch (err) {
      setRows([]);
      setTotal(0);
      setServerOnline(false);
      setListError(err instanceof Error ? err.message : "Gagal menghubungi server");
    } finally {
      setLoading(false);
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
    if (viewKind === "doctype" && activeDoctypeSlug) {
      if (treeMode && currentSchema?.kind === "tree") {
        void fetchTree(activeDoctypeSlug);
      } else {
        void fetchList(activeDoctypeSlug, searchQuery);
      }
    }
  }, [viewKind, activeDoctypeSlug, searchQuery, treeMode, currentSchema?.kind, fetchList, fetchTree]);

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
    const kind = resolveTabViewKind(tab);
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
    const defaults: Record<string, unknown> = {};
    for (const tab of currentSchema.tabs) {
      for (const sec of tab.sections) {
        for (const col of sec.columns) {
          for (const f of col.fields) {
            if (f.default_value != null && f.default_value !== "") {
              if (f.widget === "checkbox") {
                defaults[f.fieldname] = f.default_value === "1" || f.default_value === "true";
              } else if (f.default_value === "Today") {
                defaults[f.fieldname] = new Date().toISOString().slice(0, 10);
              } else {
                defaults[f.fieldname] = f.default_value;
              }
            }
          }
        }
      }
    }
    setActiveForm({
      slug: currentSchema.slug,
      docName: "__new__",
      initialDoc: defaults,
      mode: "modal",
    });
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
      setActiveDoctypeSlug(slug);
      setViewKind("doctype");
      setTreeMode(false);
      setFormError(null);
      setActiveForm({
        slug,
        docName: "__new__",
        initialDoc: {},
        mode: "modal",
      });
    },
    [ensureSchema],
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
    async (promptText: string, files: File[]): Promise<AiPanelTurnResult> => {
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

  return (
    <div
      className="h-screen w-screen overflow-hidden flex gap-3 p-3"
      data-countimo-route={
        viewKind === "admin_server"
          ? "/admin-server"
          : activeDoctypeSlug
            ? `/${activeAreaId}/${activeDoctypeSlug}`
            : `/${activeAreaId}`
      }
    >
      <FloatingLeftRail activeArea={activeAreaId} onSelectArea={handleSelectArea} />

      <div className="flex-1 flex flex-col min-w-0 gap-2.5">
        <TopSegTrack
          area={currentArea}
          activeTabId={activeTabId}
          activeDoctypeSlug={activeDoctypeSlug}
          aiOpen={aiOpen}
          serverOnline={serverOnline}
          isTier0={isTier0}
          adminOpen={viewKind === "admin_server"}
          username={session.principal?.username ?? null}
          onSelectTab={handleSelectTab}
          onOpenCommandPalette={() => setCommandOpen(true)}
          onOpenCatalogModal={() => setCatalogOpen(true)}
          onOpenAdminConsole={() => {
            setActiveForm(null);
            setViewKind((cur) => (cur === "admin_server" ? "doctype" : "admin_server"));
          }}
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
              setActiveForm({
                slug: found.slug,
                docName: "__new__",
                initialDoc: {},
                mode: "fullscreen",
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

        <main className="flex-1 flex gap-3 min-h-0">
          <div className="flex-1 min-w-0 min-h-0 flex flex-col">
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
                onAskAi={() => setAiOpen(true)}
              />
            ) : viewKind === "admin_server" && isTier0 ? (
              <div className="flex-1 min-h-0 overflow-y-auto pr-1">
                <AdminServerConsole />
              </div>
            ) : viewKind === "report" ? (
              <ReportViewer />
            ) : viewKind === "print" ? (
              <PrintPreview />
            ) : viewKind === "bank_reconcile" ? (
              <BankReconcileView />
            ) : viewKind === "manufacturing" ? (
              <ManufacturingProgressView />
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
              <Phase3AutomationView />
            ) : viewKind === "messaging" ? (
              <Phase3MessagingView />
            ) : viewKind === "contacts" ? (
              <Phase3ContactsView />
            ) : viewKind === "analytics" ? (
              <Phase3AnalyticsView />
            ) : viewKind === "knowledge" ? (
              <Phase3KnowledgeView />
            ) : viewKind === "experience" ? (
              <ExperienceSettingsView />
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
                onSearchChange={setSearchQuery}
                onRefresh={() => void fetchList(currentSchema.slug, searchQuery)}
                onCreateNew={handleCreateNew}
                onOpenRow={(name) => void handleOpenRow(name)}
                onSwitchToTree={
                  currentSchema.kind === "tree" ? () => setTreeMode(true) : undefined
                }
                onAskAi={() => setAiOpen(true)}
              />
            ) : activeWorkspace ? (
              <div className="flex flex-col h-full min-h-0 gap-3">
                {activeWorkspaces.length > 1 && (
                  <div className="flex items-center gap-1.5 overflow-x-auto pb-1 shrink-0">
                    {activeWorkspaces.map((ws) => {
                      const active = ws.name === activeWorkspace.name;
                      return (
                        <button
                          key={ws.name}
                          type="button"
                          onClick={() => setSelectedWorkspaceName(ws.name)}
                          className="px-3 py-1 rounded-full text-[11.5px] font-medium whitespace-nowrap cursor-pointer"
                          style={{
                            backgroundColor: active ? "var(--accent-emerald)" : "var(--bg-surface)",
                            color: active ? "#FFFFFF" : "var(--text-secondary)",
                            border: `1px solid ${active ? "var(--accent-emerald)" : "var(--border-default)"}`,
                          }}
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
            onAskAi={() => setAiOpen(true)}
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
                  Katalog Lengkap {activeManifest.length} DocType Countimo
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
          className="fixed bottom-4 right-4 z-50 flex items-center gap-2 px-4 py-2.5 rounded-full text-[12.5px] font-medium"
          style={{
            backgroundColor: "#141715",
            color: "#FFFFFF",
            boxShadow: "var(--shadow-popover)",
          }}
        >
          <CheckCircle2 size={15} style={{ color: "#2FB383" }} />
          <span>{toastMsg}</span>
        </div>
      )}
    </div>
  );
}

function AuthGate() {
  const { session, refreshBootstrapStatus } = useAuth();

  useEffect(() => {
    void refreshBootstrapStatus().catch(() => {
      // Server offline atau sedang menyala: LoginView tetap tersedia
    });
  }, [refreshBootstrapStatus]);

  if (session.status === "bootstrap_required") {
    return (
      <div className="min-h-screen w-screen flex items-center justify-center p-4 overflow-y-auto">
        <BootstrapWizard />
      </div>
    );
  }

  if (session.status === "unauthenticated") {
    return (
      <div className="min-h-screen w-screen flex items-center justify-center p-4 overflow-y-auto">
        <LoginView />
      </div>
    );
  }

  return <CountimoShell />;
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
