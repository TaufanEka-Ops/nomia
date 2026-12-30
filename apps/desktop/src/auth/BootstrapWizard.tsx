import { useState } from "react";
import { ArrowLeft, KeyRound, ShieldCheck } from "lucide-react";
import { useAuth } from "./AuthContext";

export function BootstrapWizard({
  onCompleted,
  onSwitchRole,
}: {
  onCompleted?: (recoveryCodes: string[]) => void;
  onSwitchRole?: () => void;
}) {
  const { bootstrapTier0, commitPendingBootstrap } = useAuth();
  const [setupToken, setSetupToken] = useState("");
  const [username, setUsername] = useState("admin_server");
  const [password, setPassword] = useState("");
  const [deviceName, setDeviceName] = useState("PC Server Toko");
  const [securityPin, setSecurityPin] = useState("");
  const [recoveryCodes, setRecoveryCodes] = useState<string[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const pinClean = securityPin.trim();
    if (!/^\d{6}$/.test(pinClean)) {
      setError("PIN Keamanan wajib terdiri dari tepat 6 digit angka.");
      return;
    }
    setError(null);
    setLoading(true);
    try {
      const resp = await bootstrapTier0({
        setupToken: setupToken.trim(),
        username: username.trim(),
        password,
        securityPin: pinClean,
        deviceName: deviceName.trim(),
        holdSession: true,
      });
      setRecoveryCodes(resp.recovery_codes);
      onCompleted?.(resp.recovery_codes);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Aktivasi Komputer Server gagal");
    } finally {
      setLoading(false);
    }
  };

  if (recoveryCodes) {
    return (
      <div className="nomia-glass-dark w-full max-w-md mx-auto rounded-3xl p-6 space-y-4">
        <div className="flex items-center gap-2.5 text-[16px] font-semibold text-[#7CC4FA]">
          <ShieldCheck size={20} />
          <span>Komputer Server Berhasil Diaktifkan &amp; Terkunci</span>
        </div>
        <p className="text-[13px] m-0 text-[#B5C6D8]">
          Simpan 8 kode pemulihan (<em>Recovery Codes</em>) di tempat aman. Kode hanya ditampilkan satu kali ini:
        </p>
        <div className="grid grid-cols-2 gap-2.5" data-testid="recovery-codes-grid">
          {recoveryCodes.map((code) => (
            <code
              key={code}
              className="px-3 py-2.5 rounded-xl text-[13px] font-mono text-center bg-white/[0.08] border border-white/[0.14] text-[#EDF3F9]"
            >
              {code}
            </code>
          ))}
        </div>
        <button
          type="button"
          data-testid="recovery-codes-continue"
          onClick={() => commitPendingBootstrap?.()}
          className="countimo-btn-primary w-full h-11 text-[13.5px] font-semibold cursor-pointer"
        >
          Saya Sudah Menyimpan Kode → Masuk ke Nomia
        </button>
      </div>
    );
  }

  return (
    <form onSubmit={handleSubmit} className="w-full max-w-lg mx-auto space-y-5">
      <div className="space-y-1.5">
        {onSwitchRole && (
          <button
            type="button"
            onClick={onSwitchRole}
            className="inline-flex items-center gap-1.5 border-0 bg-transparent p-0 text-[12.5px] font-medium text-gray-500 hover:text-gray-800 dark:text-gray-400 dark:hover:text-gray-200 cursor-pointer mb-1"
          >
            <ArrowLeft size={14} />
            <span>Ganti Peran Komputer</span>
          </button>
        )}
        <div className="inline-flex items-center justify-center w-11 h-11 rounded-xl bg-brand-50 dark:bg-brand-500/15 text-brand-500 dark:text-brand-400 mb-1 block">
          <KeyRound size={20} />
        </div>
        <h2 className="m-0 text-[28px] font-medium tracking-[-0.03em] text-gray-900 dark:text-white">
          Aktivasi Komputer Server
        </h2>
        <p className="m-0 text-[13px] text-gray-500 dark:text-gray-400">
          Masukkan Kode Lisensi / Aktivasi Server dan buat PIN Keamanan 6-Digit untuk menjaga tindakan penting.
        </p>
      </div>

      {error && (
        <div
          role="alert"
          className="px-4 py-3 rounded-2xl text-[13px] border border-[#C93B2B]/25 bg-[#F4D6D0]/80 dark:bg-[#C93B2B]/20 text-[#9B2C20] dark:text-[#FF9A8E]"
        >
          {error}
        </div>
      )}

      <div className="space-y-3">
        <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
          Kode Lisensi / Aktivasi Server
          <input
            type="text"
            required
            value={setupToken}
            onChange={(e) => setSetupToken(e.target.value)}
            placeholder="Tempel kode aktivasi dari konsol / berkas server"
            className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
          />
        </label>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            Username Admin Server
            <input
              type="text"
              required
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
            />
          </label>
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            Nama Perangkat Server
            <input
              type="text"
              required
              value={deviceName}
              onChange={(e) => setDeviceName(e.target.value)}
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
            />
          </label>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            Kata Sandi Kuat (Min. 8 karakter)
            <input
              type="password"
              required
              minLength={8}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder="Minimal 8 karakter"
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
            />
          </label>

          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            PIN Keamanan 6-Digit
            <input
              type="password"
              inputMode="numeric"
              required
              maxLength={6}
              pattern="\d{6}"
              value={securityPin}
              onChange={(e) => setSecurityPin(e.target.value.replace(/\D/g, "").slice(0, 6))}
              placeholder="Contoh: 482910"
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full tracking-[0.3em] font-mono"
            />
          </label>
        </div>

        <div className="px-4 py-3 rounded-2xl bg-white/55 dark:bg-white/[0.05] border border-white/75 dark:border-white/12 text-[11.5px] leading-relaxed text-gray-600 dark:text-gray-300">
          Login harian cukup memakai <strong>username &amp; kata sandi</strong>. PIN 6-digit diminta hanya untuk tindakan sensitif (memutus sesi, Kill-Switch AI, restore database). Google Authenticator (2FA QR Code) bersifat opsional dan dapat diaktifkan nanti di <strong>Admin Server → Keamanan &amp; 2FA</strong>.
        </div>
      </div>

      <button
        type="submit"
        disabled={loading}
        className="countimo-btn-primary w-full h-12 text-[14px] font-semibold cursor-pointer disabled:opacity-60"
      >
        {loading ? "Mengaktifkan Server..." : "Aktifkan & Kunci Komputer Server"}
      </button>
    </form>
  );
}
