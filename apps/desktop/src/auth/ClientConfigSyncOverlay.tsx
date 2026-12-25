import { useEffect, useState } from "react";
import { CheckCircle2, RefreshCw, ShieldCheck } from "lucide-react";

export interface ClientConfigSyncOverlayProps {
  bootDone: boolean;
  companyName?: string;
  minDurationMs?: number;
  onFinished: () => void;
}

export function ClientConfigSyncOverlay({
  bootDone,
  companyName,
  minDurationMs = 1200,
  onFinished,
}: ClientConfigSyncOverlayProps) {
  const [minElapsed, setMinElapsed] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setMinElapsed(true), minDurationMs);
    return () => clearTimeout(timer);
  }, [minDurationMs]);

  useEffect(() => {
    if (bootDone && minElapsed) {
      onFinished();
    }
  }, [bootDone, minElapsed, onFinished]);

  const steps = [
    {
      title: "Perangkat & hak akses jabatan terverifikasi",
      done: true,
    },
    {
      title: `Memetakan modul, pola penomoran surat, kolom form, & alur kerja dari server (${
        companyName?.trim() || "Server Nomia"
      })`,
      done: bootDone,
    },
    {
      title: "Ruang kerja siap digunakan",
      done: bootDone && minElapsed,
    },
  ];

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Sinkronisasi Konfigurasi PC Klien"
      data-testid="client-config-sync-overlay"
      className="fixed inset-0 z-50 flex items-center justify-center p-4"
      style={{ backgroundColor: "var(--backdrop-modal)" }}
    >
      <div
        className="w-full max-w-md rounded-2xl border p-6 space-y-4"
        style={{
          backgroundColor: "var(--bg-surface)",
          borderColor: "var(--border-default)",
          boxShadow: "var(--shadow-modal)",
          color: "var(--text-primary)",
        }}
      >
        <div className="flex items-center gap-3">
          <span
            className="inline-flex h-10 w-10 items-center justify-center rounded-xl"
            style={{
              backgroundColor: "var(--status-info-soft)",
              color: "var(--status-info)",
            }}
          >
            <ShieldCheck size={19} />
          </span>
          <div>
            <h2 className="m-0 text-[16px] font-semibold">
              Menyinkronkan Konfigurasi Perusahaan
            </h2>
            <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
              PC Klien terhubung ke server Nomia. Mohon tunggu sebentar.
            </p>
          </div>
        </div>

        <div className="space-y-2.5">
          {steps.map((step, idx) => (
            <div
              key={idx}
              data-testid={`client-sync-step-${idx + 1}`}
              className="flex items-start gap-2.5 rounded-xl border px-3 py-2.5"
              style={{
                borderColor: "var(--border-default)",
                backgroundColor: "var(--bg-subtle)",
              }}
            >
              {step.done ? (
                <CheckCircle2
                  size={16}
                  className="shrink-0 mt-0.5"
                  style={{ color: "var(--accent-emerald)" }}
                />
              ) : (
                <RefreshCw
                  size={15}
                  className="shrink-0 mt-0.5 animate-spin"
                  style={{ color: "var(--status-info)" }}
                />
              )}
              <span
                className="text-[12.5px] leading-snug"
                style={{
                  color: step.done ? "var(--text-primary)" : "var(--text-secondary)",
                }}
              >
                {step.title}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
