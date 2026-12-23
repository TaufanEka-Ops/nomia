import { useState, type FormEvent } from "react";
import {
  FileText,
  Paperclip,
  Send,
  Settings2,
  ShieldCheck,
  Sparkles,
  X,
} from "lucide-react";
import { AiConfirmationDialog } from "../ai/AiConfirmationDialog";
import { LlmSettingsModal } from "../ai/LlmSettingsModal";
import type { PreparedChallenge, UiAction } from "../engine/contracts";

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
  onSendTurn?: (
    prompt: string,
    attachments: File[],
  ) => Promise<AiPanelTurnResult>;
  onConfirmChallenge?: (
    challenge: PreparedChallenge,
    args: Record<string, unknown>,
    pinOrTotpCode?: string,
  ) => Promise<void>;
}

const ACCEPTED_EXTENSIONS =
  ".bmp,.csv,.docx,.gif,.htm,.html,.jpeg,.jpg,.json,.log,.markdown,.md,.pdf,.png,.rst,.text,.tif,.tiff,.tsv,.txt,.webp,.xlsx,.yaml,.yml";

export function AiPanelOverlay({
  open,
  activeLabel,
  onClose,
  isNarrowViewport = false,
  initialMessages = [],
  onSendTurn,
  onConfirmChallenge,
}: AiPanelOverlayProps) {
  const [messages, setMessages] = useState<AiChatEntry[]>(initialMessages);
  const [prompt, setPrompt] = useState("");
  const [attachments, setAttachments] = useState<File[]>([]);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [pendingChallenge, setPendingChallenge] = useState<PreparedChallenge | null>(null);
  const [pendingArgs, setPendingArgs] = useState<Record<string, unknown>>({});
  const [confirming, setConfirming] = useState(false);
  const [confirmError, setConfirmError] = useState<string | null>(null);

  if (!open) return null;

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
        const res = await onSendTurn(trimmed, attachments);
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
      <aside
        aria-label="Panel Asisten AI Countimo"
        data-testid="panel-ai"
        data-narrow={isNarrowViewport ? "true" : "false"}
        className={`${isNarrowViewport ? "w-[290px]" : "w-[340px]"} shrink-0 flex flex-col justify-between p-4 gap-3 bg-white dark:bg-gray-900 border-l border-gray-200 dark:border-gray-800`}
      >
        <div className="flex items-center justify-between gap-2 pb-3 border-b border-gray-100 dark:border-gray-800">
          <div className="flex items-center gap-2.5 min-w-0">
            <div className="w-8 h-8 rounded-lg bg-brand-50 dark:bg-brand-500/15 text-brand-500 dark:text-brand-400 flex items-center justify-center shrink-0">
              <Sparkles size={16} />
            </div>
            <span className="font-semibold text-[15px] truncate text-gray-900 dark:text-white">
              Asisten AI Countimo
            </span>
          </div>
          <div className="flex items-center gap-1">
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
      </aside>

      <LlmSettingsModal open={settingsOpen} onClose={() => setSettingsOpen(false)} />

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
