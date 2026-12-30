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
  offset?: number;
  pageSize?: number;
  onPageChange?: (nextOffset: number) => void;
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

const rowColumnHelper = createColumnHelper<Record<string, unknown>>();

export function MetadataListView({
  schema,
  rows,
  total,
  loading,
  error,
  searchQuery,
  aiOpen,
  isNarrowViewport,
  offset = 0,
  pageSize = 50,
  onPageChange,
  onSearchChange,
  onRefresh,
  onCreateNew,
  onOpenRow,
  onSwitchToTree,
  onAskAi,
}: MetadataListViewProps) {
  const columnHelper = rowColumnHelper;

  const columns = useMemo(() => {
    const cols = [
      columnHelper.accessor((r) => r.name, {
        id: "name",
        header: () => "NOMOR / ID",
        cell: (info) => (
          <span className="font-medium text-[13.5px] text-brand-500 dark:text-brand-400">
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
      {/* Content Header + Breadcrumb */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <h1 className="m-0 text-[24px] font-semibold tracking-tight text-gray-900 dark:text-white/90">
              {schema.label_id}
            </h1>
            <TermHint
              glossaryKey={schema.glossary_key}
              inlineText={schema.summary_hint_id}
              onAskAi={onAskAi}
            />
          </div>
          <p className="m-0 mt-1 text-[13px] text-gray-500 dark:text-gray-400">
            {schema.summary_hint_id}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          {schema.kind === "tree" && onSwitchToTree && (
            <button
              type="button"
              onClick={onSwitchToTree}
              data-countimo-action={`view_tree_${schema.slug}`}
              className="countimo-btn-secondary inline-flex items-center gap-1.5 h-10 px-3.5 cursor-pointer"
            >
              <FolderTree size={15} className="text-gray-500 dark:text-gray-400" />
              <span>Tampilan Struktur</span>
            </button>
          )}
          <button
            type="button"
            onClick={onRefresh}
            className="countimo-btn-secondary inline-flex items-center gap-1.5 h-10 px-3.5 cursor-pointer"
          >
            <RefreshCw size={14} className={loading ? "animate-spin" : ""} />
            <span>Muat Ulang</span>
          </button>

          <button
            type="button"
            onClick={onCreateNew}
            data-countimo-action={`create_${schema.slug}`}
            className="countimo-btn-primary inline-flex items-center gap-1.5 h-10 px-4 cursor-pointer"
          >
            <Plus size={16} />
            <span>
              {schema.kind === "single"
                ? `Edit ${schema.label_id}`
                : `Buat ${schema.label_id}`}
            </span>
          </button>
        </div>
      </div>

      {/* 4 TailAdmin KPI Strip */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
        {[
          { label: "Total Rekaman", value: total, tone: "text-gray-900 dark:text-white/90" },
          { label: "Status Draf", value: draftCount, tone: "text-amber-600 dark:text-orange-400" },
          { label: "Status Disubmit", value: submittedCount, tone: "text-emerald-600 dark:text-emerald-400" },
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
            tone: "text-brand-500 dark:text-brand-400",
          },
        ].map((kpi) => (
          <div
            key={kpi.label}
            className="nomia-glass-panel rounded-[22px] px-5 py-4"
          >
            <div className="text-[12.5px] font-medium text-gray-500 dark:text-gray-400">
              {kpi.label}
            </div>
            <div className={`tabular-nums font-bold text-[24px] mt-1 tracking-tight ${kpi.tone}`}>
              {kpi.value}
            </div>
          </div>
        ))}
      </div>

      {/* Main Table Card + Right Insight Card */}
      <div className="flex gap-5 flex-1 min-h-0">
        <section className="nomia-glass-panel rounded-[24px] flex-1 flex flex-col min-w-0 overflow-hidden">
          <div className="flex flex-wrap items-center justify-between gap-3 px-5 py-4 border-b border-gray-100 dark:border-gray-800">
            <div className="flex items-center gap-2.5 px-3.5 h-10 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-900 flex-1 max-w-md focus-within:border-brand-500">
              <Search size={15} className="text-gray-400 shrink-0" />
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => onSearchChange(e.target.value)}
                placeholder={`Cari ID atau judul ${schema.label_id}...`}
                className="border-0 outline-none bg-transparent w-full text-[13.5px] text-gray-900 dark:text-white placeholder:text-gray-400"
              />
            </div>

            <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[12px] font-medium bg-gray-100 dark:bg-gray-800 text-gray-600 dark:text-gray-300">
              {schema.module} • {schema.kind}
            </span>
          </div>

          {error && (
            <div
              className="mx-5 mt-3 px-3.5 py-2.5 rounded-lg text-[13px] border border-red-200 dark:border-red-500/30"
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
                    className="border-b border-gray-200 dark:border-gray-800 bg-gray-50/70 dark:bg-white/[0.02]"
                  >
                    {hg.headers.map((header) => (
                      <th
                        key={header.id}
                        className="px-5 py-3 text-left font-medium text-[12px] text-gray-500 dark:text-gray-400 whitespace-nowrap"
                      >
                        {flexRender(header.column.columnDef.header, header.getContext())}
                      </th>
                    ))}
                  </tr>
                ))}
              </thead>
              <tbody className="divide-y divide-gray-100 dark:divide-gray-800">
                {table.getRowModel().rows.length === 0 ? (
                  <tr>
                    <td
                      colSpan={columns.length}
                      className="px-5 py-12 text-center text-[13.5px] text-gray-500 dark:text-gray-400"
                    >
                      {loading
                        ? "Memuat data dari server..."
                        : `Belum ada data ${schema.label_id}. Klik "Buat ${schema.label_id}" untuk menambahkan rekaman baru.`}
                    </td>
                  </tr>
                ) : (
                  table.getRowModel().rows.map((row) => (
                    <tr
                      key={row.id}
                      onClick={() => onOpenRow(String(row.original.name ?? ""))}
                      className="cursor-pointer transition-colors hover:bg-gray-50 dark:hover:bg-white/[0.02]"
                    >
                      {row.getVisibleCells().map((cell) => (
                        <td
                          key={cell.id}
                          className="px-5 py-3.5 text-[13.5px] text-gray-700 dark:text-gray-300 whitespace-nowrap"
                        >
                          {flexRender(cell.column.columnDef.cell, cell.getContext())}
                        </td>
                      ))}
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
          {onPageChange && total > pageSize && (
            <div className="flex flex-wrap items-center justify-between gap-2 px-5 py-3 border-t border-black/[0.06] dark:border-white/[0.08] text-[12px] text-gray-500 dark:text-gray-400">
              <span className="tabular-nums">
                Menampilkan {rows.length === 0 ? 0 : offset + 1}–{Math.min(offset + rows.length, total)} dari {total}
              </span>
              <div className="inline-flex items-center gap-2">
                <button
                  type="button"
                  disabled={offset <= 0 || loading}
                  onClick={() => onPageChange(Math.max(0, offset - pageSize))}
                  className="countimo-btn-secondary h-8 px-3 cursor-pointer disabled:opacity-45"
                >
                  Sebelumnya
                </button>
                <button
                  type="button"
                  disabled={offset + pageSize >= total || loading}
                  onClick={() => onPageChange(offset + pageSize)}
                  className="countimo-btn-secondary h-8 px-3 cursor-pointer disabled:opacity-45"
                >
                  Berikutnya
                </button>
              </div>
            </div>
          )}
        </section>

        {showRightInsight && (
          <aside
            data-testid="right-insight-card"
            className="nomia-glass-panel hidden 2xl:flex rounded-[24px] w-[280px] shrink-0 p-5 flex-col gap-4 overflow-y-auto"
          >
            <h2 className="m-0 font-semibold text-[16px] text-gray-900 dark:text-white/90">
              Ringkasan Skema
            </h2>
            <div className="p-3.5 rounded-xl space-y-2 text-[13px] bg-gray-50 dark:bg-gray-900/60 border border-gray-100 dark:border-gray-800">
              <div className="flex justify-between gap-2">
                <span className="text-gray-500 dark:text-gray-400">Entitas</span>
                <strong className="text-gray-900 dark:text-white text-right">{schema.name}</strong>
              </div>
              <div className="flex justify-between gap-2">
                <span className="text-gray-500 dark:text-gray-400">Subtipe</span>
                <strong className="text-gray-900 dark:text-white">{schema.kind}</strong>
              </div>
              <div className="flex justify-between gap-2">
                <span className="text-gray-500 dark:text-gray-400">Penomoran</span>
                <strong className="text-gray-900 dark:text-white">{schema.autoname.mode}</strong>
              </div>
              {schema.tree_parent_field && (
                <div className="flex justify-between gap-2">
                  <span className="text-gray-500 dark:text-gray-400">Parent</span>
                  <code className="text-[12px] text-brand-500">{schema.tree_parent_field}</code>
                </div>
              )}
            </div>
            <p className="m-0 text-[12.5px] leading-relaxed text-gray-500 dark:text-gray-400">
              Dirender otomatis dari metadata <code className="text-gray-700 dark:text-gray-300">{schema.slug}.json</code> tanpa kode UI manual per DocType.
            </p>
          </aside>
        )}
      </div>
    </div>
  );
}
