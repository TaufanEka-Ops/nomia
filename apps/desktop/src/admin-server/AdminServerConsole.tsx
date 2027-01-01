import { useCallback, useEffect, useState } from "react";
import {
  Activity,
  Copy,
  DatabaseBackup,
  Globe,
  KeyRound,
  Lock,
  Power,
  ShieldAlert,
  ShieldCheck,
  UserCog,
  Users,
} from "lucide-react";
import QRCode from "qrcode";
import {
  apiClient,
  type AuditLogEntry,
  type BackupArtifact,
  type NetworkMode,
  type NetworkProfileConfig,
  type NetworkProbeResult,
  type RegistrationCodeItem,
  type SafeAccountView,
  type TotpEnrollment,
  type TunnelDetectionStatus,
} from "../engine/apiClient";
import type { AiMode, KillSwitchState, UserTier } from "../engine/contracts";

type AdminTabId =
  | "accounts"
  | "reg_codes"
  | "security_2fa"
  | "rbac"
  | "ai_kill_switch"
  | "audit_logs"
  | "backup_restore"
  | "network";

const TIER_OPTIONS: Array<{ value: UserTier; label: string }> = [
  { value: "tier1_admin_ops", label: "Tier 1 — Admin Operasional" },
  { value: "tier2_head", label: "Tier 2 — Kepala Divisi / Approver" },
  { value: "tier3_staff", label: "Tier 3 — Staf Operasional" },
  { value: "tier4_auditor", label: "Tier 4 — Auditor / Viewer" },
];

export function AdminServerConsole() {
  const [activeTab, setActiveTab] = useState<AdminTabId>("accounts");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // Accounts state
  const [accounts, setAccounts] = useState<SafeAccountView[]>([]);
  const [newUsername, setNewUsername] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [newTier, setNewTier] = useState<UserTier>("tier3_staff");
  const [newCompany, setNewCompany] = useState("PT Demo");

  // RBAC state
  const [rolesCount, setRolesCount] = useState(0);
  const [profilesCount, setProfilesCount] = useState(0);
  const [permUserId, setPermUserId] = useState("");
  const [permAllow, setPermAllow] = useState("Warehouse");
  const [permValue, setPermValue] = useState("");
  const [permApplicableFor, setPermApplicableFor] = useState("");
  const [permHideDesc, setPermHideDesc] = useState(false);

  // AI Policy & Kill-Switch state
  const [killSwitch, setKillSwitch] = useState<KillSwitchState>({
    global_disabled: false,
    disabled_accounts: [],
    reason: "",
  });
  const [selectedAiAccountId, setSelectedAiAccountId] = useState("");
  const [aiEnabled, setAiEnabled] = useState(true);
  const [aiMode, setAiMode] = useState<AiMode>("draft_only");
  const [aiMaxAmount, setAiMaxAmount] = useState("25000000");

  // Audit & Flow Runs state
  const [auditLogs, setAuditLogs] = useState<AuditLogEntry[]>([]);
  const [flowRuns, setFlowRuns] = useState<Array<Record<string, unknown>>>([]);

  // Backup state
  const [lastBackup, setLastBackup] = useState<BackupArtifact | null>(null);
  const [restorePath, setRestorePath] = useState("");
  const [restoreSha, setRestoreSha] = useState("");

  // Network state
  const [tunnels, setTunnels] = useState<TunnelDetectionStatus | null>(null);
  const [netMode, setNetMode] = useState<NetworkMode>("lan");
  const [netPort, setNetPort] = useState("8443");
  const [netHost, setNetHost] = useState("");
  const [netTls, setNetTls] = useState(true);
  const [netConfig, setNetConfig] = useState<NetworkProfileConfig | null>(null);
  const [probeResult, setProbeResult] = useState<NetworkProbeResult | null>(null);

  // Registration codes state
  const [regCodes, setRegCodes] = useState<RegistrationCodeItem[]>([]);
  const [codeLabel, setCodeLabel] = useState("");
  const [codeMaxUses, setCodeMaxUses] = useState("5");
  const [codeTier, setCodeTier] = useState<UserTier>("tier3_staff");
  const [codeCompany, setCodeCompany] = useState("");

  // Security PIN & Optional TOTP QR Code state
  const [currentPinInput, setCurrentPinInput] = useState("");
  const [newPinInput, setNewPinInput] = useState("");
  const [totpEnroll, setTotpEnroll] = useState<TotpEnrollment | null>(null);
  const [totpQrDataUrl, setTotpQrDataUrl] = useState<string | null>(null);
  const [totpVerifyCode, setTotpVerifyCode] = useState("");
  const [totpCurrentCode, setTotpCurrentCode] = useState("");
  const [totpRecoveryCodes, setTotpRecoveryCodes] = useState<string[] | null>(null);
  const [disableTotpCode, setDisableTotpCode] = useState("");
  const [disableRecoveryCode, setDisableRecoveryCode] = useState("");

  // Sensitive action PIN confirmation modal
  const [pinPrompt, setPinPrompt] = useState<{
    label: string;
    run: (pin: string) => Promise<void>;
  } | null>(null);
  const [pinPromptValue, setPinPromptValue] = useState("");

  const tier0Account = accounts.find((a) => a.tier === "tier0_admin_server");
  const adminHasPin = Boolean(tier0Account?.security_pin_enabled);
  const adminHasTotp = Boolean(tier0Account?.totp_enabled);

  const runWithOptionalPin = async (label: string, run: (pin?: string) => Promise<void>) => {
    try {
      await run(undefined);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (/pin keamanan/i.test(msg)) {
        setError(null);
        setPinPromptValue("");
        setPinPrompt({
          label,
          run: async (pin) => {
            await run(pin);
          },
        });
      } else {
        setError(msg);
      }
    }
  };

  const loadTab = useCallback(async (tab: AdminTabId) => {
    setError(null);
    try {
      if (tab === "accounts" || tab === "ai_kill_switch" || tab === "security_2fa") {
        const list = await apiClient.admin.listAccounts();
        setAccounts(list);
        if (list.length > 0) {
          setSelectedAiAccountId((cur) => cur || list[0].auth_account_id);
        }
      }
      if (tab === "rbac") {
        const [roles, profiles] = await Promise.all([
          apiClient.admin.listRoles(),
          apiClient.admin.listRoleProfiles(),
        ]);
        setRolesCount(roles.length);
        setProfilesCount(profiles.length);
      }
      if (tab === "ai_kill_switch") {
        const ks = await apiClient.admin.getKillSwitch();
        setKillSwitch(ks);
      }
      if (tab === "audit_logs") {
        const [logs, runs] = await Promise.all([
          apiClient.admin.listAuditLogs(100),
          apiClient.admin.listFlowRuns(50),
        ]);
        setAuditLogs(logs);
        setFlowRuns(runs);
      }
      if (tab === "reg_codes") {
        const list = await apiClient.admin.listRegistrationCodes();
        setRegCodes(list);
      }
      if (tab === "network") {
        const net = await apiClient.admin.getNetworkStatus();
        setTunnels(net.tunnels);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal memuat data Admin Server");
    }
  }, []);

  useEffect(() => {
    void loadTab(activeTab);
  }, [activeTab, loadTab]);

  const handleCreateAccount = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setNotice(null);
    try {
      const created = await apiClient.admin.createAccount({
        username: newUsername.trim(),
        password: newPassword,
        tier: newTier,
        allowed_companies: newCompany.trim() ? [newCompany.trim()] : [],
      });
      setAccounts((prev) => [...prev, created]);
      setNewUsername("");
      setNewPassword("");
      setNotice(`Akun '${created.username}' berhasil dibuat.`);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal membuat akun");
    }
  };

  const handleSeedCompany = async () => {
    setError(null);
    setNotice(null);
    const target = newCompany.trim();
    if (!target) {
      setError("Isi nama perusahaan terlebih dahulu.");
      return;
    }
    try {
      const res = await apiClient.admin.seedIndonesiaCompany(target);
      setNotice(
        `Data contoh perusahaan '${target}' disiapkan (${String(res.accounts ?? "-")} akun COA, ${String(res.print_formats ?? "-")} format cetak).`,
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menyiapkan data contoh perusahaan");
    }
  };

  const handleRevokeAccount = async (id: string, username: string) => {
    setError(null);
    setNotice(null);
    await runWithOptionalPin(`Putuskan sesi '${username}'`, async (pin) => {
      await apiClient.admin.revokeAccount(id, pin);
      setNotice(`Seluruh sesi '${username}' diputuskan secara instan (<1 ms).`);
    });
  };

  const handleSaveUserPermission = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setNotice(null);
    try {
      await apiClient.admin.upsertUserPermission({
        user_id: permUserId.trim(),
        allow_doctype: permAllow,
        for_value: permValue.trim(),
        applicable_for: permApplicableFor.trim() || null,
        hide_descendants: permHideDesc,
      });
      setNotice(`User Permission (${permAllow}: ${permValue}) disimpan.`);
      setPermValue("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menyimpan User Permission");
    }
  };

  const handleToggleGlobalKillSwitch = async () => {
    setError(null);
    setNotice(null);
    await runWithOptionalPin("Ubah status Global AI Kill-Switch", async (pin) => {
      const updated = await apiClient.admin.setKillSwitch(
        {
          global_disabled: !killSwitch.global_disabled,
          disabled_accounts: killSwitch.disabled_accounts,
          reason: !killSwitch.global_disabled
            ? "Dihentikan sementara oleh Admin Server"
            : "Diaktifkan kembali oleh Admin Server",
        },
        pin,
      );
      setKillSwitch(updated);
      setNotice(
        updated.global_disabled
          ? "Global AI Kill-Switch AKTIF: semua eksekusi AI diblokir instan."
          : "Global AI Kill-Switch DINONAKTIFKAN.",
      );
    });
  };

  const handleSaveAiPolicy = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedAiAccountId) return;
    setError(null);
    setNotice(null);
    try {
      await apiClient.admin.updateAiPolicy(selectedAiAccountId, {
        ai_enabled: aiEnabled,
        ai_mode: aiMode,
        allowed_llm_providers: ["ollama", "gemini", "openai_compatible", "anthropic"],
        max_transaction_amount_ai: aiMaxAmount,
        blocked_tools: [],
        require_pin_above_amount: null,
      });
      setNotice("Kebijakan AI akun berhasil diperbarui.");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal memperbarui kebijakan AI");
    }
  };

  const handleCreateBackup = async () => {
    setError(null);
    setNotice(null);
    try {
      const art = await apiClient.admin.createBackup();
      setLastBackup(art);
      setRestorePath(art.file_path);
      setRestoreSha(art.sha256_hex);
      setNotice(`Backup selesai (${art.backend_kind}), SHA-256: ${art.sha256_hex.slice(0, 16)}...`);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal membuat backup PostgreSQL");
    }
  };

  const handleRestoreBackup = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setNotice(null);
    await runWithOptionalPin("Restore database PostgreSQL", async (pin) => {
      await apiClient.admin.restoreBackup(restorePath.trim(), restoreSha.trim(), pin);
      setNotice("Restore database berhasil dengan verifikasi checksum SHA-256.");
    });
  };

  const handleSaveSecurityPin = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setNotice(null);
    if (!/^\d{6}$/.test(newPinInput.trim())) {
      setError("PIN Keamanan baru wajib terdiri dari tepat 6 digit angka.");
      return;
    }
    try {
      await apiClient.auth.setSecurityPin({
        new_pin: newPinInput.trim(),
        current_pin: adminHasPin ? currentPinInput.trim() : undefined,
      });
      setCurrentPinInput("");
      setNewPinInput("");
      setNotice("PIN Keamanan 6-Digit berhasil disimpan.");
      await loadTab("security_2fa");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menyimpan PIN Keamanan");
    }
  };

  const handleEnrollTotpQr = async () => {
    setError(null);
    setNotice(null);
    setTotpRecoveryCodes(null);
    try {
      const enrolled = await apiClient.auth.totpEnroll();
      setTotpEnroll(enrolled);
      const url = await QRCode.toDataURL(enrolled.otpauth_url, {
        width: 220,
        margin: 2,
      });
      setTotpQrDataUrl(url);
      setNotice("Pindai QR Code dengan Google Authenticator lalu masukkan kode 6-digit.");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menyiapkan QR Code 2FA");
    }
  };

  const handleVerifyTotpQr = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!totpEnroll) return;
    setError(null);
    setNotice(null);
    try {
      const res = await apiClient.auth.totpVerify(
        totpEnroll.secret_base32,
        totpVerifyCode.trim(),
        adminHasTotp ? totpCurrentCode.trim() : undefined,
      );
      setTotpRecoveryCodes(res.recovery_codes);
      setTotpEnroll(null);
      setTotpQrDataUrl(null);
      setTotpVerifyCode("");
      setTotpCurrentCode("");
      setNotice("Google Authenticator (2FA) berhasil diaktifkan.");
      await loadTab("security_2fa");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Kode verifikasi TOTP tidak cocok");
    }
  };

  const handleDisableTotp = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setNotice(null);
    try {
      await apiClient.auth.totpDisable({
        totp_code: disableTotpCode.trim() || undefined,
        recovery_code: disableRecoveryCode.trim() || undefined,
      });
      setDisableTotpCode("");
      setDisableRecoveryCode("");
      setNotice("Google Authenticator (2FA) dinonaktifkan. Login kembali memakai username & kata sandi.");
      await loadTab("security_2fa");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menonaktifkan 2FA");
    }
  };

  const handleSaveNetwork = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setNotice(null);
    try {
      const cfg = await apiClient.admin.saveNetworkProfile({
        mode: netMode,
        bind_port: Number(netPort) || 8443,
        public_hostname: netHost.trim() || null,
        tls_enabled: netTls,
      });
      setNetConfig(cfg);
      setNotice(`Profil jaringan '${cfg.profile_id}' tersimpan.`);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menyimpan profil jaringan");
    }
  };

  const handleProbeNetwork = async () => {
    setError(null);
    try {
      const res = await apiClient.admin.probeNetwork("127.0.0.1", Number(netPort) || 8443);
      setProbeResult(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal melakukan probe jaringan");
    }
  };

  const tabs: Array<{ id: AdminTabId; label: string; icon: typeof Users }> = [
    { id: "accounts", label: "Akun & Tier", icon: Users },
    { id: "reg_codes", label: "Kode Registrasi", icon: KeyRound },
    { id: "security_2fa", label: "Keamanan & 2FA", icon: Lock },
    { id: "rbac", label: "RBAC & Batasan Data", icon: UserCog },
    { id: "ai_kill_switch", label: "Kebijakan AI & Kill-Switch", icon: ShieldAlert },
    { id: "audit_logs", label: "Audit Log & Flow Run", icon: Activity },
    { id: "backup_restore", label: "Backup & Restore", icon: DatabaseBackup },
    { id: "network", label: "Jaringan & Tunnel", icon: Globe },
  ];

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="m-0 font-semibold text-[18px] flex items-center gap-2">
            <ShieldCheck size={20} className="text-brand-500 dark:text-brand-400" />
            <span>Konsol Tata Kelola Admin Server (Tier 0)</span>
          </h1>
          <p className="m-0 text-[12px]" style={{ color: "var(--text-secondary)" }}>
            Akses eksklusif loopback lokal • Audit log imutabel aktif • Kontrol sesi instan &lt;1 ms
          </p>
        </div>
      </div>

      <div className="flex flex-wrap gap-1.5" role="tablist">
        {tabs.map((t) => {
          const Icon = t.icon;
          const active = activeTab === t.id;
          return (
            <button
              key={t.id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => setActiveTab(t.id)}
              className={`flex items-center gap-1.5 px-3.5 py-2 rounded-lg text-[12.5px] font-medium cursor-pointer border transition-colors ${
                active
                  ? "bg-brand-500 text-white border-brand-500"
                  : "bg-white dark:bg-gray-900 text-gray-700 dark:text-gray-300 border-gray-200 dark:border-gray-800 hover:bg-gray-50 dark:hover:bg-gray-800"
              }`}
            >
              <Icon size={13} />
              <span>{t.label}</span>
            </button>
          );
        })}
      </div>

      {error && (
        <div
          role="alert"
          className="px-3.5 py-2.5 rounded-[10px] text-[12.5px]"
          style={{ backgroundColor: "#FDECEC", color: "#B42318" }}
        >
          {error}
        </div>
      )}
      {notice && (
        <div
          role="status"
          className="px-3.5 py-2.5 rounded-[10px] text-[12.5px]"
          style={{ backgroundColor: "var(--accent-emerald-soft)", color: "var(--accent-emerald)" }}
        >
          {notice}
        </div>
      )}

      {activeTab === "accounts" && (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
          <form onSubmit={handleCreateAccount} className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Buat Akun Karyawan</h2>
            <label className="block text-[12px]">
              Username
              <input
                type="text"
                required
                value={newUsername}
                onChange={(e) => setNewUsername(e.target.value)}
                placeholder="kasir_toko"
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              />
            </label>
            <label className="block text-[12px]">
              Kata Sandi Awal
              <input
                type="password"
                required
                value={newPassword}
                onChange={(e) => setNewPassword(e.target.value)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              />
            </label>
            <label className="block text-[12px]">
              Preset Tier Akun
              <select
                value={newTier}
                onChange={(e) => setNewTier(e.target.value as UserTier)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              >
                {TIER_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-[12px]">
              Perusahaan Diizinkan (PG RLS)
              <input
                type="text"
                value={newCompany}
                onChange={(e) => setNewCompany(e.target.value)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              />
            </label>
            <button
              type="submit"
              className="countimo-btn-primary w-full h-10 cursor-pointer"
            >
              Tambah Akun
            </button>
            <button
              type="button"
              onClick={() => void handleSeedCompany()}
              className="w-full py-2 rounded-full text-[12px] cursor-pointer"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              Siapkan Data Contoh (COA PSAK, Pajak, Cetak)
            </button>
          </form>

          <div className="countimo-card p-4 lg:col-span-2 space-y-2">
            <h2 className="m-0 text-[14px] font-semibold">Daftar Akun ({accounts.length})</h2>
            <div className="divide-y" style={{ borderColor: "var(--border-hairline)" }}>
              {accounts.map((acc) => (
                <div
                  key={acc.auth_account_id}
                  className="py-2.5 flex flex-wrap items-center justify-between gap-2 text-[12.5px]"
                >
                  <div>
                    <div className="font-semibold">
                      {acc.username}{" "}
                      <span className="text-[11px] font-normal" style={{ color: "var(--text-muted)" }}>
                        ({acc.tier})
                      </span>
                    </div>
                    <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                      Peran: {acc.roles.join(", ") || "-"} • Perusahaan:{" "}
                      {acc.allowed_companies.join(", ") || "Semua (Tier 0)"}
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleRevokeAccount(acc.auth_account_id, acc.username)}
                    className="flex items-center gap-1 px-3 py-1 rounded-full text-[11.5px] font-medium cursor-pointer"
                    style={{
                      backgroundColor: "#FDECEC",
                      color: "#B42318",
                      border: "1px solid #F7C7C4",
                    }}
                  >
                    <Power size={12} />
                    <span>Putuskan Sesi</span>
                  </button>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {activeTab === "rbac" && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="countimo-card p-4 space-y-2">
            <h2 className="m-0 text-[14px] font-semibold">Ringkasan Matriks RBAC</h2>
            <div className="text-[12.5px]">
              Total Role Terdaftar: <strong>{rolesCount}</strong> (target 52) • Role Profile:{" "}
              <strong>{profilesCount}</strong> (target 5)
            </div>
            <p className="text-[12px] m-0" style={{ color: "var(--text-secondary)" }}>
              Tier 1–4 ditentukan 100% oleh Role, DocPerm/Custom DocPerm, Module Profile, User
              Permission, Authorization Rule, dan AI Account Policy.
            </p>
          </div>

          <form onSubmit={handleSaveUserPermission} className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Tambah User Permission (RLS)</h2>
            <div className="grid grid-cols-2 gap-2">
              <label className="block text-[12px]">
                User ID
                <input
                  type="text"
                  required
                  value={permUserId}
                  onChange={(e) => setPermUserId(e.target.value)}
                  className="mt-1 w-full px-2.5 py-1.5 rounded-[8px] text-[12px]"
                  style={{ border: "1px solid var(--border-default)" }}
                />
              </label>
              <label className="block text-[12px]">
                Allow DocType
                <select
                  value={permAllow}
                  onChange={(e) => setPermAllow(e.target.value)}
                  className="mt-1 w-full px-2.5 py-1.5 rounded-[8px] text-[12px]"
                  style={{ border: "1px solid var(--border-default)" }}
                >
                  {["Company", "Branch", "Warehouse", "Cost Center", "Territory", "Customer", "Supplier"].map(
                    (dt) => (
                      <option key={dt} value={dt}>
                        {dt}
                      </option>
                    ),
                  )}
                </select>
              </label>
            </div>
            <div className="grid grid-cols-2 gap-2">
              <label className="block text-[12px]">
                For Value
                <input
                  type="text"
                  required
                  value={permValue}
                  onChange={(e) => setPermValue(e.target.value)}
                  placeholder="Gudang Cabang A"
                  className="mt-1 w-full px-2.5 py-1.5 rounded-[8px] text-[12px]"
                  style={{ border: "1px solid var(--border-default)" }}
                />
              </label>
              <label className="block text-[12px]">
                Applicable For (Opsional)
                <input
                  type="text"
                  value={permApplicableFor}
                  onChange={(e) => setPermApplicableFor(e.target.value)}
                  placeholder="Stock Entry"
                  className="mt-1 w-full px-2.5 py-1.5 rounded-[8px] text-[12px]"
                  style={{ border: "1px solid var(--border-default)" }}
                />
              </label>
            </div>
            <label className="flex items-center gap-2 text-[12px]">
              <input
                type="checkbox"
                checked={permHideDesc}
                onChange={(e) => setPermHideDesc(e.target.checked)}
              />
              <span>Sembunyikan Turunan (hide_descendants = 1)</span>
            </label>
            <button
              type="submit"
              className="countimo-btn-primary px-4 h-9 cursor-pointer"
            >
              Simpan User Permission
            </button>
          </form>
        </div>
      )}

      {activeTab === "ai_kill_switch" && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Global AI Kill-Switch</h2>
            <div className="text-[12.5px]">
              Status saat ini:{" "}
              <strong data-testid="kill-switch-status">
                {killSwitch.global_disabled ? "TERKUNCI (MATI GLOBAL)" : "NORMAL (AKTIF)"}
              </strong>
            </div>
            <button
              type="button"
              onClick={() => void handleToggleGlobalKillSwitch()}
              className="px-4 py-2 rounded-full text-[12.5px] font-semibold cursor-pointer"
              style={{
                backgroundColor: killSwitch.global_disabled ? "var(--accent-emerald)" : "#B42318",
                color: killSwitch.global_disabled ? "var(--cta-primary-fg)" : "#FFFFFF",
                border: "none",
              }}
            >
              {killSwitch.global_disabled
                ? "Aktifkan Kembali AI Global"
                : "Hentikan Semua AI Sekarang (Kill-Switch)"}
            </button>
          </div>

          <form onSubmit={handleSaveAiPolicy} className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Kebijakan AI per Akun</h2>
            <label className="block text-[12px]">
              Akun Target
              <select
                value={selectedAiAccountId}
                onChange={(e) => setSelectedAiAccountId(e.target.value)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              >
                {accounts.map((a) => (
                  <option key={a.auth_account_id} value={a.auth_account_id}>
                    {a.username} ({a.tier})
                  </option>
                ))}
              </select>
            </label>
            <label className="flex items-center gap-2 text-[12px]">
              <input
                type="checkbox"
                checked={aiEnabled}
                onChange={(e) => setAiEnabled(e.target.checked)}
              />
              <span>Izinkan Asisten AI</span>
            </label>
            <label className="block text-[12px]">
              Mode AI
              <select
                value={aiMode}
                onChange={(e) => setAiMode(e.target.value as AiMode)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              >
                <option value="disabled">disabled</option>
                <option value="read_only">read_only</option>
                <option value="draft_only">draft_only</option>
                <option value="full_with_confirmation">full_with_confirmation</option>
              </select>
            </label>
            <label className="block text-[12px]">
              Batas Maksimum Nominal Transaksi AI (IDR)
              <input
                type="text"
                value={aiMaxAmount}
                onChange={(e) => setAiMaxAmount(e.target.value)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              />
            </label>
            <button
              type="submit"
              className="countimo-btn-primary px-4 h-9 cursor-pointer"
            >
              Simpan Kebijakan AI
            </button>
          </form>
        </div>
      )}

      {activeTab === "audit_logs" && (
        <div className="countimo-card p-4 space-y-3">
          <h2 className="m-0 text-[14px] font-semibold">
            Security Audit Log (Append-Only) — {auditLogs.length} Entri • Flow Run ({flowRuns.length})
          </h2>
          <div className="space-y-1.5 max-h-80 overflow-y-auto text-[12px]">
            {auditLogs.map((log) => (
              <div
                key={log.audit_id}
                className="p-2 rounded-[8px] flex flex-wrap justify-between gap-2"
                style={{ backgroundColor: "var(--bg-subtle)" }}
              >
                <div>
                  <strong>{log.event_type}</strong> • {log.actor_username ?? "anon"} •{" "}
                  {log.success ? "BERHASIL" : "DITOLAK"}
                  {log.reason ? ` — ${log.reason}` : ""}
                </div>
                <span style={{ color: "var(--text-muted)" }}>{log.event_time}</span>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "backup_restore" && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Backup PostgreSQL + SHA-256</h2>
            <button
              type="button"
              onClick={() => void handleCreateBackup()}
              className="countimo-btn-primary px-4 h-10 cursor-pointer"
            >
              Buat Backup Database Sekarang
            </button>
            {lastBackup && (
              <div className="text-[12px] space-y-1 p-3 rounded-[8px]" style={{ backgroundColor: "var(--bg-subtle)" }}>
                <div>Berkas: {lastBackup.file_path}</div>
                <div className="font-mono break-all">
                  SHA-256: <code>{lastBackup.sha256_hex}</code>
                </div>
                <div>Backend: {lastBackup.backend_kind} ({lastBackup.size_bytes} byte)</div>
              </div>
            )}
          </div>

          <form onSubmit={handleRestoreBackup} className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Restore Database (Verifikasi SHA-256)</h2>
            <label className="block text-[12px]">
              Path Berkas Backup (.dump)
              <input
                type="text"
                required
                value={restorePath}
                onChange={(e) => setRestorePath(e.target.value)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12px]"
                style={{ border: "1px solid var(--border-default)" }}
              />
            </label>
            <label className="block text-[12px]">
              Expected SHA-256 Checksum (64 hex)
              <input
                type="text"
                required
                value={restoreSha}
                onChange={(e) => setRestoreSha(e.target.value)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] font-mono text-[12px]"
                style={{ border: "1px solid var(--border-default)" }}
              />
            </label>
            <button
              type="submit"
              className="px-4 py-1.5 rounded-full text-[12px] font-semibold cursor-pointer"
              style={{ backgroundColor: "#B42318", color: "#FFFFFF", border: "none" }}
            >
              Verifikasi SHA-256 &amp; Restore
            </button>
          </form>
        </div>
      )}

      {activeTab === "network" && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <form onSubmit={handleSaveNetwork} className="countimo-card p-4 space-y-3">
            <h2 className="m-0 text-[14px] font-semibold">Wizard Profil Jaringan LAN / Tunnel</h2>
            {tunnels && (
              <div className="text-[12px] p-2.5 rounded-[8px]" style={{ backgroundColor: "var(--bg-subtle)" }}>
                cloudflared: <strong>{tunnels.cloudflared_available ? "Terdeteksi" : "Tidak Ada"}</strong> •
                tailscale: <strong>{tunnels.tailscale_available ? "Terdeteksi" : "Tidak Ada"}</strong>
              </div>
            )}
            <label className="block text-[12px]">
              Mode Jaringan
              <select
                value={netMode}
                onChange={(e) => setNetMode(e.target.value as NetworkMode)}
                className="mt-1 w-full px-3 py-1.5 rounded-[8px] text-[12.5px]"
                style={{ border: "1px solid var(--border-default)" }}
              >
                <option value="local_only">Local Only (127.0.0.1)</option>
                <option value="lan">LAN Kantor (0.0.0.0)</option>
                <option value="cloudflared_tunnel">Cloudflare Tunnel (cloudflared)</option>
                <option value="tailscale">Tailscale Mesh VPN</option>
              </select>
            </label>
            <div className="grid grid-cols-2 gap-2">
              <label className="block text-[12px]">
                Port
                <input
                  type="text"
                  value={netPort}
                  onChange={(e) => setNetPort(e.target.value)}
                  className="mt-1 w-full px-2.5 py-1.5 rounded-[8px] text-[12px]"
                  style={{ border: "1px solid var(--border-default)" }}
                />
              </label>
              <label className="block text-[12px]">
                Hostname Publik / LAN
                <input
                  type="text"
                  value={netHost}
                  onChange={(e) => setNetHost(e.target.value)}
                  placeholder="erp.toko.id"
                  className="mt-1 w-full px-2.5 py-1.5 rounded-[8px] text-[12px]"
                  style={{ border: "1px solid var(--border-default)" }}
                />
              </label>
            </div>
            <label className="flex items-center gap-2 text-[12px]">
              <input
                type="checkbox"
                checked={netTls}
                onChange={(e) => setNetTls(e.target.checked)}
              />
              <span>Wajibkan HTTPS / TLS</span>
            </label>
            <div className="flex gap-2">
              <button
                type="submit"
                className="px-4 py-1.5 rounded-full text-[12px] font-semibold cursor-pointer"
                style={{ backgroundColor: "var(--accent-emerald)", color: "var(--cta-primary-fg)", border: "none" }}
              >
                Buat &amp; Simpan Profil
              </button>
              <button
                type="button"
                onClick={() => void handleProbeNetwork()}
                className="px-4 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-default)",
                }}
              >
                Uji Koneksi (Probe)
              </button>
            </div>
          </form>

          <div className="countimo-card p-4 space-y-2">
            <h2 className="m-0 text-[14px] font-semibold">Konfigurasi Dihasilkan &amp; Hasil Probe</h2>
            {netConfig ? (
              <pre
                className="p-3 rounded-[8px] text-[11.5px] overflow-x-auto m-0"
                style={{ backgroundColor: "var(--bg-subtle)" }}
              >
                {netConfig.generated_config_text}
              </pre>
            ) : (
              <p className="text-[12px] m-0" style={{ color: "var(--text-muted)" }}>
                Pilih mode jaringan lalu klik &ldquo;Buat &amp; Simpan Profil&rdquo;.
              </p>
            )}
            {probeResult && (
              <div className="text-[12px] pt-2">
                Probe {probeResult.target}:{" "}
                <strong>{probeResult.reachable ? "TERJANGKAU" : "GAGAL"}</strong> (
                {probeResult.latency_ms} ms) — {probeResult.detail}
              </div>
            )}
          </div>
        </div>
      )}
      {activeTab === "reg_codes" && (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
          <form
            onSubmit={async (e) => {
              e.preventDefault();
              setError(null);
              setNotice(null);
              try {
                const max = Math.max(1, Number(codeMaxUses) || 5);
                const created = await apiClient.admin.createRegistrationCode({
                  label: codeLabel.trim() || "Kode PC Klien",
                  default_tier: codeTier,
                  allowed_companies: codeCompany.trim() ? [codeCompany.trim()] : [],
                  max_uses: max,
                });
                setRegCodes((prev) => [created, ...prev]);
                setCodeLabel("");
                setNotice(`Kode registrasi baru dibuat: ${created.code} (kuota ${created.max_uses} perangkat)`);
              } catch (err) {
                setError(err instanceof Error ? err.message : "Gagal membuat kode registrasi");
              }
            }}
            className="countimo-card p-5 space-y-3"
          >
            <h2 className="m-0 text-[15px] font-semibold">Buat Kode Registrasi Baru</h2>
            <p className="m-0 text-[12px] text-gray-500 dark:text-gray-400">
              Berikan kode ini ke komputer klien lain agar bisa mendaftarkan Security Key dan membuat akun staf baru.
            </p>
            <label className="block text-[12.5px] font-medium">
              Label / Nama Kelompok
              <input
                type="text"
                value={codeLabel}
                onChange={(e) => setCodeLabel(e.target.value)}
                placeholder="Mis. Kasir Cabang Utama"
                className="countimo-input mt-1 w-full h-10 px-3"
              />
            </label>
            <label className="block text-[12.5px] font-medium">
              Kuota Maksimal Perangkat
              <input
                type="number"
                min={1}
                max={500}
                value={codeMaxUses}
                onChange={(e) => setCodeMaxUses(e.target.value)}
                className="countimo-input mt-1 w-full h-10 px-3 tabular-nums"
              />
            </label>
            <label className="block text-[12.5px] font-medium">
              Tingkat Akses Default
              <select
                value={codeTier}
                onChange={(e) => setCodeTier(e.target.value as UserTier)}
                className="countimo-input mt-1 w-full h-10 px-3"
              >
                {TIER_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-[12.5px] font-medium">
              Perusahaan (Opsional)
              <input
                type="text"
                value={codeCompany}
                onChange={(e) => setCodeCompany(e.target.value)}
                placeholder="PT Demo"
                className="countimo-input mt-1 w-full h-10 px-3"
              />
            </label>
            <button type="submit" className="countimo-btn-primary w-full h-10 cursor-pointer">
              Generate Kode Registrasi
            </button>
          </form>

          <div className="countimo-card p-5 lg:col-span-2 space-y-3">
            <h2 className="m-0 text-[15px] font-semibold">
              Daftar Kode Registrasi ({regCodes.length})
            </h2>
            {regCodes.length === 0 ? (
              <div className="py-8 text-center text-[13px] text-gray-500 dark:text-gray-400">
                Belum ada kode registrasi. Buat kode di panel kiri untuk menghubungkan komputer klien baru.
              </div>
            ) : (
              <div className="overflow-x-auto">
                <table className="w-full border-collapse text-left">
                  <thead>
                    <tr className="border-b border-gray-200 dark:border-gray-800 text-[12px] text-gray-500 dark:text-gray-400">
                      <th className="py-2.5 pr-3 font-medium">Kode</th>
                      <th className="py-2.5 px-3 font-medium">Label</th>
                      <th className="py-2.5 px-3 font-medium">Kuota</th>
                      <th className="py-2.5 px-3 font-medium">Status</th>
                      <th className="py-2.5 pl-3 font-medium text-right">Aksi</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-gray-100 dark:divide-gray-800">
                    {regCodes.map((rc) => {
                      const full = rc.used_count >= rc.max_uses;
                      return (
                        <tr key={rc.code_id} className="text-[13px]">
                          <td className="py-3 pr-3 font-mono font-semibold text-brand-600 dark:text-brand-400 whitespace-nowrap">
                            {rc.code}
                          </td>
                          <td className="py-3 px-3 text-gray-700 dark:text-gray-300">
                            {rc.label || "—"}
                          </td>
                          <td className="py-3 px-3 tabular-nums text-gray-700 dark:text-gray-300 whitespace-nowrap">
                            {rc.used_count} / {rc.max_uses}
                          </td>
                          <td className="py-3 px-3 whitespace-nowrap">
                            <span
                              className={`inline-flex px-2.5 py-0.5 rounded-full text-[11.5px] font-medium ${
                                !rc.is_active
                                  ? "bg-red-50 text-red-600 dark:bg-red-500/15 dark:text-red-400"
                                  : full
                                    ? "bg-amber-50 text-amber-600 dark:bg-amber-500/15 dark:text-orange-400"
                                    : "bg-emerald-50 text-emerald-600 dark:bg-emerald-500/15 dark:text-emerald-400"
                              }`}
                            >
                              {!rc.is_active ? "Dicabut" : full ? "Penuh" : "Aktif"}
                            </span>
                          </td>
                          <td className="py-3 pl-3 text-right whitespace-nowrap space-x-1.5">
                            <button
                              type="button"
                              onClick={() => {
                                void navigator.clipboard?.writeText(rc.code);
                                setNotice(`Kode ${rc.code} disalin ke clipboard`);
                              }}
                              className="countimo-btn-secondary inline-flex items-center gap-1 px-2.5 h-8 cursor-pointer"
                            >
                              <Copy size={12} />
                              <span>Salin</span>
                            </button>
                            {rc.is_active && (
                              <button
                                type="button"
                                onClick={async () => {
                                  try {
                                    await apiClient.admin.revokeRegistrationCode(rc.code_id);
                                    setRegCodes((prev) =>
                                      prev.map((item) =>
                                        item.code_id === rc.code_id
                                          ? { ...item, is_active: false }
                                          : item,
                                      ),
                                    );
                                    setNotice(`Kode ${rc.code} berhasil dicabut.`);
                                  } catch (err) {
                                    setError(
                                      err instanceof Error
                                        ? err.message
                                        : "Gagal mencabut kode registrasi",
                                    );
                                  }
                                }}
                                className="inline-flex items-center px-2.5 h-8 rounded-lg border border-red-200 dark:border-red-500/30 bg-transparent text-red-600 dark:text-red-400 text-[12px] font-medium cursor-pointer hover:bg-red-50 dark:hover:bg-red-500/10"
                              >
                                Cabut
                              </button>
                            )}
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        </div>
      )}

      {activeTab === "security_2fa" && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <form onSubmit={handleSaveSecurityPin} className="countimo-card p-5 space-y-4">
            <div>
              <h2 className="m-0 text-[15px] font-semibold text-gray-900 dark:text-white flex items-center gap-2">
                <Lock size={16} className="text-brand-500" />
                <span>PIN Keamanan 6-Digit</span>
              </h2>
              <p className="m-0 mt-1 text-[12.5px] text-gray-500 dark:text-gray-400">
                Status:{" "}
                <strong className={adminHasPin ? "text-emerald-600 dark:text-emerald-400" : "text-amber-600"}>
                  {adminHasPin ? "Aktif" : "Belum Diatur"}
                </strong>
                . Diminta hanya untuk tindakan sensitif (putuskan sesi, Kill-Switch AI, restore database).
              </p>
            </div>

            {adminHasPin && (
              <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
                PIN Lama (6 Digit)
                <input
                  type="password"
                  inputMode="numeric"
                  required
                  maxLength={6}
                  value={currentPinInput}
                  onChange={(e) => setCurrentPinInput(e.target.value.replace(/\D/g, "").slice(0, 6))}
                  placeholder="••••••"
                  className="countimo-input mt-1 w-full h-10 px-3 font-mono tracking-[0.3em]"
                />
              </label>
            )}

            <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
              {adminHasPin ? "PIN Baru (6 Digit)" : "Buat PIN Keamanan (6 Digit)"}
              <input
                type="password"
                inputMode="numeric"
                required
                maxLength={6}
                value={newPinInput}
                onChange={(e) => setNewPinInput(e.target.value.replace(/\D/g, "").slice(0, 6))}
                placeholder="Contoh: 482910"
                className="countimo-input mt-1 w-full h-10 px-3 font-mono tracking-[0.3em]"
              />
            </label>

            <button type="submit" className="countimo-btn-primary px-4 h-10 cursor-pointer">
              {adminHasPin ? "Perbarui PIN Keamanan" : "Aktifkan PIN Keamanan"}
            </button>
          </form>

          <div className="countimo-card p-5 space-y-4">
            <div>
              <h2 className="m-0 text-[15px] font-semibold text-gray-900 dark:text-white flex items-center gap-2">
                <ShieldCheck size={16} className="text-brand-500" />
                <span>Google Authenticator / 2FA (Opsional)</span>
              </h2>
              <p className="m-0 mt-1 text-[12.5px] text-gray-500 dark:text-gray-400">
                Status:{" "}
                <strong className={adminHasTotp ? "text-emerald-600 dark:text-emerald-400" : "text-gray-500"}>
                  {adminHasTotp ? "Aktif" : "Nonaktif (Opsional)"}
                </strong>
                . Bila aktif, login Admin Server akan meminta kode 6-digit dari aplikasi authenticator.
              </p>
            </div>

            {!adminHasTotp && !totpEnroll && (
              <button
                type="button"
                onClick={() => void handleEnrollTotpQr()}
                className="countimo-btn-primary px-4 h-10 cursor-pointer"
              >
                Aktifkan 2FA dengan QR Code
              </button>
            )}

            {totpEnroll && (
              <form onSubmit={handleVerifyTotpQr} className="space-y-3" data-testid="totp-qr-enroll-box">
                <div className="flex flex-col sm:flex-row items-center gap-4 p-3.5 rounded-xl bg-gray-50 dark:bg-white/[0.03] border border-gray-200 dark:border-gray-800">
                  {totpQrDataUrl && (
                    <img
                      src={totpQrDataUrl}
                      alt="QR Code Google Authenticator"
                      data-testid="totp-qr-image"
                      className="w-40 h-40 rounded-lg bg-white p-1.5 border border-gray-200"
                    />
                  )}
                  <div className="space-y-1.5 text-[12px] min-w-0">
                    <div className="font-medium text-gray-800 dark:text-gray-200">
                      1. Pindai QR Code di Google Authenticator / Authy
                    </div>
                    <div className="text-gray-500 dark:text-gray-400">
                      2. Atau ketik manual kode rahasia ini:
                    </div>
                    <code className="block px-2.5 py-1.5 rounded bg-white dark:bg-gray-900 border border-gray-200 dark:border-gray-700 font-mono text-[11.5px] break-all">
                      {totpEnroll.secret_base32}
                    </code>
                  </div>
                </div>
                {adminHasTotp && (
                  <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
                    Kode 6-Digit Saat Ini (Wajib untuk mengganti Authenticator)
                    <input
                      type="text"
                      inputMode="numeric"
                      required
                      maxLength={6}
                      value={totpCurrentCode}
                      onChange={(e) => setTotpCurrentCode(e.target.value.replace(/\D/g, "").slice(0, 6))}
                      placeholder="123456"
                      className="countimo-input mt-1 w-full h-10 px-3 font-mono tracking-[0.3em]"
                    />
                  </label>
                )}
                <label className="block text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
                  Masukkan Kode 6-Digit dari Aplikasi Authenticator
                  <input
                    type="text"
                    inputMode="numeric"
                    required
                    maxLength={6}
                    value={totpVerifyCode}
                    onChange={(e) => setTotpVerifyCode(e.target.value.replace(/\D/g, "").slice(0, 6))}
                    placeholder="123456"
                    className="countimo-input mt-1 w-full h-10 px-3 font-mono tracking-[0.3em]"
                  />
                </label>
                <div className="flex gap-2">
                  <button type="submit" className="countimo-btn-primary px-4 h-10 cursor-pointer">
                    Verifikasi &amp; Aktifkan
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setTotpEnroll(null);
                      setTotpQrDataUrl(null);
                    }}
                    className="countimo-btn-secondary px-4 h-10 cursor-pointer"
                  >
                    Batal
                  </button>
                </div>
              </form>
            )}

            {totpRecoveryCodes && (
              <div className="p-3.5 rounded-xl bg-emerald-50/70 dark:bg-emerald-500/10 border border-emerald-200 dark:border-emerald-500/30 space-y-2">
                <div className="text-[12.5px] font-semibold text-emerald-700 dark:text-emerald-400">
                  Simpan Kode Pemulihan 2FA Baru (Tampil Sekali):
                </div>
                <div className="grid grid-cols-2 gap-2">
                  {totpRecoveryCodes.map((c) => (
                    <code key={c} className="px-2 py-1 rounded bg-white dark:bg-gray-900 text-center text-[12px] font-mono">
                      {c}
                    </code>
                  ))}
                </div>
              </div>
            )}

            {adminHasTotp && (
              <form onSubmit={handleDisableTotp} className="space-y-3 pt-2 border-t border-gray-200 dark:border-gray-800">
                <div className="text-[12.5px] font-medium text-gray-700 dark:text-gray-300">
                  Nonaktifkan 2FA (verifikasi dengan Kode 6-Digit Authenticator atau Recovery Code)
                </div>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                  <input
                    type="text"
                    inputMode="numeric"
                    maxLength={6}
                    value={disableTotpCode}
                    onChange={(e) => setDisableTotpCode(e.target.value.replace(/\D/g, "").slice(0, 6))}
                    placeholder="Kode 2FA 6-Digit"
                    className="countimo-input h-10 px-3 font-mono"
                  />
                  <input
                    type="text"
                    value={disableRecoveryCode}
                    onChange={(e) => setDisableRecoveryCode(e.target.value)}
                    placeholder="Atau Recovery Code (XXXX-YYYY)"
                    className="countimo-input h-10 px-3 font-mono"
                  />
                </div>
                <button
                  type="submit"
                  className="px-4 h-10 rounded-lg border border-red-200 dark:border-red-500/30 bg-red-50 dark:bg-red-500/10 text-red-700 dark:text-red-400 text-[12.5px] font-medium cursor-pointer"
                >
                  Nonaktifkan 2FA
                </button>
              </form>
            )}
          </div>
        </div>
      )}

      {pinPrompt && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
          role="dialog"
          aria-modal="true"
        >
          <form
            onSubmit={async (e) => {
              e.preventDefault();
              const action = pinPrompt;
              const pin = pinPromptValue.trim();
              setPinPrompt(null);
              try {
                await action.run(pin);
              } catch (err) {
                setError(err instanceof Error ? err.message : "PIN keamanan ditolak");
              }
            }}
            className="w-full max-w-sm rounded-2xl bg-white dark:bg-gray-900 border border-gray-200 dark:border-gray-800 p-5 space-y-4 shadow-xl"
          >
            <div>
              <h3 className="m-0 text-[15px] font-semibold text-gray-900 dark:text-white">
                Konfirmasi PIN Keamanan
              </h3>
              <p className="m-0 mt-1 text-[12.5px] text-gray-500 dark:text-gray-400">
                Masukkan PIN 6-Digit untuk melanjutkan: <strong>{pinPrompt.label}</strong>
              </p>
            </div>
            <input
              type="password"
              inputMode="numeric"
              autoFocus
              required
              maxLength={6}
              value={pinPromptValue}
              onChange={(e) => setPinPromptValue(e.target.value.replace(/\D/g, "").slice(0, 6))}
              placeholder="••••••"
              className="countimo-input w-full h-11 px-3 text-center text-[18px] font-mono tracking-[0.4em]"
            />
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setPinPrompt(null)}
                className="countimo-btn-secondary px-4 h-9 cursor-pointer"
              >
                Batal
              </button>
              <button type="submit" className="countimo-btn-primary px-4 h-9 cursor-pointer">
                Konfirmasi
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
