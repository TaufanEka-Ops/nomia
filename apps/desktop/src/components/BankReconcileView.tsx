import { useCallback, useEffect, useMemo, useState } from "react";
import { CheckCircle2, RefreshCw, Scale, Undo2 } from "lucide-react";
import { apiClient } from "../engine/apiClient";
import {
  addDecimal,
  cellText,
  errorMessage,
  formatCurrency,
  formatNumber,
  subtractDecimal,
  toNumber,
} from "./domainViewUtils";

const STATUS_OPTIONS = ["Pending", "Settled", "Unreconciled", "Reconciled", "Cancelled"];

function statusLabel(status: string): string {
  switch (status) {
    case "Reconciled":
      return "Cocok";
    case "Unreconciled":
      return "Belum Cocok";
    case "Settled":
      return "Selesai";
    case "Cancelled":
      return "Dibatalkan";
    case "Pending":
      return "Menunggu";
    default:
      return status || "—";
  }
}

function statusColor(status: string): string {
  if (status === "Reconciled") return "var(--accent-emerald)";
  if (status === "Cancelled") return "var(--status-danger)";
  if (status === "Settled") return "var(--status-warn)";
  return "var(--text-muted)";
}

export function BankReconcileView() {
  const [rows, setRows] = useState<Record<string, unknown>[]>([]);
  const [serverTotal, setServerTotal] = useState(0);
  const [statusFilter, setStatusFilter] = useState("Semua");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [updating, setUpdating] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const pageSize = 200;
      const maxPages = 100;
      let all: Record<string, unknown>[] = [];
      let offset = 0;
      let total = 0;
      for (let page = 0; page < maxPages; page += 1) {
        const res = await apiClient.listDocs("bank_transaction", "", pageSize, offset);
        total = res.total;
        all = all.concat(res.items);
        offset += res.items.length;
        if (res.items.length === 0 || all.length >= total) break;
      }
      setRows(all);
      setServerTotal(total);
    } catch (err) {
      setRows([]);
      setServerTotal(0);
      setError(errorMessage(err, "Gagal memuat transaksi bank"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const filtered = useMemo(
    () =>
      statusFilter === "Semua"
        ? rows
        : rows.filter((row) => String(row.status ?? "") === statusFilter),
    [rows, statusFilter],
  );

  const totals = useMemo(() => {
    const deposit = addDecimal(filtered.map((row) => String(row.deposit ?? "0")));
    const withdrawal = addDecimal(filtered.map((row) => String(row.withdrawal ?? "0")));
    return { deposit, withdrawal, difference: subtractDecimal(deposit, withdrawal) };
  }, [filtered]);

  const toggleMatched = useCallback(
    async (row: Record<string, unknown>) => {
      const name = String(row.name ?? "");
      if (!name) return;
      const nextStatus: "Reconciled" | "Unreconciled" =
        String(row.status ?? "") === "Reconciled" ? "Unreconciled" : "Reconciled";
      setUpdating(name);
      setError(null);
      try {
        const updated = await apiClient.reconcileBankTransaction(name, nextStatus);
        setRows((prev) =>
          prev.map((item) =>
            String(item.name ?? "") === name
              ? { ...item, ...(updated && updated.name ? updated : { status: nextStatus }) }
              : item,
          ),
        );
      } catch (err) {
        setError(errorMessage(err, "Gagal memperbarui status rekonsiliasi"));
      } finally {
        setUpdating(null);
      }
    },
    [],
  );

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="bank_reconcile">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
            Rekonsiliasi Bank
          </h1>
          <p className="m-0 mt-0.5" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
            Cocokkan transaksi bank dengan mutasi kas, lalu pantau selisih setoran dan penarikan.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void load()}
          disabled={loading}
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

      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <div className="countimo-card p-3.5">
          <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
            Total Setoran
          </div>
          <div className="font-semibold tabular-nums text-[15px]" style={{ color: "var(--accent-emerald)" }}>
            {formatCurrency(totals.deposit)}
          </div>
        </div>
        <div className="countimo-card p-3.5">
          <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
            Total Penarikan
          </div>
          <div className="font-semibold tabular-nums text-[15px]" style={{ color: "var(--status-danger)" }}>
            {formatCurrency(totals.withdrawal)}
          </div>
        </div>
        <div className="countimo-card p-3.5">
          <div className="flex items-center gap-1 text-[11px]" style={{ color: "var(--text-muted)" }}>
            <Scale size={11} /> Selisih (Setoran − Penarikan)
          </div>
          <div className="font-semibold tabular-nums text-[15px]" style={{ color: "var(--text-primary)" }}>
            {formatCurrency(totals.difference)}
          </div>
        </div>
      </div>

      {serverTotal > rows.length && (
        <div className="text-[11.5px]" style={{ color: "var(--status-warn)" }}>
          Total di atas hanya menghitung {rows.length} dari {serverTotal} transaksi yang berhasil dimuat.
        </div>
      )}

      <section className="countimo-card p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="font-semibold text-[13px]">Transaksi Bank ({filtered.length})</div>
          <label className="flex items-center gap-1.5 text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
            Status
            <select
              value={statusFilter}
              onChange={(e) => setStatusFilter(e.target.value)}
              className="px-2 py-1 rounded-[8px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              <option value="Semua">Semua</option>
              {STATUS_OPTIONS.map((status) => (
                <option key={status} value={status}>
                  {statusLabel(status)}
                </option>
              ))}
            </select>
          </label>
        </div>

        {error && (
          <div role="alert" className="text-[12.5px]" style={{ color: "var(--status-danger)" }}>
            {error}
          </div>
        )}

        {loading ? (
          <div className="py-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
            Memuat transaksi...
          </div>
        ) : filtered.length === 0 ? (
          <div className="py-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
            Belum ada transaksi bank pada filter ini.
          </div>
        ) : (
          <div className="overflow-auto">
            <table className="w-full border-collapse text-[12px]" data-countimo-table="bank_reconcile">
              <thead>
                <tr style={{ backgroundColor: "var(--bg-subtle)" }}>
                  {["Tanggal", "Rekening", "Keterangan", "Referensi", "Setoran", "Penarikan", "Status", "Aksi"].map(
                    (label) => (
                      <th
                        key={label}
                        className="text-left font-semibold px-2.5 py-1.5 whitespace-nowrap"
                        style={{ color: "var(--text-secondary)", borderBottom: "1px solid var(--border-default)" }}
                      >
                        {label}
                      </th>
                    ),
                  )}
                </tr>
              </thead>
              <tbody>
                {filtered.map((row) => {
                  const name = String(row.name ?? "");
                  const status = String(row.status ?? "");
                  const matched = status === "Reconciled";
                  return (
                    <tr key={name} style={{ borderBottom: "1px solid var(--border-hairline)" }}>
                      <td className="px-2.5 py-1.5 whitespace-nowrap">{cellText(row.date)}</td>
                      <td className="px-2.5 py-1.5">{cellText(row.bank_account)}</td>
                      <td className="px-2.5 py-1.5">{cellText(row.description)}</td>
                      <td className="px-2.5 py-1.5">{cellText(row.reference_number)}</td>
                      <td className="px-2.5 py-1.5 tabular-nums text-right">
                        {toNumber(row.deposit) ? formatNumber(row.deposit) : "—"}
                      </td>
                      <td className="px-2.5 py-1.5 tabular-nums text-right">
                        {toNumber(row.withdrawal) ? formatNumber(row.withdrawal) : "—"}
                      </td>
                      <td className="px-2.5 py-1.5">
                        <span
                          className="px-2 py-0.5 rounded-full text-[10.5px] font-semibold"
                          style={{
                            color: statusColor(status),
                            backgroundColor: "var(--bg-subtle)",
                            border: `1px solid ${statusColor(status)}`,
                          }}
                        >
                          {statusLabel(status)}
                        </span>
                      </td>
                      <td className="px-2.5 py-1.5">
                        <button
                          type="button"
                          onClick={() => void toggleMatched(row)}
                          disabled={updating === name}
                          data-countimo-action={`toggle_match_${name}`}
                          className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[11px] cursor-pointer disabled:opacity-60"
                          style={{
                            backgroundColor: matched ? "var(--bg-subtle)" : "var(--accent-emerald)",
                            color: matched ? "var(--text-primary)" : "#FFFFFF",
                            border: matched ? "1px solid var(--border-default)" : "none",
                          }}
                        >
                          {matched ? <Undo2 size={11} /> : <CheckCircle2 size={11} />}
                          {matched ? "Batalkan Cocok" : "Tandai Cocok"}
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
