import { useCallback, useEffect, useMemo, useState } from "react";
import { AnimatePresence } from "framer-motion";
import { CheckCircle2, Layers, X } from "lucide-react";
import { apiClient } from "./engine/apiClient";
import { MetadataFormView } from "./engine/MetadataFormView";
import { MetadataListView } from "./engine/MetadataListView";
import { GLOSSARY, MANIFEST, getSchema } from "./engine/schemaLoader";
import type { AreaNavId, OpenDocChip } from "./engine/types";
import { AiPanelOverlay } from "./shell/AiPanelOverlay";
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
    </div>
  );
}

function OverviewWorkspace({
  areaLabel,
  onSelectDoctype,
}: {
  areaLabel: string;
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
            Fase 0 Spike Generator: 50 DocType perwakilan (3.429 field) siap dibuka dan disimpan ke PostgreSQL 16 tanpa kode layar manual.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        {[
          { label: "DocType Spike Aktif", val: "50 / 50", note: "100% ter-generate" },
          { label: "Tabel Fisik PostgreSQL", val: "48 + 2 Single", note: "Migrasi sqlx siap" },
          { label: "Kamus Istilah Awam", val: `${GLOSSARY.length}`, note: "4 posisi hint aktif" },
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
            <span>Akses Cepat Modul Prioritas Spike 50</span>
          </div>
          <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
            Klik kartu mana saja untuk membuka List &amp; Form UI
          </span>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2.5">
          {MANIFEST.slice(0, 18).map((item) => (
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
  const [activeAreaId, setActiveAreaId] = useState<AreaNavId>("penjualan");
  const [activeTabId, setActiveTabId] = useState<string>("faktur");
  const [activeDoctypeSlug, setActiveDoctypeSlug] = useState<string | null>("sales_invoice");
  const [viewKind, setViewKind] = useState<"doctype" | "overview" | "experience">("doctype");

  const [rows, setRows] = useState<Record<string, unknown>[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [listError, setListError] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [serverOnline, setServerOnline] = useState<boolean | null>(null);

  const [activeForm, setActiveForm] = useState<ActiveFormState | null>(null);
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [chips, setChips] = useState<OpenDocChip[]>([]);
  const [activeChipKey, setActiveChipKey] = useState<string | null>(null);

  const [commandOpen, setCommandOpen] = useState(false);
  const [catalogOpen, setCatalogOpen] = useState(false);
  const [aiOpen, setAiOpen] = useState(false);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const [viewportWidth, setViewportWidth] = useState<number>(() =>
    typeof window !== "undefined" ? window.innerWidth : 1440,
  );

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
      .checkHealth()
      .then(() => setServerOnline(true))
      .catch(() => setServerOnline(false));
  }, []);

  const currentArea = useMemo(
    () => NAV_AREAS.find((a) => a.id === activeAreaId) ?? NAV_AREAS[0],
    [activeAreaId],
  );

  const currentSchema = useMemo(
    () => (activeDoctypeSlug ? getSchema(activeDoctypeSlug) : undefined),
    [activeDoctypeSlug],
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

  useEffect(() => {
    if (viewKind === "doctype" && activeDoctypeSlug) {
      void fetchList(activeDoctypeSlug, searchQuery);
    }
  }, [viewKind, activeDoctypeSlug, searchQuery, fetchList]);

  const navigateToDoctype = useCallback((slug: string) => {
    const schema = getSchema(slug);
    if (!schema) return;
    setActiveAreaId(schema.area_nav);
    const area = NAV_AREAS.find((a) => a.id === schema.area_nav);
    const matchedTab = area?.tabs.find(
      (t) => t.slug === slug || t.dropdown?.some((d) => d.slug === slug),
    );
    if (matchedTab) {
      setActiveTabId(matchedTab.id);
    }
    setActiveDoctypeSlug(slug);
    setViewKind("doctype");
    setActiveForm(null);
    setActiveChipKey(null);
    setSearchQuery("");
  }, []);

  const handleSelectArea = (areaId: AreaNavId) => {
    setActiveAreaId(areaId);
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
    if (tab.targetType === "overview") {
      setViewKind("overview");
      setActiveDoctypeSlug(null);
    } else if (tab.targetType === "experience") {
      setViewKind("experience");
      setActiveDoctypeSlug(null);
    } else {
      const targetSlug = overrideSlug ?? tab.slug ?? "sales_invoice";
      setActiveDoctypeSlug(targetSlug);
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
      let saved: Record<string, unknown>;
      if (activeForm.docName === "__new__") {
        saved = await apiClient.createDoc(activeForm.slug, payload);
        if (submit) {
          saved = await apiClient.updateDoc(
            activeForm.slug,
            String(saved.name),
            { docstatus: 1 },
          );
        }
      } else {
        if (submit) {
          payload.docstatus = 1;
        }
        saved = await apiClient.updateDoc(activeForm.slug, activeForm.docName, payload);
      }

      setToastMsg(
        submit
          ? `Dokumen ${String(saved.name)} berhasil disimpan & disubmit.`
          : `Dokumen ${String(saved.name)} berhasil disimpan ke PostgreSQL.`,
      );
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

  const activeFormSchema = activeForm ? getSchema(activeForm.slug) : undefined;
  const isNarrowViewport = viewportWidth < 1360;

  return (
    <div className="h-screen w-screen overflow-hidden flex gap-3 p-3">
      <FloatingLeftRail activeArea={activeAreaId} onSelectArea={handleSelectArea} />

      <div className="flex-1 flex flex-col min-w-0 gap-2.5">
        <TopSegTrack
          area={currentArea}
          activeTabId={activeTabId}
          activeDoctypeSlug={activeDoctypeSlug}
          aiOpen={aiOpen}
          serverOnline={serverOnline}
          onSelectTab={handleSelectTab}
          onOpenCommandPalette={() => setCommandOpen(true)}
          onOpenCatalogModal={() => setCatalogOpen(true)}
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
            ) : viewKind === "experience" ? (
              <ExperienceSettingsView />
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
                onAskAi={() => setAiOpen(true)}
              />
            ) : (
              <OverviewWorkspace
                areaLabel={currentArea.label}
                onSelectDoctype={navigateToDoctype}
              />
            )}
          </div>

          <AiPanelOverlay
            open={aiOpen}
            activeLabel={currentSchema?.label_id ?? currentArea.label}
            onClose={() => setAiOpen(false)}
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

      {/* Catalog Modal for all 50 Spike DocTypes */}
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
              className="flex items-center justify-between px-5 py-3.5"
              style={{ borderBottom: "1px solid var(--border-hairline)" }}
            >
              <div>
                <div className="font-semibold text-[15px]">
                  Katalog Lengkap 50 DocType Spike Generator
                </div>
                <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                  Seluruh entitas di bawah ini ter-generate dari Clean-Room specs/ dan siap dibuka &amp; disimpan.
                </div>
              </div>
              <button
                type="button"
                onClick={() => setCatalogOpen(false)}
                className="border-0 bg-transparent cursor-pointer p-1"
                style={{ color: "var(--text-muted)" }}
              >
                <X size={16} />
              </button>
            </div>
            <div className="p-4 overflow-y-auto grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5">
              {MANIFEST.map((item) => (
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
        manifest={MANIFEST}
        glossary={GLOSSARY}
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

export function App() {
  return (
    <ThemeProvider>
      <CountimoShell />
    </ThemeProvider>
  );
}

export default App;
