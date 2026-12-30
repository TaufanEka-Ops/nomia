import { FileText, X } from "lucide-react";
import type { OpenDocChip } from "../engine/types";

interface DocTabRowProps {
  chips: OpenDocChip[];
  activeChipKey: string | null;
  onSelectChip: (key: string) => void;
  onCloseChip: (key: string) => void;
}

export function DocTabRow({
  chips,
  activeChipKey,
  onSelectChip,
  onCloseChip,
}: DocTabRowProps) {
  if (chips.length === 0) return null;

  return (
    <div
      aria-label="Dokumen Terbuka"
      className="nomia-glass-panel flex items-center gap-2 px-4 md:px-5 py-2 rounded-2xl overflow-x-auto shrink-0"
    >
      <span className="text-[11.5px] font-medium text-gray-500 dark:text-gray-400 shrink-0 mr-1">
        Dokumen Aktif:
      </span>
      {chips.map((chip) => {
        const isActive = chip.key === activeChipKey;
        return (
          <div
            key={chip.key}
            className={`inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[12px] font-medium shrink-0 border transition-colors ${
              isActive
                ? "bg-[#182B40] text-[#F5F9FD] border-[#182B40] dark:bg-[#7CC4FA] dark:text-[#0D1622] dark:border-[#7CC4FA]"
                : "bg-white/60 text-gray-700 border-white/70 hover:bg-white/90 dark:bg-white/[0.06] dark:text-gray-200 dark:border-white/15"
            }`}
          >
            <FileText size={12} className="shrink-0 opacity-70" />
            <button
              type="button"
              onClick={() => onSelectChip(chip.key)}
              className="border-0 bg-transparent p-0 cursor-pointer font-medium text-inherit"
            >
              {chip.label}
            </button>
            <button
              type="button"
              aria-label={`Tutup ${chip.label}`}
              onClick={() => onCloseChip(chip.key)}
              className="border-0 bg-transparent p-0.5 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer flex items-center text-current opacity-70 hover:opacity-100"
            >
              <X size={12} />
            </button>
          </div>
        );
      })}
    </div>
  );
}
