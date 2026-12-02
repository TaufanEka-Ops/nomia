import { useState } from "react";
import { HelpCircle } from "lucide-react";
import { getGlossaryTerm } from "./schemaLoader";
import { useTheme } from "../theme/ThemeProvider";

interface TermHintProps {
  glossaryKey?: string | null;
  inlineText?: string | null;
  onAskAi?: (topic: string) => void;
}

export function TermHint({ glossaryKey, inlineText, onAskAi }: TermHintProps) {
  const { beginnerGuideMode } = useTheme();
  const [open, setOpen] = useState(false);
  const term = getGlossaryTerm(glossaryKey);

  if (!term && !inlineText) return null;

  const title = term?.label_id ?? "Panduan";
  const body = term?.hint_awam ?? inlineText ?? "";
  const example = term?.contoh_umkm;

  return (
    <span className="relative inline-flex items-center">
      <button
        type="button"
        aria-label={`Penjelasan istilah ${title}`}
        onClick={(e) => {
          e.stopPropagation();
          setOpen((v) => !v);
        }}
        onMouseEnter={() => setOpen(true)}
        onMouseLeave={() => setOpen(false)}
        className={`border-0 bg-transparent p-0.5 cursor-pointer inline-flex items-center transition-opacity ${
          beginnerGuideMode ? "opacity-100" : "opacity-35 hover:opacity-100"
        }`}
        style={{ color: open ? "var(--accent-emerald)" : "var(--nav-rail-icon)" }}
      >
        <HelpCircle size={14} />
      </button>

      {open && (
        <div
          role="tooltip"
          className="absolute left-0 top-6 z-50 w-72 p-3 text-left"
          style={{
            backgroundColor: "#141715",
            color: "#D7E2D9",
            borderRadius: "10px",
            boxShadow: "var(--shadow-popover)",
          }}
        >
          <div className="font-semibold text-[12px] text-white mb-1">{title}</div>
          <p className="text-[11.5px] leading-snug m-0 mb-1.5">{body}</p>
          {example && (
            <p className="text-[10.5px] m-0 mb-1.5 opacity-80 italic">
              Contoh: {example}
            </p>
          )}
          {onAskAi && (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                setOpen(false);
                onAskAi(title);
              }}
              className="border-0 bg-transparent p-0 cursor-pointer text-[11px] font-semibold"
              style={{ color: "#2FB383" }}
            >
              Tanya AI →
            </button>
          )}
        </div>
      )}
    </span>
  );
}
