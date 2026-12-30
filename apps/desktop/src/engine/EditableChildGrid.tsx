import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  type ColumnDef,
  createColumnHelper,
  flexRender,
  getCoreRowModel,
  useReactTable,
} from "@tanstack/react-table";
import { Calculator, Plus, Trash2 } from "lucide-react";
import { multiplyDecimal, parseDecimal } from "../components/domainViewUtils";
import { apiClient } from "./apiClient";
import { LinkSearchInput } from "./LinkSearchInput";
import { fetchSchema, getSchema } from "./schemaLoader";
import type { UiDoctypeSchema, UiFieldSchema, UiListColumn } from "./types";

const columnHelper = createColumnHelper<Record<string, unknown>>();

export interface EditableChildGridProps {
  field: UiFieldSchema;
  rows: Record<string, unknown>[];
  readOnly: boolean;
  onChange: (rows: Record<string, unknown>[]) => void;
  /** Optional ordered column allowlist from form profile (e.g., Delivery Note hides rate/amount). */
  visibleColumns?: string[];
  /** Optional header defaults inherited when picking an item. */
  defaultCompany?: string;
  defaultWarehouse?: string;
  defaultDeliveryDate?: string;
  /** Enable optional Flexo/roll weight-to-meter calculator helper on item rows. */
  enableRollCalculator?: boolean;
}

interface RollCalcState {
  rowIdx: number;
  gramatur: string;
  lebarCm: string;
  beratKg: string;
  panjangM: string;
}

/**
 * Standard paper roll conversion:
 * weight_kg = (gramatur_gsm * width_m * length_m) / 1000
 * => length_m = (weight_kg * 100000) / (gramatur_gsm * width_cm)
 * => weight_kg = (gramatur_gsm * width_cm * length_m) / 100000
 */
export function computeRollLengthMeters(
  gramaturGsm: number,
  widthCm: number,
  weightKg: number,
): number | null {
  if (!(gramaturGsm > 0 && widthCm > 0 && weightKg > 0)) return null;
  return (weightKg * 100_000) / (gramaturGsm * widthCm);
}

export function computeRollWeightKg(
  gramaturGsm: number,
  widthCm: number,
  lengthMeters: number,
): number | null {
  if (!(gramaturGsm > 0 && widthCm > 0 && lengthMeters > 0)) return null;
  return (gramaturGsm * widthCm * lengthMeters) / 100_000;
}

export function EditableChildGrid({
  field,
  rows,
  readOnly,
  onChange,
  visibleColumns,
  defaultCompany,
  defaultWarehouse,
  defaultDeliveryDate,
  enableRollCalculator = false,
}: EditableChildGridProps) {
  const [childSchema, setChildSchema] = useState<UiDoctypeSchema | undefined>(() =>
    field.child_schema_slug ? getSchema(field.child_schema_slug) : undefined,
  );
  const [rollCalc, setRollCalc] = useState<RollCalcState | null>(null);

  // Keep latest values in refs so cell callbacks NEVER invalidate TanStack `columns`
  // (which previously caused React to unmount/remount `<input>` on every single keystroke!)
  const rowsRef = useRef(rows);
  rowsRef.current = rows;
  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;
  const defaultCompanyRef = useRef(defaultCompany);
  defaultCompanyRef.current = defaultCompany;
  const defaultWarehouseRef = useRef(defaultWarehouse);
  defaultWarehouseRef.current = defaultWarehouse;
  const defaultDeliveryDateRef = useRef(defaultDeliveryDate);
  defaultDeliveryDateRef.current = defaultDeliveryDate;
  const itemCacheRef = useRef<Map<string, Record<string, unknown>>>(new Map());

  useEffect(() => {
    const slug = field.child_schema_slug;
    if (!slug) {
      setChildSchema(undefined);
      return;
    }
    const cached = getSchema(slug);
    if (cached) {
      setChildSchema(cached);
      return;
    }
    let cancelled = false;
    void fetchSchema(slug)
      .then((loaded) => {
        if (!cancelled) setChildSchema(loaded);
      })
      .catch(() => {
        // Fallback placeholder shown if offline and uncached
      });
    return () => {
      cancelled = true;
    };
  }, [field.child_schema_slug]);

  const childFieldMap = useMemo(() => {
    const map = new Map<string, UiFieldSchema>();
    if (!childSchema) return map;
    for (const t of childSchema.tabs) {
      for (const s of t.sections) {
        for (const c of s.columns) {
          for (const f of c.fields) {
            map.set(f.fieldname, f);
          }
        }
      }
    }
    return map;
  }, [childSchema]);

  const childFieldNames = useMemo(() => {
    const names = new Set<string>(childFieldMap.keys());
    if (childSchema) {
      for (const col of childSchema.list_columns) {
        names.add(col.fieldname);
      }
    }
    return names;
  }, [childSchema, childFieldMap]);

  const childFieldNamesRef = useRef(childFieldNames);
  childFieldNamesRef.current = childFieldNames;

  const visibleColumnsKey = visibleColumns ? visibleColumns.join(",") : "";

  const gridColumns = useMemo<UiListColumn[]>(() => {
    if (!childSchema) return [];
    const listMap = new Map<string, UiListColumn>(
      childSchema.list_columns.map((c) => [c.fieldname, c]),
    );

    if (visibleColumns && visibleColumns.length > 0) {
      const picked: UiListColumn[] = [];
      for (const fname of visibleColumns) {
        const fromList = listMap.get(fname);
        if (fromList) {
          picked.push(fromList);
          continue;
        }
        const fromSchema = childFieldMap.get(fname);
        if (fromSchema) {
          picked.push({
            fieldname: fromSchema.fieldname,
            label_id: fromSchema.label_id,
            fieldtype: fromSchema.fieldtype,
            glossary_key: fromSchema.glossary_key,
          });
        }
      }
      if (picked.length > 0) return picked;
    }

    if (childSchema.list_columns.length) {
      return childSchema.list_columns;
    }
    return childSchema.tabs
      .flatMap((t) => t.sections)
      .flatMap((s) => s.columns)
      .flatMap((c) => c.fields)
      .filter((f) => !f.hidden && !f.is_virtual && f.widget !== "section_break")
      .slice(0, 6)
      .map((f) => ({
        fieldname: f.fieldname,
        label_id: f.label_id,
        fieldtype: f.fieldtype,
        glossary_key: f.glossary_key,
      }));
  }, [childSchema, childFieldMap, visibleColumnsKey]);

  const applyRowPatch = useCallback(
    (rowIdx: number, patch: Record<string, unknown>) => {
      const currentRows = rowsRef.current;
      const names = childFieldNamesRef.current;
      const next = currentRows.map((r, i) => {
        if (i !== rowIdx) return r;
        const updated: Record<string, unknown> = { ...r, ...patch };
        if (names.has("conversion_factor") && !updated.conversion_factor) {
          updated.conversion_factor = "1";
        }
        if ("qty" in patch && names.has("received_qty")) {
          const rej = parseDecimal(String(updated.rejected_qty ?? "").trim());
          if (!rej || String(updated.rejected_qty ?? "0").trim() === "0") {
            updated.received_qty = updated.qty;
          }
        }
        if (
          ("qty" in patch || "rate" in patch || "basic_rate" in patch) &&
          names.has("amount")
        ) {
          const qtyStr = String(updated.qty ?? "").trim();
          const rateKey = names.has("rate") ? "rate" : "basic_rate";
          const rateStr = String(updated[rateKey] ?? "").trim();
          if (parseDecimal(qtyStr) && parseDecimal(rateStr)) {
            const amt = multiplyDecimal(qtyStr, rateStr, 2);
            updated.amount = amt;
            if (names.has("base_rate")) updated.base_rate = rateStr;
            if (names.has("base_amount")) updated.base_amount = amt;
          }
        }
        return updated;
      });
      onChangeRef.current(next);
    },
    [],
  );

  const applyRowEdit = useCallback(
    (rowIdx: number, fieldname: string, nextValue: unknown) => {
      const patch: Record<string, unknown> = { [fieldname]: nextValue };

      // If UOM changed on a row with cached Item UOM conversions, auto-fill conversion_factor
      if (fieldname === "uom" && typeof nextValue === "string") {
        const currentRow = rowsRef.current[rowIdx];
        const code = String(currentRow?.item_code ?? "").trim();
        const cachedItem = code ? itemCacheRef.current.get(code) : undefined;
        if (cachedItem) {
          const stockUom = String(cachedItem.stock_uom ?? "").trim();
          if (nextValue === stockUom) {
            patch.conversion_factor = "1";
          } else if (Array.isArray(cachedItem.uoms)) {
            const match = (cachedItem.uoms as Record<string, unknown>[]).find(
              (u) => String(u.uom ?? "").trim().toLowerCase() === nextValue.trim().toLowerCase(),
            );
            if (match && match.conversion_factor != null) {
              patch.conversion_factor = String(match.conversion_factor);
            }
          }
        }
      }

      applyRowPatch(rowIdx, patch);
    },
    [applyRowPatch],
  );

  const hydrateItemForRow = useCallback(
    (rowIdx: number, itemCode: string) => {
      const trimmed = itemCode.trim();
      if (!trimmed) return;
      const names = childFieldNamesRef.current;

      const applyFromItem = (itemDoc: Record<string, unknown>) => {
        const currentRow = rowsRef.current[rowIdx];
        if (!currentRow || String(currentRow.item_code ?? "").trim() !== trimmed) {
          return;
        }
        const patch: Record<string, unknown> = {};
        if (names.has("item_name")) {
          patch.item_name = String(itemDoc.item_name ?? itemDoc.name ?? trimmed);
        }
        const stockUom = String(itemDoc.stock_uom ?? "Pcs").trim() || "Pcs";
        if (names.has("stock_uom")) patch.stock_uom = stockUom;
        if (names.has("uom") && !currentRow.uom) patch.uom = stockUom;
        if (names.has("conversion_factor") && !currentRow.conversion_factor) {
          patch.conversion_factor = "1";
        }
        if (names.has("qty") && (currentRow.qty == null || String(currentRow.qty).trim() === "")) {
          patch.qty = "1";
        }
        const rawRate = itemDoc.standard_rate ?? itemDoc.valuation_rate;
        const rateStr = rawRate != null && String(rawRate).trim() !== "" ? String(rawRate) : "";
        if (
          rateStr &&
          names.has("rate") &&
          (!currentRow.rate || String(currentRow.rate).trim() === "0")
        ) {
          patch.rate = rateStr;
        }
        if (
          rateStr &&
          names.has("basic_rate") &&
          (!currentRow.basic_rate || String(currentRow.basic_rate).trim() === "0")
        ) {
          patch.basic_rate = rateStr;
        }
        const defWh = defaultWarehouseRef.current?.trim();
        if (defWh) {
          if (names.has("warehouse") && !currentRow.warehouse) patch.warehouse = defWh;
          if (names.has("t_warehouse") && !currentRow.t_warehouse) patch.t_warehouse = defWh;
        }
        const defDate = defaultDeliveryDateRef.current?.trim();
        if (defDate) {
          if (names.has("delivery_date") && !currentRow.delivery_date) patch.delivery_date = defDate;
          if (names.has("schedule_date") && !currentRow.schedule_date) patch.schedule_date = defDate;
        }
        if (Object.keys(patch).length > 0) {
          applyRowPatch(rowIdx, patch);
        }
      };

      const cached = itemCacheRef.current.get(trimmed);
      if (cached) {
        applyFromItem(cached);
        return;
      }

      void apiClient
        .getDoc("item", trimmed)
        .then((itemDoc) => {
          itemCacheRef.current.set(trimmed, itemDoc);
          applyFromItem(itemDoc);
        })
        .catch(() => {
          // Offline or custom draft item code
        });
    },
    [applyRowPatch],
  );

  const deleteRow = useCallback((rowIdx: number) => {
    onChangeRef.current(rowsRef.current.filter((_, idx) => idx !== rowIdx));
  }, []);

  const columns = useMemo(() => {
    const base: ColumnDef<Record<string, unknown>, unknown>[] = gridColumns.map((col) => {
      const colField = childFieldMap.get(col.fieldname);
      const linkTarget = colField?.options.link_target ?? null;
      const selectOpts = colField?.options.select_options ?? [];
      const isDate = col.fieldtype === "Date";
      const isCheck = col.fieldtype === "Check";
      const isNumeric = ["Currency", "Float", "Percent", "Int"].includes(col.fieldtype);

      return columnHelper.accessor((row) => row[col.fieldname], {
        id: col.fieldname,
        header: () => col.label_id,
        cell: (info) => {
          const rowIdx = info.row.index;
          const val = info.getValue();
          const strVal = val == null ? "" : String(val);

          if (isCheck) {
            return (
              <input
                type="checkbox"
                checked={Boolean(val)}
                disabled={readOnly}
                data-countimo-field={`${field.fieldname}.${rowIdx}.${col.fieldname}`}
                onChange={(e) => applyRowEdit(rowIdx, col.fieldname, e.target.checked)}
              />
            );
          }

          if (linkTarget) {
            return (
              <LinkSearchInput
                linkTarget={linkTarget}
                value={strVal}
                disabled={readOnly}
                compact
                defaultCompany={defaultCompanyRef.current}
                dataField={`${field.fieldname}.${rowIdx}.${col.fieldname}`}
                onChange={(nextVal) => applyRowEdit(rowIdx, col.fieldname, nextVal)}
                onSelectOption={(opt) => {
                  if (col.fieldname === "item_code") {
                    hydrateItemForRow(rowIdx, opt.value);
                  }
                }}
              />
            );
          }

          if (col.fieldtype === "Select" && selectOpts.length > 0) {
            return (
              <select
                value={strVal}
                disabled={readOnly}
                data-countimo-field={`${field.fieldname}.${rowIdx}.${col.fieldname}`}
                onChange={(e) => applyRowEdit(rowIdx, col.fieldname, e.target.value)}
                className="countimo-input w-full px-2 py-1.5 text-[12.5px]"
              >
                <option value="">-- Pilih --</option>
                {selectOpts.map((opt) => (
                  <option key={opt} value={opt}>
                    {opt}
                  </option>
                ))}
              </select>
            );
          }

          return (
            <input
              type={isDate ? "date" : "text"}
              value={strVal}
              disabled={readOnly}
              data-countimo-field={`${field.fieldname}.${rowIdx}.${col.fieldname}`}
              onChange={(e) => applyRowEdit(rowIdx, col.fieldname, e.target.value)}
              className={`countimo-input w-full px-2.5 py-1.5 text-[12.5px] ${
                isNumeric ? "text-right tabular-nums" : ""
              }`}
            />
          );
        },
      });
    });

    if (!readOnly) {
      base.push(
        columnHelper.display({
          id: "__actions",
          header: "",
          cell: (info) => (
            <div className="flex items-center gap-1 justify-end">
              {enableRollCalculator && childFieldNamesRef.current.has("qty") && (
                <button
                  type="button"
                  title="Kalkulator Konversi Roll (KG ↔ Meter)"
                  aria-label="Kalkulator Konversi Roll"
                  data-countimo-action={`roll_calc_${field.fieldname}_${info.row.index}`}
                  onClick={() => {
                    const row = rowsRef.current[info.row.index] ?? {};
                    const currentQty = String(row.qty ?? "").trim();
                    setRollCalc({
                      rowIdx: info.row.index,
                      gramatur: "230",
                      lebarCm: "28.75",
                      beratKg: currentQty || "150",
                      panjangM: "",
                    });
                  }}
                  className="border-0 bg-transparent cursor-pointer p-1 rounded"
                  style={{ color: "var(--text-muted)" }}
                >
                  <Calculator size={14} />
                </button>
              )}
              <button
                type="button"
                aria-label="Hapus baris"
                onClick={() => deleteRow(info.row.index)}
                className="border-0 bg-transparent cursor-pointer p-1"
                style={{ color: "var(--status-danger)" }}
              >
                <Trash2 size={14} />
              </button>
            </div>
          ),
        }),
      );
    }
    return base;
  }, [
    gridColumns,
    childFieldMap,
    readOnly,
    field.fieldname,
    applyRowEdit,
    hydrateItemForRow,
    deleteRow,
    enableRollCalculator,
  ]);

  const table = useReactTable({
    data: rows,
    columns,
    getCoreRowModel: getCoreRowModel(),
  });

  if (field.child_status !== "included" || !childSchema) {
    return (
      <div
        data-countimo-table={field.fieldname}
        className="p-3 rounded-[10px] text-[12px]"
        style={{
          backgroundColor: "var(--bg-subtle)",
          border: "1px dashed var(--border-strong)",
          color: "var(--text-secondary)",
        }}
      >
        <div className="font-semibold mb-0.5">{field.label_id}</div>
        <div>
          Tabel anak <code>{field.options.child_doctype ?? field.fieldname}</code>{" "}
          terdaftar di skema dan dijadwalkan aktif penuh pada ekspansi Fase 1–3.
        </div>
      </div>
    );
  }

  const computedMeters = rollCalc
    ? computeRollLengthMeters(
        Number(rollCalc.gramatur),
        Number(rollCalc.lebarCm),
        Number(rollCalc.beratKg),
      )
    : null;

  const computedKg = rollCalc
    ? computeRollWeightKg(
        Number(rollCalc.gramatur),
        Number(rollCalc.lebarCm),
        Number(rollCalc.panjangM),
      )
    : null;

  return (
    <div
      data-countimo-table={field.fieldname}
      className="rounded-[12px] overflow-hidden"
      style={{ border: "1px solid var(--border-default)" }}
    >
      <div
        className="flex items-center justify-between px-3 py-2"
        style={{
          backgroundColor: "var(--bg-subtle)",
          borderBottom: "1px solid var(--border-hairline)",
        }}
      >
        <span className="font-semibold text-[12.5px]" style={{ color: "var(--text-primary)" }}>
          {field.label_id} ({rows.length} baris)
        </span>
        {!readOnly && (
          <button
            type="button"
            data-countimo-action={`add_row_${field.fieldname}`}
            onClick={() => {
              const seed: Record<string, unknown> = {};
              if (childFieldNames.has("conversion_factor")) seed.conversion_factor = "1";
              if (defaultWarehouse) {
                if (childFieldNames.has("warehouse")) seed.warehouse = defaultWarehouse;
                if (childFieldNames.has("t_warehouse")) seed.t_warehouse = defaultWarehouse;
              }
              if (defaultDeliveryDate) {
                if (childFieldNames.has("delivery_date")) seed.delivery_date = defaultDeliveryDate;
                if (childFieldNames.has("schedule_date")) seed.schedule_date = defaultDeliveryDate;
              }
              onChange([...rows, seed]);
            }}
            className="flex items-center gap-1 px-2.5 py-1 rounded-full border-0 cursor-pointer text-[11px] font-semibold"
            style={{
              backgroundColor: "var(--accent-emerald-soft)",
              color: "var(--accent-emerald)",
            }}
          >
            <Plus size={12} />
            <span>Tambah Baris</span>
          </button>
        )}
      </div>

      {rollCalc && (
        <div
          data-testid="roll-converter-panel"
          className="px-3 py-2.5 text-[12px] space-y-2"
          style={{
            backgroundColor: "var(--bg-subtle)",
            borderBottom: "1px solid var(--border-hairline)",
          }}
        >
          <div className="flex items-center justify-between">
            <span className="font-semibold" style={{ color: "var(--text-primary)" }}>
              Kalkulator Konversi Roll (Baris #{rollCalc.rowIdx + 1})
            </span>
            <button
              type="button"
              onClick={() => setRollCalc(null)}
              className="text-[11px] border-0 bg-transparent cursor-pointer"
              style={{ color: "var(--text-muted)" }}
            >
              Tutup
            </button>
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
            <label className="space-y-0.5">
              <span className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                Gramatur (gsm)
              </span>
              <input
                type="text"
                value={rollCalc.gramatur}
                onChange={(e) => setRollCalc({ ...rollCalc, gramatur: e.target.value })}
                className="countimo-input w-full px-2 py-1 text-[12px] tabular-nums"
              />
            </label>
            <label className="space-y-0.5">
              <span className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                Lebar Roll (cm)
              </span>
              <input
                type="text"
                value={rollCalc.lebarCm}
                onChange={(e) => setRollCalc({ ...rollCalc, lebarCm: e.target.value })}
                className="countimo-input w-full px-2 py-1 text-[12px] tabular-nums"
              />
            </label>
            <label className="space-y-0.5">
              <span className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                Berat (KG)
              </span>
              <input
                type="text"
                value={rollCalc.beratKg}
                onChange={(e) =>
                  setRollCalc({ ...rollCalc, beratKg: e.target.value, panjangM: "" })
                }
                className="countimo-input w-full px-2 py-1 text-[12px] tabular-nums"
              />
            </label>
            <label className="space-y-0.5">
              <span className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                atau Panjang (Meter)
              </span>
              <input
                type="text"
                value={rollCalc.panjangM}
                onChange={(e) =>
                  setRollCalc({ ...rollCalc, panjangM: e.target.value, beratKg: "" })
                }
                className="countimo-input w-full px-2 py-1 text-[12px] tabular-nums"
              />
            </label>
          </div>
          <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5">
            <div className="text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
              {computedMeters !== null ? (
                <>
                  Estimasi Panjang: <strong>{computedMeters.toFixed(1)} meter</strong> (dari{" "}
                  {rollCalc.beratKg} kg)
                </>
              ) : computedKg !== null ? (
                <>
                  Estimasi Berat: <strong>{computedKg.toFixed(2)} kg</strong> (dari{" "}
                  {rollCalc.panjangM} meter)
                </>
              ) : (
                "Isi Gramatur, Lebar, dan Berat (KG) atau Panjang (Meter)."
              )}
            </div>
            <div className="flex items-center gap-1.5">
              {computedKg !== null && (
                <button
                  type="button"
                  onClick={() => {
                    applyRowPatch(rollCalc.rowIdx, { qty: computedKg.toFixed(2) });
                    setRollCalc(null);
                  }}
                  className="px-2.5 py-1 rounded-lg border-0 cursor-pointer text-[11px] font-semibold"
                  style={{ backgroundColor: "var(--brand-primary, #2e6b9e)", color: "var(--cta-primary-fg, #fff)" }}
                >
                  Pakai {computedKg.toFixed(2)} KG ke Qty
                </button>
              )}
              {computedMeters !== null && (
                <button
                  type="button"
                  onClick={() => {
                    applyRowPatch(rollCalc.rowIdx, { qty: computedMeters.toFixed(1) });
                    setRollCalc(null);
                  }}
                  className="px-2.5 py-1 rounded-lg border-0 cursor-pointer text-[11px] font-semibold"
                  style={{ backgroundColor: "var(--accent-emerald)", color: "var(--cta-primary-fg)" }}
                >
                  Pakai {computedMeters.toFixed(1)} Meter ke Qty
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      <div className="overflow-x-auto">
        <table className="w-full border-collapse">
          <thead>
            {table.getHeaderGroups().map((hg) => (
              <tr
                key={hg.id}
                style={{ borderBottom: "1px solid var(--border-hairline)" }}
              >
                <th
                  className="px-2 py-2 text-left uppercase font-semibold"
                  style={{ fontSize: "var(--fs-th)", color: "var(--text-muted)" }}
                >
                  #
                </th>
                {hg.headers.map((header) => (
                  <th
                    key={header.id}
                    className="px-2 py-2 text-left uppercase font-semibold"
                    style={{ fontSize: "var(--fs-th)", color: "var(--text-muted)" }}
                  >
                    {flexRender(header.column.columnDef.header, header.getContext())}
                  </th>
                ))}
              </tr>
            ))}
          </thead>
          <tbody>
            {table.getRowModel().rows.length === 0 ? (
              <tr>
                <td
                  colSpan={columns.length + 1}
                  className="px-3 py-4 text-center text-[12px]"
                  style={{ color: "var(--text-muted)" }}
                >
                  Belum ada baris data. Klik &ldquo;Tambah Baris&rdquo; untuk mengisi.
                </td>
              </tr>
            ) : (
              table.getRowModel().rows.map((row) => (
                <tr
                  key={row.id}
                  style={{ borderBottom: "1px solid var(--border-hairline)" }}
                >
                  <td
                    className="px-2 py-1.5 text-[11px] tabular-nums"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {row.index + 1}
                  </td>
                  {row.getVisibleCells().map((cell) => (
                    <td key={cell.id} className="px-2 py-1.5 min-w-[110px]">
                      {flexRender(cell.column.columnDef.cell, cell.getContext())}
                    </td>
                  ))}
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
