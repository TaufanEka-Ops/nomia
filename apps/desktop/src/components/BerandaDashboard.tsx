import { useEffect, useMemo, useState } from "react";
import { motion } from "framer-motion";
import {
  Area,
  AreaChart,
  Bar,
  BarChart,
  CartesianGrid,
  PolarAngleAxis,
  RadialBar,
  RadialBarChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import {
  ArrowRight,
  ArrowUpRight,
  Boxes,
  FileText,
  Layers,
  MoreHorizontal,
  Receipt,
  RefreshCw,
  ShoppingBag,
  Users,
} from "lucide-react";
import { apiClient } from "../engine/apiClient";
import type { UiManifestEntry } from "../engine/types";
import { useTheme } from "../theme/ThemeProvider";
import { PILL_SPRING, TAB_TRANSITION } from "../theme/motion";

interface BerandaDashboardProps {
  manifestCount: number;
  glossaryCount: number;
  manifestItems: UiManifestEntry[];
  serverOnline: boolean | null;
  enabledDashboardTabs?: string[];
  onSelectDoctype: (slug: string) => void;
  onOpenCatalog?: () => void;
}

const MONTH_LABELS = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

interface DashboardStats {
  customersTotal: number | null;
  invoicesTotal: number | null;
  ordersTotal: number | null;
  itemsTotal: number | null;
  items: Record<string, unknown>[];
  recentInvoices: Record<string, unknown>[];
  purchaseInvoices: Record<string, unknown>[];
  loaded: boolean;
}

type BerandaTabId = "summary" | "sales" | "purchase" | "inventory";

interface ExtraDashboardStats {
  purchaseOrdersTotal: number | null;
  suppliersTotal: number | null;
  warehousesTotal: number | null;
  stockEntriesTotal: number | null;
  materialRequestsTotal: number | null;
  stockEntries: Record<string, unknown>[];
  loaded: boolean;
}

const EMPTY_EXTRA_STATS: ExtraDashboardStats = {
  purchaseOrdersTotal: null,
  suppliersTotal: null,
  warehousesTotal: null,
  stockEntriesTotal: null,
  materialRequestsTotal: null,
  stockEntries: [],
  loaded: false,
};

const BERANDA_TABS: ReadonlyArray<{ id: BerandaTabId; label: string }> = [
  { id: "summary", label: "Ringkasan" },
  { id: "sales", label: "Penjualan (Pemasukan)" },
  { id: "purchase", label: "Pembelian (Pengeluaran)" },
  { id: "inventory", label: "Persediaan (Stok)" },
];

function formatRupiahCompact(value: number): string {
  if (!Number.isFinite(value)) return "Rp 0";
  const abs = Math.abs(value);
  if (abs >= 1_000_000_000) return `Rp ${(value / 1_000_000_000).toFixed(1)}M`;
  if (abs >= 1_000_000) return `Rp ${(value / 1_000_000).toFixed(1)}jt`;
  if (abs >= 1_000) return `Rp ${Math.round(value / 1_000)}rb`;
  return `Rp ${Math.round(value).toLocaleString("id-ID")}`;
}

function formatRupiahFull(value: unknown): string {
  const num = Number(value ?? 0);
  if (!Number.isFinite(num)) return "—";
  return `Rp ${num.toLocaleString("id-ID", { maximumFractionDigits: 0 })}`;
}

function formatCount(value: number | null, serverOnline: boolean | null): string {
  if (value != null) return value.toLocaleString("id-ID");
  return serverOnline === false ? "—" : "0";
}

function statusPill(docstatus: unknown) {
  const n = Number(docstatus ?? 0);
  if (n === 1) {
    return {
      label: "Disubmit",
      cls: "bg-[#DCF2E8] text-[#1E7A56] dark:bg-[#62D4A3]/16 dark:text-[#62D4A3]",
    };
  }
  if (n === 2) {
    return {
      label: "Dibatalkan",
      cls: "bg-[#F7DCD9] text-[#C23B32] dark:bg-[#C23B32]/24 dark:text-[#F78C83]",
    };
  }
  return {
    label: "Draf",
    cls: "bg-[#F7E8D4] text-[#9A5B1D] dark:bg-[#9A5B1D]/26 dark:text-[#F2B872]",
  };
}

function DashboardKpiCard({
  label,
  value,
  note,
  icon: Icon,
  onClick,
}: {
  label: string;
  value: string;
  note: string;
  icon: typeof Users;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="nomia-glass-panel text-left rounded-[22px] p-5 md:p-6 hover:border-[#5CA4E4] dark:hover:border-[#7CC4FA]/40 transition-all cursor-pointer"
    >
      <div className="flex items-center justify-center w-11 h-11 rounded-2xl bg-black/[0.06] dark:bg-white/[0.08] text-[#245680] dark:text-[#7CC4FA]">
        <Icon size={20} strokeWidth={1.8} />
      </div>
      <div className="mt-5">
        <span className="text-[13.5px] text-gray-500 dark:text-gray-400">{label}</span>
        <h4 className="m-0 mt-1.5 text-[24px] leading-tight font-bold tracking-tight tabular-nums text-gray-900 dark:text-white/90">
          {value}
        </h4>
        <div className="mt-1.5 text-[12px] text-gray-500 dark:text-gray-400">{note}</div>
      </div>
    </button>
  );
}

function MonthlyBarChartCard({
  title,
  subtitle,
  data,
  dataKey,
  seriesLabel,
  color,
  hasSeries,
  emptyTitle,
  emptyText,
  emptyCtaLabel,
  onEmptyCta,
  gridColor,
  tickColor,
  tooltipBg,
  tooltipBorder,
}: {
  title: string;
  subtitle: string;
  data: Array<{ month: string; penjualan: number; pembelian: number }>;
  dataKey: "penjualan" | "pembelian";
  seriesLabel: string;
  color: string;
  hasSeries: boolean;
  emptyTitle: string;
  emptyText: string;
  emptyCtaLabel: string;
  onEmptyCta: () => void;
  gridColor: string;
  tickColor: string;
  tooltipBg: string;
  tooltipBorder: string;
}) {
  return (
    <div className="nomia-glass-panel rounded-[24px] p-5 md:p-6">
      <div className="mb-4">
        <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
          {title}
        </h3>
        <p className="m-0 mt-0.5 text-[12.5px] text-gray-500 dark:text-gray-400">
          {subtitle}
        </p>
      </div>
      <div className="h-[230px] w-full min-w-0">
        {hasSeries ? (
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={data} margin={{ top: 8, right: 6, left: -12, bottom: 0 }}>
              <CartesianGrid strokeDasharray="3 3" vertical={false} stroke={gridColor} />
              <XAxis
                dataKey="month"
                axisLine={false}
                tickLine={false}
                tick={{ fill: tickColor, fontSize: 12 }}
              />
              <YAxis
                axisLine={false}
                tickLine={false}
                tick={{ fill: tickColor, fontSize: 11.5 }}
                tickFormatter={(v) => formatRupiahCompact(Number(v)).replace("Rp ", "")}
              />
              <Tooltip
                cursor={{ fill: "rgba(127,127,127,0.08)" }}
                contentStyle={{
                  backgroundColor: tooltipBg,
                  border: `1px solid ${tooltipBorder}`,
                  borderRadius: "10px",
                  fontSize: "12.5px",
                  color: "#EDF3F9",
                  boxShadow: "0 4px 12px rgba(16,24,40,0.08)",
                }}
                formatter={(val) => [formatRupiahFull(val), seriesLabel]}
              />
              <Bar dataKey={dataKey} fill={color} radius={[8, 8, 8, 8]} maxBarSize={28} />
            </BarChart>
          </ResponsiveContainer>
        ) : (
          <div className="h-full rounded-2xl border border-dashed border-black/[0.12] dark:border-white/[0.12] bg-black/[0.02] dark:bg-white/[0.025] flex flex-col items-center justify-center text-center px-6">
            <Receipt size={26} className="text-gray-300 dark:text-gray-600 mb-2" />
            <div className="text-[13.5px] font-medium text-gray-700 dark:text-gray-300">
              {emptyTitle}
            </div>
            <p className="m-0 mt-1 text-[12px] text-gray-500 dark:text-gray-400 max-w-xs">
              {emptyText}
            </p>
            <button
              type="button"
              onClick={onEmptyCta}
              className="countimo-btn-primary mt-3 px-3.5 py-1.5 cursor-pointer"
            >
              {emptyCtaLabel}
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

function InvoiceHistoryTableCard({
  title,
  rows,
  partyLabel,
  emptyText,
  onOpenRow,
  onViewAll,
  onReload,
  loading,
}: {
  title: string;
  rows: Record<string, unknown>[];
  partyLabel: string;
  emptyText: string;
  onOpenRow: () => void;
  onViewAll: () => void;
  onReload: () => void;
  loading: boolean;
}) {
  return (
    <div className="nomia-glass-panel rounded-[24px] overflow-hidden">
      <div className="flex items-center justify-between gap-3 px-5 md:px-6 py-4 border-b border-gray-100 dark:border-gray-800">
        <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">{title}</h3>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onReload}
            aria-label={`Muat ulang ${title}`}
            className="w-8 h-8 rounded-lg border-0 bg-transparent text-gray-400 hover:bg-gray-100 hover:text-gray-600 dark:hover:bg-gray-800 dark:hover:text-gray-200 flex items-center justify-center cursor-pointer"
          >
            <RefreshCw size={14} className={loading ? "animate-spin" : ""} />
          </button>
          <button
            type="button"
            onClick={onViewAll}
            className="inline-flex items-center gap-1.5 h-9 px-3 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
          >
            <span>Lihat Semua</span>
            <ArrowRight size={13} />
          </button>
        </div>
      </div>

      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-left">
          <thead>
            <tr className="border-b border-gray-100 dark:border-gray-800 bg-gray-50/70 dark:bg-white/[0.02]">
              <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                No. Faktur
              </th>
              <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                {partyLabel}
              </th>
              <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                Tanggal
              </th>
              <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400 text-right">
                Total
              </th>
              <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400 text-right">
                Status
              </th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-100 dark:divide-gray-800">
            {rows.length === 0 ? (
              <tr>
                <td
                  colSpan={5}
                  className="py-10 px-5 text-center text-[13px] text-gray-500 dark:text-gray-400"
                >
                  {emptyText}
                </td>
              </tr>
            ) : (
              rows.slice(0, 6).map((row, idx) => {
                const pill = statusPill(row.docstatus);
                const id = String(row.name ?? `DOC-${idx + 1}`);
                const party =
                  row.customer_name ??
                  row.customer ??
                  row.supplier_name ??
                  row.supplier ??
                  "—";
                return (
                  <tr
                    key={id}
                    onClick={onOpenRow}
                    className="hover:bg-gray-50 dark:hover:bg-white/[0.02] cursor-pointer transition-colors"
                  >
                    <td className="py-3.5 px-5 text-[13.5px] font-medium text-brand-500 dark:text-brand-400 whitespace-nowrap">
                      {id}
                    </td>
                    <td className="py-3.5 px-4 text-[13.5px] text-gray-700 dark:text-gray-300 whitespace-nowrap">
                      {String(party)}
                    </td>
                    <td className="py-3.5 px-4 text-[13px] text-gray-500 dark:text-gray-400 whitespace-nowrap tabular-nums">
                      {String(row.posting_date ?? "—")}
                    </td>
                    <td className="py-3.5 px-4 text-[13.5px] font-medium text-gray-900 dark:text-white/90 text-right whitespace-nowrap tabular-nums">
                      {formatRupiahFull(row.grand_total)}
                    </td>
                    <td className="py-3.5 px-5 text-right whitespace-nowrap">
                      <span
                        className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium ${pill.cls}`}
                      >
                        {pill.label}
                      </span>
                    </td>
                  </tr>
                );
              })
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}

export function BerandaDashboard({
  manifestCount,
  glossaryCount,
  manifestItems,
  serverOnline,
  enabledDashboardTabs,
  onSelectDoctype,
  onOpenCatalog,
}: BerandaDashboardProps) {
  const { theme } = useTheme();
  const isDark = theme === "dark";
  const visibleTabs = useMemo(() => {
    if (!enabledDashboardTabs || enabledDashboardTabs.length === 0) {
      return BERANDA_TABS;
    }
    const allowed = new Set(["ringkasan", ...enabledDashboardTabs]);
    return BERANDA_TABS.filter((tab) => {
      const blueprintId: Record<BerandaTabId, string> = {
        summary: "ringkasan",
        sales: "penjualan",
        purchase: "pembelian",
        inventory: "persediaan",
      };
      return allowed.has(blueprintId[tab.id]);
    });
  }, [enabledDashboardTabs]);
  const [dashboardTab, setDashboardTab] = useState<BerandaTabId>("summary");
  useEffect(() => {
    if (!visibleTabs.some((tab) => tab.id === dashboardTab)) {
      setDashboardTab("summary");
    }
  }, [visibleTabs, dashboardTab]);
  const [chartTab, setChartTab] = useState<"overview" | "sales" | "purchase">("overview");
  const [refreshTick, setRefreshTick] = useState(0);
  const [loading, setLoading] = useState(false);
  const [extraLoading, setExtraLoading] = useState(false);
  const [extraStats, setExtraStats] = useState<ExtraDashboardStats>(EMPTY_EXTRA_STATS);
  const [stats, setStats] = useState<DashboardStats>({
    customersTotal: null,
    invoicesTotal: null,
    ordersTotal: null,
    itemsTotal: null,
    items: [],
    recentInvoices: [],
    purchaseInvoices: [],
    loaded: false,
  });

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    void Promise.allSettled([
      apiClient.listDocs("customer", ""),
      apiClient.listDocs("sales_invoice", ""),
      apiClient.listDocs("sales_order", ""),
      apiClient.listDocs("item", ""),
      apiClient.listDocs("purchase_invoice", ""),
    ])
      .then(([custRes, siRes, soRes, itemRes, piRes]) => {
        if (cancelled) return;
        setStats({
          customersTotal: custRes.status === "fulfilled" ? custRes.value.total : null,
          invoicesTotal: siRes.status === "fulfilled" ? siRes.value.total : null,
          ordersTotal: soRes.status === "fulfilled" ? soRes.value.total : null,
          itemsTotal: itemRes.status === "fulfilled" ? itemRes.value.total : null,
          items: itemRes.status === "fulfilled" ? itemRes.value.items : [],
          recentInvoices: siRes.status === "fulfilled" ? siRes.value.items : [],
          purchaseInvoices: piRes.status === "fulfilled" ? piRes.value.items : [],
          loaded: true,
        });
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [refreshTick]);

  // Extra module data is lazy-loaded only when Pembelian or Persediaan is opened,
  // then cached until the user explicitly reloads the dashboard.
  useEffect(() => {
    if (dashboardTab === "summary" || dashboardTab === "sales") return;
    if (extraStats.loaded) return;
    let cancelled = false;
    setExtraLoading(true);
    void Promise.allSettled([
      apiClient.listDocs("purchase_order", ""),
      apiClient.listDocs("supplier", ""),
      apiClient.listDocs("warehouse", ""),
      apiClient.listDocs("stock_entry", ""),
      apiClient.listDocs("material_request", ""),
    ])
      .then(([poRes, supRes, whRes, seRes, mrRes]) => {
        if (cancelled) return;
        setExtraStats({
          purchaseOrdersTotal: poRes.status === "fulfilled" ? poRes.value.total : null,
          suppliersTotal: supRes.status === "fulfilled" ? supRes.value.total : null,
          warehousesTotal: whRes.status === "fulfilled" ? whRes.value.total : null,
          stockEntriesTotal: seRes.status === "fulfilled" ? seRes.value.total : null,
          materialRequestsTotal: mrRes.status === "fulfilled" ? mrRes.value.total : null,
          stockEntries: seRes.status === "fulfilled" ? seRes.value.items : [],
          loaded: true,
        });
      })
      .finally(() => {
        if (!cancelled) setExtraLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [dashboardTab, extraStats.loaded, refreshTick]);

  const reloadDashboard = () => {
    setExtraStats(EMPTY_EXTRA_STATS);
    setRefreshTick((t) => t + 1);
  };

  const {
    monthlyData,
    submittedCount,
    draftCount,
    totalRevenue,
    collectionPct,
    hasRealSeries,
    hasSalesSeries,
    hasPurchaseSeries,
    purchaseTotal,
    purchaseSubmittedCount,
  } = useMemo(() => {
      const salesByMonth = Array<number>(12).fill(0);
      const purchaseByMonth = Array<number>(12).fill(0);
      let submitted = 0;
      let draft = 0;
      let revenue = 0;
      let buyTotal = 0;
      let buySubmitted = 0;

      for (const inv of stats.recentInvoices) {
        const ds = Number(inv.docstatus ?? 0);
        if (ds === 1) submitted += 1;
        else if (ds === 0) draft += 1;
        const amt = Number(inv.grand_total ?? inv.base_grand_total ?? 0);
        if (Number.isFinite(amt) && ds !== 2) revenue += amt;
        const rawDate = String(inv.posting_date ?? inv.creation ?? "");
        const m = rawDate.match(/^\d{4}-(\d{2})/);
        if (m) {
          const idx = Number(m[1]) - 1;
          if (idx >= 0 && idx < 12) salesByMonth[idx] += Number.isFinite(amt) ? amt : 0;
        }
      }

      for (const pi of stats.purchaseInvoices) {
        const ds = Number(pi.docstatus ?? 0);
        if (ds === 2) continue;
        if (ds === 1) buySubmitted += 1;
        const amt = Number(pi.grand_total ?? pi.base_grand_total ?? 0);
        if (Number.isFinite(amt)) buyTotal += amt;
        const rawDate = String(pi.posting_date ?? pi.creation ?? "");
        const m = rawDate.match(/^\d{4}-(\d{2})/);
        if (m) {
          const idx = Number(m[1]) - 1;
          if (idx >= 0 && idx < 12) purchaseByMonth[idx] += Number.isFinite(amt) ? amt : 0;
        }
      }

      const salesHasSeries = salesByMonth.some((v) => v > 0);
      const purchaseHasSeries = purchaseByMonth.some((v) => v > 0);
      const real = salesHasSeries || purchaseHasSeries;
      const data = MONTH_LABELS.map((month, i) => ({
        month,
        penjualan: Math.round(salesByMonth[i]),
        pembelian: Math.round(purchaseByMonth[i]),
      }));

      const denom = submitted + draft;
      const pct = denom > 0 ? Math.round((submitted / denom) * 1000) / 10 : 0;

      return {
        monthlyData: data,
        submittedCount: submitted,
        draftCount: draft,
        totalRevenue: revenue,
        collectionPct: pct,
        hasRealSeries: real,
        hasSalesSeries: salesHasSeries,
        hasPurchaseSeries: purchaseHasSeries,
        purchaseTotal: buyTotal,
        purchaseSubmittedCount: buySubmitted,
      };
    }, [stats.recentInvoices, stats.purchaseInvoices]);

  const radialData = [{ name: "Rasio", value: collectionPct, fill: "#7CC4FA" }];

  const gridColor = isDark ? "rgba(255,255,255,0.08)" : "rgba(19,32,48,0.07)";
  const tickColor = isDark ? "#92A5B8" : "#526478";
  const tooltipBg = "rgba(17, 28, 42, 0.95)";
  const tooltipBorder = "rgba(124, 196, 250, 0.18)";

  const quickShortcuts = useMemo(() => {
    const preferred = [
      { slug: "sales_invoice", label: "Faktur Penjualan", desc: "Catat & posting tagihan", icon: Receipt },
      { slug: "sales_order", label: "Pesanan Penjualan", desc: "Order dari pelanggan", icon: FileText },
      { slug: "purchase_invoice", label: "Faktur Pembelian", desc: "Tagihan pemasok (AP)", icon: ShoppingBag },
      { slug: "item", label: "Barang & Stok", desc: "Master produk & jasa", icon: Boxes },
      { slug: "customer", label: "Pelanggan", desc: "Direktori mitra bisnis", icon: Users },
      { slug: "journal_entry", label: "Jurnal Umum", desc: "Buku besar akuntansi", icon: Layers },
    ];
    return preferred.filter((p) => manifestItems.some((m) => m.slug === p.slug));
  }, [manifestItems]);

  return (
    <div className="space-y-6 pb-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div
          role="tablist"
          aria-label="Tab Dashboard Beranda"
          className="nomia-glass-panel inline-flex flex-wrap items-center gap-1 p-1 rounded-full"
        >
          {visibleTabs.map((tab) => {
            const active = dashboardTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                aria-selected={active}
                onClick={() => setDashboardTab(tab.id)}
                className={`relative px-4 py-1.5 rounded-full border-0 text-[12.5px] font-medium cursor-pointer transition-colors ${
                  active
                    ? "text-[#F5F9FD] dark:text-[#0D1622]"
                    : "bg-transparent text-gray-600 dark:text-gray-300 hover:text-gray-900 dark:hover:text-white"
                }`}
              >
                {active && (
                  <motion.span
                    layoutId="nomia-beranda-tab-pill"
                    transition={PILL_SPRING}
                    aria-hidden="true"
                    className="absolute inset-0 rounded-full bg-[#182B40] dark:bg-[#7CC4FA] shadow-xs pointer-events-none"
                  />
                )}
                <span className="relative z-10">{tab.label}</span>
              </button>
            );
          })}
        </div>
        <button
          type="button"
          aria-label="Muat ulang data Beranda"
          onClick={reloadDashboard}
          className="countimo-btn-secondary inline-flex items-center gap-1.5 h-9 px-4 cursor-pointer"
        >
          <RefreshCw size={14} className={loading || extraLoading ? "animate-spin" : ""} />
          <span>Muat Ulang</span>
        </button>
      </div>

      <motion.div
        key={dashboardTab}
        initial={{ opacity: 0, x: 10 }}
        animate={{ opacity: 1, x: 0 }}
        transition={TAB_TRANSITION}
        className="space-y-4 md:space-y-5"
      >
      {dashboardTab === "summary" && (
        <>
      {/* Top 12-col Nomia Glass Dashboard Grid */}
      <div className="grid grid-cols-12 gap-4 md:gap-5">
        {/* Left 7 columns: KPI pair + Monthly Sales Bar Chart */}
        <div className="col-span-12 xl:col-span-7 space-y-4 md:space-y-5">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 md:gap-5">
            {/* KPI 1: Customers (Frosted Light Glass) */}
            <button
              type="button"
              onClick={() => onSelectDoctype("customer")}
              className="nomia-glass-panel text-left rounded-[24px] p-5 md:p-6 hover:border-[#5CA4E4] dark:hover:border-[#7CC4FA]/40 transition-all cursor-pointer"
            >
              <div className="flex items-center justify-center w-11 h-11 rounded-2xl bg-black/[0.06] dark:bg-white/[0.08] text-[#245680] dark:text-[#7CC4FA]">
                <Users size={20} strokeWidth={1.8} />
              </div>
              <div className="flex items-end justify-between mt-5 gap-3">
                <div>
                  <span className="text-[13.5px] text-gray-500 dark:text-gray-400">
                    Pelanggan
                  </span>
                  <h4 className="m-0 mt-1 text-[34px] leading-tight font-medium tracking-[-0.03em] tabular-nums text-gray-900 dark:text-white/95">
                    {stats.customersTotal != null
                      ? stats.customersTotal.toLocaleString("id-ID")
                      : serverOnline === false
                        ? "—"
                        : "0"}
                  </h4>
                </div>
                <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11.5px] font-semibold bg-[#DCEBFA] text-[#1D4567] dark:bg-[#7CC4FA]/18 dark:text-[#7CC4FA]">
                  <ArrowUpRight size={13} />
                  Aktif
                </span>
              </div>
            </button>

            {/* KPI 2: Sales Orders / Invoices (Sky-to-Pearl Light / Deep Cerulean Dark Highlight Card) */}
            <button
              type="button"
              onClick={() => onSelectDoctype("sales_order")}
              className="nomia-glass-gradient text-left rounded-[24px] p-5 md:p-6 hover:brightness-[0.98] dark:hover:brightness-[1.06] transition-all cursor-pointer"
            >
              <div className="flex items-center justify-center w-11 h-11 rounded-2xl bg-white/60 dark:bg-[#7CC4FA]/18 text-[#142230] dark:text-[#9FD4FC]">
                <Boxes size={20} strokeWidth={1.8} />
              </div>
              <div className="flex items-end justify-between mt-5 gap-3">
                <div>
                  <span className="text-[13.5px] font-medium text-[#1A2835]/80 dark:text-[#C5DCF0]">
                    Pesanan Penjualan
                  </span>
                  <h4 className="m-0 mt-1 text-[34px] leading-tight font-medium tracking-[-0.03em] tabular-nums text-[#121920] dark:text-[#EDF4FB]">
                    {stats.ordersTotal != null
                      ? stats.ordersTotal.toLocaleString("id-ID")
                      : serverOnline === false
                        ? "—"
                        : "0"}
                  </h4>
                </div>
                <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11.5px] font-semibold bg-white/65 dark:bg-[#7CC4FA]/20 text-[#1D4567] dark:text-[#CBE6FC] border border-white/60 dark:border-[#7CC4FA]/30">
                  {stats.itemsTotal != null ? `${stats.itemsTotal} item` : `${manifestCount} tipe`}
                </span>
              </div>
            </button>
          </div>

          {/* Monthly Sales Bar Chart Card */}
          <div className="nomia-glass-panel rounded-[24px] p-5 md:p-6">
            <div className="flex items-center justify-between gap-2 mb-4">
              <div>
                <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
                  Penjualan Bulanan
                </h3>
                <p className="m-0 mt-0.5 text-[12.5px] text-gray-500 dark:text-gray-400">
                  Akumulasi nilai faktur penjualan per bulan tahun berjalan
                </p>
              </div>
              <button
                type="button"
                onClick={() => setRefreshTick((t) => t + 1)}
                title="Muat ulang metrik"
                className="w-8 h-8 rounded-lg border-0 bg-transparent text-gray-400 hover:bg-gray-100 hover:text-gray-600 dark:hover:bg-gray-800 dark:hover:text-gray-200 flex items-center justify-center cursor-pointer"
              >
                <RefreshCw size={15} className={loading ? "animate-spin" : ""} />
              </button>
            </div>

            <div className="h-[230px] w-full min-w-0">
              {hasRealSeries ? (
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart data={monthlyData} margin={{ top: 8, right: 6, left: -12, bottom: 0 }}>
                    <CartesianGrid strokeDasharray="3 3" vertical={false} stroke={gridColor} />
                    <XAxis
                      dataKey="month"
                      axisLine={false}
                      tickLine={false}
                      tick={{ fill: tickColor, fontSize: 12 }}
                    />
                    <YAxis
                      axisLine={false}
                      tickLine={false}
                      tick={{ fill: tickColor, fontSize: 11.5 }}
                      tickFormatter={(v) => formatRupiahCompact(Number(v)).replace("Rp ", "")}
                    />
                    <Tooltip
                      cursor={{ fill: isDark ? "rgba(255,255,255,0.04)" : "rgba(46,107,158,0.06)" }}
                      contentStyle={{
                        backgroundColor: tooltipBg,
                        border: `1px solid ${tooltipBorder}`,
                        borderRadius: "10px",
                        fontSize: "12.5px",
                        color: "#EDF3F9",
                        boxShadow: "0 4px 12px rgba(16,24,40,0.08)",
                      }}
                      formatter={(val) => [formatRupiahFull(val), "Penjualan"]}
                    />
                    <Bar
                      dataKey="penjualan"
                      fill={isDark ? "#7CC4FA" : "#2E6B9E"}
                      radius={[8, 8, 8, 8]}
                      maxBarSize={24}
                    />
                  </BarChart>
                </ResponsiveContainer>
              ) : (
                <div className="h-full rounded-2xl border border-dashed border-black/[0.12] dark:border-white/[0.12] bg-black/[0.02] dark:bg-white/[0.025] flex flex-col items-center justify-center text-center px-6">
                  <Receipt size={26} className="text-gray-300 dark:text-gray-600 mb-2" />
                  <div className="text-[13.5px] font-medium text-gray-700 dark:text-gray-300">
                    Belum ada transaksi faktur penjualan
                  </div>
                  <p className="m-0 mt-1 text-[12px] text-gray-500 dark:text-gray-400 max-w-xs">
                    Grafik batang otomatis terisi setelah Anda membuat dan mem-posting Faktur Penjualan.
                  </p>
                  <button
                    type="button"
                    onClick={() => onSelectDoctype("sales_invoice")}
                    className="countimo-btn-primary mt-3 px-3.5 py-1.5 cursor-pointer"
                  >
                    Buka Faktur Penjualan
                  </button>
                </div>
              )}
            </div>
          </div>
        </div>

        {/* Right 5 columns: Signature Deep Fjord Slate-Glass Focal Gauge Card */}
        <div className="col-span-12 xl:col-span-5">
          <div className="nomia-glass-dark rounded-[24px] flex flex-col h-full overflow-hidden">
            <div className="p-5 md:p-6 flex-1 flex flex-col">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <h3 className="m-0 text-[18px] font-semibold text-[#EDF3F9]">
                    Rasio Penyelesaian Faktur
                  </h3>
                  <p className="m-0 mt-1 text-[13px] text-[#9EB0C2]">
                    Persentase faktur penjualan berstatus Disubmit
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => onSelectDoctype("sales_invoice")}
                  aria-label="Lihat semua faktur"
                  className="w-8 h-8 rounded-full border border-white/15 bg-white/10 text-[#EDF3F9] hover:bg-white/20 flex items-center justify-center cursor-pointer"
                >
                  <MoreHorizontal size={18} />
                </button>
              </div>

              <div className="relative h-[200px] w-full flex items-center justify-center mt-2">
                <ResponsiveContainer width="100%" height="100%">
                  <RadialBarChart
                    cx="50%"
                    cy="72%"
                    innerRadius="72%"
                    outerRadius="98%"
                    barSize={16}
                    data={radialData}
                    startAngle={180}
                    endAngle={0}
                  >
                    <PolarAngleAxis
                      type="number"
                      domain={[0, 100]}
                      angleAxisId={0}
                      tick={false}
                    />
                    <RadialBar
                      background={{ fill: "rgba(255,255,255,0.12)" }}
                      dataKey="value"
                      cornerRadius={12}
                    />
                  </RadialBarChart>
                </ResponsiveContainer>

                <div className="absolute inset-x-0 bottom-[26px] flex flex-col items-center pointer-events-none">
                  <span className="text-[36px] font-medium tracking-tight tabular-nums text-[#EDF3F9]">
                    {collectionPct.toFixed(1)}%
                  </span>
                  <span className="mt-1 inline-flex items-center px-3 py-0.5 rounded-full text-[11.5px] font-semibold bg-[#7CC4FA]/18 text-[#7CC4FA] border border-[#7CC4FA]/30">
                    {stats.invoicesTotal ?? 0} total faktur
                  </span>
                </div>
              </div>

              <p className="m-0 mt-auto pt-2 text-center text-[13px] text-[#9EB0C2] leading-relaxed">
                {totalRevenue > 0
                  ? `Total nilai penjualan tercatat ${formatRupiahFull(totalRevenue)} pada faktur yang dimuat.`
                  : `Belum ada transaksi bulan ini. Klik tombol di bawah untuk mencatat penjualan pertama. ${glossaryCount} istilah bisnis tersedia di kamus.`}
              </p>
            </div>

            {/* Bottom 3-column dark glass summary band */}
            <div className="grid grid-cols-3 divide-x divide-white/10 bg-white/[0.06] border-t border-white/10 py-4 px-2 text-center">
              <div>
                <div className="text-[11.5px] text-[#9EB0C2] mb-1">
                  Disubmit
                </div>
                <div className="text-[16px] font-semibold tabular-nums text-[#EDF3F9]">
                  {submittedCount}
                </div>
              </div>
              <div>
                <div className="text-[11.5px] text-[#9EB0C2] mb-1">
                  Draf
                </div>
                <div className="text-[16px] font-semibold tabular-nums text-[#EDF3F9]">
                  {draftCount}
                </div>
              </div>
              <div>
                <div className="text-[11.5px] text-[#9EB0C2] mb-1">
                  Total Omzet
                </div>
                <div className="text-[15px] font-semibold tabular-nums text-[#7CC4FA]">
                  {formatRupiahCompact(totalRevenue)}
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Middle Row: Statistics Dual-Series Area Chart */}
      <div className="nomia-glass-panel rounded-[24px] p-5 md:p-6">
        <div className="flex flex-wrap items-center justify-between gap-4 mb-5">
          <div>
            <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
              Statistik Arus Transaksi
            </h3>
            <p className="m-0 mt-0.5 text-[13px] text-gray-500 dark:text-gray-400">
              Perbandingan faktur penjualan &amp; faktur pembelian sepanjang tahun
            </p>
          </div>

          <div className="inline-flex items-center p-1 rounded-lg bg-gray-100 dark:bg-gray-800/80 border border-gray-200/70 dark:border-gray-700/60">
            {(
              [
                { id: "overview", label: "Ringkasan" },
                { id: "sales", label: "Penjualan" },
                { id: "purchase", label: "Pembelian" },
              ] as const
            ).map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => setChartTab(t.id)}
                className={`px-3 py-1.5 rounded-md border-0 text-[12.5px] font-medium cursor-pointer transition-all ${
                  chartTab === t.id
                    ? "bg-white dark:bg-gray-900 text-gray-900 dark:text-white shadow-xs"
                    : "bg-transparent text-gray-500 dark:text-gray-400 hover:text-gray-800 dark:hover:text-gray-200"
                }`}
              >
                {t.label}
              </button>
            ))}
          </div>
        </div>

        <div className="h-[250px] w-full min-w-0">
          <ResponsiveContainer width="100%" height="100%">
            <AreaChart data={monthlyData} margin={{ top: 8, right: 20, left: -8, bottom: 0 }}>
              <defs>
                <linearGradient id="countimoSalesGrad" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor={isDark ? "#7CC4FA" : "#2E6B9E"} stopOpacity={0.32} />
                  <stop offset="100%" stopColor={isDark ? "#7CC4FA" : "#2E6B9E"} stopOpacity={0} />
                </linearGradient>
                <linearGradient id="countimoPurchaseGrad" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor={isDark ? "#F0B775" : "#C88A4B"} stopOpacity={0.28} />
                  <stop offset="100%" stopColor={isDark ? "#F0B775" : "#C88A4B"} stopOpacity={0} />
                </linearGradient>
              </defs>
              <CartesianGrid strokeDasharray="3 3" vertical={false} stroke={gridColor} />
              <XAxis
                dataKey="month"
                axisLine={false}
                tickLine={false}
                tick={{ fill: tickColor, fontSize: 12 }}
              />
              <YAxis
                axisLine={false}
                tickLine={false}
                tick={{ fill: tickColor, fontSize: 11.5 }}
                tickFormatter={(v) => formatRupiahCompact(Number(v)).replace("Rp ", "")}
              />
              <Tooltip
                contentStyle={{
                  backgroundColor: tooltipBg,
                  border: `1px solid ${tooltipBorder}`,
                  borderRadius: "10px",
                  fontSize: "12.5px",
                  color: "#EDF3F9",
                  boxShadow: "0 4px 12px rgba(16,24,40,0.08)",
                }}
                formatter={(val, name) => [
                  formatRupiahFull(val),
                  name === "penjualan" ? "Penjualan" : "Pembelian",
                ]}
              />
              {(chartTab === "overview" || chartTab === "sales") && (
                <Area
                  type="monotone"
                  dataKey="penjualan"
                  stroke={isDark ? "#7CC4FA" : "#2E6B9E"}
                  strokeWidth={2.2}
                  fill="url(#countimoSalesGrad)"
                />
              )}
              {(chartTab === "overview" || chartTab === "purchase") && (
                <Area
                  type="monotone"
                  dataKey="pembelian"
                  stroke={isDark ? "#F0B775" : "#C88A4B"}
                  strokeWidth={2}
                  fill="url(#countimoPurchaseGrad)"
                />
              )}
            </AreaChart>
          </ResponsiveContainer>
        </div>
      </div>

      {/* Bottom Row: Recent Invoices Table + Quick Module Access */}
      <div className="grid grid-cols-12 gap-4 md:gap-5">
        <div className="nomia-glass-panel col-span-12 xl:col-span-8 rounded-[24px] overflow-hidden">
          <div className="flex items-center justify-between gap-3 px-5 md:px-6 py-4 border-b border-gray-100 dark:border-gray-800">
            <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
              Faktur Penjualan Terbaru
            </h3>
            <button
              type="button"
              onClick={() => onSelectDoctype("sales_invoice")}
              className="inline-flex items-center gap-1.5 h-9 px-3 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
            >
              <span>Lihat Semua</span>
              <ArrowRight size={13} />
            </button>
          </div>

          <div className="overflow-x-auto">
            <table className="w-full border-collapse text-left">
              <thead>
                <tr className="border-b border-gray-100 dark:border-gray-800 bg-gray-50/70 dark:bg-white/[0.02]">
                  <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                    No. Faktur
                  </th>
                  <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                    Pelanggan
                  </th>
                  <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                    Tanggal
                  </th>
                  <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400 text-right">
                    Total
                  </th>
                  <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400 text-right">
                    Status
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-100 dark:divide-gray-800">
                {stats.recentInvoices.length === 0 ? (
                  <tr>
                    <td
                      colSpan={5}
                      className="py-10 px-5 text-center text-[13px] text-gray-500 dark:text-gray-400"
                    >
                      {serverOnline === false
                        ? "Server belum terhubung. Jalankan server Nomia untuk memuat faktur terbaru."
                        : "Belum ada faktur penjualan. Klik \"Lihat Semua\" untuk membuat faktur pertama."}
                    </td>
                  </tr>
                ) : (
                  stats.recentInvoices.slice(0, 6).map((inv, idx) => {
                    const pill = statusPill(inv.docstatus);
                    const id = String(inv.name ?? `INV-${idx + 1}`);
                    return (
                      <tr
                        key={id}
                        onClick={() => onSelectDoctype("sales_invoice")}
                        className="hover:bg-gray-50 dark:hover:bg-white/[0.02] cursor-pointer transition-colors"
                      >
                        <td className="py-3.5 px-5 text-[13.5px] font-medium text-brand-500 dark:text-brand-400 whitespace-nowrap">
                          {id}
                        </td>
                        <td className="py-3.5 px-4 text-[13.5px] text-gray-700 dark:text-gray-300 whitespace-nowrap">
                          {String(inv.customer_name ?? inv.customer ?? "—")}
                        </td>
                        <td className="py-3.5 px-4 text-[13px] text-gray-500 dark:text-gray-400 whitespace-nowrap tabular-nums">
                          {String(inv.posting_date ?? "—")}
                        </td>
                        <td className="py-3.5 px-4 text-[13.5px] font-medium text-gray-900 dark:text-white/90 text-right whitespace-nowrap tabular-nums">
                          {formatRupiahFull(inv.grand_total)}
                        </td>
                        <td className="py-3.5 px-5 text-right whitespace-nowrap">
                          <span
                            className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium ${pill.cls}`}
                          >
                            {pill.label}
                          </span>
                        </td>
                      </tr>
                    );
                  })
                )}
              </tbody>
            </table>
          </div>
        </div>

        {/* Right: Quick Module Shortcuts */}
        <div className="nomia-glass-panel col-span-12 xl:col-span-4 rounded-[24px] p-5 md:p-6 flex flex-col">
          <div className="flex items-center justify-between gap-2 mb-4">
            <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
              Akses Cepat
            </h3>
            {onOpenCatalog && (
              <button
                type="button"
                onClick={onOpenCatalog}
                className="border-0 bg-transparent text-[12.5px] font-medium text-brand-500 hover:text-brand-600 dark:text-brand-400 cursor-pointer"
              >
                Semua ({manifestCount})
              </button>
            )}
          </div>

          <div className="space-y-2 flex-1">
            {quickShortcuts.map((item) => {
              const Icon = item.icon;
              return (
                <button
                  key={item.slug}
                  type="button"
                  onClick={() => onSelectDoctype(item.slug)}
                  className="w-full flex items-center justify-between gap-3 p-3 rounded-xl border border-gray-100 dark:border-gray-800 bg-gray-50/60 dark:bg-white/[0.02] hover:border-brand-200 hover:bg-brand-50/40 dark:hover:border-brand-500/30 dark:hover:bg-brand-500/10 cursor-pointer transition-colors text-left"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <div className="w-9 h-9 rounded-lg bg-white dark:bg-gray-800 border border-gray-200/80 dark:border-gray-700 flex items-center justify-center text-gray-600 dark:text-gray-300 shrink-0">
                      <Icon size={17} />
                    </div>
                    <div className="min-w-0">
                      <div className="text-[13.5px] font-medium text-gray-900 dark:text-white truncate">
                        {item.label}
                      </div>
                      <div className="text-[12px] text-gray-500 dark:text-gray-400 truncate">
                        {item.desc}
                      </div>
                    </div>
                  </div>
                  <ArrowRight size={15} className="text-gray-400 shrink-0" />
                </button>
              );
            })}
          </div>
        </div>
      </div>
        </>
      )}

      {dashboardTab === "sales" && (
        <div className="space-y-4 md:space-y-6">
          <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4 md:gap-6">
            <DashboardKpiCard
              label="Total Penjualan"
              value={formatRupiahFull(totalRevenue)}
              note="Akumulasi nilai faktur penjualan"
              icon={Receipt}
              onClick={() => onSelectDoctype("sales_invoice")}
            />
            <DashboardKpiCard
              label="Faktur Lunas / Disubmit"
              value={formatCount(submittedCount, serverOnline)}
              note={`${stats.invoicesTotal ?? 0} total faktur tercatat`}
              icon={FileText}
              onClick={() => onSelectDoctype("sales_invoice")}
            />
            <DashboardKpiCard
              label="Pesanan Berjalan (SO)"
              value={formatCount(stats.ordersTotal, serverOnline)}
              note="Pesanan penjualan pelanggan"
              icon={ShoppingBag}
              onClick={() => onSelectDoctype("sales_order")}
            />
            <DashboardKpiCard
              label="Pelanggan Aktif"
              value={formatCount(stats.customersTotal, serverOnline)}
              note="Direktori pelanggan bisnis"
              icon={Users}
              onClick={() => onSelectDoctype("customer")}
            />
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => onSelectDoctype("sales_invoice")}
              className="countimo-btn-primary px-4 py-2 cursor-pointer"
            >
              Buat Faktur Penjualan
            </button>
            <button
              type="button"
              onClick={() => onSelectDoctype("sales_order")}
              className="inline-flex items-center gap-1.5 h-9 px-4 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
            >
              Buat Pesanan Penjualan
            </button>
          </div>

          <MonthlyBarChartCard
            title="Grafik Penjualan Bulanan"
            subtitle="Nilai faktur penjualan per bulan tahun berjalan"
            data={monthlyData}
            dataKey="penjualan"
            seriesLabel="Penjualan"
            color={isDark ? "#7CC4FA" : "#2E6B9E"}
            hasSeries={hasSalesSeries}
            emptyTitle="Belum ada transaksi bulan ini"
            emptyText="Klik tombol di bawah untuk mencatat penjualan pertama."
            emptyCtaLabel="Mulai catat penjualan"
            onEmptyCta={() => onSelectDoctype("sales_invoice")}
            gridColor={gridColor}
            tickColor={tickColor}
            tooltipBg={tooltipBg}
            tooltipBorder={tooltipBorder}
          />

          <InvoiceHistoryTableCard
            title="Faktur Penjualan Terbaru"
            rows={stats.recentInvoices}
            partyLabel="Pelanggan"
            emptyText={
              serverOnline === false
                ? "Server belum terhubung. Jalankan server Nomia untuk memuat faktur terbaru."
                : "Belum ada faktur penjualan. Klik \"Buat Faktur Penjualan\" untuk mencatat penjualan pertama."
            }
            onOpenRow={() => onSelectDoctype("sales_invoice")}
            onViewAll={() => onSelectDoctype("sales_invoice")}
            onReload={reloadDashboard}
            loading={loading}
          />
        </div>
      )}

      {dashboardTab === "purchase" && (
        <div className="space-y-4 md:space-y-6">
          <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4 md:gap-6">
            <DashboardKpiCard
              label="Total Pembelian"
              value={formatRupiahFull(purchaseTotal)}
              note="Akumulasi nilai faktur pembelian"
              icon={ShoppingBag}
              onClick={() => onSelectDoctype("purchase_invoice")}
            />
            <DashboardKpiCard
              label="Faktur Beli Disubmit"
              value={formatCount(purchaseSubmittedCount, serverOnline)}
              note={`${stats.purchaseInvoices.length} faktur pembelian dimuat`}
              icon={FileText}
              onClick={() => onSelectDoctype("purchase_invoice")}
            />
            <DashboardKpiCard
              label="Pesanan Beli (PO)"
              value={formatCount(extraStats.purchaseOrdersTotal, serverOnline)}
              note="Pesanan pembelian ke pemasok"
              icon={Boxes}
              onClick={() => onSelectDoctype("purchase_order")}
            />
            <DashboardKpiCard
              label="Pemasok Aktif"
              value={formatCount(extraStats.suppliersTotal, serverOnline)}
              note="Direktori pemasok bisnis"
              icon={Users}
              onClick={() => onSelectDoctype("supplier")}
            />
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => onSelectDoctype("purchase_order")}
              className="inline-flex items-center gap-1.5 h-9 px-4 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
            >
              Buat Pesanan Pembelian
            </button>
            <button
              type="button"
              onClick={() => onSelectDoctype("purchase_invoice")}
              className="countimo-btn-primary px-4 py-2 cursor-pointer"
            >
              Buat Faktur Pembelian
            </button>
          </div>

          <MonthlyBarChartCard
            title="Pengeluaran Pembelian Bulanan"
            subtitle="Nilai faktur pembelian per bulan tahun berjalan"
            data={monthlyData}
            dataKey="pembelian"
            seriesLabel="Pembelian"
            color={isDark ? "#F0B775" : "#C88A4B"}
            hasSeries={hasPurchaseSeries}
            emptyTitle="Belum ada transaksi pembelian bulan ini"
            emptyText="Klik tombol di bawah untuk mencatat pembelian pertama."
            emptyCtaLabel="Mulai catat pembelian"
            onEmptyCta={() => onSelectDoctype("purchase_invoice")}
            gridColor={gridColor}
            tickColor={tickColor}
            tooltipBg={tooltipBg}
            tooltipBorder={tooltipBorder}
          />

          <InvoiceHistoryTableCard
            title="Faktur Pembelian Terbaru"
            rows={stats.purchaseInvoices}
            partyLabel="Pemasok"
            emptyText={
              serverOnline === false
                ? "Server belum terhubung. Jalankan server Nomia untuk memuat faktur pembelian terbaru."
                : "Belum ada faktur pembelian. Klik \"Buat Faktur Pembelian\" untuk mencatat pembelian pertama."
            }
            onOpenRow={() => onSelectDoctype("purchase_invoice")}
            onViewAll={() => onSelectDoctype("purchase_invoice")}
            onReload={reloadDashboard}
            loading={loading || extraLoading}
          />
        </div>
      )}

      {dashboardTab === "inventory" && (
        <div className="space-y-4 md:space-y-6">
          <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4 md:gap-6">
            <DashboardKpiCard
              label="Total Master Barang"
              value={formatCount(stats.itemsTotal, serverOnline)}
              note="Barang dan jasa yang terdaftar"
              icon={Boxes}
              onClick={() => onSelectDoctype("item")}
            />
            <DashboardKpiCard
              label="Jumlah Gudang"
              value={formatCount(extraStats.warehousesTotal, serverOnline)}
              note="Lokasi penyimpanan stok"
              icon={Layers}
              onClick={() => onSelectDoctype("warehouse")}
            />
            <DashboardKpiCard
              label="Mutasi Stok Terbaru"
              value={formatCount(extraStats.stockEntriesTotal, serverOnline)}
              note="Transaksi keluar-masuk stok"
              icon={RefreshCw}
              onClick={() => onSelectDoctype("stock_entry")}
            />
            <DashboardKpiCard
              label="Permintaan Material"
              value={formatCount(extraStats.materialRequestsTotal, serverOnline)}
              note="Permintaan barang untuk operasional"
              icon={FileText}
              onClick={() => onSelectDoctype("material_request")}
            />
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => onSelectDoctype("item")}
              className="countimo-btn-primary px-4 py-2 cursor-pointer"
            >
              Tambah Barang
            </button>
            <button
              type="button"
              onClick={() => onSelectDoctype("stock_entry")}
              className="inline-flex items-center gap-1.5 h-9 px-4 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
            >
              Catat Mutasi Stok
            </button>
          </div>

          <div className="nomia-glass-panel rounded-[24px] overflow-hidden">
            <div className="flex items-center justify-between gap-3 px-5 md:px-6 py-4 border-b border-gray-100 dark:border-gray-800">
              <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
                Daftar Barang Terbaru / Status Stok
              </h3>
              <button
                type="button"
                onClick={() => onSelectDoctype("item")}
                className="inline-flex items-center gap-1.5 h-9 px-3 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
              >
                <span>Lihat Semua</span>
                <ArrowRight size={13} />
              </button>
            </div>
            <div className="overflow-x-auto">
              <table className="w-full border-collapse text-left">
                <thead>
                  <tr className="border-b border-gray-100 dark:border-gray-800 bg-gray-50/70 dark:bg-white/[0.02]">
                    <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Nama Barang
                    </th>
                    <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Kode
                    </th>
                    <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Kelompok
                    </th>
                    <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Satuan
                    </th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-gray-100 dark:divide-gray-800">
                  {stats.items.length === 0 ? (
                    <tr>
                      <td
                        colSpan={4}
                        className="py-10 px-5 text-center text-[13px] text-gray-500 dark:text-gray-400"
                      >
                        {serverOnline === false
                          ? "Server belum terhubung. Jalankan server Nomia untuk memuat daftar barang."
                          : "Belum ada data barang. Klik \"Tambah Barang\" untuk menambahkan barang pertama."}
                      </td>
                    </tr>
                  ) : (
                    stats.items.slice(0, 6).map((item, idx) => {
                      const id = String(item.name ?? item.item_code ?? `ITEM-${idx + 1}`);
                      return (
                        <tr
                          key={id}
                          onClick={() => onSelectDoctype("item")}
                          className="hover:bg-gray-50 dark:hover:bg-white/[0.02] cursor-pointer transition-colors"
                        >
                          <td className="py-3.5 px-5 text-[13.5px] font-medium text-gray-900 dark:text-white/90 whitespace-nowrap">
                            {String(item.item_name ?? item.item_code ?? id)}
                          </td>
                          <td className="py-3.5 px-4 text-[13px] text-brand-500 dark:text-brand-400 whitespace-nowrap">
                            {String(item.item_code ?? id)}
                          </td>
                          <td className="py-3.5 px-4 text-[13px] text-gray-600 dark:text-gray-300 whitespace-nowrap">
                            {String(item.item_group ?? "—")}
                          </td>
                          <td className="py-3.5 px-5 text-[13px] text-gray-600 dark:text-gray-300 whitespace-nowrap">
                            {String(item.stock_uom ?? item.uom ?? "—")}
                          </td>
                        </tr>
                      );
                    })
                  )}
                </tbody>
              </table>
            </div>
          </div>

          <div className="nomia-glass-panel rounded-[24px] overflow-hidden">
            <div className="flex items-center justify-between gap-3 px-5 md:px-6 py-4 border-b border-gray-100 dark:border-gray-800">
              <h3 className="m-0 text-[18px] font-semibold text-gray-900 dark:text-white/90">
                Riwayat Mutasi Stok Terbaru
              </h3>
              <button
                type="button"
                onClick={() => onSelectDoctype("stock_entry")}
                className="inline-flex items-center gap-1.5 h-9 px-3 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-[12.5px] font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700 cursor-pointer"
              >
                <span>Lihat Semua</span>
                <ArrowRight size={13} />
              </button>
            </div>
            <div className="overflow-x-auto">
              <table className="w-full border-collapse text-left">
                <thead>
                  <tr className="border-b border-gray-100 dark:border-gray-800 bg-gray-50/70 dark:bg-white/[0.02]">
                    <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      No. Mutasi
                    </th>
                    <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Tanggal
                    </th>
                    <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Jenis
                    </th>
                    <th className="py-3 px-4 text-[12px] font-medium text-gray-500 dark:text-gray-400">
                      Gudang
                    </th>
                    <th className="py-3 px-5 text-[12px] font-medium text-gray-500 dark:text-gray-400 text-right">
                      Jumlah
                    </th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-gray-100 dark:divide-gray-800">
                  {extraStats.stockEntries.length === 0 ? (
                    <tr>
                      <td
                        colSpan={5}
                        className="py-10 px-5 text-center text-[13px] text-gray-500 dark:text-gray-400"
                      >
                        {serverOnline === false
                          ? "Server belum terhubung. Jalankan server Nomia untuk memuat mutasi stok terbaru."
                          : "Belum ada mutasi stok. Klik \"Catat Mutasi Stok\" untuk mencatat pergerakan stok pertama."}
                      </td>
                    </tr>
                  ) : (
                    extraStats.stockEntries.slice(0, 6).map((entry, idx) => {
                      const id = String(entry.name ?? `SE-${idx + 1}`);
                      return (
                        <tr
                          key={id}
                          onClick={() => onSelectDoctype("stock_entry")}
                          className="hover:bg-gray-50 dark:hover:bg-white/[0.02] cursor-pointer transition-colors"
                        >
                          <td className="py-3.5 px-5 text-[13.5px] font-medium text-brand-500 dark:text-brand-400 whitespace-nowrap">
                            {id}
                          </td>
                          <td className="py-3.5 px-4 text-[13px] text-gray-500 dark:text-gray-400 whitespace-nowrap tabular-nums">
                            {String(entry.posting_date ?? "—")}
                          </td>
                          <td className="py-3.5 px-4 text-[13px] text-gray-600 dark:text-gray-300 whitespace-nowrap">
                            {String(entry.stock_entry_type ?? "—")}
                          </td>
                          <td className="py-3.5 px-4 text-[13px] text-gray-600 dark:text-gray-300 whitespace-nowrap">
                            {String(entry.to_warehouse ?? entry.from_warehouse ?? "—")}
                          </td>
                          <td className="py-3.5 px-5 text-[13px] font-medium text-gray-900 dark:text-white/90 text-right whitespace-nowrap tabular-nums">
                            {String(entry.total_qty ?? "—")}
                          </td>
                        </tr>
                      );
                    })
                  )}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      )}
      </motion.div>
    </div>
  );
}
