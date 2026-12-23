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
      className="flex items-center gap-2 px-4 md:px-6 py-2 bg-white dark:bg-gray-900 border-b border-gray-200 dark:border-gray-800 overflow-x-auto shrink-0"
    >
      <span className="text-[11.5px] font-medium text-gray-400 dark:text-gray-500 shrink-0 mr-1">
        Dokumen Aktif:
      </span>
      {chips.map((chip) => {
        const isActive = chip.key === activeChipKey;
        return (
          <div
            key={chip.key}
            className={`inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-[12px] font-medium shrink-0 border transition-colors ${
              isActive
                ? "bg-brand-50 text-brand-600 border-brand-200 dark:bg-brand-500/15 dark:text-brand-300 dark:border-brand-500/30"
                : "bg-gray-50 text-gray-600 border-gray-200 hover:bg-gray-100 dark:bg-white/[0.03] dark:text-gray-300 dark:border-gray-800"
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
