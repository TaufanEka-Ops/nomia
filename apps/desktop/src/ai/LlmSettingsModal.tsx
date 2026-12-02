import { useEffect, useState } from "react";
import { CheckCircle2, KeyRound, PlugZap, X } from "lucide-react";

export type LlmProviderKind = "open_ai_compat" | "gemini" | "anthropic" | "ollama";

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

interface LlmSettingsModalProps {
  open: boolean;
  onClose: () => void;
  invokeFn?: InvokeFn;
}

const PROVIDERS: Array<{
  id: LlmProviderKind;
  label: string;
  defaultUrl: string;
  defaultModel: string;
  needsKey: boolean;
}> = [
  {
    id: "open_ai_compat",
    label: "OpenAI / OpenRouter / DeepSeek",
    defaultUrl: "https://api.openai.com/v1",
    defaultModel: "gpt-4o-mini",
    needsKey: true,
  },
  {
    id: "gemini",
    label: "Google Gemini",
    defaultUrl: "https://generativelanguage.googleapis.com/v1beta",
    defaultModel: "gemini-2.5-flash",
    needsKey: true,
  },
  {
    id: "anthropic",
    label: "Anthropic Claude",
    defaultUrl: "https://api.anthropic.com/v1",
    defaultModel: "claude-3-7-sonnet-latest",
    needsKey: true,
  },
  {
    id: "ollama",
    label: "Ollama Lokal (Tanpa Cloud)",
    defaultUrl: "http://127.0.0.1:11434",
    defaultModel: "qwen2.5:7b",
    needsKey: false,
  },
];

async function defaultInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

/**
 * Manages the 4 per-desktop LLM providers via OS Keyring Tauri commands.
 * Never persists raw API keys in WebView JS state, `localStorage`, or `sessionStorage`.
 */
export function LlmSettingsModal({
  open,
  onClose,
  invokeFn = defaultInvoke,
}: LlmSettingsModalProps) {
  const [selectedId, setSelectedId] = useState<LlmProviderKind>("open_ai_compat");
  const [baseUrl, setBaseUrl] = useState("https://api.openai.com/v1");
  const [model, setModel] = useState("gpt-4o-mini");
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [maskedHint, setMaskedHint] = useState<string | null>(null);
  const [hasKey, setHasKey] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<LlmTestResult | null>(null);
  const [busy, setBusy] = useState(false);

  const meta = PROVIDERS.find((p) => p.id === selectedId) ?? PROVIDERS[0];

  useEffect(() => {
    if (!open) return;
    setTestResult(null);
    setStatusMsg(null);
    setApiKeyInput("");
    void invokeFn<MaskedLlmProviderConfig>("load_llm_provider_config", {
      providerId: selectedId,
    })
      .then((cfg) => {
        setBaseUrl(cfg.base_url);
        setModel(cfg.model);
        setHasKey(cfg.has_api_key);
        setMaskedHint(cfg.masked_key_hint ?? null);
      })
      .catch(() => {
        setBaseUrl(meta.defaultUrl);
        setModel(meta.defaultModel);
        setHasKey(false);
        setMaskedHint(null);
      });
  }, [open, selectedId, invokeFn, meta.defaultModel, meta.defaultUrl]);

  if (!open) return null;

  const handleSave = async () => {
    setBusy(true);
    setStatusMsg(null);
    try {
      const saved = await invokeFn<MaskedLlmProviderConfig>("save_llm_provider_config", {
        input: {
          provider_id: selectedId,
          kind: selectedId,
          base_url: baseUrl,
          model,
          api_key: apiKeyInput.trim() ? apiKeyInput.trim() : null,
          set_active: true,
        },
      });
      setApiKeyInput("");
      setHasKey(saved.has_api_key);
      setMaskedHint(saved.masked_key_hint ?? null);
      setStatusMsg("Konfigurasi & kunci API disimpan aman di OS Keyring desktop.");
    } catch (err) {
      setStatusMsg(err instanceof Error ? err.message : "Gagal menyimpan konfigurasi LLM.");
    } finally {
      setBusy(false);
    }
  };

  const handleTest = async () => {
    setBusy(true);
    setTestResult(null);
    try {
      const res = await invokeFn<LlmTestResult>("test_llm_provider_config", {
        providerId: selectedId,
      });
      setTestResult(res);
    } catch (err) {
      setTestResult({
        ok: false,
        provider_id: selectedId,
        latency_ms: 0,
        message: err instanceof Error ? err.message : "Gagal menguji koneksi LLM.",
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Setelan Penyedia LLM Per-Desktop"
      className="fixed inset-0 z-50 flex items-center justify-center p-4"
      style={{ backgroundColor: "var(--backdrop-modal)" }}
    >
      <div
        className="countimo-card w-full max-w-lg p-5 space-y-4"
        style={{
          backgroundColor: "var(--bg-surface)",
          border: "1px solid var(--border-default)",
          borderRadius: "16px",
          boxShadow: "var(--shadow-modal)",
        }}
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <KeyRound size={18} style={{ color: "var(--accent-emerald)" }} />
            <h2 className="m-0 font-semibold text-[15px]" style={{ color: "var(--text-primary)" }}>
              Setelan LLM Per-Desktop (OS Keyring)
            </h2>
          </div>
          <button
            type="button"
            aria-label="Tutup setelan LLM"
            onClick={onClose}
            className="border-0 bg-transparent cursor-pointer p-1"
            style={{ color: "var(--text-muted)" }}
          >
            <X size={16} />
          </button>
        </div>

        <div className="grid grid-cols-2 gap-2">
          {PROVIDERS.map((p) => (
            <button
              key={p.id}
              type="button"
              data-testid={`llm-provider-tab-${p.id}`}
              onClick={() => setSelectedId(p.id)}
              className="px-3 py-2 rounded-[10px] text-left text-[12px] font-medium cursor-pointer"
              style={{
                backgroundColor:
                  selectedId === p.id ? "var(--accent-emerald-soft)" : "var(--bg-subtle)",
                border:
                  selectedId === p.id
                    ? "1px solid var(--accent-emerald)"
                    : "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              {p.label}
            </button>
          ))}
        </div>

        <div className="space-y-3">
          <div>
            <label className="block text-[11.5px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
              Base URL Endpoint
            </label>
            <input
              type="text"
              value={baseUrl}
              onChange={(e) => setBaseUrl(e.target.value)}
              className="w-full px-3 py-2 rounded-[10px] text-[12.5px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
          </div>

          <div>
            <label className="block text-[11.5px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
              Nama Model
            </label>
            <input
              type="text"
              value={model}
              onChange={(e) => setModel(e.target.value)}
              className="w-full px-3 py-2 rounded-[10px] text-[12.5px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
          </div>

          {meta.needsKey && (
            <div>
              <label className="block text-[11.5px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
                API Key (disimpan di OS Keyring, tidak pernah di localStorage / server)
              </label>
              <input
                type="password"
                data-testid="llm-api-key-input"
                value={apiKeyInput}
                onChange={(e) => setApiKeyInput(e.target.value)}
                placeholder={
                  hasKey
                    ? `Tersimpan aman (${maskedHint ?? "OS Keyring"}) — isi untuk mengganti`
                    : "Tempel API key..."
                }
                className="w-full px-3 py-2 rounded-[10px] text-[12.5px]"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-default)",
                  color: "var(--text-primary)",
                }}
              />
            </div>
          )}
        </div>

        {statusMsg && (
          <div
            data-testid="llm-settings-status"
            className="flex items-center gap-2 p-2.5 rounded-[10px] text-[12px]"
            style={{
              backgroundColor: "var(--accent-emerald-soft)",
              color: "var(--accent-emerald)",
            }}
          >
            <CheckCircle2 size={15} />
            <span>{statusMsg}</span>
          </div>
        )}

        {testResult && (
          <div
            className="p-2.5 rounded-[10px] text-[12px]"
            style={{
              backgroundColor: testResult.ok
                ? "var(--accent-emerald-soft)"
                : "var(--status-danger-soft)",
              color: testResult.ok ? "var(--accent-emerald)" : "var(--status-danger)",
            }}
          >
            {testResult.message} ({testResult.latency_ms} ms)
          </div>
        )}

        <div className="flex items-center justify-between pt-1">
          <button
            type="button"
            disabled={busy}
            onClick={() => void handleTest()}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            <PlugZap size={14} />
            <span>Uji Koneksi</span>
          </button>

          <div className="flex gap-2">
            <button
              type="button"
              onClick={onClose}
              className="px-3.5 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
              style={{
                backgroundColor: "var(--bg-surface)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              Tutup
            </button>
            <button
              type="button"
              data-testid="llm-save-btn"
              disabled={busy}
              onClick={() => void handleSave()}
              className="countimo-btn-primary px-4 py-1.5 rounded-full border-0 cursor-pointer text-[12px] font-semibold"
            >
              Simpan &amp; Aktifkan
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
