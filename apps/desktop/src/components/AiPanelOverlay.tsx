import { useEffect, useRef, useState, type FormEvent } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Brain,
  FileText,
  Maximize2,
  Minimize2,
  Paperclip,
  Send,
  Settings2,
  ShieldCheck,
  Sparkles,
  X,
} from "lucide-react";
import { AiConfirmationDialog } from "../ai/AiConfirmationDialog";
import { LlmSettingsModal, type MaskedLlmProviderConfig } from "../ai/LlmSettingsModal";
import type { PreparedChallenge, UiAction } from "../engine/contracts";
import { MOTION_EASING, OVERLAY_TRANSITION } from "../theme/motion";

export type ThinkingEffort = "low" | "medium" | "high" | "xhigh";

export interface AiSendTurnOptions {
  providerId?: string;
  modelOverride?: string;
  thinkingEffort: ThinkingEffort;
}

type PanelInvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

export interface AiChatEntry {
  id: string;
  role: "user" | "assistant";
  text: string;
  citations?: string[];
  uiActions?: UiAction[];
  tainted?: boolean;
}

export interface AiPanelTurnResult {
  reply: string;
  citations?: string[];
  ui_actions_executed?: UiAction[];
  pending_challenge?: PreparedChallenge | null;
  pending_tool_args?: Record<string, unknown> | null;
  tainted_by_untrusted_data?: boolean;
}

interface AiPanelOverlayProps {
  open: boolean;
  activeLabel: string;
  onClose: () => void;
  isNarrowViewport?: boolean;
  initialMessages?: AiChatEntry[];
  invokeFn?: PanelInvokeFn;
  onSendTurn?: (
    prompt: string,
    attachments: File[],
    options?: AiSendTurnOptions,
  ) => Promise<AiPanelTurnResult>;
  onConfirmChallenge?: (
    challenge: PreparedChallenge,
    args: Record<string, unknown>,
    pinOrTotpCode?: string,
  ) => Promise<void>;
}

const ACCEPTED_EXTENSIONS =
  ".bmp,.csv,.docx,.gif,.htm,.html,.jpeg,.jpg,.json,.log,.markdown,.md,.pdf,.png,.rst,.text,.tif,.tiff,.tsv,.txt,.webp,.xlsx,.yaml,.yml";

const AI_PANEL_WIDTH_STORAGE_KEY = "nomia_ai_panel_width";
const AI_THINKING_EFFORT_STORAGE_KEY = "nomia_ai_thinking_effort";
const THINKING_EFFORT_VALUES: readonly ThinkingEffort[] = ["low", "medium", "high", "xhigh"];
const THINKING_EFFORT_LABELS: Record<ThinkingEffort, string> = {
  low: "Low",
  medium: "Medium",
  high: "High",
  xhigh: "Extra High",
};

async function defaultPanelInvoke<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
  if (!win.__TAURI_INTERNALS__) {
    throw new Error("Tauri runtime tidak tersedia");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

function readStoredThinkingEffort(): ThinkingEffort {
  try {
    const raw = window.localStorage?.getItem(AI_THINKING_EFFORT_STORAGE_KEY);
    if (raw && (THINKING_EFFORT_VALUES as readonly string[]).includes(raw)) {
      return raw as ThinkingEffort;
    }
  } catch {
    // Ignore storage failures; default effort remains active.
  }
  return "medium";
}

function persistThinkingEffort(effort: ThinkingEffort): void {
  try {
    window.localStorage?.setItem(AI_THINKING_EFFORT_STORAGE_KEY, effort);
  } catch {
    // Ignore storage failures; selection still applies for this session.
  }
}

function providerDisplayName(cfg: MaskedLlmProviderConfig): string {
  const pid = cfg.provider_id.toLowerCase();
  const baseUrl = cfg.base_url.toLowerCase();
  if (pid.includes("deepseek") || baseUrl.includes("deepseek")) return "DeepSeek";
  if (pid.includes("openrouter") || baseUrl.includes("openrouter")) return "OpenRouter";
  if (cfg.kind === "gemini" || pid.includes("gemini")) return "Gemini";
  if (cfg.kind === "anthropic" || pid.includes("anthropic") || pid.includes("claude")) {
    return "Anthropic";
  }
  if (cfg.kind === "ollama" || pid.includes("ollama")) return "Ollama";
  if (cfg.kind === "open_ai_compat") {
    return pid === "open_ai_compat" ? "OpenAI" : pid.replace(/[_-]+/g, " ");
  }
  return cfg.provider_id;
}
const AI_PANEL_DEFAULT_WIDTH = 360;
const AI_PANEL_NARROW_WIDTH = 300;
const AI_PANEL_MIN_WIDTH = 300;
const AI_PANEL_MAX_WIDTH = 640;

function panelMaxWidth(): number {
  const viewport =
    typeof window !== "undefined" && window.innerWidth > 0 ? window.innerWidth : 1280;
  return Math.max(
    AI_PANEL_MIN_WIDTH,
    Math.min(AI_PANEL_MAX_WIDTH, Math.floor(viewport * 0.5)),
  );
}

function clampPanelWidth(width: number): number {
  return Math.min(panelMaxWidth(), Math.max(AI_PANEL_MIN_WIDTH, width));
}

function readStoredPanelWidth(fallback: number): number {
  try {
    const raw = window.localStorage?.getItem(AI_PANEL_WIDTH_STORAGE_KEY);
    const parsed = raw ? Number(raw) : Number.NaN;
    if (Number.isFinite(parsed)) return clampPanelWidth(parsed);
  } catch {
    // localStorage may be unavailable in hardened WebViews.
  }
  return clampPanelWidth(fallback);
}

function persistPanelWidth(width: number): void {
  try {
    window.localStorage?.setItem(AI_PANEL_WIDTH_STORAGE_KEY, String(Math.round(width)));
  } catch {
    // Ignore storage failures; resize still works for the current session.
  }
}

export function AiPanelOverlay({
  open,
  activeLabel,
  onClose,
  isNarrowViewport = false,
  initialMessages = [],
  invokeFn = defaultPanelInvoke,
  onSendTurn,
  onConfirmChallenge,
}: AiPanelOverlayProps) {
  const [messages, setMessages] = useState<AiChatEntry[]>(initialMessages);
  const [prompt, setPrompt] = useState("");
  const [attachments, setAttachments] = useState<File[]>([]);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [providers, setProviders] = useState<MaskedLlmProviderConfig[]>([]);
  const [providersRefreshTick, setProvidersRefreshTick] = useState(0);
  const [selectedProviderId, setSelectedProviderId] = useState("");
  const [thinkingEffort, setThinkingEffort] = useState<ThinkingEffort>(() =>
    readStoredThinkingEffort(),
  );
  const [pendingChallenge, setPendingChallenge] = useState<PreparedChallenge | null>(null);
  const [pendingArgs, setPendingArgs] = useState<Record<string, unknown>>({});
  const [confirming, setConfirming] = useState(false);
  const [confirmError, setConfirmError] = useState<string | null>(null);
  const [panelWidth, setPanelWidth] = useState<number>(() =>
    readStoredPanelWidth(isNarrowViewport ? AI_PANEL_NARROW_WIDTH : AI_PANEL_DEFAULT_WIDTH),
  );
  const [panelMaximized, setPanelMaximized] = useState(false);
  const panelWidthRef = useRef(panelWidth);
  panelWidthRef.current = panelWidth;
  const preMaximizeWidthRef = useRef(AI_PANEL_DEFAULT_WIDTH);
  const panelResizeRef = useRef<{ startX: number; startWidth: number } | null>(null);

  useEffect(() => {
    if (!open) return;
    if (
      invokeFn === defaultPanelInvoke &&
      !(window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__
    ) {
      return;
    }
    let cancelled = false;
    void (async () => {
      try {
        const list = await invokeFn<MaskedLlmProviderConfig[]>("list_llm_provider_configs");
        if (cancelled) return;
        const valid = Array.isArray(list) ? list : [];
        setProviders(valid);
        setSelectedProviderId((prev) => {
          if (prev && valid.some((p) => p.provider_id === prev)) return prev;
          return (valid.find((p) => p.is_active) ?? valid[0])?.provider_id ?? "";
        });
      } catch {
        if (!cancelled) setProviders([]);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [open, providersRefreshTick, invokeFn]);

  useEffect(() => {
    const onResize = () => {
      const clamped = clampPanelWidth(panelWidthRef.current);
      panelWidthRef.current = clamped;
      setPanelWidth(clamped);
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  useEffect(() => {
    const onMove = (e: PointerEvent) => {
      const drag = panelResizeRef.current;
      if (!drag) return;
      const next = clampPanelWidth(drag.startWidth + (drag.startX - e.clientX));
      panelWidthRef.current = next;
      setPanelWidth(next);
    };
    const onUp = () => {
      if (!panelResizeRef.current) return;
      panelResizeRef.current = null;
      persistPanelWidth(panelWidthRef.current);
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onUp);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onUp);
    };
  }, []);

  const startPanelResize = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    panelResizeRef.current = { startX: e.clientX, startWidth: panelWidthRef.current };
    setPanelMaximized(false);
  };

  const resetPanelWidth = () => {
    panelResizeRef.current = null;
    setPanelMaximized(false);
    panelWidthRef.current = AI_PANEL_DEFAULT_WIDTH;
    setPanelWidth(AI_PANEL_DEFAULT_WIDTH);
    persistPanelWidth(AI_PANEL_DEFAULT_WIDTH);
  };

  const togglePanelMaximize = () => {
    let next: number;
    if (panelMaximized) {
      next = clampPanelWidth(preMaximizeWidthRef.current);
      setPanelMaximized(false);
    } else {
      preMaximizeWidthRef.current = panelWidthRef.current;
      next = panelMaxWidth();
      setPanelMaximized(true);
    }
    panelWidthRef.current = next;
    setPanelWidth(next);
    persistPanelWidth(next);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const trimmed = prompt.trim();
    if (!trimmed || sending) return;

    const userMsg: AiChatEntry = {
      id: `u-${Date.now()}`,
      role: "user",
      text: trimmed,
    };
    setMessages((prev) => [...prev, userMsg]);
    setPrompt("");
    setError(null);
    setSending(true);

    try {
      if (onSendTurn) {
        const selectedProvider = providers.find((p) => p.provider_id === selectedProviderId);
        const sendOptions: AiSendTurnOptions = { thinkingEffort };
        if (selectedProvider) {
          sendOptions.providerId = selectedProvider.provider_id;
          sendOptions.modelOverride = selectedProvider.model;
        }
        const res = await onSendTurn(trimmed, attachments, sendOptions);
        setMessages((prev) => [
          ...prev,
          {
            id: `a-${Date.now()}`,
            role: "assistant",
            text: res.reply,
            citations: res.citations,
            uiActions: res.ui_actions_executed,
            tainted: res.tainted_by_untrusted_data,
          },
        ]);
        if (res.pending_challenge) {
          setPendingChallenge(res.pending_challenge);
          setPendingArgs(res.pending_tool_args ?? {});
          setConfirmError(null);
        }
      } else {
        setMessages((prev) => [
          ...prev,
          {
            id: `a-${Date.now()}`,
            role: "assistant",
            text: `Siap membantu di konteks ${activeLabel}. Hubungkan penyedia LLM di Setelan LLM untuk memulai.`,
            citations: [`meta:${activeLabel}`],
          },
        ]);
      }
      setAttachments([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal memproses pesan AI.");
    } finally {
      setSending(false);
    }
  };

  const handleConfirm = async (pinOrTotpCode?: string) => {
    if (!pendingChallenge) return;
    setConfirming(true);
    setConfirmError(null);
    try {
      if (onConfirmChallenge) {
        await onConfirmChallenge(pendingChallenge, pendingArgs, pinOrTotpCode);
      }
      setMessages((prev) => [
        ...prev,
        {
          id: `c-${Date.now()}`,
          role: "assistant",
          text: `Tindakan ${pendingChallenge.tool_name} telah dikonfirmasi secara kriptografis dan dijalankan.`,
        },
      ]);
      setPendingChallenge(null);
    } catch (err) {
      setConfirmError(err instanceof Error ? err.message : "Eksekusi konfirmasi ditolak server.");
    } finally {
      setConfirming(false);
    }
  };

  return (
    <>
      <AnimatePresence initial={false}>
        {open && (
          <motion.aside
            key="nomia-ai-panel"
            aria-label="Panel Asisten AI Nomia"
            data-testid="panel-ai"
            data-narrow={isNarrowViewport ? "true" : "false"}
            initial={{ opacity: 0, x: 24 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: 20 }}
            transition={{ ...OVERLAY_TRANSITION, duration: 0.24, ease: MOTION_EASING.smartAnimate }}
            style={{ width: `${panelWidth}px` }}
            className="nomia-glass-panel relative shrink-0 flex flex-col justify-between p-4 gap-3 rounded-[24px] overflow-hidden"
          >
            <div
              data-testid="ai-panel-resize-handle"
              role="separator"
              aria-orientation="vertical"
              aria-label="Ubah lebar Panel Asisten AI"
              title="Seret untuk mengubah lebar panel; klik dua kali untuk mengatur ulang"
              onPointerDown={startPanelResize}
              onDoubleClick={resetPanelWidth}
              className="absolute left-0 top-0 bottom-0 w-1.5 z-10 cursor-col-resize touch-none hover:bg-[#5CA4E4]/40 active:bg-[#7CC4FA]"
            />
            <div className="flex items-center justify-between gap-2 pb-3 border-b border-black/[0.06] dark:border-white/[0.08]">
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="w-8 h-8 rounded-xl bg-[#DCEBFA] dark:bg-[#7CC4FA]/18 text-[#1D4567] dark:text-[#7CC4FA] flex items-center justify-center shrink-0">
                  <Sparkles size={16} />
                </div>
                <span className="font-semibold text-[15px] truncate text-gray-900 dark:text-white">
                  Asisten AI Nomia
                </span>
              </div>
          <div className="flex items-center gap-1">
            <button
              type="button"
              aria-label={panelMaximized ? "Normalkan ukuran panel AI" : "Perlebar panel AI"}
              title={panelMaximized ? "Kembalikan ukuran panel" : "Perlebar panel"}
              onClick={togglePanelMaximize}
              className="w-8 h-8 rounded-lg border-0 bg-transparent text-gray-400 hover:bg-gray-100 hover:text-gray-700 dark:hover:bg-gray-800 dark:hover:text-gray-200 flex items-center justify-center cursor-pointer"
            >
              {panelMaximized ? <Minimize2 size={14} /> : <Maximize2 size={14} />}
            </button>
            <button
              type="button"
              aria-label="Setelan LLM"
              onClick={() => setSettingsOpen(true)}
              className="w-8 h-8 rounded-lg border-0 bg-transparent text-gray-400 hover:bg-gray-100 hover:text-gray-700 dark:hover:bg-gray-800 dark:hover:text-gray-200 flex items-center justify-center cursor-pointer"
            >
              <Settings2 size={15} />
            </button>
            <button
              type="button"
              aria-label="Tutup Panel AI"
              onClick={onClose}
              className="w-8 h-8 rounded-lg border-0 bg-transparent text-gray-400 hover:bg-gray-100 hover:text-gray-700 dark:hover:bg-gray-800 dark:hover:text-gray-200 flex items-center justify-center cursor-pointer"
            >
              <X size={16} />
            </button>
          </div>
        </div>

        <div
          className="p-2.5 rounded-[10px] text-[11.5px] space-y-1"
          style={{
            backgroundColor: "var(--status-info-soft)",
            color: "var(--text-primary)",
          }}
        >
          <div className="flex items-center gap-1.5 font-semibold" style={{ color: "var(--status-info)" }}>
            <ShieldCheck size={14} />
            <span>Zero-Trust Per-Desktop</span>
          </div>
          <div style={{ color: "var(--text-secondary)" }}>
            Konteks: <strong>{activeLabel}</strong>
            {isNarrowViewport ? " • Mode kompak (<1360px)" : ""}
          </div>
        </div>

        <div className="flex-1 overflow-y-auto space-y-2.5 min-h-[140px]">
          {messages.length === 0 ? (
            <div className="text-[12px] p-2.5 rounded-[10px]" style={{ backgroundColor: "var(--bg-subtle)", color: "var(--text-secondary)" }}>
              Unggah nota PDF/gambar (24 format) atau minta AI mengisi draf form lewat atribut semantik <code>data-countimo-*</code>.
            </div>
          ) : (
            messages.map((m) => (
              <div
                key={m.id}
                className={`p-3 rounded-xl text-[13px] leading-relaxed space-y-1.5 ${
                  m.role === "user"
                    ? "bg-brand-50 dark:bg-brand-500/15 text-gray-900 dark:text-white border border-brand-100 dark:border-brand-500/25"
                    : "bg-gray-50 dark:bg-white/[0.04] text-gray-800 dark:text-gray-200 border border-gray-100 dark:border-gray-800"
                }`}
              >
                <div>{m.text}</div>

                {m.uiActions && m.uiActions.length > 0 && (
                  <div data-testid="ai-ui-action-feed" className="flex flex-wrap gap-1 pt-1">
                    {m.uiActions.map((act, idx) => (
                      <span
                        key={`${m.id}-ui-${idx}`}
                        className="px-2 py-0.5 rounded-full text-[10.5px] font-medium"
                        style={{
                          backgroundColor: "var(--status-info-soft)",
                          color: "var(--status-info)",
                        }}
                      >
                        {act.action}
                      </span>
                    ))}
                  </div>
                )}

                {m.citations && m.citations.length > 0 && (
                  <div className="flex flex-wrap gap-1 pt-1">
                    {m.citations.map((cit) => (
                      <span
                        key={cit}
                        data-testid="ai-citation-chip"
                        className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10.5px] font-medium"
                        style={{
                          backgroundColor: "var(--bg-surface)",
                          border: "1px solid var(--border-default)",
                          color: "var(--text-secondary)",
                        }}
                      >
                        <FileText size={10} />
                        <span>{cit}</span>
                      </span>
                    ))}
                  </div>
                )}
              </div>
            ))
          )}
        </div>

        {error && (
          <div
            className="px-2.5 py-2 rounded-[10px] text-[11.5px]"
            style={{
              backgroundColor: "var(--status-danger-soft)",
              color: "var(--status-danger)",
            }}
          >
            {error}
          </div>
        )}

        <form onSubmit={(e) => void handleSubmit(e)} className="pt-2 space-y-2" style={{ borderTop: "1px solid var(--border-hairline)" }}>
          {attachments.length > 0 && (
            <div className="flex flex-wrap gap-1">
              {attachments.map((f) => (
                <span
                  key={f.name}
                  className="px-2 py-0.5 rounded-full text-[10.5px]"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    border: "1px solid var(--border-default)",
                  }}
                >
                  {f.name}
                </span>
              ))}
            </div>
          )}

          <div className="flex items-center gap-1.5">
            <label
              title="Lampirkan berkas (24 format)"
              className="p-2 rounded-[10px] cursor-pointer"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-secondary)",
              }}
            >
              <Paperclip size={14} />
              <input
                type="file"
                multiple
                accept={ACCEPTED_EXTENSIONS}
                className="hidden"
                onChange={(e) => setAttachments(Array.from(e.target.files ?? []))}
              />
            </label>

            <input
              type="text"
              value={prompt}
              onChange={(e) => setPrompt(e.target.value)}
              placeholder="Tanya AI atau unggah nota..."
              className="flex-1 min-w-0 px-3 py-2 rounded-[10px] text-[12px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />

            <button
              type="submit"
              aria-label="Kirim pesan AI"
              disabled={sending}
              className="countimo-btn-primary p-2 rounded-[10px] border-0 cursor-pointer"
            >
              <Send size={14} />
            </button>
          </div>
        </form>

        <div
          data-testid="ai-panel-toolbar"
          className="flex items-center gap-1.5 text-[11.5px]"
        >
          <select
            data-testid="ai-provider-select"
            aria-label="Provider dan model AI"
            value={selectedProviderId}
            onChange={(e) => setSelectedProviderId(e.target.value)}
            title="Pilih provider dan model AI"
            className="flex-1 min-w-0 h-7 px-2 rounded-lg text-[11.5px] cursor-pointer truncate"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            {providers.length === 0 && (
              <option value="">Belum ada provider tersimpan</option>
            )}
            {providers.map((cfg) => (
              <option key={cfg.provider_id} value={cfg.provider_id}>
                {providerDisplayName(cfg)} • {cfg.model}
                {cfg.is_active ? " (aktif)" : ""}
              </option>
            ))}
          </select>

          <label
            className="inline-flex items-center gap-1 h-7 px-1.5 rounded-lg shrink-0"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-secondary)",
            }}
            title="Tingkat thinking effort"
          >
            <Brain size={12} aria-hidden="true" />
            <select
              data-testid="ai-thinking-effort-select"
              aria-label="Tingkat thinking effort AI"
              value={thinkingEffort}
              onChange={(e) => {
                const next = e.target.value as ThinkingEffort;
                setThinkingEffort(next);
                persistThinkingEffort(next);
              }}
              className="h-6 !min-h-0 !bg-transparent !border-0 !pr-6 outline-none text-[11.5px] cursor-pointer"
              style={{ color: "var(--text-primary)" }}
            >
              {THINKING_EFFORT_VALUES.map((effort) => (
                <option key={effort} value={effort}>
                  {THINKING_EFFORT_LABELS[effort]}
                </option>
              ))}
            </select>
          </label>

          <button
            type="button"
            aria-label="Tambah / Atur Provider..."
            title="Tambah / Atur Provider..."
            onClick={() => setSettingsOpen(true)}
            className="h-7 px-2 rounded-lg border-0 text-[10.5px] font-medium cursor-pointer shrink-0 whitespace-nowrap"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-secondary)",
            }}
          >
            + Provider
          </button>
        </div>
          </motion.aside>
        )}
      </AnimatePresence>

      <LlmSettingsModal
        open={settingsOpen}
        invokeFn={invokeFn}
        onSaved={() => setProvidersRefreshTick((t) => t + 1)}
        onClose={() => {
          setSettingsOpen(false);
          setProvidersRefreshTick((t) => t + 1);
        }}
      />

      <AiConfirmationDialog
        challenge={pendingChallenge}
        submitting={confirming}
        error={confirmError}
        onConfirm={handleConfirm}
        onCancel={() => {
          setPendingChallenge(null);
          setConfirmError(null);
        }}
      />
    </>
  );
}
