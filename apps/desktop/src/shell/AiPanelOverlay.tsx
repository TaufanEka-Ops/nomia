import { ShieldCheck, Sparkles, X } from "lucide-react";

interface AiPanelOverlayProps {
  open: boolean;
  activeLabel: string;
  onClose: () => void;
}

export function AiPanelOverlay({ open, activeLabel, onClose }: AiPanelOverlayProps) {
  if (!open) return null;

  return (
    <aside
      aria-label="Panel Asisten AI Countimo"
      data-testid="panel-ai"
      className="w-[310px] shrink-0 flex flex-col justify-between p-4"
      style={{
        backgroundColor: "var(--bg-surface)",
        border: "1px solid var(--border-default)",
        borderRadius: "16px",
        boxShadow: "var(--shadow-modal)",
      }}
    >
      <div className="space-y-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Sparkles size={16} style={{ color: "var(--accent-emerald)" }} />
            <span className="font-semibold text-[14px]" style={{ color: "var(--text-primary)" }}>
              Asisten AI Countimo
            </span>
          </div>
          <button
            type="button"
            aria-label="Tutup Panel AI"
            onClick={onClose}
            className="border-0 bg-transparent cursor-pointer p-1"
            style={{ color: "var(--text-muted)" }}
          >
            <X size={16} />
          </button>
        </div>

        <div
          className="p-3 rounded-[10px] text-[12px] space-y-1.5"
          style={{
            backgroundColor: "var(--status-info-soft)",
            color: "var(--text-primary)",
          }}
        >
          <div className="flex items-center gap-1.5 font-semibold" style={{ color: "var(--status-info)" }}>
            <ShieldCheck size={14} />
            <span>Zero-Trust Per-Desktop (Fase 1)</span>
          </div>
          <p className="m-0 text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
            Konteks aktif: <strong>{activeLabel}</strong>. Runtime Tool Calling & In-App Computer Use
            melalui atribut semantik <code>data-countimo-*</code> diaktifkan penuh pada Fase 1.
          </p>
        </div>

        <div
          className="p-3 rounded-[10px] text-[12px]"
          style={{
            backgroundColor: "var(--bg-subtle)",
            border: "1px solid var(--border-hairline)",
            color: "var(--text-secondary)",
          }}
        >
          Pada layar &lt; 1360px, panel ini otomatis menyembunyikan kartu insight kanan agar ruang tabel tetap lega.
        </div>
      </div>

      <div className="pt-3" style={{ borderTop: "1px solid var(--border-hairline)" }}>
        <input
          type="text"
          disabled
          placeholder="Tanya AI atau unggah nota (aktif di Fase 1)..."
          className="w-full px-3 py-2 rounded-[10px] text-[12px]"
          style={{
            backgroundColor: "var(--bg-subtle)",
            border: "1px solid var(--border-default)",
            color: "var(--text-muted)",
          }}
        />
      </div>
    </aside>
  );
}
