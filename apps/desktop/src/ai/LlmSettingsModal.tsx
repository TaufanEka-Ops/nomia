import { useEffect, useMemo, useState, type ReactNode } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Cloud,
  Cpu,
  Download,
  HardDrive,
  KeyRound,
  PlugZap,
  RefreshCw,
  ScanSearch,
  Server,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  X,
} from "lucide-react";
import {
  STABILITY_WARNING_TEXT,
  scanHardwareBrowserFallback,
  type LocalHardwareScanResult,
  type OllamaInstallResult,
  type OllamaModelRecommendation,
} from "./ollamaHardware";

export type LlmProviderKind = "open_ai_compat" | "gemini" | "anthropic" | "ollama";
export type LlmSettingsMode = "api" | "ollama" | "custom";

export interface MaskedLlmProviderConfig {
  provider_id: string;
  kind: LlmProviderKind;
  base_url: string;
  model: string;
  has_api_key: boolean;
  masked_key_hint?: string | null;
  is_active: boolean;
}

export interface LlmTestResult {
  ok: boolean;
  provider_id: string;
  latency_ms: number;
  message: string;
}

type InvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

export interface LlmProviderPanelProps {
  invokeFn?: InvokeFn;
  mode?: "modal" | "page";
  onSaved?: (config: MaskedLlmProviderConfig) => void;
}

interface LlmSettingsModalProps {
  open: boolean;
  onClose: () => void;
  invokeFn?: InvokeFn;
  onSaved?: (config: MaskedLlmProviderConfig) => void;
}

interface ApiProviderPreset {
  presetId: "openai" | "anthropic" | "gemini" | "deepseek" | "openrouter";
  providerId: string;
  kind: LlmProviderKind;
  label: string;
  description: string;
  defaultUrl: string;
  defaultModel: string;
  testId: string;
}

const OLLAMA_DEFAULT_URL = "http://127.0.0.1:11434";
const OLLAMA_DEFAULT_MODEL = "qwen2.5:7b";

const API_PRESETS: ApiProviderPreset[] = [
  {
    presetId: "openai",
    providerId: "open_ai_compat",
    kind: "open_ai_compat",
    label: "OpenAI",
    description: "GPT-4o mini & keluarga OpenAI",
    defaultUrl: "https://api.openai.com/v1",
    defaultModel: "gpt-4o-mini",
    testId: "llm-provider-tab-open_ai_compat",
  },
  {
    presetId: "anthropic",
    providerId: "anthropic",
    kind: "anthropic",
    label: "Anthropic Claude",
    description: "Claude Sonnet & Haiku",
    defaultUrl: "https://api.anthropic.com/v1",
    defaultModel: "claude-3-7-sonnet-latest",
    testId: "llm-provider-tab-anthropic",
  },
  {
    presetId: "gemini",
    providerId: "gemini",
    kind: "gemini",
    label: "Google Gemini",
    description: "Gemini Flash & Pro",
    defaultUrl: "https://generativelanguage.googleapis.com/v1beta",
    defaultModel: "gemini-2.5-flash",
    testId: "llm-provider-tab-gemini",
  },
  {
    presetId: "deepseek",
    providerId: "deepseek",
    kind: "open_ai_compat",
    label: "DeepSeek",
    description: "deepseek-chat & deepseek-reasoner",
    defaultUrl: "https://api.deepseek.com/v1",
    defaultModel: "deepseek-chat",
    testId: "llm-preset-deepseek",
  },
  {
    presetId: "openrouter",
    providerId: "openrouter",
    kind: "open_ai_compat",
    label: "OpenRouter",
    description: "Akses banyak model lewat satu key",
    defaultUrl: "https://openrouter.ai/api/v1",
    defaultModel: "openai/gpt-4o-mini",
    testId: "llm-preset-openrouter",
  },
];

const ANTHROPIC_CURATED_MODELS = [
  "claude-3-7-sonnet-latest",
  "claude-3-5-sonnet-latest",
  "claude-3-5-haiku-latest",
];

const GEMINI_CURATED_MODELS = ["gemini-2.5-flash", "gemini-2.5-pro", "gemini-2.0-flash"];

const KIND_LABELS: Record<LlmProviderKind, string> = {
  open_ai_compat: "OpenAI-compatible",
  anthropic: "Anthropic",
  gemini: "Gemini",
  ollama: "Ollama Lokal",
};

const INPUT_CLASS =
  "w-full rounded-lg border border-gray-300 bg-white px-3.5 py-2.5 text-sm text-gray-800 placeholder:text-gray-400 focus:border-brand-500 focus:outline-none focus:ring-2 focus:ring-brand-500/20 dark:border-gray-700 dark:bg-gray-900 dark:text-white dark:placeholder:text-gray-500";

async function defaultInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

function hasTauriRuntime(): boolean {
  if (typeof window === "undefined") return false;
  return Boolean((window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__);
}

function errorMessage(err: unknown, fallback: string): string {
  if (typeof err === "string" && err.trim()) return err;
  if (err instanceof Error && err.message.trim()) return err.message;
  return fallback;
}

async function scanModelsViaBrowser(
  kind: LlmProviderKind,
  baseUrl: string,
  apiKey: string | null,
): Promise<string[]> {
  const base = baseUrl.trim().replace(/\/+$/, "");
  if (!base) {
    throw new Error("Endpoint Base URL wajib diisi sebelum memindai model.");
  }
  if (kind === "anthropic") return [...ANTHROPIC_CURATED_MODELS];
  if (kind === "gemini") return [...GEMINI_CURATED_MODELS];

  const isOllama = kind === "ollama";
  const url = isOllama ? `${base}/api/tags` : `${base}/models`;
  let response: Response;
  try {
    response = await fetch(url, {
      method: "GET",
      headers: !isOllama && apiKey ? { Authorization: `Bearer ${apiKey}` } : undefined,
    });
  } catch {
    if (isOllama) {
      throw new Error(
        `Tidak dapat menghubungi Ollama di ${base}. Pastikan Ollama sudah berjalan dan mengizinkan CORS (OLLAMA_ORIGINS=*).`,
      );
    }
    throw new Error(
      `Tidak dapat menghubungi ${base}. Periksa koneksi internet, Base URL, dan pengaturan CORS provider.`,
    );
  }

  if (!response.ok) {
    throw new Error(
      isOllama
        ? `Ollama mengembalikan HTTP ${response.status}. Periksa kembali alamat server Ollama.`
        : `Provider menolak permintaan daftar model (HTTP ${response.status}). Periksa API Key dan Base URL.`,
    );
  }

  const raw = (await response.json()) as Record<string, unknown>;
  let models: string[] = [];
  if (isOllama) {
    const items = Array.isArray(raw.models) ? raw.models : [];
    models = items
      .map((item) => {
        const rec = item as Record<string, unknown>;
        const name = rec.name ?? rec.model;
        return typeof name === "string" ? name.trim() : "";
      })
      .filter(Boolean);
  } else {
    const items = Array.isArray(raw.data) ? raw.data : Array.isArray(raw.models) ? raw.models : [];
    models = items
      .map((item) => {
        const rec = item as Record<string, unknown>;
        const name = rec.id ?? rec.name;
        return typeof name === "string" ? name.trim() : "";
      })
      .filter(Boolean);
  }
  if (models.length === 0) {
    throw new Error(
      "Provider tidak mengembalikan daftar model. Anda tetap bisa mengetik nama model secara manual.",
    );
  }
  return models;
}

function ModeTabButton({
  active,
  icon,
  title,
  subtitle,
  testId,
  onClick,
}: {
  active: boolean;
  icon: ReactNode;
  title: string;
  subtitle: string;
  testId: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      data-testid={testId}
      aria-pressed={active}
      onClick={onClick}
      className={`flex items-start gap-3 rounded-xl border p-3.5 text-left transition-colors cursor-pointer ${
        active
          ? "border-brand-500 bg-brand-50 text-brand-600 dark:border-brand-500/70 dark:bg-brand-500/15 dark:text-brand-400"
          : "border-gray-200 bg-white text-gray-700 hover:bg-gray-50 dark:border-gray-800 dark:bg-gray-900 dark:text-gray-300 dark:hover:bg-gray-800"
      }`}
    >
      <span
        className={`mt-0.5 flex h-9 w-9 shrink-0 items-center justify-center rounded-lg ${
          active
            ? "bg-brand-500 text-white"
            : "bg-gray-100 text-gray-500 dark:bg-gray-800 dark:text-gray-400"
        }`}
      >
        {icon}
      </span>
      <span className="min-w-0">
        <span className="block text-sm font-semibold">{title}</span>
        <span className="mt-0.5 block text-xs text-gray-500 dark:text-gray-400">{subtitle}</span>
      </span>
    </button>
  );
}

function FormField({
  label,
  hint,
  children,
}: {
  label: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">{label}</label>
      {children}
      {hint && <p className="m-0 text-xs text-gray-500 dark:text-gray-400">{hint}</p>}
    </div>
  );
}

function ModelScanResults({
  models,
  selectedModel,
  scanning,
  scanError,
  onSelect,
}: {
  models: string[];
  selectedModel: string;
  scanning: boolean;
  scanError: string | null;
  onSelect: (model: string) => void;
}) {
  return (
    <>
      {scanError && (
        <div
          data-testid="llm-scan-error"
          className="rounded-lg border border-red-200 bg-red-50 px-3.5 py-2.5 text-xs text-red-700 dark:border-red-500/30 dark:bg-red-500/10 dark:text-red-300"
        >
          {scanError}
        </div>
      )}
      {models.length > 0 && (
        <div
          data-testid="llm-scan-results"
          className="rounded-xl border border-gray-200 bg-gray-50 p-3 dark:border-gray-800 dark:bg-gray-800/40"
        >
          <div className="mb-2 flex items-center justify-between gap-2">
            <span className="text-xs font-semibold text-gray-600 dark:text-gray-300">
              {scanning ? "Memindai model..." : `${models.length} model ditemukan — klik untuk memilih`}
            </span>
          </div>
          <div className="flex flex-wrap gap-2">
            {models.map((item) => {
              const selected = item === selectedModel;
              return (
                <button
                  key={item}
                  type="button"
                  data-testid={`llm-model-option-${item}`}
                  onClick={() => onSelect(item)}
                  className={`rounded-full border px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer ${
                    selected
                      ? "border-brand-500 bg-brand-500 text-white"
                      : "border-gray-200 bg-white text-gray-700 hover:border-brand-400 hover:text-brand-600 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-200 dark:hover:border-brand-500 dark:hover:text-brand-400"
                  }`}
                >
                  {item}
                </button>
              );
            })}
          </div>
        </div>
      )}
    </>
  );
}

/**
 * Reusable Model & AI settings panel (TailAdmin v2).
 * Works as a full page (Setelan → Model & AI) or inside the AI overlay modal.
 * Raw API keys are only sent to Tauri commands backed by the OS Keyring — never localStorage,
 * sessionStorage, or the Countimo server.
 */
export function LlmProviderPanel({
  invokeFn = defaultInvoke,
  mode = "page",
  onSaved,
}: LlmProviderPanelProps) {
  const [modeTab, setModeTab] = useState<LlmSettingsMode>("api");
  const [apiPresetId, setApiPresetId] = useState<ApiProviderPreset["presetId"]>("openai");
  const [baseUrl, setBaseUrl] = useState(API_PRESETS[0].defaultUrl);
  const [model, setModel] = useState(API_PRESETS[0].defaultModel);
  const [customProviderId, setCustomProviderId] = useState("");
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [hasKey, setHasKey] = useState(false);
  const [maskedHint, setMaskedHint] = useState<string | null>(null);
  const [savedProviders, setSavedProviders] = useState<MaskedLlmProviderConfig[]>([]);
  const [models, setModels] = useState<string[]>([]);
  const [scanError, setScanError] = useState<string | null>(null);
  const [scanning, setScanning] = useState(false);
  const [hwScan, setHwScan] = useState<LocalHardwareScanResult | null>(null);
  const [hwScanning, setHwScanning] = useState(false);
  const [hwError, setHwError] = useState<string | null>(null);
  const [installingOllama, setInstallingOllama] = useState(false);
  const [confirmInstallOpen, setConfirmInstallOpen] = useState(false);
  const [installResult, setInstallResult] = useState<OllamaInstallResult | null>(null);
  const [pullingModel, setPullingModel] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [statusIsError, setStatusIsError] = useState(false);
  const [testResult, setTestResult] = useState<LlmTestResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [refreshTick, setRefreshTick] = useState(0);

  const currentPreset = useMemo(
    () => API_PRESETS.find((p) => p.presetId === apiPresetId) ?? API_PRESETS[0],
    [apiPresetId],
  );
  const browserMode = !hasTauriRuntime();

  useEffect(() => {
    let cancelled = false;
    async function loadSavedProviders() {
      try {
        const list = await invokeFn<MaskedLlmProviderConfig[]>("list_llm_provider_configs");
        if (!cancelled) {
          setSavedProviders(Array.isArray(list) ? list : []);
        }
      } catch {
        if (!cancelled) setSavedProviders([]);
      }
    }
    void loadSavedProviders();
    return () => {
      cancelled = true;
    };
  }, [invokeFn, refreshTick]);

  useEffect(() => {
    let cancelled = false;
    const providerId = modeTab === "api" ? currentPreset.providerId : modeTab === "ollama" ? "ollama" : null;
    if (!providerId) return;
    async function loadConfig() {
      try {
        const cfg = await invokeFn<MaskedLlmProviderConfig>("load_llm_provider_config", {
          providerId,
        });
        if (cancelled || !cfg) return;
        if (cfg.base_url) setBaseUrl(cfg.base_url);
        if (cfg.model) setModel(cfg.model);
        setHasKey(Boolean(cfg.has_api_key));
        setMaskedHint(cfg.masked_key_hint ?? null);
      } catch {
        // Default preset values remain when the provider has not been saved yet.
      }
    }
    void loadConfig();
    return () => {
      cancelled = true;
    };
  }, [modeTab, currentPreset.providerId, invokeFn]);

  const resetMessages = () => {
    setStatusMsg(null);
    setStatusIsError(false);
    setTestResult(null);
    setScanError(null);
    setModels([]);
  };

  const selectModeTab = (nextMode: LlmSettingsMode) => {
    resetMessages();
    setApiKeyInput("");
    setModeTab(nextMode);
    if (nextMode === "api") {
      setBaseUrl(currentPreset.defaultUrl);
      setModel(currentPreset.defaultModel);
      setHasKey(false);
      setMaskedHint(null);
    } else if (nextMode === "ollama") {
      setBaseUrl(OLLAMA_DEFAULT_URL);
      setModel(OLLAMA_DEFAULT_MODEL);
      setHasKey(false);
      setMaskedHint(null);
    } else {
      setCustomProviderId("");
      setBaseUrl("");
      setModel("");
      setHasKey(false);
      setMaskedHint(null);
    }
  };

  const selectApiPreset = (preset: ApiProviderPreset) => {
    resetMessages();
    setApiKeyInput("");
    setApiPresetId(preset.presetId);
    setBaseUrl(preset.defaultUrl);
    setModel(preset.defaultModel);
    setHasKey(false);
    setMaskedHint(null);
  };

  const activeKind: LlmProviderKind =
    modeTab === "ollama" ? "ollama" : modeTab === "custom" ? "open_ai_compat" : currentPreset.kind;
  const activeProviderId =
    modeTab === "ollama"
      ? "ollama"
      : modeTab === "custom"
        ? customProviderId.trim()
        : currentPreset.providerId;

  const performScan = async () => {
    setScanning(true);
    setScanError(null);
    setModels([]);
    const trimmedKey = apiKeyInput.trim() || null;
    const trimmedBase = baseUrl.trim();
    try {
      let list: string[];
      if (invokeFn === defaultInvoke && browserMode) {
        list = await scanModelsViaBrowser(activeKind, trimmedBase, trimmedKey);
      } else {
        list = await invokeFn<string[]>("scan_llm_models", {
          input: {
            kind: activeKind,
            base_url: trimmedBase,
            api_key: trimmedKey,
            provider_id: activeProviderId || null,
          },
        });
      }
      if (!Array.isArray(list) || list.length === 0) {
        throw new Error(
          "Provider tidak mengembalikan daftar model. Anda tetap bisa mengetik nama model secara manual.",
        );
      }
      setModels(list);
    } catch (err) {
      setScanError(
        errorMessage(
          err,
          "Gagal memindai daftar model. Periksa Base URL / API Key, atau ketik nama model secara manual.",
        ),
      );
    } finally {
      setScanning(false);
    }
  };

  const handleSave = async () => {
    const trimmedProviderId = modeTab === "custom" ? customProviderId.trim() : activeProviderId;
    const trimmedBaseUrl = baseUrl.trim();
    const trimmedModel = model.trim();

    if (!trimmedProviderId) {
      setStatusIsError(true);
      setStatusMsg("Nama / ID Provider wajib diisi (contoh: tencent_hunyuan).");
      return;
    }
    if (!trimmedBaseUrl) {
      setStatusIsError(true);
      setStatusMsg("Endpoint Base URL wajib diisi.");
      return;
    }
    if (!trimmedModel) {
      setStatusIsError(true);
      setStatusMsg("Nama model wajib diisi atau pilih dari hasil Scan Model.");
      return;
    }

    setBusy(true);
    setStatusMsg(null);
    setStatusIsError(false);
    try {
      const saved = await invokeFn<MaskedLlmProviderConfig>("save_llm_provider_config", {
        input: {
          provider_id: trimmedProviderId,
          kind: activeKind,
          base_url: trimmedBaseUrl,
          model: trimmedModel,
          api_key: apiKeyInput.trim() ? apiKeyInput.trim() : null,
          set_active: true,
        },
      });
      setApiKeyInput("");
      if (saved) {
        setHasKey(Boolean(saved.has_api_key));
        setMaskedHint(saved.masked_key_hint ?? null);
        onSaved?.(saved);
      }
      setStatusIsError(false);
      setStatusMsg(
        activeKind === "ollama"
          ? "Konfigurasi Ollama lokal berhasil disimpan dan diaktifkan."
          : "Konfigurasi & API Key disimpan aman di OS Keyring desktop dan langsung diaktifkan.",
      );
      setRefreshTick((tick) => tick + 1);
    } catch (err) {
      setStatusIsError(true);
      setStatusMsg(errorMessage(err, "Gagal menyimpan konfigurasi LLM. Silakan coba lagi."));
    } finally {
      setBusy(false);
    }
  };

  const handleTest = async () => {
    if (!activeProviderId) {
      setTestResult({
        ok: false,
        provider_id: "",
        latency_ms: 0,
        message: "Nama / ID Provider wajib diisi sebelum menguji koneksi.",
      });
      return;
    }
    setBusy(true);
    setTestResult(null);
    try {
      if (invokeFn === defaultInvoke && browserMode) {
        throw new Error(
          "Tes koneksi penyimpanan aman hanya tersedia di aplikasi desktop Tauri. Pengaturan tetap bisa dicoba lewat Scan Model.",
        );
      }
      const res = await invokeFn<LlmTestResult>("test_llm_provider_config", {
        providerId: activeProviderId,
      });
      setTestResult(res);
    } catch (err) {
      setTestResult({
        ok: false,
        provider_id: activeProviderId,
        latency_ms: 0,
        message: errorMessage(err, "Gagal menguji koneksi LLM. Periksa kembali pengaturan Anda."),
      });
    } finally {
      setBusy(false);
    }
  };

  const renderModelField = (placeholder: string) => (
    <FormField
      label="Nama Model"
      hint="Klik Scan Model untuk melihat daftar model, atau ketik nama model secara manual."
    >
      <div className="flex flex-col gap-2 sm:flex-row">
        <input
          type="text"
          data-testid="llm-model-input"
          value={model}
          onChange={(e) => setModel(e.target.value)}
          placeholder={placeholder}
          className={INPUT_CLASS}
        />
        <button
          type="button"
          data-testid="llm-scan-btn"
          disabled={scanning || busy}
          onClick={() => void performScan()}
          className="inline-flex shrink-0 items-center justify-center gap-1.5 rounded-lg border border-gray-300 bg-white px-3.5 py-2.5 text-sm font-medium text-gray-700 transition-colors hover:bg-gray-50 disabled:cursor-not-allowed disabled:opacity-60 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-200 dark:hover:bg-gray-800 cursor-pointer"
        >
          {scanning ? (
            <RefreshCw size={15} className="animate-spin" />
          ) : (
            <ScanSearch size={15} />
          )}
          <span>{scanning ? "Memindai..." : "Scan Model"}</span>
        </button>
      </div>
    </FormField>
  );

  const renderScanResults = () => (
    <ModelScanResults
      models={models}
      selectedModel={model}
      scanning={scanning}
      scanError={scanError}
      onSelect={(picked) => setModel(picked)}
    />
  );

  const renderActions = () => (
    <div className="flex flex-wrap items-center justify-between gap-3 border-t border-gray-100 pt-4 dark:border-gray-800">
      <button
        type="button"
        data-testid="llm-test-btn"
        disabled={busy}
        onClick={() => void handleTest()}
        className="inline-flex items-center gap-1.5 rounded-lg border border-gray-300 bg-white px-3.5 py-2 text-sm font-medium text-gray-700 transition-colors hover:bg-gray-50 disabled:cursor-not-allowed disabled:opacity-60 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-200 dark:hover:bg-gray-800 cursor-pointer"
      >
        <PlugZap size={15} />
        <span>Tes Koneksi</span>
      </button>
      <button
        type="button"
        data-testid="llm-save-btn"
        disabled={busy}
        onClick={() => void handleSave()}
        className="inline-flex items-center gap-1.5 rounded-lg bg-brand-500 px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-brand-600 disabled:cursor-not-allowed disabled:opacity-60 cursor-pointer"
      >
        <CheckCircle2 size={15} />
        <span>{busy ? "Menyimpan..." : "Simpan & Aktifkan"}</span>
      </button>
    </div>
  );

  const content = (
    <>
      {browserMode && (
        <div
          data-testid="llm-browser-banner"
          className="flex items-start gap-2.5 rounded-xl border border-blue-200 bg-blue-50 px-3.5 py-3 text-xs text-blue-800 dark:border-blue-500/30 dark:bg-blue-500/10 dark:text-blue-200"
        >
          <ShieldCheck size={16} className="mt-0.5 shrink-0" />
          <span>
            Mode pengembangan browser: demi keamanan, API Key tidak pernah disimpan di localStorage
            atau browser. Penyimpanan aman OS Keyring aktif saat aplikasi berjalan sebagai desktop
            Tauri.
          </span>
        </div>
      )}

      <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-3">
        <ModeTabButton
          active={modeTab === "api"}
          icon={<Cloud size={17} />}
          title="API Key"
          subtitle="Provider populer"
          testId="llm-mode-tab-api"
          onClick={() => selectModeTab("api")}
        />
        <ModeTabButton
          active={modeTab === "ollama"}
          icon={<HardDrive size={17} />}
          title="Ollama Lokal"
          subtitle="Tanpa cloud & API Key"
          testId="llm-provider-tab-ollama"
          onClick={() => selectModeTab("ollama")}
        />
        <ModeTabButton
          active={modeTab === "custom"}
          icon={<SlidersHorizontal size={17} />}
          title="Custom Provider"
          subtitle="Provider lain / OpenAI-compatible"
          testId="llm-mode-tab-custom"
          onClick={() => selectModeTab("custom")}
        />
      </div>

      <div className="rounded-2xl border border-gray-200 bg-white p-4 dark:border-gray-800 dark:bg-gray-900 md:p-5">
        {modeTab === "api" && (
          <div className="space-y-5">
            <div className="space-y-2.5">
              <div className="text-sm font-semibold text-gray-800 dark:text-white">
                1. Pilih Provider
              </div>
              <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
                {API_PRESETS.map((preset) => {
                  const active = preset.presetId === apiPresetId;
                  return (
                    <button
                      key={preset.presetId}
                      type="button"
                      data-testid={preset.testId}
                      aria-pressed={active}
                      onClick={() => selectApiPreset(preset)}
                      className={`rounded-xl border px-3.5 py-2.5 text-left transition-colors cursor-pointer ${
                        active
                          ? "border-brand-500 bg-brand-50 dark:border-brand-500/70 dark:bg-brand-500/15"
                          : "border-gray-200 bg-white hover:bg-gray-50 dark:border-gray-800 dark:bg-gray-900 dark:hover:bg-gray-800"
                      }`}
                    >
                      <div
                        className={`text-sm font-semibold ${
                          active
                            ? "text-brand-600 dark:text-brand-400"
                            : "text-gray-800 dark:text-gray-200"
                        }`}
                      >
                        {preset.label}
                      </div>
                      <div className="mt-0.5 text-[11px] text-gray-500 dark:text-gray-400">
                        {preset.description}
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="space-y-4">
              <FormField
                label="Endpoint Base URL"
                hint="Sudah terisi otomatis sesuai provider. Ubah hanya jika Anda memakai endpoint lain."
              >
                <input
                  type="text"
                  data-testid="llm-base-url-input"
                  value={baseUrl}
                  onChange={(e) => setBaseUrl(e.target.value)}
                  className={INPUT_CLASS}
                />
              </FormField>

              <FormField
                label="API Key"
                hint="Disimpan aman di OS Keyring desktop. Tidak pernah ditulis ke localStorage atau dikirim ke server Nomia."
              >
                <input
                  type="password"
                  data-testid="llm-api-key-input"
                  value={apiKeyInput}
                  onChange={(e) => setApiKeyInput(e.target.value)}
                  autoComplete="off"
                  placeholder={
                    hasKey
                      ? `Tersimpan aman (${maskedHint ?? "OS Keyring"}) — isi untuk mengganti`
                      : "Tempel API Key di sini..."
                  }
                  className={INPUT_CLASS}
                />
              </FormField>

              {renderModelField(currentPreset.defaultModel)}
              {renderScanResults()}
            </div>

            {renderActions()}
          </div>
        )}

        {modeTab === "ollama" && (
          <div className="space-y-5">
            <div className="flex items-start gap-2.5 rounded-xl border border-emerald-200 bg-emerald-50 p-3.5 text-xs text-emerald-800 dark:border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-200">
              <Sparkles size={16} className="mt-0.5 shrink-0" />
              <span>
                Ollama berjalan lokal di komputer Anda. Tidak perlu API Key dan tidak ada data yang
                dikirim ke cloud. Gunakan <b>Scan Hardware PC</b> untuk rekomendasi model paling cocok.
              </span>
            </div>

            {/* Peringatan Stabilitas RAM / Tab Browser */}
            <div
              data-testid="ollama-stability-warning"
              className="flex items-start gap-2.5 rounded-xl border border-amber-300 bg-amber-50 p-3.5 text-xs text-amber-900 dark:border-amber-500/40 dark:bg-amber-500/10 dark:text-amber-200"
            >
              <AlertTriangle size={16} className="mt-0.5 shrink-0" />
              <span>{hwScan?.stability_warning ?? STABILITY_WARNING_TEXT}</span>
            </div>

            {/* Hardware Scanner & Auto-Install Card */}
            <div className="rounded-xl border border-gray-200 bg-gray-50/70 p-4 space-y-3 dark:border-gray-800 dark:bg-gray-900/50">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <Cpu size={16} className="text-brand-500" />
                  <div>
                    <div className="text-sm font-semibold text-gray-800 dark:text-gray-100">
                      Scan Hardware & Rekomendasi Model
                    </div>
                    <div className="text-[11px] text-gray-500 dark:text-gray-400">
                      Otomatis mengurutkan hingga 5 model dari yang paling cerdas dan lancar di PC ini.
                    </div>
                  </div>
                </div>
                <button
                  type="button"
                  data-countimo-action="scan-ollama-hardware"
                  disabled={hwScanning}
                  onClick={async () => {
                    setHwScanning(true);
                    setHwError(null);
                    setInstallResult(null);
                    try {
                      let result: LocalHardwareScanResult;
                      if (!(invokeFn === defaultInvoke && browserMode)) {
                        result = await invokeFn<LocalHardwareScanResult>(
                          "scan_local_hardware_for_ollama",
                          { baseUrl: baseUrl.trim() || OLLAMA_DEFAULT_URL },
                        );
                      } else {
                        result = await scanHardwareBrowserFallback(
                          baseUrl.trim() || OLLAMA_DEFAULT_URL,
                        );
                      }
                      setHwScan(result);
                      if (result.installed_models.length > 0) {
                        setModels(result.installed_models);
                      }
                    } catch (err) {
                      setHwError(err instanceof Error ? err.message : String(err));
                    } finally {
                      setHwScanning(false);
                    }
                  }}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-brand-500 px-3 h-8 text-xs font-medium text-white hover:bg-brand-600 cursor-pointer disabled:opacity-60"
                >
                  <RefreshCw size={13} className={hwScanning ? "animate-spin" : ""} />
                  {hwScanning ? "Memindai..." : "Scan Hardware PC"}
                </button>
              </div>

              {hwError && (
                <div className="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-800 dark:bg-red-950/30 dark:text-red-300">
                  {hwError}
                </div>
              )}

              {hwScan && (
                <div className="space-y-3">
                  {/* Compact Hardware Summary */}
                  <div className="grid grid-cols-2 sm:grid-cols-4 gap-2 text-xs">
                    <div className="rounded-lg border border-gray-200 bg-white p-2.5 dark:border-gray-800 dark:bg-gray-900">
                      <div className="text-[10px] text-gray-500">RAM Total / Tersedia</div>
                      <div className="font-semibold text-gray-800 dark:text-gray-100">
                        {hwScan.total_ram_gb.toFixed(1)} / {hwScan.available_ram_gb.toFixed(1)} GB
                      </div>
                    </div>
                    <div className="rounded-lg border border-gray-200 bg-white p-2.5 dark:border-gray-800 dark:bg-gray-900">
                      <div className="text-[10px] text-gray-500">CPU</div>
                      <div className="font-semibold text-gray-800 dark:text-gray-100 truncate" title={hwScan.cpu_name}>
                        {hwScan.cpu_cores} core
                      </div>
                    </div>
                    <div className="rounded-lg border border-gray-200 bg-white p-2.5 dark:border-gray-800 dark:bg-gray-900">
                      <div className="text-[10px] text-gray-500">GPU / VRAM</div>
                      <div className="font-semibold text-gray-800 dark:text-gray-100 truncate">
                        {hwScan.vram_gb ? `${hwScan.vram_gb.toFixed(1)} GB` : "CPU-only"}
                      </div>
                    </div>
                    <div className="rounded-lg border border-gray-200 bg-white p-2.5 dark:border-gray-800 dark:bg-gray-900">
                      <div className="text-[10px] text-gray-500">Status Ollama</div>
                      <div
                        className={`font-semibold ${
                          hwScan.ollama_running
                            ? "text-emerald-600 dark:text-emerald-400"
                            : hwScan.ollama_installed
                              ? "text-amber-600 dark:text-amber-400"
                              : "text-red-600 dark:text-red-400"
                        }`}
                      >
                        {hwScan.ollama_running
                          ? "Berjalan"
                          : hwScan.ollama_installed
                            ? "Terpasang (mati)"
                            : "Belum terpasang"}
                      </div>
                    </div>
                  </div>

                  {/* Auto-Install Prompt when Ollama missing */}
                  {!hwScan.ollama_installed && (
                    <div className="rounded-lg border border-sky-200 bg-sky-50 p-3 text-xs space-y-2 dark:border-sky-500/30 dark:bg-sky-500/10">
                      <div className="font-semibold text-sky-900 dark:text-sky-200">
                        Ollama belum terdeteksi di komputer ini.
                      </div>
                      {!confirmInstallOpen ? (
                        <button
                          type="button"
                          onClick={() => setConfirmInstallOpen(true)}
                          className="inline-flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 h-8 text-xs font-medium text-white hover:bg-sky-700 cursor-pointer"
                        >
                          <Download size={13} /> Install Ollama & Hubungkan Otomatis
                        </button>
                      ) : (
                        <div className="space-y-2">
                          <div className="text-sky-800 dark:text-sky-300">
                            Nomia akan memasang Ollama dari installer resmi lalu menghubungkan
                            endpoint <code>{OLLAMA_DEFAULT_URL}</code> secara otomatis. Lanjutkan?
                          </div>
                          <div className="flex items-center gap-2">
                            <button
                              type="button"
                              disabled={installingOllama}
                              onClick={async () => {
                                setInstallingOllama(true);
                                setHwError(null);
                                try {
                                  if (!!(invokeFn === defaultInvoke && browserMode)) {
                                    setInstallResult({
                                      ok: false,
                                      installed: false,
                                      running: false,
                                      message:
                                        "Instalasi otomatis hanya tersedia di aplikasi desktop native. Jalankan perintah berikut di terminal Anda:",
                                      manual_command: "curl -fsSL https://ollama.com/install.sh | sh",
                                    });
                                  } else {
                                    const res = await invokeFn<OllamaInstallResult>(
                                      "install_and_connect_ollama",
                                      { baseUrl: baseUrl.trim() || OLLAMA_DEFAULT_URL },
                                    );
                                    setInstallResult(res);
                                    if (res.ok) {
                                      setBaseUrl(OLLAMA_DEFAULT_URL);
                                      const rescanned = await invokeFn<LocalHardwareScanResult>(
                                        "scan_local_hardware_for_ollama",
                                        { baseUrl: OLLAMA_DEFAULT_URL },
                                      );
                                      setHwScan(rescanned);
                                    }
                                  }
                                } catch (err) {
                                  setHwError(err instanceof Error ? err.message : String(err));
                                } finally {
                                  setInstallingOllama(false);
                                  setConfirmInstallOpen(false);
                                }
                              }}
                              className="inline-flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 h-7 text-xs font-medium text-white cursor-pointer disabled:opacity-60"
                            >
                              {installingOllama ? "Memasang..." : "Ya, Install Sekarang"}
                            </button>
                            <button
                              type="button"
                              onClick={() => setConfirmInstallOpen(false)}
                              className="rounded-lg border px-3 h-7 text-xs cursor-pointer"
                            >
                              Batal
                            </button>
                          </div>
                        </div>
                      )}
                    </div>
                  )}

                  {installResult && (
                    <div
                      className={`rounded-lg border p-3 text-xs space-y-1.5 ${
                        installResult.ok
                          ? "border-emerald-200 bg-emerald-50 text-emerald-800 dark:border-emerald-700 dark:bg-emerald-950/30 dark:text-emerald-200"
                          : "border-amber-200 bg-amber-50 text-amber-900 dark:border-amber-700 dark:bg-amber-950/30 dark:text-amber-200"
                      }`}
                    >
                      <div>{installResult.message}</div>
                      {installResult.manual_command && (
                        <code className="block rounded bg-black/10 px-2 py-1 font-mono text-[11px]">
                          {installResult.manual_command}
                        </code>
                      )}
                    </div>
                  )}

                  {/* Ranked Recommendations (Max 5) */}
                  <div className="space-y-2">
                    <div className="text-xs font-semibold text-gray-700 dark:text-gray-200">
                      Rekomendasi Model (Diurutkan Paling Cerdas & Cocok — Maks. 5)
                    </div>
                    <div className="space-y-2" data-testid="ollama-recommendations">
                      {hwScan.recommendations.map((rec: OllamaModelRecommendation, idx: number) => {
                        const badgeClass =
                          rec.tier === "terbaik"
                            ? "bg-emerald-100 text-emerald-800 border-emerald-300 dark:bg-emerald-500/20 dark:text-emerald-300 dark:border-emerald-500/40"
                            : rec.tier === "menengah"
                              ? "bg-sky-100 text-sky-800 border-sky-300 dark:bg-sky-500/20 dark:text-sky-300 dark:border-sky-500/40"
                              : rec.tier === "cukup"
                                ? "bg-amber-100 text-amber-800 border-amber-300 dark:bg-amber-500/20 dark:text-amber-300 dark:border-amber-500/40"
                                : "bg-red-100 text-red-800 border-red-300 dark:bg-red-500/20 dark:text-red-300 dark:border-red-500/40";
                        return (
                          <div
                            key={rec.model}
                            className="rounded-lg border border-gray-200 bg-white p-2.5 flex flex-wrap items-center justify-between gap-2 dark:border-gray-800 dark:bg-gray-900"
                          >
                            <div className="min-w-0 flex-1 space-y-0.5">
                              <div className="flex items-center gap-2 flex-wrap">
                                <span className="text-[11px] font-bold text-gray-400">
                                  #{idx + 1}
                                </span>
                                <span className="text-xs font-semibold font-mono text-gray-900 dark:text-gray-100">
                                  {rec.model}
                                </span>
                                <span className={`px-2 py-0.5 rounded-full text-[10px] font-semibold border ${badgeClass}`}>
                                  {rec.label}
                                </span>
                                <span className="text-[10px] text-gray-500">
                                  ~{rec.est_ram_gb.toFixed(1)} GB
                                </span>
                                {rec.installed && (
                                  <span className="px-1.5 py-0.5 rounded bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 text-[10px] font-medium">
                                    Terpasang
                                  </span>
                                )}
                              </div>
                              <div className="text-[11px] text-gray-500 dark:text-gray-400">
                                {rec.reason}
                              </div>
                              {rec.warning && (
                                <div className="text-[10px] text-amber-700 dark:text-amber-400 flex items-center gap-1">
                                  <AlertTriangle size={11} /> {rec.warning}
                                </div>
                              )}
                            </div>
                            <button
                              type="button"
                              disabled={pullingModel !== null}
                              onClick={async () => {
                                setModel(rec.model);
                                if (rec.installed || !hwScan.ollama_running) {
                                  setStatusMsg(`Model "${rec.model}" dipilih. Klik Simpan Pengaturan untuk mengaktifkan.`);
                                  return;
                                }
                                if (!!(invokeFn === defaultInvoke && browserMode)) {
                                  setStatusMsg(
                                    `Model "${rec.model}" dipilih. Jalankan "ollama pull ${rec.model}" di terminal lalu klik Tes Koneksi.`,
                                  );
                                  return;
                                }
                                setPullingModel(rec.model);
                                setHwError(null);
                                try {
                                  await invokeFn<MaskedLlmProviderConfig>(
                                    "pull_and_use_ollama_model",
                                    {
                                      baseUrl: baseUrl.trim() || OLLAMA_DEFAULT_URL,
                                      model: rec.model,
                                    },
                                  );
                                  setStatusMsg(
                                    `Model "${rec.model}" berhasil ditarik dan langsung diaktifkan!`,
                                  );
                                } catch (err) {
                                  setHwError(err instanceof Error ? err.message : String(err));
                                } finally {
                                  setPullingModel(null);
                                }
                              }}
                              className="inline-flex items-center gap-1 rounded-lg border border-brand-500/40 bg-brand-50 px-2.5 h-7 text-[11px] font-medium text-brand-700 hover:bg-brand-100 cursor-pointer dark:bg-brand-500/15 dark:text-brand-300 disabled:opacity-50"
                            >
                              {pullingModel === rec.model
                                ? "Menarik..."
                                : rec.installed
                                  ? "Pakai Model"
                                  : "Tarik & Pakai"}
                            </button>
                          </div>
                        );
                      })}
                    </div>
                  </div>
                </div>
              )}
            </div>

            <div className="space-y-4">
              <FormField
                label="Endpoint Ollama"
                hint="Default: http://127.0.0.1:11434"
              >
                <input
                  type="text"
                  data-testid="llm-base-url-input"
                  value={baseUrl}
                  onChange={(e) => setBaseUrl(e.target.value)}
                  placeholder={OLLAMA_DEFAULT_URL}
                  className={INPUT_CLASS}
                />
              </FormField>

              {renderModelField(OLLAMA_DEFAULT_MODEL)}
              {renderScanResults()}
            </div>

            {renderActions()}
          </div>
        )}

        {modeTab === "custom" && (
          <div className="space-y-5">
            <div className="flex items-start gap-2.5 rounded-xl border border-gray-200 bg-gray-50 p-3.5 text-xs text-gray-600 dark:border-gray-800 dark:bg-gray-800/40 dark:text-gray-300">
              <Server size={16} className="mt-0.5 shrink-0" />
              <span>
                Gunakan untuk provider lain yang kompatibel dengan format OpenAI (misalnya Tencent
                Hunyuan, HighFlash, vLLM, atau LM Studio).
              </span>
            </div>

            <div className="space-y-4">
              <FormField
                label="Nama / ID Provider"
                hint="Nama unik untuk menyimpan konfigurasi ini di komputer Anda."
              >
                <input
                  type="text"
                  data-testid="llm-provider-id-input"
                  value={customProviderId}
                  onChange={(e) => setCustomProviderId(e.target.value)}
                  placeholder="tencent_hunyuan"
                  className={INPUT_CLASS}
                />
              </FormField>

              <FormField
                label="Endpoint Base URL"
                hint="Gunakan format OpenAI-compatible dan biasanya diakhiri /v1."
              >
                <input
                  type="text"
                  data-testid="llm-base-url-input"
                  value={baseUrl}
                  onChange={(e) => setBaseUrl(e.target.value)}
                  placeholder="https://provider-anda.com/v1"
                  className={INPUT_CLASS}
                />
              </FormField>

              <FormField
                label="API Key (opsional)"
                hint="Kosongkan jika provider lokal Anda tidak memerlukan API Key."
              >
                <input
                  type="password"
                  data-testid="llm-api-key-input"
                  value={apiKeyInput}
                  onChange={(e) => setApiKeyInput(e.target.value)}
                  autoComplete="off"
                  placeholder="Tempel API Key jika diperlukan..."
                  className={INPUT_CLASS}
                />
              </FormField>

              {renderModelField("Nama model, mis. my-model")}
              {renderScanResults()}
            </div>

            {renderActions()}
          </div>
        )}
      </div>

      {statusMsg && (
        <div
          data-testid="llm-settings-status"
          role="status"
          className={`flex items-center gap-2 rounded-xl border px-3.5 py-3 text-sm ${
            statusIsError
              ? "border-red-200 bg-red-50 text-red-700 dark:border-red-500/30 dark:bg-red-500/10 dark:text-red-300"
              : "border-emerald-200 bg-emerald-50 text-emerald-700 dark:border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-300"
          }`}
        >
          {statusIsError ? <X size={16} /> : <CheckCircle2 size={16} />}
          <span>{statusMsg}</span>
        </div>
      )}

      {testResult && (
        <div
          data-testid="llm-test-result"
          className={`rounded-xl border px-3.5 py-3 text-sm ${
            testResult.ok
              ? "border-emerald-200 bg-emerald-50 text-emerald-700 dark:border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-300"
              : "border-red-200 bg-red-50 text-red-700 dark:border-red-500/30 dark:bg-red-500/10 dark:text-red-300"
          }`}
        >
          {testResult.message}
          {testResult.latency_ms > 0 ? ` (${testResult.latency_ms} ms)` : ""}
        </div>
      )}

      <div className="rounded-2xl border border-gray-200 bg-white p-4 dark:border-gray-800 dark:bg-gray-900 md:p-5">
        <div className="mb-3 flex items-center gap-2">
          <KeyRound size={16} className="text-brand-500 dark:text-brand-400" />
          <h3 className="m-0 text-sm font-semibold text-gray-800 dark:text-white">
            Provider Tersimpan
          </h3>
        </div>
        {savedProviders.length === 0 ? (
          <p className="m-0 text-xs text-gray-500 dark:text-gray-400">
            Belum ada provider tersimpan yang terdeteksi. Simpan konfigurasi di atas untuk
            mengaktifkan model AI.
          </p>
        ) : (
          <div className="grid grid-cols-1 gap-2.5 md:grid-cols-2">
            {savedProviders.map((item) => (
              <div
                key={item.provider_id}
                data-testid={`llm-saved-provider-${item.provider_id}`}
                className={`rounded-xl border p-3 ${
                  item.is_active
                    ? "border-brand-400 bg-brand-50/60 dark:border-brand-500/50 dark:bg-brand-500/10"
                    : "border-gray-200 bg-gray-50/60 dark:border-gray-800 dark:bg-gray-800/30"
                }`}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="truncate text-sm font-semibold text-gray-800 dark:text-gray-100">
                    {item.provider_id}
                  </span>
                  {item.is_active && (
                    <span className="shrink-0 rounded-full bg-brand-500 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-white">
                      Aktif
                    </span>
                  )}
                </div>
                <div className="mt-1 truncate text-xs text-gray-500 dark:text-gray-400">
                  {KIND_LABELS[item.kind] ?? item.kind} • {item.model}
                </div>
                <div className="mt-0.5 truncate text-[11px] text-gray-400 dark:text-gray-500">
                  {item.base_url}
                </div>
                {item.has_api_key && (
                  <div className="mt-1 text-[11px] text-emerald-600 dark:text-emerald-400">
                    API Key tersimpan aman {item.masked_key_hint ? `(${item.masked_key_hint})` : ""}
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </>
  );

  const wrapperClass = mode === "page" ? "mx-auto max-w-5xl space-y-5" : "space-y-5";

  if (mode === "modal") {
    return <div className={wrapperClass}>{content}</div>;
  }

  return (
    <div className={wrapperClass}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="m-0 text-2xl font-semibold tracking-tight text-gray-900 dark:text-white/90">
            Pengaturan Model &amp; AI
          </h1>
          <p className="m-0 mt-1 text-sm text-gray-500 dark:text-gray-400">
            Pilih provider, tempel API Key, lalu simpan. Konfigurasi AI berlaku untuk desktop ini
            dan kunci API tetap aman di OS Keyring.
          </p>
        </div>
        <nav
          aria-label="breadcrumb"
          className="text-[13px] text-gray-500 dark:text-gray-400"
        >
          Setelan <span className="mx-1.5 text-gray-300 dark:text-gray-600">&gt;</span>
          <span className="font-medium text-gray-800 dark:text-gray-200">Model &amp; AI</span>
        </nav>
      </div>
      {content}
    </div>
  );
}

/**
 * Modal wrapper kept for the AI panel overlay. The full page uses `LlmProviderPanel` directly.
 */
export function LlmSettingsModal({
  open,
  onClose,
  invokeFn = defaultInvoke,
  onSaved,
}: LlmSettingsModalProps) {
  if (!open) return null;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Setelan Penyedia LLM Per-Desktop"
      className="fixed inset-0 z-50 flex items-center justify-center bg-gray-900/50 p-4 backdrop-blur-sm"
    >
      <div className="flex max-h-[90vh] w-full max-w-3xl flex-col overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-2xl dark:border-gray-800 dark:bg-gray-900">
        <div className="flex items-center justify-between gap-3 border-b border-gray-100 px-5 py-4 dark:border-gray-800">
          <div className="flex items-center gap-2.5">
            <span className="flex h-9 w-9 items-center justify-center rounded-lg bg-brand-50 text-brand-500 dark:bg-brand-500/15 dark:text-brand-400">
              <KeyRound size={18} />
            </span>
            <div>
              <h2 className="m-0 text-base font-semibold text-gray-900 dark:text-white">
                Setelan Model &amp; AI
              </h2>
              <p className="m-0 text-xs text-gray-500 dark:text-gray-400">
                Penyimpanan aman lewat OS Keyring desktop
              </p>
            </div>
          </div>
          <button
            type="button"
            aria-label="Tutup setelan LLM"
            onClick={onClose}
            className="flex h-8 w-8 items-center justify-center rounded-lg border-0 bg-transparent text-gray-400 hover:bg-gray-100 hover:text-gray-700 dark:hover:bg-gray-800 dark:hover:text-gray-200 cursor-pointer"
          >
            <X size={17} />
          </button>
        </div>
        <div className="overflow-y-auto p-5">
          <LlmProviderPanel invokeFn={invokeFn} mode="modal" onSaved={onSaved} />
        </div>
      </div>
    </div>
  );
}
