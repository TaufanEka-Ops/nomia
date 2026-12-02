import {
  BookOpen,
  Boxes,
  Building2,
  Factory,
  FileBarChart2,
  Home,
  LayoutGrid,
  Settings,
  ShoppingBag,
  ShoppingCart,
  Wallet,
} from "lucide-react";
import { motion } from "framer-motion";
import type { AreaNavId } from "../engine/types";
import { NAV_AREAS, type NavAreaConfig } from "./navConfig";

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

interface FloatingLeftRailProps {
  activeArea: AreaNavId;
  onSelectArea: (area: AreaNavId) => void;
}

export function FloatingLeftRail({ activeArea, onSelectArea }: FloatingLeftRailProps) {
  return (
    <aside
      aria-label="Navigasi Area Utama"
      data-countimo-action="rail_navigation"
      className="flex flex-col items-center py-3 px-1.5 shrink-0 select-none overflow-y-auto"
      style={{
        width: "72px",
        backgroundColor: "var(--nav-rail-bg)",
        borderRadius: "29px",
        boxShadow: "var(--shadow-modal)",
      }}
    >
      <div className="flex flex-col gap-1 w-full">
        {NAV_AREAS.map((area) => {
          const Icon = ICONS[area.icon];
          const isActive = area.id === activeArea;
          return (
            <button
              key={area.id}
              type="button"
              onClick={() => onSelectArea(area.id)}
              data-countimo-route={area.id}
              aria-current={isActive ? "page" : undefined}
              className="relative flex flex-col items-center justify-center py-1.5 px-1 rounded-[12px] cursor-pointer border-0 bg-transparent transition-colors"
            >
              {isActive && (
                <motion.span
                  layoutId="rail-active-indicator"
                  transition={{ duration: 0.28, ease: [0.4, 0, 0.2, 1] }}
                  className="absolute inset-0 rounded-[12px]"
                  style={{ backgroundColor: "var(--nav-rail-active)" }}
                />
              )}
              <Icon
                size={18}
                strokeWidth={1.85}
                className="relative z-10 mb-0.5"
                style={{
                  color: isActive ? "var(--nav-rail-icon-active)" : "var(--nav-rail-icon)",
                }}
              />
              <span
                className="relative z-10 text-center leading-tight font-medium"
                style={{
                  fontSize: "var(--fs-rail)",
                  color: "var(--nav-rail-label)",
                }}
              >
                {area.label}
              </span>
            </button>
          );
        })}
      </div>
    </aside>
  );
}
