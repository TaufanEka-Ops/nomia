import { X } from "lucide-react";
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
      className="flex items-center gap-2 px-1 py-0.5 overflow-x-auto"
    >
      <span className="text-[11px] font-medium shrink-0" style={{ color: "var(--text-muted)" }}>
        Dokumen Aktif:
      </span>
      {chips.map((chip) => {
        const isActive = chip.key === activeChipKey;
        return (
          <div
            key={chip.key}
            className="inline-flex items-center gap-1.5 px-2.5 py-1 shrink-0 transition-opacity"
            style={{
              backgroundColor: "var(--doc-chip-bg)",
              color: "var(--doc-chip-fg)",
              borderRadius: "6px",
              fontSize: "var(--fs-chip)",
              fontWeight: 700,
              outline: isActive ? "2px solid var(--accent-emerald)" : "none",
            }}
          >
            <button
              type="button"
              onClick={() => onSelectChip(chip.key)}
              className="border-0 bg-transparent p-0 cursor-pointer font-bold text-inherit"
            >
              {chip.label}
            </button>
            <button
              type="button"
              aria-label={`Tutup ${chip.label}`}
              onClick={() => onCloseChip(chip.key)}
              className="border-0 bg-transparent p-0 cursor-pointer flex items-center"
              style={{ color: "var(--doc-chip-x)" }}
            >
              <X size={12} />
            </button>
          </div>
        );
      })}
    </div>
  );
}
