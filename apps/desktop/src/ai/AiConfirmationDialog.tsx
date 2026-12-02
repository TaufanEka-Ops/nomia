import { useState, type MouseEvent } from "react";
import { AlertTriangle, KeyRound, ShieldAlert, ShieldCheck, X } from "lucide-react";
import type { PreparedChallenge } from "../engine/contracts";

interface AiConfirmationDialogProps {
  challenge: PreparedChallenge | null;
  submitting?: boolean;
  error?: string | null;
  onConfirm: (pinOrTotpCode?: string) => void | Promise<void>;
  onCancel: () => void;
}

function formatMoneyIdr(raw?: string | null): string | null {
  if (!raw) return null;
  const num = Number(raw);
  if (Number.isFinite(num)) {
    return new Intl.NumberFormat("id-ID", {
      style: "currency",
      currency: "IDR",
      maximumFractionDigits: 2,
    }).format(num);
  }
  return raw;
}

/**
 * Isolated Dual Ed25519 Human Confirmation Modal (`Decision 4A` & `ADR-0002`).
 * - Marked `data-countimo-isolated="confirmation-dialog"` so `SemanticActionRegistry` cannot touch it.
 * - Rejects synthetic/scripted clicks (`!event.isTrusted`).
 */
export function AiConfirmationDialog({
  challenge,
  submitting = false,
  error = null,
  onConfirm,
  onCancel,
}: AiConfirmationDialogProps) {
  const [pinOrTotp, setPinOrTotp] = useState("");
  const [untrustedClickBlocked, setUntrustedClickBlocked] = useState(false);

  if (!challenge) return null;

  const { preview } = challenge;
  const formattedTotal = formatMoneyIdr(preview.monetary_total);
  const needsPin = preview.requires_pin_or_totp;
  const pinMissing = needsPin && pinOrTotp.trim().length === 0;

  const handleConfirmClick = (event: MouseEvent<HTMLButtonElement>) => {
    if (!event.isTrusted) {
      event.preventDefault();
      event.stopPropagation();
      setUntrustedClickBlocked(true);
      return;
    }
    setUntrustedClickBlocked(false);
    void onConfirm(needsPin ? pinOrTotp.trim() : undefined);
  };

  return (
    <div
      data-countimo-isolated="confirmation-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Dialog Konfirmasi Kriptografis AI"
      className="fixed inset-0 z-[100] flex items-center justify-center p-4"
      style={{ backgroundColor: "var(--backdrop-modal)" }}
    >
      <div
        className="countimo-card w-full max-w-lg p-5 space-y-4"
        style={{
          backgroundColor: "var(--bg-surface)",
          border: "1px solid var(--border-strong)",
          borderRadius: "16px",
          boxShadow: "var(--shadow-modal)",
        }}
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <ShieldCheck size={20} style={{ color: "var(--accent-emerald)" }} />
            <div>
              <h2 className="m-0 font-semibold text-[15px]" style={{ color: "var(--text-primary)" }}>
                Konfirmasi Tindakan AI (Dual Ed25519)
              </h2>
              <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                Alat: <code>{preview.tool_name}</code>
                {preview.doctype ? (
                  <>
                    {" "}
                    • Entitas: <strong>{preview.doctype}</strong>
                  </>
                ) : null}
                {preview.doc_name ? ` (${preview.doc_name})` : ""}
              </div>
            </div>
          </div>

          <button
            type="button"
            aria-label="Batal konfirmasi"
            onClick={onCancel}
            className="border-0 bg-transparent cursor-pointer p-1"
            style={{ color: "var(--text-muted)" }}
          >
            <X size={16} />
          </button>
        </div>

        {preview.untrusted_taint && (
          <div
            role="alert"
            data-testid="untrusted-taint-banner"
            className="p-3 rounded-[10px] text-[12px] flex items-start gap-2"
            style={{
              backgroundColor: "var(--status-warn-soft)",
              border: "1px solid var(--status-warn)",
              color: "var(--status-warn)",
            }}
          >
            <AlertTriangle size={16} className="shrink-0 mt-0.5" />
            <div>
              <div className="font-semibold">
                Peringatan Data Eksternal Tidak Tepercaya (Untrusted Data Fence)
              </div>
              <div className="mt-0.5">
                Tindakan ini dipengaruhi oleh lampiran atau konten eksternal
                {preview.taint_sources.length > 0
                  ? ` (${preview.taint_sources.join(", ")})`
                  : ""}
                . Periksa seluruh angka dan penerima secara teliti sebelum menyetujui.
              </div>
            </div>
          </div>
        )}

        {untrustedClickBlocked && (
          <div
            role="alert"
            data-testid="untrusted-click-error"
            className="p-2.5 rounded-[10px] text-[12px] flex items-center gap-2"
            style={{
              backgroundColor: "var(--status-danger-soft)",
              color: "var(--status-danger)",
            }}
          >
            <ShieldAlert size={15} />
            <span>
              Klik sintetis/terprogram ditolak (`isTrusted = false`). Konfirmasi wajib dilakukan langsung oleh manusia.
            </span>
          </div>
        )}

        {error && (
          <div
            role="alert"
            className="p-2.5 rounded-[10px] text-[12px]"
            style={{
              backgroundColor: "var(--status-danger-soft)",
              color: "var(--status-danger)",
            }}
          >
            {error}
          </div>
        )}

        <div
          className="p-3 rounded-[10px] space-y-2 text-[12px]"
          style={{
            backgroundColor: "var(--bg-subtle)",
            border: "1px solid var(--border-default)",
          }}
        >
          <div className="font-semibold" style={{ color: "var(--text-primary)" }}>
            {preview.summary_id}
          </div>

          {formattedTotal && (
            <div className="flex items-center justify-between">
              <span style={{ color: "var(--text-muted)" }}>Total Nominal:</span>
              <strong className="tabular-nums text-[13.5px]" style={{ color: "var(--text-primary)" }}>
                {formattedTotal}
              </strong>
            </div>
          )}

          {preview.gl_or_stock_impact && (
            <div>
              <span style={{ color: "var(--text-muted)" }}>Dampak Stok / GL: </span>
              <span style={{ color: "var(--text-primary)" }}>{preview.gl_or_stock_impact}</span>
            </div>
          )}

          {preview.changed_fields.length > 0 && (
            <div className="pt-1 space-y-1">
              <div className="text-[11px] font-semibold uppercase" style={{ color: "var(--text-muted)" }}>
                Perubahan Field
              </div>
              <ul className="m-0 pl-4 space-y-0.5">
                {preview.changed_fields.map((diff) => (
                  <li key={diff.fieldname}>
                    <code>{diff.label_id}</code>:{" "}
                    <span>{diff.before != null ? `${String(diff.before)} → ` : ""}</span>
                    <strong>{JSON.stringify(diff.after)}</strong>
                  </li>
                ))}
              </ul>
            </div>
          )}

          <div className="text-[10.5px] pt-1" style={{ color: "var(--text-muted)" }}>
            Hash Kanonik RFC 8785: <code>{challenge.canonical_payload_hash_hex.slice(0, 16)}…</code> • Berlaku hingga{" "}
            {new Date(challenge.expires_at).toLocaleTimeString("id-ID")}
          </div>
        </div>

        {needsPin && (
          <div className="space-y-1">
            <label
              htmlFor="countimo-confirm-pin-totp"
              className="flex items-center gap-1.5 text-[12px] font-semibold"
              style={{ color: "var(--text-primary)" }}
            >
              <KeyRound size={14} style={{ color: "var(--accent-emerald)" }} />
              <span>PIN / Kode TOTP Otorisasi (Nominal di atas ambang batas)</span>
            </label>
            <input
              id="countimo-confirm-pin-totp"
              data-testid="confirm-pin-totp-input"
              type="password"
              value={pinOrTotp}
              onChange={(e) => setPinOrTotp(e.target.value)}
              placeholder="Masukkan PIN atau kode TOTP 6 digit..."
              className="w-full px-3 py-2 rounded-[10px] text-[13px] outline-none"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
          </div>
        )}

        <div className="flex items-center justify-end gap-2 pt-1">
          <button
            type="button"
            onClick={onCancel}
            className="px-4 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
            style={{
              backgroundColor: "var(--bg-surface)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            Tolak &amp; Batalkan
          </button>
          <button
            type="button"
            data-testid="confirm-execute-btn"
            disabled={submitting || pinMissing}
            onClick={handleConfirmClick}
            className="countimo-btn-primary px-4 py-1.5 rounded-full border-0 cursor-pointer text-[12px] font-semibold"
          >
            {submitting ? "Menandatangani..." : "Konfirmasi & Jalankan"}
          </button>
        </div>
      </div>
    </div>
  );
}
