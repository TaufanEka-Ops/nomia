import { useState } from "react";
import { KeyRound, ShieldCheck } from "lucide-react";
import { apiClient, type TotpEnrollment } from "../engine/apiClient";
import { useAuth } from "./AuthContext";

export function BootstrapWizard({
  onCompleted,
}: {
  onCompleted?: (recoveryCodes: string[]) => void;
}) {
  const { bootstrapTier0 } = useAuth();
  const [setupToken, setSetupToken] = useState("");
  const [username, setUsername] = useState("admin_server");
  const [password, setPassword] = useState("");
  const [deviceName, setDeviceName] = useState("PC Server Toko");
  const [totpEnroll, setTotpEnroll] = useState<TotpEnrollment | null>(null);
  const [totpCode, setTotpCode] = useState("");
  const [recoveryCodes, setRecoveryCodes] = useState<string[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleEnrollTotp = async () => {
    setError(null);
    setLoading(true);
    try {
      const enrolled = await apiClient.auth.bootstrapTotpEnroll(username.trim());
      setTotpEnroll(enrolled);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal membuat rahasia TOTP");
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!totpEnroll) {
      setError("Klik 'Buat Kode TOTP 2FA' terlebih dahulu sebelum bootstrap.");
      return;
    }
    setError(null);
    setLoading(true);
    try {
      const resp = await bootstrapTier0({
        setupToken: setupToken.trim(),
        username: username.trim(),
        password,
        totpCode: totpCode.trim(),
        totpSecretB32: totpEnroll.secret_base32,
        deviceName: deviceName.trim(),
      });
      setRecoveryCodes(resp.recovery_codes);
      onCompleted?.(resp.recovery_codes);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Bootstrap Admin Server gagal");
    } finally {
      setLoading(false);
    }
  };

  if (recoveryCodes) {
    return (
      <div className="w-full max-w-lg mx-auto rounded-2xl border border-gray-200 dark:border-gray-800 bg-white dark:bg-white/[0.03] p-6 space-y-4">
        <div className="flex items-center gap-2.5 text-[16px] font-semibold text-emerald-600 dark:text-emerald-400">
          <ShieldCheck size={20} />
          <span>Bootstrap Admin Server (Tier 0) Selesai &amp; Terkunci Permanen</span>
        </div>
        <p className="text-[13px] m-0 text-gray-600 dark:text-gray-400">
          Simpan 8 kode pemulihan (*Recovery Codes*) di tempat aman. Kode hanya ditampilkan satu kali ini:
        </p>
        <div className="grid grid-cols-2 gap-2.5" data-testid="recovery-codes-grid">
          {recoveryCodes.map((code) => (
            <code
              key={code}
              className="px-3 py-2.5 rounded-lg text-[13px] font-mono text-center bg-gray-50 dark:bg-gray-800 border border-gray-200 dark:border-gray-700 text-gray-900 dark:text-white"
            >
              {code}
            </code>
          ))}
        </div>
      </div>
    );
  }

  return (
    <form onSubmit={handleSubmit} className="w-full max-w-lg mx-auto space-y-5">
      <div className="space-y-1.5">
        <div className="inline-flex items-center justify-center w-11 h-11 rounded-xl bg-brand-50 dark:bg-brand-500/15 text-brand-500 dark:text-brand-400 mb-1">
          <KeyRound size={20} />
        </div>
        <h2 className="m-0 text-[24px] font-bold tracking-tight text-gray-900 dark:text-white">
          Setup Awal Admin Server (Tier 0)
        </h2>
        <p className="m-0 text-[13.5px] text-gray-500 dark:text-gray-400">
          Hanya tersedia dari loopback lokal (127.0.0.1 / ::1) dengan Setup Token &amp; 2FA TOTP wajib.
        </p>
      </div>

      {error && (
        <div
          role="alert"
          className="px-4 py-3 rounded-lg text-[13px] border border-red-200 dark:border-red-500/30 bg-red-50 dark:bg-red-500/10 text-red-700 dark:text-red-400"
        >
          {error}
        </div>
      )}

      <div className="space-y-3">
        <label className="block text-[12px] font-medium">
          One-Time Setup Token
          <input
            type="text"
            required
            value={setupToken}
            onChange={(e) => setSetupToken(e.target.value)}
            placeholder="Tempel token dari konsol / berkas 0600"
            className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
            style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
          />
        </label>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <label className="block text-[12px] font-medium">
            Username Admin Server
            <input
              type="text"
              required
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
              style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
            />
          </label>
          <label className="block text-[12px] font-medium">
            Nama Perangkat Server
            <input
              type="text"
              required
              value={deviceName}
              onChange={(e) => setDeviceName(e.target.value)}
              className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
              style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
            />
          </label>
        </div>

        <label className="block text-[12px] font-medium">
          Kata Sandi Kuat (Min. 8 karakter)
          <input
            type="password"
            required
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
            style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
          />
        </label>

        <div className="p-4 rounded-xl space-y-2.5 bg-gray-50 dark:bg-white/[0.03] border border-gray-200 dark:border-gray-800">
          <div className="flex items-center justify-between gap-2">
            <span className="text-[13px] font-semibold text-gray-900 dark:text-white">Aktivasi 2FA TOTP (Wajib Tier 0)</span>
            <button
              type="button"
              onClick={handleEnrollTotp}
              disabled={loading}
              className="countimo-btn-primary px-3 py-1.5 cursor-pointer"
            >
              Buat Kode TOTP 2FA
            </button>
          </div>
          {totpEnroll && (
            <div className="space-y-1 text-[11.5px]" data-testid="totp-secret-box">
              <div>
                Secret Base32: <code className="font-mono font-semibold">{totpEnroll.secret_base32}</code>
              </div>
              <div className="truncate" style={{ color: "var(--text-muted)" }}>
                URI: {totpEnroll.otpauth_url}
              </div>
            </div>
          )}
          <label className="block text-[12px] font-medium">
            Kode 6-Digit Authenticator
            <input
              type="text"
              required
              value={totpCode}
              onChange={(e) => setTotpCode(e.target.value)}
              placeholder="123456"
              className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
              style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
            />
          </label>
        </div>
      </div>

      <button
        type="submit"
        disabled={loading}
        className="countimo-btn-primary w-full h-11 text-[14px] font-medium cursor-pointer disabled:opacity-60"
      >
        {loading ? "Memproses..." : "Kunci & Selesaikan Bootstrap Admin Server"}
      </button>
    </form>
  );
}
