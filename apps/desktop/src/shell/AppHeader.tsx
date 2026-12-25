import { useCallback, useEffect, useRef, useState } from "react";
import {
  Bell,
  BookOpenCheck,
  ChevronDown,
  Database,
  LogOut,
  Menu,
  Moon,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  Sparkles,
  Sun,
} from "lucide-react";
import { apiClient } from "../engine/apiClient";
import { useTheme } from "../theme/ThemeProvider";

function relativeNotificationTime(raw: unknown): string {
  if (typeof raw !== "string" || !raw) return "Terbaru";
  const ts = Date.parse(raw);
  if (Number.isNaN(ts)) return "Terbaru";
  const diffMin = Math.max(0, Math.floor((Date.now() - ts) / 60000));
  if (diffMin < 1) return "Baru saja";
  if (diffMin < 60) return `${diffMin} menit lalu`;
  const diffHours = Math.floor(diffMin / 60);
  if (diffHours < 24) return `${diffHours} jam lalu`;
  return `${Math.floor(diffHours / 24)} hari lalu`;
}

function tierBadgeLabel(tier: string | null | undefined, isTier0: boolean): string | null {
  switch (tier) {
    case "tier0_admin_server":
      return "Admin Server (Tier 0)";
    case "tier1_admin_ops":
      return "Admin Operasional (Tier 1)";
    case "tier2_head":
      return "Kepala Divisi (Tier 2)";
    case "tier3_staff":
      return "Staf (Tier 3)";
    case "tier4_auditor":
      return "Auditor (Tier 4)";
    default:
      return isTier0 ? "Admin Server (Tier 0)" : null;
  }
}

interface AppHeaderProps {
  sidebarCollapsed: boolean;
  aiOpen: boolean;
  serverOnline: boolean | null;
  isTier0?: boolean;
  tier?: string | null;
  adminOpen?: boolean;
  username?: string | null;
  userRole?: string | null;
  onToggleSidebar: () => void;
  onOpenCommandPalette: () => void;
  onOpenCatalogModal: () => void;
  onOpenAdminConsole?: () => void;
  onOpenSettings?: () => void;
  onLogout?: () => void;
  onToggleAi: () => void;
}

export function AppHeader({
  sidebarCollapsed,
  aiOpen,
  serverOnline,
  isTier0 = false,
  tier,
  adminOpen = false,
  username,
  userRole,
  onToggleSidebar,
  onOpenCommandPalette,
  onOpenCatalogModal,
  onOpenAdminConsole,
  onOpenSettings,
  onLogout,
  onToggleAi,
}: AppHeaderProps) {
  const { theme, toggleTheme, beginnerGuideMode, setBeginnerGuideMode } = useTheme();
  const [profileOpen, setProfileOpen] = useState(false);
  const [notifOpen, setNotifOpen] = useState(false);
  const [notifications, setNotifications] = useState<Record<string, unknown>[]>([]);
  const [notifLoading, setNotifLoading] = useState(false);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const notifRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!profileOpen) return;
    const onOutside = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setProfileOpen(false);
      }
    };
    window.addEventListener("mousedown", onOutside);
    return () => window.removeEventListener("mousedown", onOutside);
  }, [profileOpen]);

  useEffect(() => {
    if (!notifOpen) return;
    const onOutside = (e: MouseEvent) => {
      if (notifRef.current && !notifRef.current.contains(e.target as Node)) {
        setNotifOpen(false);
      }
    };
    window.addEventListener("mousedown", onOutside);
    return () => window.removeEventListener("mousedown", onOutside);
  }, [notifOpen]);

  const loadNotifications = useCallback(async () => {
    if (serverOnline === false) {
      setNotifications([]);
      return;
    }
    setNotifLoading(true);
    try {
      const res = await apiClient.phase3.listNotificationLogs();
      setNotifications(res.items ?? []);
    } catch {
      setNotifications([]);
    } finally {
      setNotifLoading(false);
    }
  }, [serverOnline]);

  const displayName = username || "Pengguna";
  const tierLabel = tierBadgeLabel(tier, isTier0);
  const initials = displayName
    .split(/[\s._@]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((s) => s[0]?.toUpperCase() ?? "")
    .join("") || "CT";

  return (
    <header className="sticky top-0 z-30 h-[72px] shrink-0 bg-white dark:bg-gray-900 border-b border-gray-200 dark:border-gray-800 px-4 md:px-6 flex items-center justify-between gap-3">
      {/* Left: sidebar toggle + global search command bar */}
      <div className="flex items-center gap-3 min-w-0 flex-1 max-w-xl">
        <button
          type="button"
          onClick={onToggleSidebar}
          aria-label={sidebarCollapsed ? "Perluas Sidebar" : "Ciutkan Sidebar"}
          className="w-10 h-10 shrink-0 rounded-[10px] border border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-500 dark:text-gray-400 hover:bg-gray-50 dark:hover:bg-gray-800 flex items-center justify-center cursor-pointer transition-colors"
        >
          <Menu size={18} />
        </button>

        <button
          type="button"
          onClick={onOpenCommandPalette}
          title="Pencarian Cepat & Kamus Istilah (Ctrl+K)"
          className="flex-1 max-w-[360px] h-[42px] px-3.5 rounded-lg border border-gray-200 dark:border-gray-800 bg-transparent hover:bg-gray-50 dark:hover:bg-white/[0.03] flex items-center justify-between gap-2 cursor-pointer transition-colors text-left"
        >
          <span className="flex items-center gap-2.5 min-w-0 text-[13.5px] text-gray-400 dark:text-gray-500">
            <Search size={16} className="shrink-0 text-gray-400" />
            <span className="truncate">Cari atau ketik perintah...</span>
          </span>
          <kbd className="hidden sm:inline-flex items-center gap-0.5 px-2 py-0.5 rounded-md border border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-800 text-[11px] font-medium text-gray-500 dark:text-gray-400 shrink-0">
            ⌘ K
          </kbd>
        </button>

        {/* Server status dot pill */}
        <span
          title={
            serverOnline === true
              ? "Server Nomia Terhubung"
              : serverOnline === false
                ? "Server Nomia Offline"
                : "Memeriksa Koneksi Server..."
          }
          className={`hidden 2xl:inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11.5px] font-medium shrink-0 ${
            serverOnline === true
              ? "bg-emerald-50 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-400"
              : serverOnline === false
                ? "bg-red-50 text-red-700 dark:bg-red-500/15 dark:text-red-400"
                : "bg-amber-50 text-amber-700 dark:bg-amber-500/15 dark:text-amber-400"
          }`}
        >
          <span
            className={`w-1.5 h-1.5 rounded-full ${
              serverOnline === true
                ? "bg-emerald-500"
                : serverOnline === false
                  ? "bg-red-500"
                  : "bg-amber-500"
            }`}
          />
          {serverOnline === true
            ? "Online"
            : serverOnline === false
              ? "Offline"
              : "Cek..."}
        </span>
      </div>

      {/* Right: action buttons, theme, bell, AI, user dropdown */}
      <div className="flex items-center gap-2 shrink-0">
        <button
          type="button"
          onClick={onOpenCatalogModal}
          className="hidden md:inline-flex items-center gap-1.5 h-10 px-3 rounded-lg border border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-800 text-[13px] font-medium cursor-pointer transition-colors"
        >
          <Database size={15} className="text-gray-500 dark:text-gray-400" />
          <span className="hidden lg:inline">Kelola data</span>
        </button>

        {isTier0 && onOpenAdminConsole && (
          <button
            type="button"
            onClick={onOpenAdminConsole}
            data-countimo-action="open_admin_server_console"
            className={`inline-flex items-center gap-1.5 h-10 px-3 rounded-lg border text-[13px] font-medium cursor-pointer transition-colors ${
              adminOpen
                ? "border-brand-500/40 bg-brand-50 text-brand-600 dark:bg-brand-500/15 dark:text-brand-400"
                : "border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-800"
            }`}
          >
            <ShieldCheck size={15} />
            <span>Admin Server</span>
          </button>
        )}

        <button
          type="button"
          onClick={() => setBeginnerGuideMode(!beginnerGuideMode)}
          title="Mode Panduan Pemula: tampilkan ikon (?) & penjelasan ramah awam"
          className={`hidden sm:inline-flex items-center justify-center w-10 h-10 rounded-full border cursor-pointer transition-colors ${
            beginnerGuideMode
              ? "border-brand-200 bg-brand-50 text-brand-500 dark:border-brand-500/30 dark:bg-brand-500/15 dark:text-brand-400"
              : "border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-500 dark:text-gray-400 hover:bg-gray-50 dark:hover:bg-gray-800"
          }`}
        >
          <BookOpenCheck size={17} />
        </button>

        <button
          type="button"
          onClick={toggleTheme}
          aria-label="Ganti Tema Terang/Gelap"
          title={theme === "light" ? "Aktifkan Mode Gelap" : "Aktifkan Mode Terang"}
          className="w-10 h-10 rounded-full border border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-500 dark:text-gray-400 hover:bg-gray-50 dark:hover:bg-gray-800 flex items-center justify-center cursor-pointer transition-colors"
        >
          {theme === "light" ? <Moon size={17} /> : <Sun size={17} />}
        </button>

        <div className="relative" ref={notifRef}>
          <button
            type="button"
            aria-label="Notifikasi"
            aria-expanded={notifOpen}
            onClick={() => {
              const next = !notifOpen;
              setNotifOpen(next);
              if (next && serverOnline !== false) void loadNotifications();
            }}
            className={`relative w-10 h-10 rounded-full border flex items-center justify-center cursor-pointer transition-colors ${
              notifOpen
                ? "border-brand-300 bg-brand-50 text-brand-600 dark:border-brand-500/40 dark:bg-brand-500/15 dark:text-brand-400"
                : "border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 text-gray-500 dark:text-gray-400 hover:bg-gray-50 dark:hover:bg-gray-800"
            }`}
          >
            <Bell size={17} />
            {serverOnline === false && (
              <span className="absolute top-1.5 right-1.5 w-2 h-2 rounded-full bg-orange-400 ring-2 ring-white dark:ring-gray-900" />
            )}
          </button>

          {notifOpen && (
            <div
              data-testid="notif-popover"
              className="absolute right-0 mt-2 w-80 rounded-2xl border border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 p-2 z-50"
              style={{ boxShadow: "var(--shadow-popover)" }}
            >
              <div className="flex items-center justify-between gap-2 px-2.5 py-2 border-b border-gray-100 dark:border-gray-800">
                <span className="text-[13px] font-semibold text-gray-900 dark:text-white">
                  Notifikasi &amp; Pengumuman
                </span>
                <button
                  type="button"
                  onClick={() => void loadNotifications()}
                  disabled={notifLoading}
                  className="inline-flex items-center gap-1 px-2 py-1 rounded-lg text-[11px] font-medium text-gray-600 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-white/5 cursor-pointer disabled:opacity-50"
                >
                  <RefreshCw size={11} className={notifLoading ? "animate-spin" : ""} />
                  Muat Ulang
                </button>
              </div>

              {serverOnline === false && (
                <div className="mx-1 mt-2 p-2.5 rounded-xl border border-amber-200 bg-amber-50 text-[11.5px] text-amber-800 dark:border-amber-500/30 dark:bg-amber-500/10 dark:text-amber-300">
                  Server Nomia sedang offline — periksa koneksi server.
                </div>
              )}

              {notifLoading ? (
                <div className="px-3 py-6 text-center text-[12px] text-gray-500 dark:text-gray-400">
                  Memuat notifikasi...
                </div>
              ) : notifications.length === 0 ? (
                <div className="px-3 py-6 flex flex-col items-center gap-2 text-center">
                  <Bell size={22} className="text-gray-300 dark:text-gray-600" />
                  <span className="text-[12px] text-gray-500 dark:text-gray-400">
                    Belum ada notifikasi atau pengumuman baru.
                  </span>
                </div>
              ) : (
                <ul className="mt-1 max-h-80 overflow-y-auto divide-y divide-gray-100 dark:divide-gray-800">
                  {notifications.slice(0, 10).map((item, idx) => {
                    const title = String(
                      item.title ?? item.subject ?? item.type ?? "Notifikasi baru",
                    );
                    const unread = item.read === false;
                    return (
                      <li
                        key={String(item.name ?? idx)}
                        className="px-2.5 py-2 flex items-start gap-2"
                      >
                        <span
                          className={`mt-1.5 w-1.5 h-1.5 rounded-full shrink-0 ${
                            unread ? "bg-brand-500" : "bg-gray-300 dark:bg-gray-600"
                          }`}
                        />
                        <div className="min-w-0 flex-1">
                          <div className="text-[12px] font-medium text-gray-800 dark:text-gray-200 break-words">
                            {title}
                          </div>
                          <div className="text-[10.5px] text-gray-500 dark:text-gray-400 mt-0.5 flex items-center gap-1.5">
                            <span>{relativeNotificationTime(item.creation)}</span>
                            <span>•</span>
                            <span>{unread ? "Belum dibaca" : "Sudah dibaca"}</span>
                          </div>
                        </div>
                      </li>
                    );
                  })}
                </ul>
              )}
            </div>
          )}
        </div>

        <button
          type="button"
          onClick={onToggleAi}
          data-countimo-action="toggle_ai_panel"
          className={`inline-flex items-center gap-1.5 h-10 px-3.5 rounded-lg text-[13px] font-medium cursor-pointer transition-colors ${
            aiOpen
              ? "bg-brand-600 text-white border border-brand-600"
              : "bg-brand-50 text-brand-600 border border-brand-100 hover:bg-brand-100 dark:bg-brand-500/15 dark:text-brand-300 dark:border-brand-500/30 dark:hover:bg-brand-500/25"
          }`}
        >
          <Sparkles size={15} />
          <span className="hidden sm:inline">AI Assistant</span>
        </button>

        {/* User profile dropdown */}
        <div className="relative pl-1" ref={menuRef}>
          <button
            type="button"
            onClick={() => setProfileOpen((v) => !v)}
            className="flex items-center gap-2.5 p-1 pr-2 rounded-lg border-0 bg-transparent hover:bg-gray-50 dark:hover:bg-white/5 cursor-pointer transition-colors"
          >
            <div className="w-9 h-9 rounded-full bg-brand-500 text-white text-[13px] font-semibold flex items-center justify-center shrink-0">
              {initials}
            </div>
            <span className="hidden lg:inline text-[13.5px] font-medium text-gray-800 dark:text-gray-200 max-w-[120px] truncate">
              {displayName}
            </span>
            <ChevronDown
              size={15}
              className={`hidden lg:inline text-gray-400 transition-transform ${
                profileOpen ? "rotate-180" : ""
              }`}
            />
          </button>

          {profileOpen && (
            <div
              className="absolute right-0 mt-2 w-60 rounded-2xl border border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 p-2 z-50"
              style={{ boxShadow: "var(--shadow-popover)" }}
            >
              <div className="px-3 py-2.5 border-b border-gray-100 dark:border-gray-800 mb-1">
                <div className="text-[13.5px] font-semibold text-gray-900 dark:text-white truncate">
                  {displayName}
                </div>
                <div className="text-[12px] text-gray-500 dark:text-gray-400 truncate">
                  {userRole || (isTier0 ? "Admin Server (Tier 0)" : "Pengguna ERP")}
                </div>
                {tierLabel && (
                  <span
                    data-testid="profile-tier-badge"
                    className="inline-flex items-center mt-1.5 px-2 py-0.5 rounded-full text-[10.5px] font-semibold bg-brand-50 text-brand-600 border border-brand-100 dark:bg-brand-500/15 dark:text-brand-300 dark:border-brand-500/30"
                  >
                    {tierLabel}
                  </span>
                )}
              </div>

              {onOpenSettings && (
                <button
                  type="button"
                  onClick={() => {
                    setProfileOpen(false);
                    onOpenSettings();
                  }}
                  className="w-full flex items-center gap-2.5 px-3 py-2 rounded-lg border-0 bg-transparent text-[13px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-white/5 cursor-pointer"
                >
                  <Settings size={15} className="text-gray-400" />
                  <span>Tampilan &amp; Experience</span>
                </button>
              )}

              {onLogout && (
                <button
                  type="button"
                  onClick={() => {
                    setProfileOpen(false);
                    onLogout();
                  }}
                  aria-label="Keluar Sesi"
                  className="w-full flex items-center gap-2.5 px-3 py-2 rounded-lg border-0 bg-transparent text-[13px] font-medium text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-500/10 cursor-pointer"
                >
                  <LogOut size={15} />
                  <span>Keluar</span>
                </button>
              )}
            </div>
          )}
        </div>
      </div>
    </header>
  );
}
