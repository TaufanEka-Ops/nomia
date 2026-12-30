import { useEffect, useState, type ReactNode } from "react";
import { RefreshCw } from "lucide-react";
import { apiClient } from "../../engine/apiClient";
import { cellText, docOptions } from "../domainViewUtils";

export function ErrorBanner({ message }: { message: string | null }) {
  if (!message) return null;
  return (
    <div
      role="alert"
      className="countimo-card p-3 text-[12.5px]"
      style={{ color: "var(--status-danger)", borderColor: "var(--status-danger)" }}
    >
      {message}
    </div>
  );
}

export function PageHeader({
  title,
  subtitle,
  onReload,
  loading = false,
  reloadDisabled = false,
}: {
  title: string;
  subtitle: string;
  onReload?: () => void;
  loading?: boolean;
  reloadDisabled?: boolean;
}) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
          {title}
        </h1>
        <p
          className="m-0 mt-0.5"
          style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}
        >
          {subtitle}
        </p>
      </div>
      {onReload && (
        <button
          type="button"
          onClick={onReload}
          disabled={loading || reloadDisabled}
          className="countimo-btn-secondary inline-flex items-center gap-1.5 h-9 px-3.5 cursor-pointer disabled:opacity-60"
        >
          <RefreshCw size={13} className={loading ? "animate-spin" : undefined} />
          Muat Ulang
        </button>
      )}
    </div>
  );
}

export function PrimaryButton({
  children,
  onClick,
  disabled = false,
}: {
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className="countimo-btn-primary px-3.5 h-9 cursor-pointer disabled:opacity-60"
    >
      {children}
    </button>
  );
}

export function GhostButton({
  children,
  onClick,
  disabled = false,
}: {
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className="px-2.5 py-1 rounded-[8px] text-[11.5px] cursor-pointer disabled:opacity-60"
      style={{
        backgroundColor: "var(--bg-subtle)",
        color: "var(--text-primary)",
        border: "1px solid var(--border-default)",
      }}
    >
      {children}
    </button>
  );
}

export function Field({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <label className="flex flex-col gap-1 text-[12px] min-w-0">
      <span style={{ color: "var(--text-secondary)" }}>{label}</span>
      {children}
    </label>
  );
}

export const inputStyle: React.CSSProperties = {
  backgroundColor: "var(--control-bg)",
  border: "1px solid var(--control-border)",
  color: "var(--text-primary)",
  borderRadius: "10px",
  padding: "6px 11px",
  minHeight: "34px",
  lineHeight: "1.25",
  fontSize: "13px",
  width: "100%",
  minWidth: 0,
};

export function StatCard({
  label,
  value,
  tone,
}: {
  label: string;
  value: string;
  tone?: string;
}) {
  return (
    <div className="countimo-card p-3.5">
      <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
        {label}
      </div>
      <div
        className="font-semibold tabular-nums text-[15px]"
        style={{ color: tone ?? "var(--text-primary)" }}
      >
        {value}
      </div>
    </div>
  );
}

export interface TableColumn {
  key: string;
  label: string;
  render?: (row: Record<string, unknown>) => ReactNode;
}

export function DataTable({
  rows,
  columns,
  emptyText,
  actions,
}: {
  rows: Record<string, unknown>[];
  columns: TableColumn[];
  emptyText: string;
  actions?: (row: Record<string, unknown>) => ReactNode;
}) {
  if (rows.length === 0) {
    return (
      <div className="py-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
        {emptyText}
      </div>
    );
  }
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" style={{ borderCollapse: "collapse" }}>
        <thead>
          <tr style={{ color: "var(--text-muted)", textAlign: "left" }}>
            {columns.map((column) => (
              <th key={column.key} className="py-1.5 pr-3 font-medium whitespace-nowrap">
                {column.label}
              </th>
            ))}
            {actions && <th className="py-1.5 font-medium">Aksi</th>}
          </tr>
        </thead>
        <tbody>
          {rows.map((row, index) => (
            <tr
              key={String(row.name ?? index)}
              style={{ borderTop: "1px solid var(--border-hairline)" }}
            >
              {columns.map((column) => (
                <td key={column.key} className="py-1.5 pr-3 align-top">
                  {column.render ? column.render(row) : cellText(row[column.key])}
                </td>
              ))}
              {actions && (
                <td className="py-1.5 align-top whitespace-nowrap">{actions(row)}</td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function useCompanyOptions() {
  const [companies, setCompanies] = useState<string[]>([]);
  const [company, setCompany] = useState("");

  useEffect(() => {
    let cancelled = false;
    void apiClient
      .listDocs("company")
      .then((res) => {
        if (cancelled) return;
        const names = docOptions(res.items, "company_name").map((option) => option.value);
        setCompanies(names);
        setCompany((prev) => prev || names[0] || "");
      })
      .catch(() => {
        // Daftar perusahaan bersifat best-effort.
      });
    return () => {
      cancelled = true;
    };
  }, []);
  return { companies, company, setCompany };
}

export function TabButtons({
  tabs,
  active,
  onSelect,
}: {
  tabs: { id: string; label: string }[];
  active: string;
  onSelect: (id: string) => void;
}) {
  return (
    <div className="inline-flex flex-wrap gap-1 p-1 rounded-lg bg-gray-100 dark:bg-gray-800 border border-gray-200/70 dark:border-gray-700/60">
      {tabs.map((tab) => (
        <button
          key={tab.id}
          type="button"
          onClick={() => onSelect(tab.id)}
          className={`px-3 py-1.5 rounded-md border-0 text-[12.5px] font-medium cursor-pointer transition-all ${
            active === tab.id
              ? "bg-white dark:bg-gray-900 text-brand-600 dark:text-brand-400 shadow-xs"
              : "bg-transparent text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-white"
          }`}
        >
          {tab.label}
        </button>
      ))}
    </div>
  );
}
