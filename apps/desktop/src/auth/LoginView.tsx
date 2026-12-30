import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import { KeyRound, Monitor, Server, Settings2, Shield } from "lucide-react";
import {
  getConfiguredServerUrl,
  resolveBaseUrl,
  setConfiguredServerUrl,
} from "../engine/apiClient";
import { useAuth } from "./AuthContext";
import { PILL_SPRING } from "../theme/motion";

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
    <div className="w-full max-w-[390px] mx-auto space-y-5">
      {/* Header + discreet server settings gear */}
      <div className="flex items-start justify-between gap-3">
        <div className="space-y-1">
          <h2 className="m-0 text-[28px] font-medium tracking-[-0.03em] text-gray-900 dark:text-white">
            {tab === "login" ? "Masuk ke Nomia" : "Daftarkan Komputer"}
          </h2>
          <p className="m-0 text-[13.5px] text-gray-500 dark:text-gray-400">
            {tab === "login"
              ? "Gunakan nama pengguna dan kata sandi Anda."
              : "Masukkan kode registrasi dari server untuk menghubungkan perangkat ini."}
          </p>
        </div>

        <button
          type="button"
          onClick={() => setShowServerConfig((v) => !v)}
          aria-label="Pengaturan Alamat Server"
          title={`Server: ${serverUrl}`}
          className={`mt-1 w-9 h-9 shrink-0 rounded-full border flex items-center justify-center cursor-pointer transition-colors ${
            showServerConfig
              ? "border-[#2E6B9E]/35 bg-[#DCEBFA] text-[#1D4567] dark:border-[#7CC4FA]/40 dark:bg-[#7CC4FA]/20 dark:text-[#7CC4FA]"
              : "border-black/10 dark:border-white/15 bg-white/70 dark:bg-white/[0.06] text-gray-500 hover:text-gray-800 dark:hover:text-white"
          }`}
        >
          <Settings2 size={15} />
        </button>
      </div>

      {/* Mode Switcher */}
      <div
        role="tablist"
        aria-label="Mode Akses"
        className="grid grid-cols-2 p-1 rounded-full bg-black/[0.06] dark:bg-white/[0.08] border border-white/60 dark:border-white/10 gap-1"
      >
        <button
          type="button"
          role="tab"
          aria-selected={tab === "login"}
          onClick={() => switchTab("login")}
          className={`relative h-9 rounded-full border-0 text-[13px] font-medium cursor-pointer transition-colors ${
            tab === "login"
              ? "text-[#F5F9FD] dark:text-[#0D1622]"
              : "bg-transparent text-gray-600 dark:text-gray-300 hover:text-gray-900 dark:hover:text-white"
          }`}
        >
          {tab === "login" && (
            <motion.span
              layoutId="nomia-auth-mode-pill"
              transition={PILL_SPRING}
              aria-hidden="true"
              className="absolute inset-0 rounded-full bg-[#182B40] dark:bg-[#7CC4FA] shadow-xs pointer-events-none"
            />
          )}
          <span className="relative z-10">Masuk</span>
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "register"}
          onClick={() => switchTab("register")}
          className={`relative h-9 rounded-full border-0 text-[13px] font-medium cursor-pointer transition-colors ${
            tab === "register"
              ? "text-[#F5F9FD] dark:text-[#0D1622]"
              : "bg-transparent text-gray-600 dark:text-gray-300 hover:text-gray-900 dark:hover:text-white"
          }`}
        >
          {tab === "register" && (
            <motion.span
              layoutId="nomia-auth-mode-pill"
              transition={PILL_SPRING}
              aria-hidden="true"
              className="absolute inset-0 rounded-full bg-[#182B40] dark:bg-[#7CC4FA] shadow-xs pointer-events-none"
            />
          )}
          <span className="relative z-10">Daftarkan Komputer</span>
        </button>
      </div>

      {/* Collapsible Server URL Setting */}
      {showServerConfig && (
        <div className="p-3.5 rounded-2xl bg-white/60 dark:bg-white/[0.05] border border-white/75 dark:border-white/12">
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            <span className="inline-flex items-center gap-1.5">
              <Server size={13} className="text-[#2E6B9E] dark:text-[#7CC4FA]" />
              Alamat Server Nomia
            </span>
            <input
              type="url"
              value={serverUrl}
              onChange={(e) => setServerUrl(e.target.value)}
              onBlur={handleServerUrlBlur}
              placeholder="http://192.168.1.10:8443"
              className="countimo-input mt-1.5 w-full h-10 px-4 !rounded-full"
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
          className="px-4 py-3 rounded-2xl text-[13px] border border-[#C93B2B]/25 bg-[#F4D6D0]/80 dark:bg-[#C93B2B]/20 text-[#9B2C20] dark:text-[#FF9A8E]"
        >
          {error}
        </div>
      )}

      {tab === "login" ? (
        <form onSubmit={handleLoginSubmit} className="space-y-4">
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            Nama Pengguna
            <input
              type="text"
              required
              autoComplete="username"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              placeholder="Masukkan nama pengguna"
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
            />
          </label>

          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            Kata Sandi
            <input
              type="password"
              required
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder="Masukkan kata sandi"
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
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
            className="countimo-btn-primary w-full h-12 text-[14px] font-semibold cursor-pointer disabled:opacity-60 mt-1"
          >
            {loading ? "Memverifikasi..." : "Masuk"}
          </button>

          <p className="m-0 pt-1 text-center text-[13px] text-gray-500 dark:text-gray-400">
            Komputer baru belum terhubung?{" "}
            <button
              type="button"
              onClick={() => switchTab("register")}
              className="border-0 bg-transparent p-0 font-semibold text-[#2E6B9E] hover:text-[#245680] dark:text-[#7CC4FA] cursor-pointer"
            >
              Daftar dengan kode
            </button>
          </p>
        </form>
      ) : (
        <form onSubmit={handleRegisterSubmit} className="space-y-3.5">
          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            <span className="inline-flex items-center gap-1.5">
              <KeyRound size={13} className="text-[#2E6B9E] dark:text-[#7CC4FA]" />
              Kode Registrasi dari Server
            </span>
            <input
              type="text"
              required
              value={registrationCode}
              onChange={(e) => setRegistrationCode(e.target.value.toUpperCase())}
              placeholder="CT-XXXX-XXXX"
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full font-mono tracking-wider uppercase"
            />
          </label>

          <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
            <span className="inline-flex items-center gap-1.5">
              <Monitor size={13} className="text-gray-500" />
              Nama Komputer / Perangkat
            </span>
            <input
              type="text"
              required
              value={deviceName}
              onChange={(e) => setDeviceName(e.target.value)}
              placeholder="Contoh: PC Kasir 1 / Laptop Gudang"
              className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
            />
          </label>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
              Username Baru
              <input
                type="text"
                required
                minLength={3}
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="kasir_1"
                className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
              />
            </label>

            <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
              Kata Sandi Baru
              <input
                type="password"
                required
                minLength={8}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Min. 8 karakter"
                className="countimo-input mt-1.5 w-full h-11 px-4 !rounded-full"
              />
            </label>
          </div>

          <p className="m-0 text-[12px] leading-relaxed text-gray-500 dark:text-gray-400">
            Security key perangkat ini akan otomatis didaftarkan ke server perusahaan. Selanjutnya login cukup memakai username &amp; kata sandi.
          </p>

          <button
            type="submit"
            disabled={loading}
            className="countimo-btn-primary w-full h-12 text-[14px] font-semibold cursor-pointer disabled:opacity-60"
          >
            {loading ? "Menghubungkan..." : "Hubungkan & Daftar"}
          </button>
        </form>
      )}

      {onSwitchRole && (
        <div className="pt-3 text-center border-t border-black/[0.06] dark:border-white/[0.08]">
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
