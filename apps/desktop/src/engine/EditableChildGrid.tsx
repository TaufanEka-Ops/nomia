import { useEffect, useMemo, useState } from "react";
import {
  type ColumnDef,
  createColumnHelper,
  flexRender,
  getCoreRowModel,
  useReactTable,
} from "@tanstack/react-table";
import { Plus, Trash2 } from "lucide-react";
import { multiplyDecimal, parseDecimal } from "../components/domainViewUtils";
import { fetchSchema, getSchema } from "./schemaLoader";
import type { UiDoctypeSchema, UiFieldSchema } from "./types";

interface EditableChildGridProps {
  field: UiFieldSchema;
  rows: Record<string, unknown>[];
  readOnly: boolean;
  onChange: (rows: Record<string, unknown>[]) => void;
}

export function EditableChildGrid({
  field,
  rows,
  readOnly,
  onChange,
}: EditableChildGridProps) {
  const [childSchema, setChildSchema] = useState<UiDoctypeSchema | undefined>(() =>
    field.child_schema_slug ? getSchema(field.child_schema_slug) : undefined,
  );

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

  const gridColumns = useMemo(() => {
    if (!childSchema) return [];
    const colFields = childSchema.list_columns.length
      ? childSchema.list_columns
      : childSchema.tabs
          .flatMap((t) => t.sections)
          .flatMap((s) => s.columns)
          .flatMap((c) => c.fields)
          .filter((f) => !f.hidden && !f.is_virtual && f.widget !== "section_break")
          .slice(0, 6);
    return colFields;
  }, [childSchema]);

  const childFieldNames = useMemo(() => {
    if (!childSchema) return new Set<string>();
    const names = new Set<string>(childSchema.list_columns.map((c) => c.fieldname));
    for (const t of childSchema.tabs) {
      for (const s of t.sections) {
        for (const c of s.columns) {
          for (const f of c.fields) {
            names.add(f.fieldname);
          }
        }
      }
    }
    return names;
  }, [childSchema]);

  const applyRowEdit = useMemo(
    () => (rowIdx: number, fieldname: string, nextValue: unknown) => {
      const next = rows.map((r, i) => {
        if (i !== rowIdx) return r;
        const updated: Record<string, unknown> = { ...r, [fieldname]: nextValue };
        if (
          (fieldname === "qty" || fieldname === "rate") &&
          childFieldNames.has("amount")
        ) {
          const qtyStr = String(updated.qty ?? "").trim();
          const rateStr = String(updated.rate ?? "").trim();
          if (parseDecimal(qtyStr) && parseDecimal(rateStr)) {
            const amt = multiplyDecimal(qtyStr, rateStr, 2);
            updated.amount = amt;
            if (childFieldNames.has("base_rate")) updated.base_rate = rateStr;
            if (childFieldNames.has("base_amount")) updated.base_amount = amt;
          }
        }
        return updated;
      });
      onChange(next);
    },
    [rows, onChange, childFieldNames],
  );

  const columnHelper = createColumnHelper<Record<string, unknown>>();
  const columns = useMemo(() => {
    const base: ColumnDef<Record<string, unknown>, unknown>[] = gridColumns.map((col) =>
      columnHelper.accessor((row) => row[col.fieldname], {
        id: col.fieldname,
        header: () => col.label_id,
        cell: (info) => {
          const rowIdx = info.row.index;
          const val = info.getValue();
          const isNumeric = ["Currency", "Float", "Percent", "Int"].includes(
            col.fieldtype,
          );
          if (col.fieldtype === "Check") {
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
          return (
            <input
              type="text"
              value={val == null ? "" : String(val)}
              disabled={readOnly}
              data-countimo-field={`${field.fieldname}.${rowIdx}.${col.fieldname}`}
              onChange={(e) => applyRowEdit(rowIdx, col.fieldname, e.target.value)}
              className={`countimo-input w-full px-2.5 py-1.5 text-[12.5px] ${
                isNumeric ? "text-right tabular-nums" : ""
              }`}
            />
          );
        },
      }),
    );

    if (!readOnly) {
      base.push(
        columnHelper.display({
          id: "__actions",
          header: "",
          cell: (info) => (
            <button
              type="button"
              aria-label="Hapus baris"
              onClick={() => onChange(rows.filter((_, idx) => idx !== info.row.index))}
              className="border-0 bg-transparent cursor-pointer p-1"
              style={{ color: "var(--status-danger)" }}
            >
              <Trash2 size={14} />
            </button>
          ),
        }),
      );
    }
    return base;
  }, [gridColumns, columnHelper, readOnly, rows, onChange, field.fieldname, applyRowEdit]);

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
            onClick={() => onChange([...rows, {}])}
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
                  <td className="px-2 py-1.5 text-[11px] tabular-nums" style={{ color: "var(--text-muted)" }}>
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
