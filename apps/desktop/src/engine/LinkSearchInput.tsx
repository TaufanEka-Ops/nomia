import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { ChevronDown, Loader2, Plus, Search, X } from "lucide-react";
import { apiClient } from "./apiClient";
import { MANIFEST } from "./schemaLoader";

export interface LinkOption {
  value: string;
  label: string;
  description?: string;
}

export interface LinkSearchInputProps {
  linkTarget: string;
  value: string;
  disabled?: boolean;
  placeholder?: string;
  compact?: boolean;
  dataField?: string;
  defaultCompany?: string;
  className?: string;
  onChange: (value: string) => void;
  onSelectOption?: (option: LinkOption) => void;
}

const QUICK_CREATE_META: Record<
  string,
  {
    label: string;
    primaryField: string;
    primaryLabel: string;
    extraMode?: "party" | "item" | "warehouse";
  }
> = {
  customer: {
    label: "Pelanggan",
    primaryField: "customer_name",
    primaryLabel: "Nama Pelanggan (PT / CV / Perorangan)",
    extraMode: "party",
  },
  supplier: {
    label: "Pemasok",
    primaryField: "supplier_name",
    primaryLabel: "Nama Pemasok",
    extraMode: "party",
  },
  item: {
    label: "Barang",
    primaryField: "item_code",
    primaryLabel: "Kode Barang (SKU)",
    extraMode: "item",
  },
  warehouse: {
    label: "Gudang",
    primaryField: "warehouse_name",
    primaryLabel: "Nama Gudang",
    extraMode: "warehouse",
  },
  uom: {
    label: "Satuan (UOM)",
    primaryField: "uom_name",
    primaryLabel: "Nama Satuan (mis. Rim, Roll, Kg, Pcs)",
  },
};

export function resolveLinkTargetSlug(linkTarget: string): string {
  const trimmed = linkTarget.trim();
  const exact = MANIFEST.find(
    (entry) =>
      entry.name.toLowerCase() === trimmed.toLowerCase() ||
      entry.slug.toLowerCase() === trimmed.toLowerCase(),
  );
  if (exact) return exact.slug;
  return trimmed
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
}

export function resolveLinkTargetLabel(linkTarget: string): string {
  const trimmed = linkTarget.trim();
  const exact = MANIFEST.find(
    (entry) =>
      entry.name.toLowerCase() === trimmed.toLowerCase() ||
      entry.slug.toLowerCase() === trimmed.toLowerCase(),
  );
  return exact?.label_id ?? trimmed;
}

export function LinkSearchInput({
  linkTarget,
  value,
  disabled = false,
  placeholder,
  compact = false,
  dataField,
  defaultCompany,
  className = "",
  onChange,
  onSelectOption,
}: LinkSearchInputProps) {
  const slug = useMemo(() => resolveLinkTargetSlug(linkTarget), [linkTarget]);
  const targetLabel = useMemo(() => resolveLinkTargetLabel(linkTarget), [linkTarget]);
  const quickMeta = QUICK_CREATE_META[slug];

  const inputRef = useRef<HTMLInputElement | null>(null);
  const dropdownRef = useRef<HTMLDivElement | null>(null);
  const requestSeqRef = useRef(0);

  const [open, setOpen] = useState(false);
  const [loading, setLoading] = useState(false);
  const [options, setOptions] = useState<LinkOption[]>([]);
  const [highlightIdx, setHighlightIdx] = useState(0);
  const [rect, setRect] = useState<{ top: number; left: number; width: number } | null>(null);

  // Quick-create inline state
  const [creating, setCreating] = useState(false);
  const [createSaving, setCreateSaving] = useState(false);
  const [createError, setCreateError] = useState<string | null>(null);
  const [qcName, setQcName] = useState("");
  const [qcPartyType, setQcPartyType] = useState<"Company" | "Individual">("Company");
  const [qcItemName, setQcItemName] = useState("");
  const [qcItemGroup, setQcItemGroup] = useState("Produk");
  const [qcUom, setQcUom] = useState("Pcs");

  const updatePosition = useCallback(() => {
    const el = inputRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    const minWidth = compact ? Math.max(r.width, 260) : Math.max(r.width, 280);
    const maxLeft = Math.max(8, window.innerWidth - minWidth - 8);
    setRect({
      top: r.bottom + 4,
      left: Math.min(r.left, maxLeft),
      width: Math.min(minWidth, window.innerWidth - 16),
    });
  }, [compact]);

  const fetchOptions = useCallback(
    async (query: string) => {
      const seq = ++requestSeqRef.current;
      setLoading(true);
      try {
        const res = await apiClient.linkSearch(slug, query, 20);
        if (seq !== requestSeqRef.current) return;
        const list = Array.isArray(res?.results) ? res.results : [];
        setOptions(list);
        setHighlightIdx(0);
      } catch {
        if (seq !== requestSeqRef.current) return;
        setOptions([]);
      } finally {
        if (seq === requestSeqRef.current) {
          setLoading(false);
        }
      }
    },
    [slug],
  );

  // Debounced search when open & value changes
  useEffect(() => {
    if (!open || disabled || creating) return;
    const timer = setTimeout(() => {
      void fetchOptions(value);
    }, 150);
    return () => clearTimeout(timer);
  }, [open, disabled, creating, value, fetchOptions]);

  // Keep portal aligned on scroll/resize
  useEffect(() => {
    if (!open) return;
    updatePosition();
    const onScrollOrResize = () => updatePosition();
    window.addEventListener("scroll", onScrollOrResize, true);
    window.addEventListener("resize", onScrollOrResize);
    return () => {
      window.removeEventListener("scroll", onScrollOrResize, true);
      window.removeEventListener("resize", onScrollOrResize);
    };
  }, [open, updatePosition]);

  // Close when clicking outside
  useEffect(() => {
    if (!open) return;
    const onPointerDown = (e: MouseEvent) => {
      const target = e.target as Node | null;
      if (
        inputRef.current?.contains(target) ||
        dropdownRef.current?.contains(target)
      ) {
        return;
      }
      setOpen(false);
      setCreating(false);
      setCreateError(null);
    };
    document.addEventListener("mousedown", onPointerDown);
    return () => document.removeEventListener("mousedown", onPointerDown);
  }, [open]);

  const selectOption = (opt: LinkOption) => {
    onChange(opt.value);
    onSelectOption?.(opt);
    setOpen(false);
    setCreating(false);
    setCreateError(null);
  };

  const openQuickCreate = () => {
    setCreating(true);
    setCreateError(null);
    setQcName(value.trim());
    setQcItemName(value.trim());
    if (slug === "item") {
      // Load first available item_group if any
      void apiClient
        .linkSearch("item_group", "", 5)
        .then((res) => {
          const first = res.results?.[0]?.value;
          if (first) setQcItemGroup(first);
        })
        .catch(() => {});
    }
  };

  const handleQuickCreateSubmit = async () => {
    if (!quickMeta) return;
    const trimmed = qcName.trim();
    if (!trimmed) {
      setCreateError(`${quickMeta.primaryLabel} wajib diisi.`);
      return;
    }
    setCreateSaving(true);
    setCreateError(null);
    try {
      let payload: Record<string, unknown> = {};
      if (slug === "customer") {
        payload = {
          naming_series: "CUST-.YYYY.-",
          customer_name: trimmed,
          customer_type: qcPartyType,
        };
      } else if (slug === "supplier") {
        payload = {
          naming_series: "SUP-.YYYY.-",
          supplier_name: trimmed,
          supplier_type: qcPartyType,
        };
      } else if (slug === "item") {
        payload = {
          item_code: trimmed,
          item_name: qcItemName.trim() || trimmed,
          item_group: qcItemGroup.trim() || "Produk",
          stock_uom: qcUom.trim() || "Pcs",
          is_stock_item: true,
        };
      } else if (slug === "warehouse") {
        let comp = defaultCompany?.trim() ?? "";
        if (!comp) {
          const compList = await apiClient.listDocs("company", "", 1).catch(() => null);
          comp = String(compList?.items?.[0]?.name ?? "");
        }
        payload = {
          warehouse_name: trimmed,
          company: comp,
        };
      } else if (slug === "uom") {
        payload = {
          uom_name: trimmed,
          enabled: true,
        };
      }
      const created = await apiClient.createDoc(slug, payload);
      const createdVal = String(created.name ?? trimmed);
      const createdLabel = String(
        created.customer_name ??
          created.supplier_name ??
          created.item_name ??
          created.warehouse_name ??
          created.uom_name ??
          createdVal,
      );
      selectOption({ value: createdVal, label: createdLabel, description: quickMeta.label });
    } catch (err) {
      setCreateError(
        err instanceof Error ? err.message : `Gagal membuat ${quickMeta.label} baru.`,
      );
    } finally {
      setCreateSaving(false);
    }
  };

  const resolvedPlaceholder = placeholder ?? `Cari ${targetLabel}...`;

  return (
    <div className={`relative flex items-center ${compact ? "w-full" : ""}`}>
      <input
        ref={inputRef}
        type="text"
        value={value}
        disabled={disabled}
        placeholder={resolvedPlaceholder}
        data-countimo-field={dataField}
        data-countimo-link-target={slug}
        autoComplete="off"
        onFocus={() => {
          if (disabled) return;
          updatePosition();
          setOpen(true);
          void fetchOptions(value);
        }}
        onChange={(e) => {
          onChange(e.target.value);
          if (!disabled && !open) {
            updatePosition();
            setOpen(true);
          }
        }}
        onKeyDown={(e) => {
          if (disabled || creating) return;
          if (e.key === "ArrowDown") {
            e.preventDefault();
            if (!open) {
              updatePosition();
              setOpen(true);
            } else if (options.length > 0) {
              setHighlightIdx((prev) => (prev + 1) % options.length);
            }
          } else if (e.key === "ArrowUp" && open && options.length > 0) {
            e.preventDefault();
            setHighlightIdx((prev) => (prev - 1 + options.length) % options.length);
          } else if (e.key === "Enter" && open && options[highlightIdx]) {
            e.preventDefault();
            selectOption(options[highlightIdx]);
          } else if (e.key === "Escape" && open) {
            e.preventDefault();
            setOpen(false);
          }
        }}
        className={`countimo-input w-full ${
          compact ? "px-2.5 py-1.5 pr-6 text-[12.5px]" : "px-3 py-2 pr-8 text-[13.5px]"
        } disabled:opacity-60 ${className}`}
      />
      {!disabled && (
        <button
          type="button"
          tabIndex={-1}
          aria-label={`Buka daftar ${targetLabel}`}
          onMouseDown={(e) => {
            e.preventDefault();
            if (open) {
              setOpen(false);
              setCreating(false);
            } else {
              updatePosition();
              setOpen(true);
              void fetchOptions(value);
              inputRef.current?.focus();
            }
          }}
          className="absolute right-1.5 top-1/2 -translate-y-1/2 p-0.5 border-0 bg-transparent cursor-pointer"
          style={{ color: "var(--text-muted)" }}
        >
          {loading ? <Loader2 size={13} className="animate-spin" /> : <ChevronDown size={13} />}
        </button>
      )}

      {open && !disabled && rect &&
        createPortal(
          <div
            ref={dropdownRef}
            role="listbox"
            data-countimo-link-menu={slug}
            className="fixed z-[70] rounded-xl overflow-hidden flex flex-col"
            style={{
              top: `${Math.min(rect.top, window.innerHeight - 280)}px`,
              left: `${rect.left}px`,
              width: `${rect.width}px`,
              maxHeight: "300px",
              backgroundColor: "var(--bg-surface)",
              border: "1px solid var(--border-default)",
              boxShadow: "var(--shadow-popover, 0 12px 32px rgba(0,0,0,0.18))",
            }}
          >
            {creating && quickMeta ? (
              <div className="p-3 space-y-2.5 text-[12px]">
                <div className="flex items-center justify-between">
                  <span className="font-semibold text-[12.5px]" style={{ color: "var(--text-primary)" }}>
                    + Buat {quickMeta.label} Baru
                  </span>
                  <button
                    type="button"
                    onClick={() => {
                      setCreating(false);
                      setCreateError(null);
                    }}
                    className="p-0.5 border-0 bg-transparent cursor-pointer"
                    style={{ color: "var(--text-muted)" }}
                  >
                    <X size={14} />
                  </button>
                </div>

                <div className="space-y-1.5">
                  <label className="block text-[11px] font-medium" style={{ color: "var(--text-secondary)" }}>
                    {quickMeta.primaryLabel} *
                  </label>
                  <input
                    type="text"
                    value={qcName}
                    onChange={(e) => setQcName(e.target.value)}
                    placeholder={quickMeta.primaryLabel}
                    className="countimo-input w-full px-2.5 py-1.5 text-[12.5px]"
                    autoFocus
                  />
                </div>

                {quickMeta.extraMode === "party" && (
                  <div className="space-y-1">
                    <label className="block text-[11px] font-medium" style={{ color: "var(--text-secondary)" }}>
                      Jenis
                    </label>
                    <select
                      value={qcPartyType}
                      onChange={(e) =>
                        setQcPartyType(e.target.value === "Individual" ? "Individual" : "Company")
                      }
                      className="countimo-input w-full px-2.5 py-1.5 text-[12.5px]"
                    >
                      <option value="Company">Perusahaan (PT / CV / Badan Usaha)</option>
                      <option value="Individual">Perorangan</option>
                    </select>
                  </div>
                )}

                {quickMeta.extraMode === "item" && (
                  <>
                    <div className="space-y-1">
                      <label className="block text-[11px] font-medium" style={{ color: "var(--text-secondary)" }}>
                        Nama Barang
                      </label>
                      <input
                        type="text"
                        value={qcItemName}
                        onChange={(e) => setQcItemName(e.target.value)}
                        placeholder="Nama lengkap barang"
                        className="countimo-input w-full px-2.5 py-1.5 text-[12.5px]"
                      />
                    </div>
                    <div className="grid grid-cols-2 gap-2">
                      <div className="space-y-1">
                        <label className="block text-[11px] font-medium" style={{ color: "var(--text-secondary)" }}>
                          Kelompok
                        </label>
                        <input
                          type="text"
                          value={qcItemGroup}
                          onChange={(e) => setQcItemGroup(e.target.value)}
                          className="countimo-input w-full px-2 py-1 text-[12px]"
                        />
                      </div>
                      <div className="space-y-1">
                        <label className="block text-[11px] font-medium" style={{ color: "var(--text-secondary)" }}>
                          Satuan Dasar
                        </label>
                        <input
                          type="text"
                          value={qcUom}
                          onChange={(e) => setQcUom(e.target.value)}
                          placeholder="Pcs / Kg / Rim / Roll"
                          className="countimo-input w-full px-2 py-1 text-[12px]"
                        />
                      </div>
                    </div>
                  </>
                )}

                {createError && (
                  <div className="text-[11px] px-2 py-1 rounded-md" style={{ backgroundColor: "var(--status-danger-soft)", color: "var(--status-danger)" }}>
                    {createError}
                  </div>
                )}

                <div className="flex items-center justify-end gap-1.5 pt-1">
                  <button
                    type="button"
                    onClick={() => {
                      setCreating(false);
                      setCreateError(null);
                    }}
                    className="px-2.5 py-1 rounded-lg text-[11.5px] border-0 cursor-pointer"
                    style={{ backgroundColor: "var(--bg-subtle)", color: "var(--text-secondary)" }}
                  >
                    Batal
                  </button>
                  <button
                    type="button"
                    disabled={createSaving}
                    onClick={() => void handleQuickCreateSubmit()}
                    className="px-3 py-1 rounded-lg text-[11.5px] font-semibold border-0 cursor-pointer"
                    style={{ backgroundColor: "var(--brand-primary, #2e6b9e)", color: "var(--cta-primary-fg, #ffffff)" }}
                  >
                    {createSaving ? "Menyimpan..." : "Simpan & Pilih"}
                  </button>
                </div>
              </div>
            ) : (
              <>
                <div className="overflow-y-auto max-h-[220px] py-1">
                  {loading && options.length === 0 ? (
                    <div className="px-3 py-3 text-[12px] flex items-center gap-2" style={{ color: "var(--text-muted)" }}>
                      <Loader2 size={13} className="animate-spin" />
                      <span>Mencari {targetLabel}...</span>
                    </div>
                  ) : options.length === 0 ? (
                    <div className="px-3 py-3 text-[12px] flex items-center gap-2" style={{ color: "var(--text-muted)" }}>
                      <Search size={13} />
                      <span>
                        {value.trim()
                          ? `Tidak ditemukan "${value.trim()}" di ${targetLabel}.`
                          : `Belum ada data ${targetLabel}.`}
                      </span>
                    </div>
                  ) : (
                    options.map((opt, idx) => {
                      const highlighted = idx === highlightIdx;
                      const showCode = opt.label !== opt.value;
                      return (
                        <button
                          key={opt.value}
                          type="button"
                          role="option"
                          aria-selected={highlighted}
                          onMouseEnter={() => setHighlightIdx(idx)}
                          onMouseDown={(e) => {
                            e.preventDefault();
                            selectOption(opt);
                          }}
                          className="w-full text-left px-3 py-2 border-0 cursor-pointer flex items-center justify-between gap-2 transition-colors"
                          style={{
                            backgroundColor: highlighted ? "var(--bg-subtle)" : "transparent",
                            color: "var(--text-primary)",
                          }}
                        >
                          <div className="min-w-0">
                            <div className="text-[12.5px] font-medium truncate">{opt.label}</div>
                            {showCode && (
                              <div className="text-[11px] truncate" style={{ color: "var(--text-muted)" }}>
                                {opt.value}
                              </div>
                            )}
                          </div>
                          {opt.description && (
                            <span
                              className="text-[10.5px] px-1.5 py-0.5 rounded shrink-0"
                              style={{
                                backgroundColor: "var(--bg-subtle)",
                                color: "var(--text-muted)",
                              }}
                            >
                              {opt.description}
                            </span>
                          )}
                        </button>
                      );
                    })
                  )}
                </div>

                {quickMeta && (
                  <div
                    className="p-1.5 shrink-0"
                    style={{
                      borderTop: "1px solid var(--border-hairline)",
                      backgroundColor: "var(--bg-subtle)",
                    }}
                  >
                    <button
                      type="button"
                      data-countimo-action={`quick_create_${slug}`}
                      onMouseDown={(e) => {
                        e.preventDefault();
                        openQuickCreate();
                      }}
                      className="w-full flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border-0 bg-transparent cursor-pointer text-[12px] font-semibold text-left"
                      style={{ color: "var(--brand-primary, #2e6b9e)" }}
                    >
                      <Plus size={13} />
                      <span>
                        Buat {quickMeta.label} Baru
                        {value.trim() ? `: "${value.trim()}"` : ""}
                      </span>
                    </button>
                  </div>
                )}
              </>
            )}
          </div>,
          document.body,
        )}
    </div>
  );
}
