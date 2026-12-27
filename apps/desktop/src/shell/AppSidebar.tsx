import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  BookOpen,
  Boxes,
  Building2,
  ChevronDown,
  Factory,
  FileBarChart2,
  Home,
  LayoutGrid,
  MoreHorizontal,
  Settings,
  ShoppingBag,
  ShoppingCart,
  Sparkles,
  Wallet,
  X,
} from "lucide-react";
import type { AreaNavId } from "../engine/types";
import { NAV_AREAS, NAV_GROUPS, type NavAreaConfig, type NavSubTab } from "./navConfig";

const ICONS: Record<NavAreaConfig["icon"], typeof Home> = {
  home: Home,
  cart: ShoppingCart,
  bag: ShoppingBag,
  boxes: Boxes,
  factory: Factory,
  wallet: Wallet,
  book: BookOpen,
  building: Building2,
  chart: FileBarChart2,
  grid: LayoutGrid,
  settings: Settings,
};

interface AppSidebarProps {
  activeArea: AreaNavId;
  activeTabId: string;
  activeDoctypeSlug: string | null;
  collapsed: boolean;
  mobileOpen: boolean;
  onCloseMobile: () => void;
  onSelectArea: (area: AreaNavId) => void;
  onSelectTab: (areaId: AreaNavId, tab: NavSubTab, overrideSlug?: string) => void;
  onToggleAi?: () => void;
  enabledAreas?: string[];
}

export function CountimoLogoMark({ size = 34 }: { size?: number }) {
  return (
    <div
      className="flex items-center justify-center rounded-xl shrink-0 shadow-sm"
      style={{
        width: size,
        height: size,
        background: "linear-gradient(135deg, #A2CB3A 0%, #B4E338 100%)",
      }}
    >
      <svg
        width={Math.round(size * 0.56)}
        height={Math.round(size * 0.56)}
        viewBox="0 0 20 20"
        fill="none"
        aria-hidden="true"
      >
        <rect x="2" y="9" width="4" height="9" rx="1.5" fill="#17200D" />
        <rect x="8" y="3" width="4" height="15" rx="1.5" fill="#17200D" fillOpacity="0.88" />
        <rect x="14" y="6" width="4" height="12" rx="1.5" fill="#17200D" fillOpacity="0.68" />
      </svg>
    </div>
  );
}

export function AppSidebar({
  activeArea,
  activeTabId,
  activeDoctypeSlug,
  collapsed,
  mobileOpen,
  onCloseMobile,
  onSelectArea,
  onSelectTab,
  onToggleAi,
  enabledAreas,
}: AppSidebarProps) {
  const [expandedArea, setExpandedArea] = useState<AreaNavId | null>(activeArea);
  const [expandedDropdownTab, setExpandedDropdownTab] = useState<string | null>(null);
  const enabledAreaSet =
    enabledAreas && enabledAreas.length > 0
      ? new Set(["beranda", "setelan", ...enabledAreas])
      : null;

  useEffect(() => {
    setExpandedArea(activeArea);
  }, [activeArea]);

  const isCompact = collapsed && !mobileOpen;

  const sidebarContent = (
    <aside
      aria-label="Navigasi Utama Nomia"
      data-countimo-action="rail_navigation"
      className={`nomia-glass-panel flex flex-col h-full rounded-[24px] select-none transition-[width] duration-200 ease-out shrink-0 overflow-hidden ${
        isCompact ? "w-[80px]" : "w-[268px]"
      }`}
    >
      {/* Brand header */}
      <div
        className={`h-[72px] flex items-center shrink-0 border-b border-black/[0.06] dark:border-white/[0.08] ${
          isCompact ? "justify-center px-2" : "justify-between px-5"
        }`}
      >
        <button
          type="button"
          onClick={() => {
            onSelectArea("beranda");
            onCloseMobile();
          }}
          className="flex items-center gap-3 border-0 bg-transparent p-0 cursor-pointer text-left"
        >
          <CountimoLogoMark size={34} />
          {!isCompact && (
            <div className="leading-tight">
              <div className="text-[19px] font-bold tracking-tight text-gray-900 dark:text-white flex items-center gap-1.5">
                <span>Nomia</span>
                <span className="w-2 h-2 rounded-full bg-[#96C528] dark:bg-[#B4E338] inline-block" />
              </div>
              <div className="text-[10.5px] font-medium text-gray-500 dark:text-gray-400">
                ERP Software for Your Business
              </div>
            </div>
          )}
        </button>

        {mobileOpen && (
          <button
            type="button"
            onClick={onCloseMobile}
            aria-label="Tutup Menu"
            className="xl:hidden w-8 h-8 flex items-center justify-center rounded-lg border border-gray-200 dark:border-gray-800 bg-transparent text-gray-500 hover:bg-gray-100 dark:hover:bg-gray-800 cursor-pointer"
          >
            <X size={16} />
          </button>
        )}
      </div>

      {/* Grouped navigation */}
      <nav
        aria-label="Daftar Modul"
        data-countimo-action="segtrack_navigation"
        className="flex-1 min-h-0 overflow-y-auto px-3 py-4 space-y-5"
      >
        {NAV_GROUPS.map((group) => {
          const items = NAV_AREAS.filter(
            (a) =>
              a.group === group &&
              (!enabledAreaSet ||
                enabledAreaSet.has(a.id) ||
                a.id === "beranda" ||
                a.id === "setelan"),
          );
          if (items.length === 0) return null;
          return (
            <div key={group}>
              <div
                className={`mb-2 px-3 text-[11px] font-medium uppercase tracking-wider text-gray-400 dark:text-gray-500 flex items-center ${
                  isCompact ? "justify-center" : "justify-start"
                }`}
              >
                {isCompact ? <MoreHorizontal size={16} /> : group}
              </div>

              <div className="space-y-1">
                {items.map((area) => {
                  const Icon = ICONS[area.icon];
                  const isAreaActive = area.id === activeArea;
                  const isOpen = !isCompact && expandedArea === area.id;
                  const visibleTabs = area.tabs.filter((tab) => !tab.hidden);
                  const hasMultipleTabs = visibleTabs.length > 0;

                  return (
                    <div key={area.id}>
                      <button
                        type="button"
                        title={isCompact ? area.label : undefined}
                        data-countimo-route={area.id}
                        aria-current={isAreaActive ? "page" : undefined}
                        aria-expanded={hasMultipleTabs ? isOpen : undefined}
                        onClick={() => {
                          if (isCompact) {
                            onSelectArea(area.id);
                            return;
                          }
                          if (expandedArea === area.id && isAreaActive) {
                            setExpandedArea(null);
                          } else {
                            setExpandedArea(area.id);
                            if (!isAreaActive) {
                              onSelectArea(area.id);
                            }
                          }
                        }}
                        className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-xl border-0 cursor-pointer text-[13.5px] font-medium transition-colors ${
                          isCompact ? "justify-center" : "justify-between"
                        } ${
                          isAreaActive
                            ? "bg-black/[0.08] text-gray-900 font-semibold dark:bg-white/[0.11] dark:text-white"
                            : "bg-transparent text-gray-700 hover:bg-black/[0.045] dark:text-gray-300 dark:hover:bg-white/[0.06]"
                        }`}
                      >
                        <span className="flex items-center gap-3 min-w-0">
                          <Icon
                            size={19}
                            strokeWidth={1.8}
                            className={`shrink-0 ${
                              isAreaActive
                                ? "text-[#4E6E1E] dark:text-[#B4E338]"
                                : "text-gray-500 dark:text-gray-400"
                            }`}
                          />
                          {!isCompact && (
                            <span className="truncate">{area.label}</span>
                          )}
                        </span>

                        {!isCompact && (
                          <span className="flex items-center gap-1.5 shrink-0">
                            {area.badge && (
                              <span className="px-1.5 py-0.5 rounded-full text-[10px] font-semibold uppercase tracking-wide bg-[#DAE4C8] text-[#3E5B16] dark:bg-[#B4E338] dark:text-[#17200D]">
                                {area.badge}
                              </span>
                            )}
                            {hasMultipleTabs && (
                              <ChevronDown
                                size={15}
                                className={`transition-transform duration-200 ${
                                  isOpen
                                    ? "rotate-180 text-[#4E6E1E] dark:text-[#B4E338]"
                                    : "text-gray-400"
                                }`}
                              />
                            )}
                          </span>
                        )}
                      </button>

                      {/* Accordion sub-items */}
                      <AnimatePresence initial={false}>
                        {isOpen && hasMultipleTabs && (
                          <motion.div
                            initial={{ opacity: 0, height: 0 }}
                            animate={{ opacity: 1, height: "auto" }}
                            exit={{ opacity: 0, height: 0 }}
                            transition={{ duration: 0.18, ease: [0.4, 0, 0.2, 1] }}
                            className="overflow-hidden"
                          >
                            <div className="mt-1 ml-6 pl-3 border-l border-black/[0.08] dark:border-white/[0.1] space-y-0.5">
                              {visibleTabs.map((tab) => {
                                const isTabActive =
                                  isAreaActive && tab.id === activeTabId;
                                const hasDropdown = Boolean(
                                  tab.dropdown && tab.dropdown.length > 0,
                                );
                                const isSubOpen =
                                  hasDropdown &&
                                  (expandedDropdownTab === `${area.id}:${tab.id}` ||
                                    tab.dropdown!.some((d) => d.slug === activeDoctypeSlug));

                                return (
                                  <div key={tab.id}>
                                    <button
                                      type="button"
                                      data-countimo-route={
                                        tab.slug
                                          ? `/${area.id}/${tab.slug}`
                                          : `/${area.id}/${tab.id}`
                                      }
                                      onClick={() => {
                                        if (hasDropdown) {
                                          setExpandedDropdownTab((cur) =>
                                            cur === `${area.id}:${tab.id}`
                                              ? null
                                              : `${area.id}:${tab.id}`,
                                          );
                                          onSelectTab(area.id, tab);
                                        } else {
                                          onSelectTab(area.id, tab);
                                          onCloseMobile();
                                        }
                                      }}
                                      className={`w-full flex items-center justify-between gap-2 px-3 py-2 rounded-lg border-0 cursor-pointer text-[13px] font-medium transition-colors ${
                                        isTabActive
                                          ? "bg-[#DAE4C8]/80 text-[#2F4510] font-semibold dark:bg-[#B4E338]/15 dark:text-[#D9F390]"
                                          : "bg-transparent text-gray-600 hover:bg-black/[0.045] hover:text-gray-900 dark:text-gray-400 dark:hover:bg-white/[0.06] dark:hover:text-gray-100"
                                      }`}
                                    >
                                      <span className="truncate">{tab.label}</span>
                                      {hasDropdown && (
                                        <ChevronDown
                                          size={13}
                                          className={`shrink-0 transition-transform ${
                                            isSubOpen ? "rotate-180" : ""
                                          }`}
                                        />
                                      )}
                                    </button>

                                    {hasDropdown && isSubOpen && (
                                      <div className="ml-2 pl-2.5 border-l border-gray-200/80 dark:border-gray-800 space-y-0.5 mt-0.5 mb-1">
                                        {tab.dropdown!.map((sub) => {
                                          const subActive =
                                            isAreaActive &&
                                            activeDoctypeSlug === sub.slug;
                                          return (
                                            <button
                                              key={sub.slug}
                                              type="button"
                                              onClick={() => {
                                                onSelectTab(area.id, tab, sub.slug);
                                                onCloseMobile();
                                              }}
                                              className={`w-full text-left px-2.5 py-1.5 rounded-md border-0 cursor-pointer text-[12px] transition-colors ${
                                                subActive
                                                  ? "text-brand-600 bg-brand-50/70 font-semibold dark:text-brand-400 dark:bg-brand-500/10"
                                                  : "bg-transparent text-gray-500 hover:text-gray-900 hover:bg-gray-50 dark:text-gray-400 dark:hover:text-gray-200 dark:hover:bg-white/5"
                                              }`}
                                            >
                                              {sub.label}
                                            </button>
                                          );
                                        })}
                                      </div>
                                    )}
                                  </div>
                                );
                              })}
                            </div>
                          </motion.div>
                        )}
                      </AnimatePresence>
                    </div>
                  );
                })}
              </div>
            </div>
          );
        })}
        {/* Bottom AI Assistant Promo Card (dark olive focal glass) */}
        {!isCompact && onToggleAi && (
          <div className="pt-2 pb-1">
            <div className="nomia-glass-dark rounded-2xl p-4 text-center space-y-2.5">
              <div className="mx-auto w-9 h-9 rounded-xl bg-[#B4E338]/20 border border-[#B4E338]/30 flex items-center justify-center text-[#B4E338]">
                <Sparkles size={17} />
              </div>
              <div>
                <div className="text-[13.5px] font-semibold text-[#F6F8F2]">
                  Asisten AI Nomia
                </div>
                <p className="m-0 mt-0.5 text-[11.5px] leading-snug text-[#A7B09B]">
                  Bantu input faktur, cek stok, &amp; analisis keuangan lokal.
                </p>
              </div>
              <button
                type="button"
                onClick={onToggleAi}
                className="countimo-btn-primary w-full py-2.5 px-3 cursor-pointer flex items-center justify-center gap-1.5"
              >
                <Sparkles size={13} />
                <span>Buka Asisten AI</span>
              </button>
            </div>
          </div>
        )}
      </nav>
    </aside>
  );

  return (
    <>
      {/* Desktop persistent sidebar */}
      <div className="hidden xl:flex h-full shrink-0">{sidebarContent}</div>

      {/* Mobile / tablet drawer */}
      <AnimatePresence>
        {mobileOpen && (
          <div className="fixed inset-0 z-50 flex xl:hidden">
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.18 }}
              className="fixed inset-0 bg-gray-900/50 backdrop-blur-[1px]"
              onClick={onCloseMobile}
            />
            <motion.div
              initial={{ x: -290 }}
              animate={{ x: 0 }}
              exit={{ x: -290 }}
              transition={{ duration: 0.22, ease: [0.4, 0, 0.2, 1] }}
              className="relative z-10 h-full"
            >
              {sidebarContent}
            </motion.div>
          </div>
        )}
      </AnimatePresence>
    </>
  );
}
