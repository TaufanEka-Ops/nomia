import { useState } from "react";
import { DownloadCloud, RefreshCw, ShieldCheck } from "lucide-react";

export interface DesktopUpdateInfo {
  current_version: string;
  version: string;
  date?: string | null;
  body?: string | null;
}

export type UpdaterInvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

async function defaultInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

function errorText(err: unknown, fallback: string): string {
  if (err instanceof Error) return err.message;
  if (typeof err === "string" && err.trim()) return err;
  return fallback;
}

/** Signed auto-updater panel driven by Tauri Rust commands (`tauri-plugin-updater`). */
export function UpdaterPanel({ invokeFn = defaultInvoke }: { invokeFn?: UpdaterInvokeFn }) {
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [update, setUpdate] = useState<DesktopUpdateInfo | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const check = async () => {
    setChecking(true);
    setError(null);
    setMessage(null);
    try {
      const result = await invokeFn<DesktopUpdateInfo | null>("check_desktop_update");
      setUpdate(result ?? null);
      if (!result) setMessage("Aplikasi sudah menggunakan versi terbaru.");
    } catch (err) {
      setUpdate(null);
      setError(errorText(err, "Gagal memeriksa pembaruan."));
    } finally {
      setChecking(false);
    }
  };

  const install = async () => {
    if (!update) return;
    setInstalling(true);
    setError(null);
    setMessage(`Mengunduh & memasang Countimo ${update.version}...`);
    try {
      await invokeFn<void>("install_desktop_update");
      setMessage("Pembaruan selesai dipasang. Memulai ulang aplikasi...");
      await invokeFn<void>("restart_desktop_app");
    } catch (err) {
      setInstalling(false);
      setError(errorText(err, "Gagal memasang pembaruan."));
    }
  };

  return (
    <section className="countimo-card p-5 space-y-3" data-countimo-view="updater">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2 font-semibold text-[13.5px]">
            <ShieldCheck size={15} style={{ color: "var(--accent-emerald)" }} />
            <span>Pembaruan Aplikasi (Bertanda Tangan)</span>
          </div>
          <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
            Periksa pembaruan resmi Countimo. Paket hanya dipasang bila tanda tangan digitalnya valid.
          </div>
        </div>
        <button
          type="button"
          onClick={() => void check()}
          disabled={checking || installing}
          className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] cursor-pointer disabled:opacity-60"
          style={{
            backgroundColor: "var(--bg-subtle)",
            border: "1px solid var(--border-default)",
            color: "var(--text-primary)",
          }}
        >
          {checking ? <RefreshCw size={13} className="animate-spin" /> : <DownloadCloud size={13} />}
          {checking ? "Memeriksa..." : "Periksa Pembaruan"}
        </button>
      </div>

      {update && (
        <div
          className="rounded-[10px] p-3 space-y-2"
          style={{ backgroundColor: "var(--bg-subtle)", border: "1px solid var(--border-hairline)" }}
        >
          <div className="text-[12.5px] font-semibold">
            Versi {update.version} tersedia (sekarang {update.current_version})
          </div>
          {update.date && (
            <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
              Dirilis: {update.date}
            </div>
          )}
          {update.body && (
            <div className="text-[12px] whitespace-pre-wrap" style={{ color: "var(--text-secondary)" }}>
              {update.body}
            </div>
          )}
          <button
            type="button"
            onClick={() => void install()}
            disabled={installing}
            className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12px] font-semibold cursor-pointer disabled:opacity-60"
            style={{ backgroundColor: "var(--accent-emerald)", color: "#FFFFFF", border: "none" }}
          >
            {installing ? <RefreshCw size={13} className="animate-spin" /> : <DownloadCloud size={13} />}
            {installing ? "Mengunduh & Memasang..." : `Pasang Pembaruan ${update.version}`}
          </button>
        </div>
      )}

      {message && (
        <div role="status" className="text-[12px]" style={{ color: "var(--accent-emerald)" }}>
          {message}
        </div>
      )}
      {error && (
        <div role="alert" className="text-[12px]" style={{ color: "var(--status-danger)" }}>
          {error}
        </div>
      )}
    </section>
  );
}
