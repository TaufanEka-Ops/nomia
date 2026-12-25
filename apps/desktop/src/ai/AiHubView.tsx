import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Activity,
  Brain,
  Check,
  Copy,
  Cpu,
  Network,
  PlugZap,
  Plus,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Terminal,
  Trash2,
  Wrench,
  X,
} from "lucide-react";
import {
  apiClient,
  type AgentCliApiItem,
  type AgentGraphEdge,
  type AgentGraphNode,
  type AgentHubLogItem,
  type AgentMcpItem,
  type AgentMemoryItem,
  type AgentSkillItem,
  type AgentToolCatalogItem,
} from "../engine/apiClient";
import { LlmProviderPanel } from "./LlmSettingsModal";
import { InteractiveKnowledgeGraph } from "./InteractiveKnowledgeGraph";
import { errorMessage } from "../components/domainViewUtils";
import { ErrorBanner, PageHeader, inputStyle } from "../components/phase3/Phase3Shared";

type AiHubTab = "provider" | "skills_tools" | "brain";

const LAYER_LABELS: Record<string, string> = {
  prompt_memory: "Prompt Memory",
  company_rule: "Aturan Perusahaan",
  user_preference: "Preferensi User",
  session_lesson: "Pelajaran Sesi",
  entity: "Entitas",
};

export function AiHubView() {
  const [tab, setTab] = useState<AiHubTab>("provider");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // Skills & Tools state
  const [skills, setSkills] = useState<AgentSkillItem[]>([]);
  const [mcps, setMcps] = useState<AgentMcpItem[]>([]);
  const [tools, setTools] = useState<AgentToolCatalogItem[]>([]);
  const [cliApis, setCliApis] = useState<AgentCliApiItem[]>([]);
  const [showSkillForm, setShowSkillForm] = useState(false);
  const [newSkillName, setNewSkillName] = useState("");
  const [newSkillSummary, setNewSkillSummary] = useState("");
  const [newSkillCategory, setNewSkillCategory] = useState("kustom");
  const [newSkillMd, setNewSkillMd] = useState("");
  const [showMcpForm, setShowMcpForm] = useState(false);
  const [newMcpName, setNewMcpName] = useState("");
  const [newMcpDirection, setNewMcpDirection] = useState<"client" | "server">("client");
  const [newMcpTransport, setNewMcpTransport] = useState<"streamable_http" | "http_sse" | "stdio">(
    "streamable_http",
  );
  const [newMcpEndpoint, setNewMcpEndpoint] = useState("");
  const [newMcpDesc, setNewMcpDesc] = useState("");

  // Brain / Memory state
  const [memories, setMemories] = useState<AgentMemoryItem[]>([]);
  const [pendingCount, setPendingCount] = useState(0);
  const [graphNodes, setGraphNodes] = useState<AgentGraphNode[]>([]);
  const [graphEdges, setGraphEdges] = useState<AgentGraphEdge[]>([]);
  const [logs, setLogs] = useState<AgentHubLogItem[]>([]);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);
  const [reviewText, setReviewText] = useState("");
  const [reviewing, setReviewing] = useState(false);
  const [layerFilter, setLayerFilter] = useState("all");

  const [newMemTitle, setNewMemTitle] = useState("");
  const [newMemLayer, setNewMemLayer] = useState("company_rule");
  const [newMemContent, setNewMemContent] = useState("");
  const [showMemForm, setShowMemForm] = useState(false);

  const loadSkillsTools = useCallback(async () => {
    try {
      const [sRes, mRes, tRes] = await Promise.all([
        apiClient.agentHub.listSkills(),
        apiClient.agentHub.listMcp(),
        apiClient.agentHub.listTools(),
      ]);
      setSkills(sRes.items);
      setMcps(mRes.items);
      setTools(tRes.tools);
      setCliApis(tRes.cli_apis);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat Skills & Tools AI."));
    }
  }, []);

  const loadBrain = useCallback(async () => {
    try {
      const [memRes, gRes, lRes] = await Promise.all([
        apiClient.agentHub.listMemories(),
        apiClient.agentHub.getGraph(),
        apiClient.agentHub.listLogs(),
      ]);
      setMemories(memRes.items);
      setPendingCount(memRes.pending_review);
      setGraphNodes(gRes.nodes);
      setGraphEdges(gRes.edges);
      setLogs(lRes.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat Brain / Memory AI."));
    }
  }, []);

  useEffect(() => {
    if (tab === "skills_tools") void loadSkillsTools();
    if (tab === "brain") void loadBrain();
  }, [tab, loadSkillsTools, loadBrain]);

  const handleToggleSkill = async (skill: AgentSkillItem) => {
    setError(null);
    try {
      await apiClient.agentHub.updateSkill(skill.id, {
        name: skill.name,
        category: skill.category,
        summary: skill.summary,
        content_md: skill.content_md,
        enabled: !skill.enabled,
        tags: skill.tags,
      });
      await loadSkillsTools();
      setNotice(`Skill "${skill.name}" ${!skill.enabled ? "diaktifkan" : "dinonaktifkan"}.`);
    } catch (err) {
      setError(errorMessage(err, "Gagal mengubah status skill."));
    }
  };

  const handleCreateSkill = async () => {
    if (!newSkillName.trim()) {
      setError("Nama skill wajib diisi.");
      return;
    }
    setError(null);
    try {
      await apiClient.agentHub.createSkill({
        name: newSkillName.trim(),
        category: newSkillCategory,
        summary: newSkillSummary.trim(),
        content_md: newSkillMd,
        tags: [newSkillCategory],
      });
      setNewSkillName("");
      setNewSkillSummary("");
      setNewSkillMd("");
      setShowSkillForm(false);
      await loadSkillsTools();
      setNotice("Skill kustom berhasil ditambahkan.");
    } catch (err) {
      setError(errorMessage(err, "Gagal menambahkan skill."));
    }
  };

  const handleCreateMcp = async () => {
    if (!newMcpName.trim() || !newMcpEndpoint.trim()) {
      setError("Nama dan URL / perintah MCP wajib diisi.");
      return;
    }
    setError(null);
    try {
      await apiClient.agentHub.createMcp({
        name: newMcpName.trim(),
        direction: newMcpDirection,
        transport: newMcpTransport,
        endpoint_or_cmd: newMcpEndpoint.trim(),
        description: newMcpDesc.trim(),
      });
      setNewMcpName("");
      setNewMcpEndpoint("");
      setNewMcpDesc("");
      setShowMcpForm(false);
      await loadSkillsTools();
      setNotice("Koneksi MCP berhasil ditambahkan.");
    } catch (err) {
      setError(errorMessage(err, "Gagal menambahkan koneksi MCP."));
    }
  };

  const handlePingMcp = async (mcp: AgentMcpItem) => {
    setError(null);
    try {
      const res = await apiClient.agentHub.pingMcp(mcp.id);
      await loadSkillsTools();
      setNotice(`Uji koneksi "${mcp.name}": ${res.item.status}.`);
    } catch (err) {
      setError(errorMessage(err, "Gagal menguji koneksi MCP."));
    }
  };

  const handleCopyMcpConfig = async () => {
    const snippet = JSON.stringify(
      {
        mcpServers: {
          "countimo-erp": {
            type: "streamable-http",
            url: "http://127.0.0.1:8443/api/v1/mcp",
            headers: {
              Authorization: "Bearer <COUNTIMO_JWT_TOKEN>",
            },
          },
        },
      },
      null,
      2,
    );
    try {
      await navigator.clipboard.writeText(snippet);
      setNotice("Konfigurasi JSON Nomia MCP Server disalin.");
    } catch {
      setNotice("Silakan salin konfigurasi MCP secara manual.");
    }
  };

  const handleCreateMemory = async () => {
    if (!newMemTitle.trim() || !newMemContent.trim()) {
      setError("Judul dan isi memori wajib diisi.");
      return;
    }
    setError(null);
    try {
      await apiClient.agentHub.createMemory({
        title: newMemTitle.trim(),
        layer: newMemLayer,
        content: newMemContent.trim(),
        status: "approved",
      });
      setNewMemTitle("");
      setNewMemContent("");
      setShowMemForm(false);
      await loadBrain();
      setNotice("Memori baru disimpan dan langsung aktif.");
    } catch (err) {
      setError(errorMessage(err, "Gagal menyimpan memori."));
    }
  };

  const handleReviewDecision = async (mem: AgentMemoryItem, decision: "approved" | "rejected") => {
    setError(null);
    try {
      await apiClient.agentHub.updateMemory(mem.id, { status: decision });
      await loadBrain();
      setNotice(
        decision === "approved"
          ? `Usulan "${mem.title}" disetujui & masuk ke prompt AI.`
          : `Usulan "${mem.title}" ditolak.`,
      );
    } catch (err) {
      setError(errorMessage(err, "Gagal memperbarui status memori."));
    }
  };

  const handleRunSelfImprove = async () => {
    if (reviewText.trim().length < 10) {
      setError("Tulis ringkasan koreksi/pelajaran minimal 10 karakter.");
      return;
    }
    setReviewing(true);
    setError(null);
    try {
      const res = await apiClient.agentHub.runSelfImproveReview({
        transcript_or_note: reviewText.trim(),
      });
      setReviewText("");
      await loadBrain();
      setNotice(res.message);
    } catch (err) {
      setError(errorMessage(err, "Gagal menjalankan review self-improvement."));
    } finally {
      setReviewing(false);
    }
  };

  const selectedNode = useMemo(
    () => graphNodes.find((n) => n.id === selectedNodeId) ?? null,
    [graphNodes, selectedNodeId],
  );
  const filteredMemories = useMemo(
    () => (layerFilter === "all" ? memories : memories.filter((m) => m.layer === layerFilter)),
    [memories, layerFilter],
  );

  const tabButton = (id: AiHubTab, label: string, icon: React.ReactNode, badge?: number) => (
    <button
      type="button"
      onClick={() => {
        setTab(id);
        setError(null);
        setNotice(null);
      }}
      data-countimo-action={`ai-hub-tab-${id}`}
      className={`inline-flex items-center gap-2 px-4 h-9 rounded-[10px] text-[13px] font-medium cursor-pointer transition-colors ${
        tab === id
          ? "bg-brand-500 text-white shadow-sm"
          : "text-[var(--text-secondary)] hover:bg-[var(--bg-subtle)]"
      }`}
    >
      {icon}
      <span>{label}</span>
      {badge && badge > 0 ? (
        <span className="px-1.5 py-0.5 rounded-full text-[10px] bg-amber-400 text-black font-bold">
          {badge}
        </span>
      ) : null}
    </button>
  );

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="ai_hub">
      <PageHeader
        title="Model & AI"
        subtitle="Atur provider model, Skills ERP, koneksi MCP 2-arah, CLI/API, serta Brain / Memory dengan Knowledge Graph interaktif."
      />

      {/* 3 clean tabs ala VS Code Copilot */}
      <div className="countimo-card p-2 flex flex-wrap items-center gap-2">
        {tabButton("provider", "Provider & Model", <Cpu size={15} />)}
        {tabButton("skills_tools", "Skills & Tools", <Wrench size={15} />)}
        {tabButton("brain", "Brain / Memory", <Brain size={15} />, pendingCount)}
      </div>

      <ErrorBanner message={error} />
      {notice && (
        <div className="px-3 py-2 rounded-lg text-[12px] bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/40 dark:text-emerald-300 dark:border-emerald-800">
          {notice}
        </div>
      )}

      {/* TAB 1: Provider & Model (existing panel) */}
      {tab === "provider" && <LlmProviderPanel mode="page" />}

      {/* TAB 2: Skills & Tools (Skills + 2-way MCP + CLI/API) */}
      {tab === "skills_tools" && (
        <div className="space-y-4">
          {/* Skills ERP */}
          <section className="countimo-card p-4 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Sparkles size={16} className="text-emerald-500" />
                <div>
                  <div className="font-semibold text-[14px]">Skills ERP Nomia</div>
                  <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                    Berbasis Markdown & Progressive Disclosure — hanya ringkasan singkat yang masuk prompt awal agar hemat token.
                  </div>
                </div>
              </div>
              <button
                type="button"
                onClick={() => setShowSkillForm((v) => !v)}
                className="countimo-btn-primary inline-flex items-center gap-1.5 px-3 h-8 text-[12px] cursor-pointer"
              >
                <Plus size={13} /> Tambah Skill
              </button>
            </div>

            {showSkillForm && (
              <div className="p-3 rounded-xl border space-y-2" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}>
                <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                  <input
                    value={newSkillName}
                    onChange={(e) => setNewSkillName(e.target.value)}
                    placeholder="Nama Skill (mis. SOP Penagihan B2B)"
                    className="px-2.5 h-8 rounded-lg text-[12px]"
                    style={inputStyle}
                  />
                  <select
                    value={newSkillCategory}
                    onChange={(e) => setNewSkillCategory(e.target.value)}
                    className="px-2.5 h-8 rounded-lg text-[12px]"
                    style={inputStyle}
                  >
                    <option value="kustom">Kustom</option>
                    <option value="keuangan">Keuangan</option>
                    <option value="pajak">Pajak</option>
                    <option value="penjualan">Penjualan</option>
                    <option value="operasional">Operasional</option>
                    <option value="dokumen">Dokumen</option>
                  </select>
                </div>
                <input
                  value={newSkillSummary}
                  onChange={(e) => setNewSkillSummary(e.target.value)}
                  placeholder="Ringkasan singkat (dipakai di Progressive Disclosure)"
                  className="w-full px-2.5 h-8 rounded-lg text-[12px]"
                  style={inputStyle}
                />
                <textarea
                  rows={3}
                  value={newSkillMd}
                  onChange={(e) => setNewSkillMd(e.target.value)}
                  placeholder="Isi instruksi Markdown skill..."
                  className="w-full p-2 rounded-lg text-[12px]"
                  style={inputStyle}
                />
                <div className="flex justify-end gap-2">
                  <button type="button" onClick={() => setShowSkillForm(false)} className="px-3 h-7 rounded-lg text-[12px] border cursor-pointer">
                    Batal
                  </button>
                  <button type="button" onClick={() => void handleCreateSkill()} className="countimo-btn-primary px-3 h-7 text-[12px] cursor-pointer">
                    Simpan Skill
                  </button>
                </div>
              </div>
            )}

            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              {skills.map((skill) => (
                <div
                  key={skill.id}
                  className="p-3 rounded-xl border flex flex-col gap-2"
                  style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}
                >
                  <div className="flex items-start justify-between gap-2">
                    <div>
                      <div className="font-semibold text-[13px]">{skill.name}</div>
                      <div className="text-[11px] mt-0.5" style={{ color: "var(--text-muted)" }}>
                        {skill.summary}
                      </div>
                    </div>
                    <button
                      type="button"
                      onClick={() => void handleToggleSkill(skill)}
                      className={`px-2.5 h-6 rounded-full text-[10px] font-semibold cursor-pointer ${
                        skill.enabled
                          ? "bg-emerald-500 text-white"
                          : "bg-gray-300 text-gray-700 dark:bg-gray-700 dark:text-gray-300"
                      }`}
                    >
                      {skill.enabled ? "Aktif" : "Nonaktif"}
                    </button>
                  </div>
                  <div className="flex items-center justify-between text-[10px]" style={{ color: "var(--text-muted)" }}>
                    <span className="uppercase">{skill.category} {skill.is_builtin ? "• Bawaan" : "• Kustom"}</span>
                    {!skill.is_builtin && (
                      <button
                        type="button"
                        onClick={() => void apiClient.agentHub.deleteSkill(skill.id).then(loadSkillsTools)}
                        className="text-red-500 cursor-pointer"
                      >
                        <Trash2 size={12} />
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          </section>

          {/* MCP 2-Arah */}
          <section className="countimo-card p-4 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <PlugZap size={16} className="text-sky-500" />
                <div>
                  <div className="font-semibold text-[14px]">Koneksi MCP (2-Arah)</div>
                  <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                    Hubungkan Nomia ke aplikasi luar (ArtCraft/Deskcraft, Obsidian, dll.) atau ekspos Nomia MCP Server ke VS Code / Claude / OpenCode.
                  </div>
                </div>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => void handleCopyMcpConfig()}
                  className="inline-flex items-center gap-1 px-2.5 h-8 rounded-lg text-[11px] border cursor-pointer"
                  style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
                >
                  <Copy size={12} /> Salin Config MCP Server
                </button>
                <button
                  type="button"
                  onClick={() => setShowMcpForm((v) => !v)}
                  className="countimo-btn-primary inline-flex items-center gap-1 px-3 h-8 text-[12px] cursor-pointer"
                >
                  <Plus size={13} /> Tambah MCP
                </button>
              </div>
            </div>

            {showMcpForm && (
              <div className="p-3 rounded-xl border space-y-2" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}>
                <div className="grid grid-cols-1 md:grid-cols-3 gap-2">
                  <input
                    value={newMcpName}
                    onChange={(e) => setNewMcpName(e.target.value)}
                    placeholder="Nama (mis. ArtCraft / Deskcraft)"
                    className="px-2.5 h-8 rounded-lg text-[12px]"
                    style={inputStyle}
                  />
                  <select
                    value={newMcpDirection}
                    onChange={(e) => setNewMcpDirection(e.target.value as "client" | "server")}
                    className="px-2.5 h-8 rounded-lg text-[12px]"
                    style={inputStyle}
                  >
                    <option value="client">Client (Keluar ke app lain)</option>
                    <option value="server">Server (Masuk ke Nomia)</option>
                  </select>
                  <select
                    value={newMcpTransport}
                    onChange={(e) =>
                      setNewMcpTransport(e.target.value as "streamable_http" | "http_sse" | "stdio")
                    }
                    className="px-2.5 h-8 rounded-lg text-[12px]"
                    style={inputStyle}
                  >
                    <option value="streamable_http">Streamable HTTP</option>
                    <option value="http_sse">HTTP / SSE</option>
                    <option value="stdio">stdio (Lokal CLI)</option>
                  </select>
                </div>
                <input
                  value={newMcpEndpoint}
                  onChange={(e) => setNewMcpEndpoint(e.target.value)}
                  placeholder="URL Endpoint (http://...) atau Perintah CLI"
                  className="w-full px-2.5 h-8 rounded-lg text-[12px]"
                  style={inputStyle}
                />
                <input
                  value={newMcpDesc}
                  onChange={(e) => setNewMcpDesc(e.target.value)}
                  placeholder="Deskripsi singkat koneksi"
                  className="w-full px-2.5 h-8 rounded-lg text-[12px]"
                  style={inputStyle}
                />
                <div className="flex justify-end gap-2">
                  <button type="button" onClick={() => setShowMcpForm(false)} className="px-3 h-7 rounded-lg text-[12px] border cursor-pointer">
                    Batal
                  </button>
                  <button type="button" onClick={() => void handleCreateMcp()} className="countimo-btn-primary px-3 h-7 text-[12px] cursor-pointer">
                    Simpan MCP
                  </button>
                </div>
              </div>
            )}

            <div className="space-y-2">
              {mcps.map((mcp) => (
                <div
                  key={mcp.id}
                  className="p-3 rounded-xl border flex flex-wrap items-center justify-between gap-3"
                  style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}
                >
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2 flex-wrap">
                      <span className="font-semibold text-[13px]">{mcp.name}</span>
                      <span className="px-2 py-0.5 rounded-full text-[10px] font-semibold bg-sky-100 text-sky-700 dark:bg-sky-900/40 dark:text-sky-300">
                        {mcp.direction === "server" ? "MCP Server" : "MCP Client"}
                      </span>
                      <span className="px-2 py-0.5 rounded-full text-[10px] bg-black/5 dark:bg-white/10">
                        {mcp.transport}
                      </span>
                      <span
                        className={`px-2 py-0.5 rounded-full text-[10px] font-medium ${
                          mcp.status === "connected" || mcp.status === "ready"
                            ? "bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300"
                            : mcp.status === "offline" || mcp.status === "error"
                              ? "bg-red-100 text-red-700 dark:bg-red-900/40 dark:text-red-300"
                              : "bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300"
                        }`}
                      >
                        {mcp.status}
                      </span>
                    </div>
                    <div className="text-[11px] font-mono mt-1 truncate" style={{ color: "var(--text-secondary)" }}>
                      {mcp.endpoint_or_cmd}
                    </div>
                    {mcp.description && (
                      <div className="text-[11px] mt-0.5" style={{ color: "var(--text-muted)" }}>
                        {mcp.description}
                      </div>
                    )}
                    {mcp.last_error && (
                      <div className="text-[11px] mt-0.5 text-amber-700 dark:text-amber-400">
                        {mcp.last_error}
                      </div>
                    )}
                  </div>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => void handlePingMcp(mcp)}
                      className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border cursor-pointer"
                      style={{ borderColor: "var(--border-default)" }}
                    >
                      <RefreshCw size={11} /> Uji
                    </button>
                    {mcp.id !== "mcp-countimo-server" && (
                      <button
                        type="button"
                        onClick={() => void apiClient.agentHub.deleteMcp(mcp.id).then(loadSkillsTools)}
                        className="p-1.5 text-red-500 cursor-pointer"
                      >
                        <Trash2 size={13} />
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          </section>

          {/* CLI & API Connectors + Built-in Tools */}
          <section className="countimo-card p-4 space-y-3">
            <div className="flex items-center gap-2">
              <Terminal size={16} className="text-brand-500" />
              <div>
                <div className="font-semibold text-[14px]">CLI / API Connectors & Katalog Flow Tools</div>
                <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                  Daftar allowlist resmi — agent tidak menjalankan shell bebas tanpa izin.
                </div>
              </div>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2">
              {cliApis.map((item) => (
                <div key={item.id} className="p-2.5 rounded-lg border text-[11px]" style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}>
                  <div className="font-semibold">{item.kind}</div>
                  <div className="font-mono text-[10px] truncate mt-0.5">{item.target}</div>
                  <div className="text-[10px] mt-0.5" style={{ color: "var(--text-muted)" }}>{item.access}</div>
                </div>
              ))}
            </div>
            <div className="pt-2 border-t text-[11px]" style={{ borderColor: "var(--border-hairline)" }}>
              <div className="font-semibold mb-2">Flow Tools Terdaftar ({tools.length})</div>
              <div className="flex flex-wrap gap-1.5">
                {tools.map((t) => (
                  <span
                    key={t.id}
                    title={t.description}
                    className="inline-flex items-center gap-1 px-2 py-1 rounded-full border text-[10px]"
                    style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
                  >
                    {t.requires_confirmation && <ShieldCheck size={10} className="text-amber-500" />}
                    {t.id}
                  </span>
                ))}
              </div>
            </div>
          </section>
        </div>
      )}

      {/* TAB 3: Brain / Memory (Knowledge Graph + Hermes Self-Improvement + Logs) */}
      {tab === "brain" && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 lg:grid-cols-12 gap-4">
            {/* Interactive Knowledge Graph */}
            <section className="lg:col-span-8 countimo-card p-4 space-y-2">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <Network size={16} className="text-indigo-500" />
                  <div>
                    <div className="font-semibold text-[14px]">Knowledge Graph</div>
                    <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                      Relasi interaktif antara Skill, Memori Perusahaan, Usulan Self-Improvement, dan MCP Server.
                    </div>
                  </div>
                </div>
                <div className="flex items-center gap-2 text-[10px]">
                  <span className="inline-flex items-center gap-1"><i className="w-2.5 h-2.5 rounded-full bg-emerald-500 inline-block" /> Skill</span>
                  <span className="inline-flex items-center gap-1"><i className="w-2.5 h-2.5 rounded-full bg-indigo-500 inline-block" /> Memory</span>
                  <span className="inline-flex items-center gap-1"><i className="w-2.5 h-2.5 rounded-full bg-amber-500 inline-block" /> Pending</span>
                  <span className="inline-flex items-center gap-1"><i className="w-2.5 h-2.5 rounded-full bg-sky-500 inline-block" /> MCP</span>
                </div>
              </div>

              <InteractiveKnowledgeGraph
                nodes={graphNodes}
                edges={graphEdges}
                selectedNodeId={selectedNodeId}
                onSelectNode={setSelectedNodeId}
              />
              {selectedNode && (
                <div className="p-2.5 rounded-lg text-[12px] border" style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}>
                  <b>{selectedNode.label}</b> • <span className="uppercase text-[10px]">{selectedNode.kind} ({selectedNode.group})</span>
                  {selectedNode.status ? ` • status: ${selectedNode.status}` : ""}
                </div>
              )}
            </section>

            {/* Hermes-style Self-Improvement Review Panel */}
            <section className="lg:col-span-4 countimo-card p-4 space-y-3 flex flex-col">
              <div className="flex items-center gap-2">
                <Sparkles size={16} className="text-amber-500" />
                <div>
                  <div className="font-semibold text-[14px]">Self-Improvement (Hermes)</div>
                  <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                    Usulkan pelajaran / koreksi baru agar masuk antrean Review sebelum diterapkan ke prompt AI.
                  </div>
                </div>
              </div>
              <textarea
                rows={6}
                value={reviewText}
                onChange={(e) => setReviewText(e.target.value)}
                placeholder="Contoh: Di perusahaan kami, faktur B2B selalu memakai termin NET 30 dan wajib mencantumkan nomor PO pelanggan."
                className="w-full p-2.5 rounded-xl text-[12px] flex-1"
                style={inputStyle}
              />
              <button
                type="button"
                onClick={() => void handleRunSelfImprove()}
                disabled={reviewing}
                data-countimo-action="run-self-improve-review"
                className="countimo-btn-primary inline-flex items-center justify-center gap-1.5 h-9 text-[12px] cursor-pointer disabled:opacity-60"
              >
                {reviewing ? <RefreshCw size={13} className="animate-spin" /> : <Brain size={13} />}
                Analisis & Ajukan Review
              </button>
              <button
                type="button"
                onClick={() => setShowMemForm((v) => !v)}
                className="inline-flex items-center justify-center gap-1.5 h-8 rounded-[10px] text-[12px] border cursor-pointer"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
              >
                <Plus size={13} /> Tambah Memori Langsung
              </button>
            </section>
          </div>

          {showMemForm && (
            <section className="countimo-card p-4 space-y-2">
              <div className="font-semibold text-[13px]">Tambah Memori Perusahaan</div>
              <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                <input
                  value={newMemTitle}
                  onChange={(e) => setNewMemTitle(e.target.value)}
                  placeholder="Judul memori"
                  className="px-2.5 h-8 rounded-lg text-[12px]"
                  style={inputStyle}
                />
                <select
                  value={newMemLayer}
                  onChange={(e) => setNewMemLayer(e.target.value)}
                  className="px-2.5 h-8 rounded-lg text-[12px]"
                  style={inputStyle}
                >
                  {Object.entries(LAYER_LABELS).map(([k, v]) => (
                    <option key={k} value={k}>
                      {v}
                    </option>
                  ))}
                </select>
              </div>
              <textarea
                rows={3}
                value={newMemContent}
                onChange={(e) => setNewMemContent(e.target.value)}
                placeholder="Isi aturan/preferensi..."
                className="w-full p-2 rounded-lg text-[12px]"
                style={inputStyle}
              />
              <div className="flex justify-end gap-2">
                <button type="button" onClick={() => setShowMemForm(false)} className="px-3 h-7 rounded-lg text-[12px] border cursor-pointer">
                  Batal
                </button>
                <button type="button" onClick={() => void handleCreateMemory()} className="countimo-btn-primary px-3 h-7 text-[12px] cursor-pointer">
                  Simpan Memori
                </button>
              </div>
            </section>
          )}

          {/* Memory List & Pending Review */}
          <section className="countimo-card p-4 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="font-semibold text-[14px]">
                Daftar Memori ({filteredMemories.length}) {pendingCount > 0 ? `• ${pendingCount} menunggu review` : ""}
              </div>
              <select
                value={layerFilter}
                onChange={(e) => setLayerFilter(e.target.value)}
                className="px-2.5 h-8 rounded-lg text-[12px]"
                style={inputStyle}
              >
                <option value="all">Semua Layer</option>
                {Object.entries(LAYER_LABELS).map(([k, v]) => (
                  <option key={k} value={k}>
                    {v}
                  </option>
                ))}
              </select>
            </div>
            <div className="space-y-2">
              {filteredMemories.map((mem) => (
                <div
                  key={mem.id}
                  className={`p-3 rounded-xl border space-y-1.5 ${
                    mem.status === "pending_review"
                      ? "border-amber-400 bg-amber-50/60 dark:bg-amber-950/25"
                      : ""
                  }`}
                  style={{
                    borderColor: mem.status === "pending_review" ? undefined : "var(--border-hairline)",
                    backgroundColor: mem.status === "pending_review" ? undefined : "var(--bg-subtle)",
                  }}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2 flex-wrap">
                      <span className="font-semibold text-[13px]">{mem.title}</span>
                      <span className="px-2 py-0.5 rounded-full text-[10px] bg-indigo-100 text-indigo-700 dark:bg-indigo-900/40 dark:text-indigo-300">
                        {LAYER_LABELS[mem.layer] ?? mem.layer}
                      </span>
                      <span
                        className={`px-2 py-0.5 rounded-full text-[10px] font-medium ${
                          mem.status === "approved"
                            ? "bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300"
                            : mem.status === "pending_review"
                              ? "bg-amber-200 text-amber-900"
                              : "bg-red-100 text-red-700"
                        }`}
                      >
                        {mem.status}
                      </span>
                    </div>
                    <div className="flex items-center gap-1.5">
                      {mem.status === "pending_review" && (
                        <>
                          <button
                            type="button"
                            onClick={() => void handleReviewDecision(mem, "approved")}
                            className="inline-flex items-center gap-1 px-2 h-6 rounded-lg text-[11px] bg-emerald-600 text-white cursor-pointer"
                          >
                            <Check size={11} /> Setujui
                          </button>
                          <button
                            type="button"
                            onClick={() => void handleReviewDecision(mem, "rejected")}
                            className="inline-flex items-center gap-1 px-2 h-6 rounded-lg text-[11px] bg-red-600 text-white cursor-pointer"
                          >
                            <X size={11} /> Tolak
                          </button>
                        </>
                      )}
                      <button
                        type="button"
                        onClick={() => void apiClient.agentHub.deleteMemory(mem.id).then(loadBrain)}
                        className="p-1 text-red-500 cursor-pointer"
                      >
                        <Trash2 size={12} />
                      </button>
                    </div>
                  </div>
                  <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
                    {mem.content}
                  </div>
                </div>
              ))}
            </div>
          </section>

          {/* Activity Logs */}
          <section className="countimo-card p-4 space-y-2">
            <div className="flex items-center gap-2 font-semibold text-[13px]">
              <Activity size={14} className="text-brand-500" />
              Log Aktivitas AI & Self-Improvement ({logs.length})
            </div>
            {logs.length === 0 ? (
              <div className="text-[12px]" style={{ color: "var(--text-muted)" }}>
                Belum ada log aktivitas.
              </div>
            ) : (
              <ul className="m-0 p-0 list-none space-y-1.5 text-[11px]">
                {logs.slice(0, 20).map((log) => (
                  <li
                    key={log.id}
                    className="p-2 rounded-lg flex flex-wrap items-center justify-between gap-2"
                    style={{ backgroundColor: "var(--bg-subtle)" }}
                  >
                    <span>
                      <b className="mr-1.5">[{log.event_type}]</b>
                      {log.summary}
                    </span>
                    <span style={{ color: "var(--text-muted)" }}>{log.actor}</span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
      )}
    </div>
  );
}
