import { useEffect, useState } from "react";
import { KeyRound, Lock, Monitor, Server, Settings2, Shield } from "lucide-react";
import {
  getConfiguredServerUrl,
  resolveBaseUrl,
  setConfiguredServerUrl,
} from "../engine/apiClient";
import { useAuth } from "./AuthContext";

type AuthTab = "login" | "register";

export function LoginView({
  onSuccess,
  initialTab = "login",
  onSwitchRole,
  onClientRegistered,
}: {
  onSuccess?: () => void;
  initialTab?: AuthTab;
  onSwitchRole?: () => void;
  onClientRegistered?: (principal: {
    allowed_companies?: string[];
  } | null) => void;
}) {
  const { login, registerWithCode, refreshBootstrapStatus } = useAuth();
  const [tab, setTab] = useState<AuthTab>(initialTab);
  const [showServerConfig, setShowServerConfig] = useState(false);

  const [serverUrl, setServerUrl] = useState(
    () => getConfiguredServerUrl() ?? "http://127.0.0.1:8443",
  );
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");

  // Optional 2FA step: hidden by default, only shown when server explicitly requires it
  const [requireMfaStep, setRequireMfaStep] = useState(false);
  const [useRecovery, setUseRecovery] = useState(false);
  const [totpCode, setTotpCode] = useState("");
  const [recoveryCode, setRecoveryCode] = useState("");

  // New client PC registration fields
  const [registrationCode, setRegistrationCode] = useState("");
  const [deviceName, setDeviceName] = useState("");

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (getConfiguredServerUrl()) return;
    let cancelled = false;
    void resolveBaseUrl().then((resolved) => {
      if (!cancelled && resolved) setServerUrl(resolved);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  const handleServerUrlBlur = () => {
    try {
      const normalized = setConfiguredServerUrl(serverUrl);
      setServerUrl(normalized);
      setError(null);
      void refreshBootstrapStatus().catch(() => {
        // Server belum terhubung atau membutuhkan login langsung
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Alamat server tidak valid");
    }
  };

  const handleLoginSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const normalized = setConfiguredServerUrl(serverUrl);
      setServerUrl(normalized);
      await login({
        username: username.trim(),
        password,
        totpCode: requireMfaStep && !useRecovery ? totpCode : undefined,
        recoveryCode: requireMfaStep && useRecovery ? recoveryCode : undefined,
      });
      onSuccess?.();
    } catch (err) {
      const msg = err instanceof Error ? err.message : "Login gagal";
      if (/totp|2fa|recovery/i.test(msg)) {
        setRequireMfaStep(true);
        setError("Akun ini mengaktifkan verifikasi 2FA. Masukkan kode untuk melanjutkan.");
      } else {
        setError(msg);
      }
    } finally {
      setLoading(false);
    }
  };

  const handleRegisterSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const normalized = setConfiguredServerUrl(serverUrl);
      setServerUrl(normalized);
      const registered = await registerWithCode({
        registrationCode: registrationCode.trim().toUpperCase(),
        deviceName: deviceName.trim(),
        username: username.trim(),
        password,
      });
      onClientRegistered?.(registered?.principal ?? null);
      onSuccess?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Pendaftaran komputer gagal");
    } finally {
      setLoading(false);
    }
  };

  const switchTab = (next: AuthTab) => {
    setTab(next);
    setError(null);
    setRequireMfaStep(false);
  };

  return (
    <div className="w-full max-w-[440px] mx-auto space-y-6">
      {/* Header + discreet server settings gear */}
      <div className="flex items-start justify-between gap-3">
        <div className="space-y-1.5">
          <div className="inline-flex items-center justify-center w-11 h-11 rounded-xl bg-brand-50 dark:bg-brand-500/15 text-brand-500 dark:text-brand-400 mb-1">
            {tab === "login" ? <Lock size={20} /> : <KeyRound size={20} />}
          </div>
          <h2 className="m-0 text-[28px] font-bold tracking-tight text-gray-900 dark:text-white">
            {tab === "login" ? "Masuk ke Nomia" : "Daftarkan Komputer"}
          </h2>
          <p className="m-0 text-[14px] text-gray-500 dark:text-gray-400">
            {tab === "login"
              ? "Gunakan nama pengguna dan kata sandi Anda."
              : "Masukkan kode registrasi dari komputer server untuk menghubungkan perangkat ini."}
          </p>
        </div>

        <button
          type="button"
          onClick={() => setShowServerConfig((v) => !v)}
          aria-label="Pengaturan Alamat Server"
          title={`Server: ${serverUrl}`}
          className={`mt-1 w-9 h-9 shrink-0 rounded-lg border flex items-center justify-center cursor-pointer transition-colors ${
            showServerConfig
              ? "border-brand-300 bg-brand-50 text-brand-600 dark:border-brand-500/40 dark:bg-brand-500/15 dark:text-brand-400"
              : "border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-400 hover:text-gray-700 dark:hover:text-gray-200"
          }`}
        >
          <Settings2 size={16} />
        </button>
      </div>

      {/* Mode Switcher */}
      <div
        role="tablist"
        aria-label="Mode Akses"
        className="grid grid-cols-2 p-1 rounded-xl bg-gray-100 dark:bg-gray-800 border border-gray-200/70 dark:border-gray-700/60 gap-1"
      >
        <button
          type="button"
          role="tab"
          aria-selected={tab === "login"}
          onClick={() => switchTab("login")}
          className={`h-9 rounded-lg border-0 text-[13px] font-medium cursor-pointer transition-all ${
            tab === "login"
              ? "bg-white dark:bg-gray-900 text-gray-900 dark:text-white shadow-xs"
              : "bg-transparent text-gray-500 dark:text-gray-400 hover:text-gray-800 dark:hover:text-gray-200"
          }`}
        >
          Masuk
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "register"}
          onClick={() => switchTab("register")}
          className={`h-9 rounded-lg border-0 text-[13px] font-medium cursor-pointer transition-all ${
            tab === "register"
              ? "bg-white dark:bg-gray-900 text-gray-900 dark:text-white shadow-xs"
              : "bg-transparent text-gray-500 dark:text-gray-400 hover:text-gray-800 dark:hover:text-gray-200"
          }`}
        >
          Daftarkan Komputer
        </button>
      </div>

      {/* Collapsible Server URL Setting */}
      {showServerConfig && (
        <div className="p-3.5 rounded-xl bg-gray-50 dark:bg-white/[0.03] border border-gray-200 dark:border-gray-800">
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            <span className="inline-flex items-center gap-1.5">
              <Server size={13} className="text-gray-400" />
              Alamat Server Nomia
            </span>
            <input
              type="url"
              value={serverUrl}
              onChange={(e) => setServerUrl(e.target.value)}
              onBlur={handleServerUrlBlur}
              placeholder="http://192.168.1.10:8443"
              className="countimo-input mt-1.5 w-full h-10 px-3"
            />
          </label>
          <p className="m-0 mt-1.5 text-[11.5px] text-gray-500 dark:text-gray-400">
            Otomatis terdeteksi di jaringan lokal (LAN). Ubah hanya bila IP komputer server berbeda.
          </p>
        </div>
      )}

      {error && (
        <div
          role="alert"
          className="px-4 py-3 rounded-lg text-[13px] border border-red-200 dark:border-red-500/30 bg-red-50 dark:bg-red-500/10 text-red-700 dark:text-red-400"
        >
          {error}
        </div>
      )}

      {tab === "login" ? (
        <form onSubmit={handleLoginSubmit} className="space-y-4">
          <label className="block text-[13px] font-medium text-gray-700 dark:text-gray-300">
            Nama Pengguna
            <input
              type="text"
              required
              autoComplete="username"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              placeholder="Masukkan nama pengguna"
              className="countimo-input mt-1.5 w-full h-11 px-3.5"
            />
          </label>

          <label className="block text-[13px] font-medium text-gray-700 dark:text-gray-300">
            Kata Sandi
            <input
              type="password"
              required
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder="Masukkan kata sandi"
              className="countimo-input mt-1.5 w-full h-11 px-3.5"
            />
          </label>

          {/* Contextual 2FA step — ONLY rendered if backend asks for it */}
          {requireMfaStep && (
            <div className="p-3.5 rounded-xl bg-brand-50/50 dark:bg-brand-500/10 border border-brand-200/80 dark:border-brand-500/25 space-y-2">
              <div className="flex items-center justify-between">
                <span className="text-[12.5px] font-medium text-gray-800 dark:text-gray-200 flex items-center gap-1.5">
                  <Shield size={13} className="text-brand-500" />
                  {useRecovery ? "Recovery Code" : "Kode Verifikasi (2FA)"}
                </span>
                <button
                  type="button"
                  onClick={() => setUseRecovery((v) => !v)}
                  className="border-0 bg-transparent text-[12px] font-medium text-brand-500 hover:text-brand-600 dark:text-brand-400 cursor-pointer"
                >
                  {useRecovery ? "Pakai Kode 6-Digit" : "Pakai Recovery Code"}
                </button>
              </div>
              {useRecovery ? (
                <input
                  type="text"
                  autoFocus
                  value={recoveryCode}
                  onChange={(e) => setRecoveryCode(e.target.value)}
                  placeholder="XXXX-YYYY"
                  className="countimo-input w-full h-10 px-3"
                />
              ) : (
                <input
                  type="text"
                  autoFocus
                  value={totpCode}
                  onChange={(e) => setTotpCode(e.target.value)}
                  placeholder="123456"
                  className="countimo-input w-full h-10 px-3 tracking-widest"
                />
              )}
            </div>
          )}

          <button
            type="submit"
            disabled={loading}
            className="countimo-btn-primary w-full h-11 text-[14px] font-medium cursor-pointer disabled:opacity-60"
          >
            {loading ? "Memverifikasi..." : "Masuk"}
          </button>

          <p className="m-0 pt-1 text-center text-[13px] text-gray-500 dark:text-gray-400">
            Komputer baru belum terhubung?{" "}
            <button
              type="button"
              onClick={() => switchTab("register")}
              className="border-0 bg-transparent p-0 font-medium text-brand-500 hover:text-brand-600 dark:text-brand-400 cursor-pointer"
            >
              Daftar dengan kode
            </button>
          </p>
        </form>
      ) : (
        <form onSubmit={handleRegisterSubmit} className="space-y-4">
          <label className="block text-[13px] font-medium text-gray-700 dark:text-gray-300">
            <span className="inline-flex items-center gap-1.5">
              <KeyRound size={13} className="text-brand-500" />
              Kode Registrasi dari Server
            </span>
            <input
              type="text"
              required
              value={registrationCode}
              onChange={(e) => setRegistrationCode(e.target.value.toUpperCase())}
              placeholder="CT-XXXX-XXXX"
              className="countimo-input mt-1.5 w-full h-11 px-3.5 font-mono tracking-wider uppercase"
            />
          </label>

          <label className="block text-[13px] font-medium text-gray-700 dark:text-gray-300">
            <span className="inline-flex items-center gap-1.5">
              <Monitor size={13} className="text-gray-400" />
              Nama Komputer / Perangkat
            </span>
            <input
              type="text"
              required
              value={deviceName}
              onChange={(e) => setDeviceName(e.target.value)}
              placeholder="Contoh: PC Kasir 1 / Laptop Gudang"
              className="countimo-input mt-1.5 w-full h-11 px-3.5"
            />
          </label>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <label className="block text-[13px] font-medium text-gray-700 dark:text-gray-300">
              Username Baru
              <input
                type="text"
                required
                minLength={3}
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="kasir_1"
                className="countimo-input mt-1.5 w-full h-11 px-3.5"
              />
            </label>

            <label className="block text-[13px] font-medium text-gray-700 dark:text-gray-300">
              Kata Sandi Baru
              <input
                type="password"
                required
                minLength={8}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Min. 8 karakter"
                className="countimo-input mt-1.5 w-full h-11 px-3.5"
              />
            </label>
          </div>

          <p className="m-0 text-[12px] leading-relaxed text-gray-500 dark:text-gray-400">
            Security key perangkat ini akan otomatis didaftarkan ke server perusahaan. Selanjutnya login cukup memakai username &amp; kata sandi.
          </p>

          <button
            type="submit"
            disabled={loading}
            className="countimo-btn-primary w-full h-11 text-[14px] font-medium cursor-pointer disabled:opacity-60"
          >
            {loading ? "Menghubungkan..." : "Hubungkan & Daftar"}
          </button>
        </form>
      )}

      {onSwitchRole && (
        <div className="pt-2 text-center border-t border-gray-100 dark:border-gray-800">
          <button
            type="button"
            onClick={onSwitchRole}
            className="border-0 bg-transparent p-0 text-[12.5px] font-medium text-gray-500 hover:text-gray-800 dark:text-gray-400 dark:hover:text-gray-200 cursor-pointer"
          >
            Ganti Peran Komputer (Server / Klien)
          </button>
        </div>
      )}
    </div>
  );
}
