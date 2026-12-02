import { useEffect, useMemo, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { BookOpen, FileText, Search, X } from "lucide-react";
import type { GlossaryTerm, UiManifestEntry } from "../engine/types";

interface CommandPaletteProps {
  open: boolean;
  manifest: UiManifestEntry[];
  glossary: GlossaryTerm[];
  onClose: () => void;
  onSelectDoctype: (slug: string) => void;
}

export function CommandPalette({
  open,
  manifest,
  glossary,
  onClose,
  onSelectDoctype,
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (!open) {
      setQuery("");
      return;
    }
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  const { matchedDoctypes, matchedTerms } = useMemo(() => {
    const q = query.trim().toLowerCase();
    const dts = manifest.filter(
      (d) =>
        !q ||
        d.label_id.toLowerCase().includes(q) ||
        d.name.toLowerCase().includes(q) ||
        d.slug.toLowerCase().includes(q) ||
        d.module.toLowerCase().includes(q),
    );
    const terms = glossary.filter(
      (t) =>
        !q ||
        t.label_id.toLowerCase().includes(q) ||
        t.istilah_en.toLowerCase().includes(q) ||
        t.hint_awam.toLowerCase().includes(q),
    );
    return {
      matchedDoctypes: dts.slice(0, 12),
      matchedTerms: terms.slice(0, 8),
    };
  }, [query, manifest, glossary]);

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.18, ease: [0, 0, 0.2, 1] }}
          className="fixed inset-0 z-50 flex items-start justify-center pt-20 px-4"
          style={{ backgroundColor: "var(--backdrop-modal)" }}
          onClick={onClose}
        >
          <motion.div
            initial={{ opacity: 0, scale: 0.98 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.18, ease: [0, 0, 0.2, 1] }}
            className="w-full max-w-2xl overflow-hidden"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderRadius: "16px",
              boxShadow: "var(--shadow-modal)",
              border: "1px solid var(--border-default)",
            }}
            onClick={(e) => e.stopPropagation()}
          >
            <div
              className="flex items-center gap-2.5 px-4 py-3"
              style={{ borderBottom: "1px solid var(--border-hairline)" }}
            >
              <Search size={16} style={{ color: "var(--text-muted)" }} />
              <input
                autoFocus
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Cari 50 DocType Spike atau istilah akuntansi/pajak/manufaktur (mis. BOM, PPN, Faktur)..."
                className="flex-1 border-0 outline-none bg-transparent text-[13px]"
                style={{ color: "var(--text-primary)" }}
              />
              <button
                type="button"
                aria-label="Tutup pencarian"
                onClick={onClose}
                className="border-0 bg-transparent cursor-pointer p-1"
                style={{ color: "var(--text-muted)" }}
              >
                <X size={16} />
              </button>
            </div>

            <div className="max-h-[460px] overflow-y-auto p-3 space-y-4">
              <div>
                <div
                  className="px-2 pb-1.5 text-[10.5px] font-semibold uppercase tracking-wider"
                  style={{ color: "var(--text-muted)" }}
                >
                  Entitas & Formulir ({matchedDoctypes.length})
                </div>
                <div className="space-y-1">
                  {matchedDoctypes.map((dt) => (
                    <button
                      key={dt.slug}
                      type="button"
                      onClick={() => {
                        onSelectDoctype(dt.slug);
                        onClose();
                      }}
                      className="w-full flex items-center justify-between px-3 py-2 rounded-[10px] border-0 bg-transparent hover:bg-[var(--bg-subtle)] cursor-pointer text-left"
                    >
                      <div className="flex items-center gap-2.5">
                        <FileText size={15} style={{ color: "var(--accent-emerald)" }} />
                        <div>
                          <div className="text-[13px] font-medium" style={{ color: "var(--text-primary)" }}>
                            {dt.label_id}
                          </div>
                          <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                            {dt.name} • {dt.module} • {dt.field_count} field
                          </div>
                        </div>
                      </div>
                      <span
                        className="px-2 py-0.5 rounded-full text-[10px] font-semibold"
                        style={{
                          backgroundColor: "var(--accent-emerald-soft)",
                          color: "var(--accent-emerald)",
                        }}
                      >
                        {dt.kind}
                      </span>
                    </button>
                  ))}
                </div>
              </div>

              <div>
                <div
                  className="px-2 pb-1.5 text-[10.5px] font-semibold uppercase tracking-wider"
                  style={{ color: "var(--text-muted)" }}
                >
                  Kamus Istilah Ramah Awam ({matchedTerms.length})
                </div>
                <div className="space-y-2">
                  {matchedTerms.map((term) => (
                    <div
                      key={term.glossary_key}
                      className="p-3 rounded-[10px]"
                      style={{
                        backgroundColor: "var(--bg-subtle)",
                        border: "1px solid var(--border-hairline)",
                      }}
                    >
                      <div className="flex items-center gap-2 mb-1">
                        <BookOpen size={14} style={{ color: "var(--accent-emerald)" }} />
                        <span className="font-semibold text-[12.5px]" style={{ color: "var(--text-primary)" }}>
                          {term.label_id}
                        </span>
                        <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                          ({term.istilah_en})
                        </span>
                      </div>
                      <p className="text-[12px] m-0 mb-1" style={{ color: "var(--text-secondary)" }}>
                        {term.hint_awam}
                      </p>
                      <p className="text-[11px] m-0 italic" style={{ color: "var(--text-muted)" }}>
                        Contoh UMKM: {term.contoh_umkm}
                      </p>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
