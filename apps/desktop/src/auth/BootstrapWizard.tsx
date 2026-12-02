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
      <div className="countimo-card p-6 max-w-xl mx-auto space-y-4">
        <div className="flex items-center gap-2 text-[16px] font-semibold" style={{ color: "var(--accent-emerald)" }}>
          <ShieldCheck size={20} />
          <span>Bootstrap Admin Server (Tier 0) Selesai &amp; Terkunci Permanen</span>
        </div>
        <p className="text-[12.5px] m-0" style={{ color: "var(--text-secondary)" }}>
          Simpan 8 kode pemulihan (*Recovery Codes*) di tempat aman. Kode hanya ditampilkan satu kali ini:
        </p>
        <div className="grid grid-cols-2 gap-2" data-testid="recovery-codes-grid">
          {recoveryCodes.map((code) => (
            <code
              key={code}
              className="px-3 py-2 rounded-[8px] text-[12.5px] font-mono text-center"
              style={{ backgroundColor: "var(--bg-subtle)", border: "1px solid var(--border-default)" }}
            >
              {code}
            </code>
          ))}
        </div>
      </div>
    );
  }

  return (
    <form onSubmit={handleSubmit} className="countimo-card p-6 max-w-xl mx-auto space-y-4">
      <div className="flex items-center gap-2">
        <KeyRound size={20} style={{ color: "var(--accent-emerald)" }} />
        <div>
          <h2 className="m-0 text-[16px] font-semibold">
            Setup Awal Admin Server (Tier 0 — Loopback Lokal)
          </h2>
          <p className="m-0 text-[12px]" style={{ color: "var(--text-secondary)" }}>
            Hanya tersedia dari 127.0.0.1 / ::1 dengan One-Time Setup Token &amp; 2FA TOTP wajib.
          </p>
        </div>
      </div>

      {error && (
        <div
          role="alert"
          className="px-3 py-2 rounded-[8px] text-[12px]"
          style={{ backgroundColor: "#FDECEC", color: "#B42318" }}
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

        <div className="p-3 rounded-[10px] space-y-2" style={{ backgroundColor: "var(--bg-subtle)" }}>
          <div className="flex items-center justify-between gap-2">
            <span className="text-[12px] font-semibold">Aktivasi 2FA TOTP (Wajib Tier 0)</span>
            <button
              type="button"
              onClick={handleEnrollTotp}
              disabled={loading}
              className="px-3 py-1 rounded-full text-[11.5px] font-medium cursor-pointer"
              style={{
                backgroundColor: "var(--accent-emerald)",
                color: "#FFFFFF",
                border: "none",
              }}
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
        className="w-full py-2.5 rounded-full text-[13px] font-semibold cursor-pointer"
        style={{ backgroundColor: "var(--accent-emerald)", color: "#FFFFFF", border: "none" }}
      >
        {loading ? "Memproses..." : "Kunci & Selesaikan Bootstrap Admin Server"}
      </button>
    </form>
  );
}
