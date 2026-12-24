import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { BarChart3, Download, Play, RefreshCw } from "lucide-react";
import { apiClient, type ReportCatalogItem } from "../engine/apiClient";
import {
  addDecimal,
  cellText,
  docOptions,
  errorMessage,
  formatNumber,
  labelForKey,
} from "./domainViewUtils";
import { ErrorBanner, PageHeader, inputStyle } from "./phase3/Phase3Shared";

const SUMMARY_SKIP = new Set(["report", "company", "items", "total"]);

function isNumericKey(key: string): boolean {
  return /(amount|total|debit|credit|balance|qty|cost|rate|percent|profit|income|expense|assets|liabilities|equity)/i.test(
    key,
  );
}

function columnTotal(rows: Record<string, unknown>[], key: string): string | null {
  const values = rows.map((row) => row[key]).filter((value) => value !== null && value !== undefined);
  if (values.length === 0) return null;
  const everyNumeric =
    values.every((value) => typeof value === "number") ||
    (isNumericKey(key) &&
      values.every((value) => typeof value === "number" || /^-?\d+(\.\d+)?$/.test(String(value))));
  if (!everyNumeric) return null;
  return addDecimal(values.map((value) => String(value)));
}

export function ReportViewer() {
  const [catalog, setCatalog] = useState<ReportCatalogItem[]>([]);
  const [companies, setCompanies] = useState<string[]>([]);
  const [reportId, setReportId] = useState("");
  const [company, setCompany] = useState("");
  const [fromDate, setFromDate] = useState("");
  const [toDate, setToDate] = useState("");
  const [result, setResult] = useState<Record<string, unknown> | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const requestSeq = useRef(0);

  useEffect(() => {
    let cancelled = false;
    apiClient
      .listReports()
      .then((res) => {
        if (cancelled) return;
        setCatalog(res.items);
        setReportId((prev) => prev || res.items.find((item) => item.available)?.id || res.items[0]?.id || "");
      })
      .catch((err) => {
        if (!cancelled) setError(errorMessage(err, "Gagal memuat katalog laporan"));
      });
    apiClient
      .listDocs("company")
      .then((res) => {
        if (cancelled) return;
        const names = docOptions(res.items, "company_name").map((option) => option.value);
        setCompanies(names);
        setCompany((prev) => prev || names[0] || "");
      })
      .catch(() => {
        // Company list is best-effort: the field still accepts manual input.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const run = useCallback(async () => {
    if (!reportId) return;
    const seq = ++requestSeq.current;
    setLoading(true);
    setError(null);
    try {
      const res = await apiClient.runReport(reportId, {
        company,
        from_date: fromDate || null,
        to_date: toDate || null,
      });
      if (seq !== requestSeq.current) return;
      setResult(res);
    } catch (err) {
      if (seq !== requestSeq.current) return;
      setResult(null);
      setError(errorMessage(err, "Gagal menjalankan laporan"));
    } finally {
      if (seq === requestSeq.current) setLoading(false);
    }
  }, [reportId, company, fromDate, toDate]);

  const items = useMemo(() => {
    const raw = result?.items;
    return Array.isArray(raw) ? (raw as Record<string, unknown>[]) : [];
  }, [result]);

  const columns = useMemo(() => {
    const seen = new Set<string>();
    const out: string[] = [];
    for (const row of items) {
      for (const key of Object.keys(row)) {
        if (!seen.has(key)) {
          seen.add(key);
          out.push(key);
        }
      }
    }
    return out;
  }, [items]);

  const summary = useMemo(() => {
    if (!result) return [] as Array<[string, unknown]>;
    return Object.entries(result).filter(
      ([key, value]) =>
        !SUMMARY_SKIP.has(key) &&
        (typeof value === "number" ||
          typeof value === "boolean" ||
          (typeof value === "string" && value.trim() !== "")),
    );
  }, [result]);

  const selected = catalog.find((item) => item.id === reportId);

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="report">
      <PageHeader
        title="Laporan Keuangan"
        subtitle="Jalankan laporan dari katalog server, saring per perusahaan dan rentang tanggal."
      />

      <section className="countimo-card p-4 space-y-3">
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-3">
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Laporan</span>
            <select
              value={reportId}
              onChange={(e) => setReportId(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            >
              {catalog.length === 0 && <option value="">Katalog laporan kosong</option>}
              {catalog.map((item) => (
                <option key={item.id} value={item.id} disabled={!item.available}>
                  {item.label}
                  {item.available ? "" : " (belum tersedia)"}
                </option>
              ))}
            </select>
          </label>

          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Perusahaan</span>
            <input
              list="report-company-options"
              value={company}
              onChange={(e) => setCompany(e.target.value)}
              placeholder="Nama perusahaan"
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            />
            <datalist id="report-company-options">
              {companies.map((name) => (
                <option key={name} value={name} />
              ))}
            </datalist>
          </label>

          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Dari Tanggal</span>
            <input
              type="date"
              value={fromDate}
              onChange={(e) => setFromDate(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            />
          </label>

          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Sampai Tanggal</span>
            <input
              type="date"
              value={toDate}
              onChange={(e) => setToDate(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            />
          </label>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => void run()}
            disabled={loading || !reportId}
            className="countimo-btn-primary inline-flex items-center gap-1.5 px-4 h-9 cursor-pointer disabled:opacity-60"
          >
            {loading ? <RefreshCw size={13} className="animate-spin" /> : <Play size={13} />}
            {loading ? "Menjalankan..." : "Jalankan Laporan"}
          </button>
          {selected && (
            <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
              {selected.label} · {selected.id}
            </span>
          )}
        </div>
      </section>

      <ErrorBanner message={error} />

      {!error && !result && (
        <div className="countimo-card p-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
          <BarChart3 size={22} className="mx-auto mb-2 text-brand-500 dark:text-brand-400" />
          Pilih laporan, lalu tekan &ldquo;Jalankan Laporan&rdquo;.
        </div>
      )}

      {result && (
        <section className="countimo-card p-4 space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <span className="font-semibold text-[13.5px]">
                {selected?.label ?? labelForKey(String(result.report ?? reportId))}
              </span>
              <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                {String(result.company ?? company)}
              </span>
            </div>
            {items.length > 0 && (
              <button
                type="button"
                onClick={() => {
                  const escapeCsv = (raw: unknown): string => {
                    const text = String(cellText(raw) ?? "");
                    const safe = /^[=+\-@\t\r]/.test(text) ? `'${text}` : text;
                    return `"${safe.replace(/"/g, '""')}"`;
                  };
                  const header = columns.map((c) => escapeCsv(labelForKey(c))).join(",");
                  const body = items
                    .map((row) => columns.map((c) => escapeCsv(row[c])).join(","))
                    .join("\r\n");
                  const blob = new Blob([`\uFEFF${header}\r\n${body}`], {
                    type: "text/csv;charset=utf-8;",
                  });
                  const url = URL.createObjectURL(blob);
                  const a = document.createElement("a");
                  a.href = url;
                  a.download = `${reportId || "laporan"}-${company || "countimo"}.csv`
                    .replace(/[^a-zA-Z0-9._-]+/g, "_");
                  document.body.appendChild(a);
                  a.click();
                  document.body.removeChild(a);
                  URL.revokeObjectURL(url);
                }}
                className="countimo-btn-secondary inline-flex items-center gap-1.5 h-8 px-3 cursor-pointer"
              >
                <Download size={13} />
                Ekspor CSV
              </button>
            )}
          </div>

          {summary.length > 0 && (
            <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-5 gap-2">
              {summary.map(([key, value]) => (
                <div
                  key={key}
                  className="rounded-[10px] p-2.5"
                  style={{ backgroundColor: "var(--bg-subtle)", border: "1px solid var(--border-hairline)" }}
                >
                  <div className="text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                    {labelForKey(key)}
                  </div>
                  <div className="font-semibold tabular-nums text-[13px]" style={{ color: "var(--text-primary)" }}>
                    {cellText(value)}
                  </div>
                </div>
              ))}
            </div>
          )}

          {items.length === 0 ? (
            <div className="py-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
              Tidak ada baris data untuk filter ini.
            </div>
          ) : (
            <div className="overflow-auto">
              <table className="w-full border-collapse text-[12px]" data-countimo-table="report">
                <thead>
                  <tr style={{ backgroundColor: "var(--bg-subtle)" }}>
                    {columns.map((key) => (
                      <th
                        key={key}
                        className="text-left font-semibold px-2.5 py-1.5 whitespace-nowrap"
                        style={{ color: "var(--text-secondary)", borderBottom: "1px solid var(--border-default)" }}
                      >
                        {labelForKey(key)}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {items.map((row, index) => (
                    <tr key={index} style={{ borderBottom: "1px solid var(--border-hairline)" }}>
                      {columns.map((key) => (
                        <td key={key} className="px-2.5 py-1.5 tabular-nums" style={{ color: "var(--text-primary)" }}>
                          {cellText(row[key])}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
                <tfoot>
                  <tr style={{ backgroundColor: "var(--bg-subtle)" }}>
                    {columns.map((key, index) => {
                      const total = columnTotal(items, key);
                      return (
                        <td
                          key={key}
                          className="px-2.5 py-1.5 font-semibold tabular-nums"
                          style={{ color: "var(--text-primary)" }}
                        >
                          {index === 0 ? "Total" : total === null ? "" : formatNumber(total)}
                        </td>
                      );
                    })}
                  </tr>
                </tfoot>
              </table>
            </div>
          )}
        </section>
      )}
    </div>
  );
}
