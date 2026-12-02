import { useState } from "react";
import { Lock, Shield } from "lucide-react";
import { useAuth } from "./AuthContext";

export function LoginView({ onSuccess }: { onSuccess?: () => void }) {
  const { login } = useAuth();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [useRecovery, setUseRecovery] = useState(false);
  const [totpCode, setTotpCode] = useState("");
  const [recoveryCode, setRecoveryCode] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      await login({
        username: username.trim(),
        password,
        totpCode: useRecovery ? undefined : totpCode,
        recoveryCode: useRecovery ? recoveryCode : undefined,
      });
      onSuccess?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Login gagal");
    } finally {
      setLoading(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="countimo-card p-6 max-w-md mx-auto space-y-4">
      <div className="flex items-center gap-2.5">
        <div
          className="w-9 h-9 rounded-full flex items-center justify-center"
          style={{ backgroundColor: "var(--accent-emerald-soft)", color: "var(--accent-emerald)" }}
        >
          <Lock size={18} />
        </div>
        <div>
          <h2 className="m-0 text-[16px] font-semibold">Masuk ke Countimo</h2>
          <p className="m-0 text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
            Tanda tangan Device Key Ed25519 otomatis dari OS Keyring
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
          Nama Pengguna
          <input
            type="text"
            required
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            placeholder="admin_server / staf@toko.id"
            className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
            style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
          />
        </label>

        <label className="block text-[12px] font-medium">
          Kata Sandi
          <input
            type="password"
            required
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            className="mt-1 w-full px-3 py-2 rounded-[8px] text-[13px]"
            style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
          />
        </label>

        <div className="space-y-1.5">
          <div className="flex items-center justify-between">
            <span className="text-[12px] font-medium flex items-center gap-1">
              <Shield size={12} />
              {useRecovery ? "Recovery Code" : "Kode 2FA TOTP (Wajib untuk Tier 0)"}
            </span>
            <button
              type="button"
              onClick={() => setUseRecovery((v) => !v)}
              className="border-0 bg-transparent text-[11px] underline cursor-pointer"
              style={{ color: "var(--accent-emerald)" }}
            >
              {useRecovery ? "Pakai TOTP" : "Pakai Recovery Code"}
            </button>
          </div>
          {useRecovery ? (
            <input
              type="text"
              value={recoveryCode}
              onChange={(e) => setRecoveryCode(e.target.value)}
              placeholder="XXXX-YYYY"
              className="w-full px-3 py-2 rounded-[8px] text-[13px]"
              style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
            />
          ) : (
            <input
              type="text"
              value={totpCode}
              onChange={(e) => setTotpCode(e.target.value)}
              placeholder="Opsional untuk Tier 1–4 jika 2FA belum aktif"
              className="w-full px-3 py-2 rounded-[8px] text-[13px]"
              style={{ border: "1px solid var(--border-default)", backgroundColor: "var(--bg-surface)" }}
            />
          )}
        </div>
      </div>

      <button
        type="submit"
        disabled={loading}
        className="w-full py-2.5 rounded-full text-[13px] font-semibold cursor-pointer"
        style={{ backgroundColor: "var(--accent-emerald)", color: "#FFFFFF", border: "none" }}
      >
        {loading ? "Memverifikasi..." : "Masuk"}
      </button>
    </form>
  );
}
