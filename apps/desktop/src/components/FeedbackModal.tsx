import { useState } from "react";
import { createPortal } from "react-dom";
import { Bug, Check, Copy, Download, X } from "lucide-react";

interface FeedbackModalProps {
  open: boolean;
  onClose: () => void;
  activeContext: string;
  lastError?: string | null;
}

export function FeedbackModal({
  open,
  onClose,
  activeContext,
  lastError,
}: FeedbackModalProps) {
  const [category, setCategory] = useState<"bug" | "feature" | "ux">("bug");
  const [businessType, setBusinessType] = useState("");
  const [message, setMessage] = useState("");
  const [copied, setCopied] = useState(false);

  if (!open || typeof document === "undefined") return null;

  const buildPayload = () => ({
    app: "Nomia Desktop",
    version: "0.1.0-demo",
    timestamp: new Date().toISOString(),
    category,
    business_type: businessType.trim() || "(tidak diisi)",
    active_view: activeContext,
    last_error: lastError ?? null,
    message: message.trim(),
    viewport: `${window.innerWidth}x${window.innerHeight}`,
    user_agent: navigator.userAgent,
  });

  const buildSummaryText = () => {
    const p = buildPayload();
    return [
      `[Nomia Demo Feedback — ${p.category.toUpperCase()}]`,
      `Versi: ${p.version}`,
      `Waktu: ${p.timestamp}`,
      `Jenis Usaha: ${p.business_type}`,
      `Halaman Aktif: ${p.active_view}`,
      `Layar: ${p.viewport}`,
      p.last_error ? `Error Terakhir: ${p.last_error}` : null,
      ``,
      p.message || "(pesan kosong)",
    ]
      .filter((line) => line !== null)
      .join("\n");
  };

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(buildSummaryText());
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      // Fallback ignored if clipboard permission unavailable
    }
  };

  const handleDownloadJson = () => {
    const blob = new Blob([JSON.stringify(buildPayload(), null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `nomia-feedback-${Date.now()}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return createPortal(
    <div className="fixed inset-0 z-[80] flex items-center justify-center p-4">
      <div
        className="absolute inset-0 bg-[#0B1420]/55 backdrop-blur-xs"
        onClick={onClose}
      />
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Lapor Bug atau Saran Fitur"
        className="relative z-10 w-full max-w-lg rounded-[24px] p-6 space-y-4 border border-white/75 dark:border-white/15 bg-[var(--bg-elevated)] shadow-2xl"
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-xl bg-[var(--brand-soft)] text-[var(--brand-primary)] flex items-center justify-center shrink-0">
              <Bug size={18} />
            </div>
            <div>
              <h2 className="m-0 text-[16px] font-semibold text-gray-900 dark:text-white">
                Lapor Bug &amp; Saran Fitur
              </h2>
              <p className="m-0 text-[12px] text-gray-500 dark:text-gray-400">
                Halaman aktif: <strong>{activeContext}</strong>
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Tutup dialog masukan"
            className="w-8 h-8 rounded-full border-0 bg-transparent hover:bg-black/5 dark:hover:bg-white/10 text-gray-500 flex items-center justify-center cursor-pointer"
          >
            <X size={16} />
          </button>
        </div>

        <div className="grid grid-cols-3 gap-2">
          {(
            [
              { id: "bug", label: "Bug / Error" },
              { id: "feature", label: "Saran Fitur" },
              { id: "ux", label: "Tampilan / UX" },
            ] as const
          ).map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => setCategory(item.id)}
              className={`h-9 rounded-full text-[12px] font-medium cursor-pointer border transition-colors ${
                category === item.id
                  ? "bg-[var(--brand-primary)] text-[var(--cta-primary-fg)] border-transparent"
                  : "bg-[var(--bg-subtle)] text-[var(--text-secondary)] border-[var(--border-default)]"
              }`}
            >
              {item.label}
            </button>
          ))}
        </div>

        <label className="block text-[12px] font-medium text-gray-700 dark:text-gray-300">
          Jenis Usaha Anda (Opsional)
          <input
            type="text"
            value={businessType}
            onChange={(e) => setBusinessType(e.target.value)}
            placeholder="Contoh: Toko retail, D2C jamur, konveksi, jasa cetak"
            className="countimo-input mt-1 w-full h-10 px-3.5"
          />
        </label>

        <label className="block text-[12px] font-medium text-gray-700 dark:text-gray-300">
          Ceritakan Temuan atau Kebutuhan Fitur
          <textarea
            rows={4}
            value={message}
            onChange={(e) => setMessage(e.target.value)}
            placeholder="Jelaskan langkah yang terjadi, hasil yang diharapkan, atau fitur yang Anda butuhkan..."
            className="countimo-input mt-1 w-full p-3 resize-y"
          />
        </label>

        {lastError && (
          <div className="px-3 py-2 rounded-xl text-[11.5px] bg-[var(--status-danger-soft)] text-[var(--status-danger)] truncate">
            Error otomatis dilampirkan: {lastError}
          </div>
        )}

        <div className="flex flex-wrap items-center justify-end gap-2 pt-1">
          <button
            type="button"
            onClick={() => void handleCopy()}
            className="countimo-btn-secondary inline-flex items-center gap-1.5 h-9 px-3.5 cursor-pointer"
          >
            {copied ? <Check size={14} /> : <Copy size={14} />}
            <span>{copied ? "Tersalin!" : "Salin Ringkasan"}</span>
          </button>
          <button
            type="button"
            onClick={handleDownloadJson}
            className="countimo-btn-primary inline-flex items-center gap-1.5 h-9 px-4 cursor-pointer"
          >
            <Download size={14} />
            <span>Unduh Diagnostik (.json)</span>
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
