import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Factory, RefreshCw } from "lucide-react";
import { apiClient } from "../engine/apiClient";
import {
  addDecimal,
  docOptions,
  errorMessage,
  formatCurrency,
  formatNumber,
  percentDecimal,
  toNumber,
} from "./domainViewUtils";

export function ManufacturingProgressView() {
  const [companies, setCompanies] = useState<string[]>([]);
  const [company, setCompany] = useState("");
  const [fromDate, setFromDate] = useState("");
  const [toDate, setToDate] = useState("");
  const [rows, setRows] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ran, setRan] = useState(false);
  const requestSeq = useRef(0);
  const lastAutoRunCompany = useRef<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    apiClient
      .listDocs("company")
      .then((res) => {
        if (cancelled) return;
        const names = docOptions(res.items, "company_name").map((option) => option.value);
        setCompanies(names);
        setCompany((prev) => prev || names[0] || "");
      })
      .catch(() => {
        // Company list is best-effort.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const run = useCallback(async () => {
    const seq = ++requestSeq.current;
    setLoading(true);
    setError(null);
    try {
      const res = await apiClient.runReport("work_order_progress", {
        company,
        from_date: fromDate || null,
        to_date: toDate || null,
      });
      if (seq !== requestSeq.current) return;
      const raw = res.items;
      setRows(Array.isArray(raw) ? (raw as Record<string, unknown>[]) : []);
      setRan(true);
    } catch (err) {
      if (seq !== requestSeq.current) return;
      setRows([]);
      setRan(true);
      setError(errorMessage(err, "Gagal memuat progres produksi"));
    } finally {
      if (seq === requestSeq.current) setLoading(false);
    }
  }, [company, fromDate, toDate]);

  useEffect(() => {
    if (!company) {
      lastAutoRunCompany.current = null;
      return;
    }
    if (lastAutoRunCompany.current === company) return;
    lastAutoRunCompany.current = company;
    void run();
  }, [company, run]);

  const summary = useMemo(() => {
    const planned = addDecimal(rows.map((row) => String(row.planned_qty ?? "0")));
    const passed = addDecimal(rows.map((row) => String(row.passed_qty ?? "0")));
    const pending = addDecimal(rows.map((row) => String(row.pending_qty ?? "0")));
    const cost = addDecimal(rows.map((row) => String(row.operation_cost ?? "0")));
    return {
      planned,
      passed,
      pending,
      cost,
      percent: percentDecimal(passed, planned, 1),
    };
  }, [rows]);

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="manufacturing">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
            Progres Produksi
          </h1>
          <p className="m-0 mt-0.5" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
            Qty selesai, sisa, dan biaya operasi per Perintah Kerja.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void run()}
          disabled={loading || !company}
          className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] cursor-pointer disabled:opacity-60"
          style={{
            backgroundColor: "var(--bg-surface)",
            border: "1px solid var(--border-default)",
            color: "var(--text-primary)",
          }}
        >
          <RefreshCw size={13} className={loading ? "animate-spin" : undefined} />
          Muat Ulang
        </button>
      </div>

      <section className="countimo-card p-4 space-y-3">
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Perusahaan</span>
            <input
              list="manufacturing-company-options"
              value={company}
              onChange={(e) => setCompany(e.target.value)}
              placeholder="Nama perusahaan"
              className="px-2.5 py-1.5 rounded-[10px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
            <datalist id="manufacturing-company-options">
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
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Sampai Tanggal</span>
            <input
              type="date"
              value={toDate}
              onChange={(e) => setToDate(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
          </label>
        </div>
      </section>

      {error && (
        <div
          role="alert"
          className="countimo-card p-3 text-[12.5px]"
          style={{ color: "var(--status-danger)", borderColor: "var(--status-danger)" }}
        >
          {error}
        </div>
      )}

      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        {[
          { label: "Qty Rencana", value: formatNumber(summary.planned) },
          { label: "Qty Lolos", value: formatNumber(summary.passed) },
          { label: "Qty Sisa", value: formatNumber(summary.pending) },
          { label: "Biaya Operasi", value: formatCurrency(summary.cost) },
        ].map((card) => (
          <div key={card.label} className="countimo-card p-3.5">
            <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
              {card.label}
            </div>
            <div className="font-semibold tabular-nums text-[15px]" style={{ color: "var(--text-primary)" }}>
              {card.value}
            </div>
          </div>
        ))}
      </div>

      <section className="countimo-card p-4 space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2 font-semibold text-[13px]">
            <Factory size={14} style={{ color: "var(--accent-emerald)" }} />
            <span>Perintah Kerja ({rows.length})</span>
          </div>
          <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
            Progres total {formatNumber(summary.percent, 1)}%
          </div>
        </div>

        {loading ? (
          <div className="py-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
            Memuat progres produksi...
          </div>
        ) : rows.length === 0 ? (
          <div className="py-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
            {ran ? "Belum ada Perintah Kerja pada filter ini." : "Menyiapkan data..."}
          </div>
        ) : (
          <div className="space-y-2">
            {rows.map((row) => {
              const percent = Math.max(0, Math.min(100, toNumber(row.progress_percent)));
              const name = String(row.work_order ?? "");
              return (
                <div
                  key={name}
                  data-countimo-row={`wo_${name}`}
                  className="rounded-[10px] p-3"
                  style={{ backgroundColor: "var(--bg-subtle)", border: "1px solid var(--border-hairline)" }}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div>
                      <div className="font-semibold text-[12.5px]">{name}</div>
                      <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                        {String(row.production_item ?? "—")} · {String(row.status ?? "—")}
                      </div>
                    </div>
                    <div className="text-[11.5px] tabular-nums" style={{ color: "var(--text-secondary)" }}>
                      Lolos {formatNumber(row.passed_qty)} / Rencana {formatNumber(row.planned_qty)} · Sisa{" "}
                      {formatNumber(row.pending_qty)}
                    </div>
                  </div>
                  <div
                    className="mt-2 h-2 rounded-full overflow-hidden"
                    style={{ backgroundColor: "var(--bg-muted)" }}
                    role="progressbar"
                    aria-valuenow={Math.round(percent)}
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-label={`Progres ${name}`}
                  >
                    <div
                      className="h-full rounded-full"
                      style={{ width: `${percent}%`, backgroundColor: "var(--accent-emerald)" }}
                    />
                  </div>
                  <div className="mt-1 flex justify-between text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                    <span>{formatNumber(percent, 1)}%</span>
                    <span>Biaya operasi {formatCurrency(row.operation_cost)}</span>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
