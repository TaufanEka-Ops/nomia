import { useMemo } from "react";
import {
  createColumnHelper,
  flexRender,
  getCoreRowModel,
  useReactTable,
} from "@tanstack/react-table";
import { FolderTree, Plus, RefreshCw, Search } from "lucide-react";
import type { UiDoctypeSchema } from "./types";
import { TermHint } from "./TermHint";

interface MetadataListViewProps {
  schema: UiDoctypeSchema;
  rows: Record<string, unknown>[];
  total: number;
  loading: boolean;
  error: string | null;
  searchQuery: string;
  aiOpen: boolean;
  isNarrowViewport: boolean;
  onSearchChange: (q: string) => void;
  onRefresh: () => void;
  onCreateNew: () => void;
  onOpenRow: (docName: string) => void;
  onSwitchToTree?: () => void;
  onAskAi: (topic: string) => void;
}

function docStatusBadge(status: unknown) {
  const num = Number(status ?? 0);
  if (num === 1) {
    return {
      label: "Disubmit",
      bg: "var(--accent-emerald-soft)",
      fg: "var(--accent-emerald)",
    };
  }
  if (num === 2) {
    return {
      label: "Dibatalkan",
      bg: "var(--status-danger-soft)",
      fg: "var(--status-danger)",
    };
  }
  return {
    label: "Draf",
    bg: "var(--status-warn-soft)",
    fg: "var(--status-warn)",
  };
}

export function MetadataListView({
  schema,
  rows,
  total,
  loading,
  error,
  searchQuery,
  aiOpen,
  isNarrowViewport,
  onSearchChange,
  onRefresh,
  onCreateNew,
  onOpenRow,
  onSwitchToTree,
  onAskAi,
}: MetadataListViewProps) {
  const columnHelper = createColumnHelper<Record<string, unknown>>();

  const columns = useMemo(() => {
    const cols = [
      columnHelper.accessor((r) => r.name, {
        id: "name",
        header: () => "NOMOR / ID",
        cell: (info) => (
          <span className="font-semibold text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
            {String(info.getValue() ?? "-")}
          </span>
        ),
      }),
    ];

    if (schema.kind === "submittable") {
      cols.push(
        columnHelper.accessor((r) => r.docstatus, {
          id: "docstatus",
          header: () => "STATUS",
          cell: (info) => {
            const b = docStatusBadge(info.getValue());
            return (
              <span
                className="inline-block px-2.5 py-0.5 rounded-full text-[11px] font-semibold"
                style={{ backgroundColor: b.bg, color: b.fg }}
              >
                {b.label}
              </span>
            );
          },
        }),
      );
    }

    if (schema.kind === "tree") {
      cols.push(
        columnHelper.accessor((r) => r.is_group, {
          id: "is_group",
          header: () => "HIRARKI",
          cell: (info) => (
            <span className="inline-flex items-center gap-1 text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
              <FolderTree size={13} />
              {info.getValue() ? "Grup Induk" : "Item"}
            </span>
          ),
        }),
      );
    }

    for (const lc of schema.list_columns.slice(0, 4)) {
      const isNum = ["Currency", "Float", "Percent", "Int"].includes(lc.fieldtype);
      cols.push(
        columnHelper.accessor((r) => r[lc.fieldname], {
          id: lc.fieldname,
          header: () => (
            <span className="inline-flex items-center gap-1">
              <span>{lc.label_id.toUpperCase()}</span>
              {lc.glossary_key && (
                <TermHint glossaryKey={lc.glossary_key} onAskAi={onAskAi} />
              )}
            </span>
          ),
          cell: (info) => {
            const val = info.getValue();
            if (typeof val === "boolean") {
              return val ? "Ya" : "Tidak";
            }
            return (
              <span className={isNum ? "tabular-nums font-semibold" : ""}>
                {val == null || val === "" ? "—" : String(val)}
              </span>
            );
          },
        }),
      );
    }
    return cols;
  }, [schema, columnHelper, onAskAi]);

  const table = useReactTable({
    data: rows,
    columns,
    getCoreRowModel: getCoreRowModel(),
  });

  const draftCount = rows.filter((r) => Number(r.docstatus ?? 0) === 0).length;
  const submittedCount = rows.filter((r) => Number(r.docstatus ?? 0) === 1).length;
  const showRightInsight = !(aiOpen && isNarrowViewport);

  return (
    <div
      data-countimo-route={`/${schema.area_nav}/${schema.slug}`}
      data-countimo-doctype={schema.slug}
      className="flex flex-col gap-4 h-full min-h-0"
    >
      {/* Content Header + 4 Stat KPI Strip */}
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <h1
              className="m-0 font-semibold"
              style={{
                fontSize: "var(--fs-h1)",
                letterSpacing: "-0.01em",
                color: "var(--text-primary)",
              }}
            >
              {schema.label_id}
            </h1>
            <TermHint
              glossaryKey={schema.glossary_key}
              inlineText={schema.summary_hint_id}
              onAskAi={onAskAi}
            />
          </div>
          <p className="m-0 mt-0.5" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
            {schema.summary_hint_id}
          </p>
        </div>

        <div className="flex items-center gap-2">
          {schema.kind === "tree" && onSwitchToTree && (
            <button
              type="button"
              onClick={onSwitchToTree}
              data-countimo-action={`view_tree_${schema.slug}`}
              className="flex items-center gap-1.5 px-3 py-2 rounded-full cursor-pointer text-[12px] font-medium"
              style={{
                backgroundColor: "var(--bg-surface)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              <FolderTree size={13} />
              <span>Tampilan Pohon</span>
            </button>
          )}
          <button
            type="button"
            onClick={onRefresh}
            className="flex items-center gap-1.5 px-3 py-2 rounded-full cursor-pointer text-[12px] font-medium"
            style={{
              backgroundColor: "var(--bg-surface)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            <RefreshCw size={13} className={loading ? "animate-spin" : ""} />
            <span>Muat Ulang</span>
          </button>

          <button
            type="button"
            onClick={onCreateNew}
            data-countimo-action={`create_${schema.slug}`}
            className="countimo-btn-primary flex items-center gap-1.5 px-4 py-2 border-0 cursor-pointer"
          >
            <Plus size={15} />
            <span>
              {schema.kind === "single"
                ? `Edit ${schema.label_id}`
                : `Buat ${schema.label_id}`}
            </span>
          </button>
        </div>
      </div>

      {/* 4 KPI Strip */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        {[
          { label: "Total Rekaman", value: total },
          { label: "Status Draf", value: draftCount },
          { label: "Status Disubmit", value: submittedCount },
          {
            label: "Kolom Terpetakan",
            value: schema.tabs.reduce(
              (acc, t) =>
                acc +
                t.sections.reduce(
                  (sa, s) => sa + s.columns.reduce((ca, c) => ca + c.fields.length, 0),
                  0,
                ),
              0,
            ),
          },
        ].map((kpi) => (
          <div key={kpi.label} className="countimo-card px-4 py-3">
            <div style={{ fontSize: "var(--fs-hint)", color: "var(--text-muted)" }}>
              {kpi.label}
            </div>
            <div
              className="tabular-nums font-semibold mt-0.5"
              style={{ fontSize: "var(--fs-kpi)", color: "var(--text-primary)" }}
            >
              {kpi.value}
            </div>
          </div>
        ))}
      </div>

      {/* Main Table Card + Right Insight Card */}
      <div className="flex gap-4 flex-1 min-h-0">
        <section className="countimo-card flex-1 flex flex-col min-w-0 overflow-hidden">
          <div
            className="flex items-center justify-between gap-3 px-4 py-3"
            style={{ borderBottom: "1px solid var(--border-hairline)" }}
          >
            <div
              className="flex items-center gap-2 px-3 py-1.5 rounded-[10px] flex-1 max-w-md"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
              }}
            >
              <Search size={14} style={{ color: "var(--text-muted)" }} />
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => onSearchChange(e.target.value)}
                placeholder={`Cari ID atau judul ${schema.label_id}...`}
                className="border-0 outline-none bg-transparent w-full text-[12.5px]"
                style={{ color: "var(--text-primary)" }}
              />
            </div>

            <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
              Modul: {schema.module} • {schema.kind}
            </span>
          </div>

          {error && (
            <div
              className="mx-4 mt-3 px-3 py-2 rounded-[10px] text-[12px]"
              style={{
                backgroundColor: "var(--status-danger-soft)",
                color: "var(--status-danger)",
              }}
            >
              Koneksi server: {error}
            </div>
          )}

          <div className="flex-1 overflow-auto">
            <table className="w-full border-collapse">
              <thead>
                {table.getHeaderGroups().map((hg) => (
                  <tr
                    key={hg.id}
                    style={{ borderBottom: "1px solid var(--border-hairline)" }}
                  >
                    {hg.headers.map((header) => (
                      <th
                        key={header.id}
                        className="px-4 py-2.5 text-left font-semibold uppercase"
                        style={{
                          fontSize: "var(--fs-th)",
                          letterSpacing: "0.06em",
                          color: "var(--text-muted)",
                        }}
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
                      colSpan={columns.length}
                      className="px-4 py-10 text-center text-[12.5px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {loading
                        ? "Memuat data dari server..."
                        : `Belum ada data ${schema.label_id}. Klik "+ Buat ${schema.label_id}" untuk mencoba simpan ke PostgreSQL.`}
                    </td>
                  </tr>
                ) : (
                  table.getRowModel().rows.map((row) => (
                    <tr
                      key={row.id}
                      onClick={() => onOpenRow(String(row.original.name ?? ""))}
                      className="cursor-pointer transition-colors hover:bg-[var(--bg-subtle)]"
                      style={{ borderBottom: "1px solid var(--border-hairline)" }}
                    >
                      {row.getVisibleCells().map((cell) => (
                        <td key={cell.id} className="px-4 py-2.5 text-[12.5px]">
                          {flexRender(cell.column.columnDef.cell, cell.getContext())}
                        </td>
                      ))}
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </section>

        {showRightInsight && (
          <aside
            data-testid="right-insight-card"
            className="countimo-card w-[280px] shrink-0 p-4 flex flex-col gap-3 overflow-y-auto"
          >
            <h2
              className="m-0 font-semibold"
              style={{ fontSize: "var(--fs-h2)", color: "var(--text-primary)" }}
            >
              Ringkasan Skema
            </h2>
            <div
              className="p-3 rounded-[10px] space-y-1.5 text-[12px]"
              style={{ backgroundColor: "var(--bg-subtle)" }}
            >
              <div>
                <span style={{ color: "var(--text-muted)" }}>Entitas: </span>
                <strong>{schema.name}</strong>
              </div>
              <div>
                <span style={{ color: "var(--text-muted)" }}>Subtipe: </span>
                <strong>{schema.kind}</strong>
              </div>
              <div>
                <span style={{ color: "var(--text-muted)" }}>Penomoran: </span>
                <strong>{schema.autoname.mode}</strong>
              </div>
              {schema.tree_parent_field && (
                <div>
                  <span style={{ color: "var(--text-muted)" }}>Parent Pohon: </span>
                  <code>{schema.tree_parent_field}</code>
                </div>
              )}
            </div>
            <p className="m-0 text-[11.5px] leading-relaxed" style={{ color: "var(--text-secondary)" }}>
              Layar ini dirender otomatis 100% dari metadata <code>{schema.slug}.json</code> tanpa
              kode UI manual per DocType.
            </p>
          </aside>
        )}
      </div>
    </div>
  );
}
