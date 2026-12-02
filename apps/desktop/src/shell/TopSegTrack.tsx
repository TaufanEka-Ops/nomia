import { useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Bell,
  BookOpenCheck,
  ChevronDown,
  Database,
  LogOut,
  Moon,
  Search,
  ShieldCheck,
  Sparkles,
  Sun,
} from "lucide-react";
import type { NavAreaConfig, NavSubTab } from "./navConfig";
import { useTheme } from "../theme/ThemeProvider";

interface TopSegTrackProps {
  area: NavAreaConfig;
  activeTabId: string;
  activeDoctypeSlug: string | null;
  aiOpen: boolean;
  serverOnline: boolean | null;
  isTier0?: boolean;
  adminOpen?: boolean;
  username?: string | null;
  onSelectTab: (tab: NavSubTab, overrideSlug?: string) => void;
  onOpenCommandPalette: () => void;
  onOpenCatalogModal: () => void;
  onOpenAdminConsole?: () => void;
  onLogout?: () => void;
  onToggleAi: () => void;
}

export function TopSegTrack({
  area,
  activeTabId,
  activeDoctypeSlug,
  aiOpen,
  serverOnline,
  isTier0 = false,
  adminOpen = false,
  username,
  onSelectTab,
  onOpenCommandPalette,
  onOpenCatalogModal,
  onOpenAdminConsole,
  onLogout,
  onToggleAi,
}: TopSegTrackProps) {
  const { theme, toggleTheme, beginnerGuideMode, setBeginnerGuideMode } = useTheme();
  const [openDropdownTab, setOpenDropdownTab] = useState<string | null>(null);

  return (
    <header className="flex items-center justify-between gap-3 px-1">
      {/* Brand mark */}
      <div className="flex items-center gap-2.5 shrink-0">
        <div
          className="w-8 h-8 rounded-full flex items-center justify-center font-bold text-sm"
          style={{
            backgroundColor: "var(--accent-emerald)",
            color: "#FFFFFF",
          }}
        >
          C
        </div>
        <div className="leading-tight">
          <div className="font-semibold text-[13px]" style={{ color: "var(--text-primary)" }}>
            Countimo
          </div>
          <div className="flex items-center gap-1.5 text-[10px]" style={{ color: "var(--text-secondary)" }}>
            <span
              className="inline-block w-1.5 h-1.5 rounded-full"
              style={{
                backgroundColor:
                  serverOnline === true
                    ? "var(--accent-emerald)"
                    : serverOnline === false
                      ? "var(--status-danger)"
                      : "var(--status-warn)",
              }}
            />
            <span>
              {serverOnline === true
                ? "Server Terhubung"
                : serverOnline === false
                  ? "Server Offline"
                  : "Memeriksa..."}
            </span>
          </div>
        </div>
      </div>

      {/* Row 1: Top Dark Pill segtrack (#262B26) */}
      <nav
        aria-label="Sub-menu Modul"
        data-countimo-action="segtrack_navigation"
        className="relative flex items-center gap-1 p-1 overflow-x-auto max-w-full"
        style={{
          backgroundColor: "var(--nav-segtrack-bg)",
          borderRadius: "999px",
        }}
      >
        {area.tabs.map((tab) => {
          const isActive = tab.id === activeTabId;
          const hasDropdown = Boolean(tab.dropdown && tab.dropdown.length > 0);
          return (
            <div key={tab.id} className="relative">
              <button
                type="button"
                data-countimo-route={tab.slug ? `/${area.id}/${tab.slug}` : `/${area.id}/${tab.id}`}
                onClick={() => {
                  onSelectTab(tab);
                  if (hasDropdown) {
                    setOpenDropdownTab((cur) => (cur === tab.id ? null : tab.id));
                  } else {
                    setOpenDropdownTab(null);
                  }
                }}
                className="relative z-10 flex items-center gap-1 px-3.5 py-1.5 rounded-full border-0 bg-transparent cursor-pointer whitespace-nowrap font-medium"
                style={{
                  fontSize: "var(--fs-tab)",
                  color: isActive ? "var(--nav-seg-active-fg)" : "#D7E2D9",
                }}
              >
                {isActive && (
                  <motion.span
                    layoutId="segtrack-active-pill"
                    transition={{ duration: 0.28, ease: [0.4, 0, 0.2, 1] }}
                    className="absolute inset-0 rounded-full -z-10"
                    style={{ backgroundColor: "var(--nav-seg-active-bg)" }}
                  />
                )}
                <span>{tab.label}</span>
                {hasDropdown && <ChevronDown size={13} />}
              </button>

              <AnimatePresence>
                {hasDropdown && openDropdownTab === tab.id && (
                  <motion.div
                    initial={{ opacity: 0, scale: 0.98 }}
                    animate={{ opacity: 1, scale: 1 }}
                    exit={{ opacity: 0 }}
                    transition={{ duration: 0.18, ease: [0, 0, 0.2, 1] }}
                    className="fixed mt-2 min-w-[210px] py-1.5 z-50"
                    style={{
                      backgroundColor: "var(--bg-surface)",
                      border: "1px solid var(--border-default)",
                      borderRadius: "12px",
                      boxShadow: "var(--shadow-popover)",
                    }}
                  >
                    {tab.dropdown!.map((sub) => (
                      <button
                        key={sub.slug}
                        type="button"
                        onClick={() => {
                          onSelectTab(tab, sub.slug);
                          setOpenDropdownTab(null);
                        }}
                        className="w-full text-left px-3.5 py-2 text-[12px] border-0 cursor-pointer flex items-center justify-between hover:opacity-90"
                        style={{
                          backgroundColor:
                            activeDoctypeSlug === sub.slug
                              ? "var(--accent-emerald-soft)"
                              : "transparent",
                          color:
                            activeDoctypeSlug === sub.slug
                              ? "var(--accent-emerald)"
                              : "var(--text-primary)",
                        }}
                      >
                        <span>{sub.label}</span>
                      </button>
                    ))}
                  </motion.div>
                )}
              </AnimatePresence>
            </div>
          );
        })}
      </nav>

      {/* Right top action pills */}
      <div className="flex items-center gap-1.5 shrink-0">
        <button
          type="button"
          onClick={onOpenCommandPalette}
          title="Pencarian Cepat & Kamus Istilah (Ctrl+K)"
          className="flex items-center gap-1.5 px-3 py-1.5 rounded-full cursor-pointer text-[12px] font-medium"
          style={{
            backgroundColor: "var(--bg-surface)",
            border: "1px solid var(--border-default)",
            color: "var(--text-secondary)",
          }}
        >
          <Search size={13} />
          <span className="hidden xl:inline">Cari</span>
          <kbd className="text-[10px] px-1.5 py-0.5 rounded bg-[var(--bg-muted)]">Ctrl+K</kbd>
        </button>

        <button
          type="button"
          onClick={onOpenCatalogModal}
          className="flex items-center gap-1.5 px-3 py-1.5 rounded-full cursor-pointer text-[12px] font-medium"
          style={{
            backgroundColor: "var(--bg-surface)",
            border: "1px solid var(--border-default)",
            color: "var(--text-primary)",
          }}
        >
          <Database size={13} />
          <span>Kelola data</span>
        </button>

        {isTier0 && onOpenAdminConsole && (
          <button
            type="button"
            onClick={onOpenAdminConsole}
            data-countimo-action="open_admin_server_console"
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-full cursor-pointer text-[12px] font-medium"
            style={{
              backgroundColor: adminOpen ? "var(--accent-emerald-soft)" : "var(--bg-surface)",
              border: `1px solid ${adminOpen ? "var(--accent-emerald)" : "var(--border-default)"}`,
              color: adminOpen ? "var(--accent-emerald)" : "var(--text-primary)",
            }}
          >
            <ShieldCheck size={13} />
            <span>Admin Server</span>
          </button>
        )}

        <button
          type="button"
          onClick={() => setBeginnerGuideMode(!beginnerGuideMode)}
          title="Mode Panduan Pemula: tampilkan ikon (?) & penjelasan ramah awam"
          className="flex items-center gap-1.5 px-3 py-1.5 rounded-full cursor-pointer text-[12px] font-medium"
          style={{
            backgroundColor: beginnerGuideMode
              ? "var(--accent-emerald-soft)"
              : "var(--bg-surface)",
            border: `1px solid ${beginnerGuideMode ? "var(--accent-emerald)" : "var(--border-default)"}`,
            color: beginnerGuideMode ? "var(--accent-emerald)" : "var(--text-secondary)",
          }}
        >
          <BookOpenCheck size={13} />
          <span className="hidden lg:inline">Panduan Pemula</span>
        </button>

        <button
          type="button"
          onClick={toggleTheme}
          aria-label="Ganti Tema Terang/Gelap"
          className="w-8 h-8 rounded-full flex items-center justify-center cursor-pointer"
          style={{
            backgroundColor: "var(--bg-surface)",
            border: "1px solid var(--border-default)",
            color: "var(--text-primary)",
          }}
        >
          {theme === "light" ? <Moon size={14} /> : <Sun size={14} />}
        </button>

        <button
          type="button"
          aria-label="Notifikasi"
          className="w-8 h-8 rounded-full flex items-center justify-center cursor-pointer"
          style={{
            backgroundColor: "var(--bg-surface)",
            border: "1px solid var(--border-default)",
            color: "var(--text-primary)",
          }}
        >
          <Bell size={14} />
        </button>

        <button
          type="button"
          onClick={onToggleAi}
          data-countimo-action="toggle_ai_panel"
          className="flex items-center gap-1.5 px-3.5 py-1.5 rounded-full cursor-pointer text-[12px] font-semibold"
          style={{
            backgroundColor: aiOpen ? "var(--accent-emerald)" : "var(--cta-primary-bg)",
            color: "#FFFFFF",
            border: "none",
          }}
        >
          <Sparkles size={13} />
          <span>AI Assistant</span>
        </button>

        {onLogout && (
          <button
            type="button"
            onClick={onLogout}
            title={username ? `Keluar (${username})` : "Keluar"}
            aria-label="Keluar Sesi"
            className="w-8 h-8 rounded-full flex items-center justify-center cursor-pointer"
            style={{
              backgroundColor: "var(--bg-surface)",
              border: "1px solid var(--border-default)",
              color: "var(--text-secondary)",
            }}
          >
            <LogOut size={14} />
          </button>
        )}
      </div>
    </header>
  );
}
