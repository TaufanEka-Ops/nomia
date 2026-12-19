import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { cellText, errorMessage, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  Field,
  GhostButton,
  PageHeader,
  StatCard,
  TabButtons,
  inputStyle,
  useCompanyOptions,
} from "./Phase3Shared";

const TABS = [
  { id: "dashboard", label: "Dashboard" },
  { id: "charts", label: "Dashboard Chart" },
  { id: "cards", label: "Number Card" },
  { id: "onboarding", label: "Onboarding Modul" },
];

function renderStructured(value: unknown) {
  if (value === null || value === undefined) return "—";
  if (typeof value === "object") return JSON.stringify(value);
  return cellText(value);
}

export function Phase3AnalyticsView() {
  const { companies, company, setCompany } = useCompanyOptions();
  const [tab, setTab] = useState("dashboard");
  const [dashboards, setDashboards] = useState<Record<string, unknown>[]>([]);
  const [dashboard, setDashboard] = useState<Record<string, unknown> | null>(null);
  const [charts, setCharts] = useState<Record<string, unknown>[]>([]);
  const [cards, setCards] = useState<Record<string, unknown>[]>([]);
  const [modules, setModules] = useState<Record<string, unknown>[]>([]);
  const [cardValues, setCardValues] = useState<Record<string, Record<string, unknown>>>({});
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [dashRes, chartRes, cardRes, onboardingRes] = await Promise.all([
        apiClient.phase3.listDashboards(),
        apiClient.phase3.listDashboardCharts(),
        apiClient.phase3.listNumberCards(),
        apiClient.phase3.listOnboarding(),
      ]);
      setDashboards(dashRes.items);
      setCharts(chartRes.items);
      setCards(cardRes.items);
      setModules(
        Array.isArray(onboardingRes.items)
          ? (onboardingRes.items as Record<string, unknown>[])
          : [],
      );
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat analitik dan onboarding"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const openDashboard = async (name: string) => {
    if (!name) return;
    setBusy(`dash-${name}`);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.getDashboard(name, company);
      setDashboard(result);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat dashboard"));
    } finally {
      setBusy(null);
    }
  };

  const syncChart = async (name: string) => {
    setBusy(`chart-${name}`);
    setError(null);
    setNotice(null);
    try {
      await apiClient.phase3.syncDashboardChart(name, company);
      setNotice(`Chart ${name} berhasil disinkronkan.`);
    } catch (err) {
      setError(errorMessage(err, "Gagal sinkronisasi chart"));
    } finally {
      setBusy(null);
    }
  };

  const loadCardValue = async (name: string) => {
    setBusy(`card-${name}`);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.numberCardValue(name, company);
      setCardValues((prev) => ({ ...prev, [name]: result }));
    } catch (err) {
      setError(errorMessage(err, "Gagal menghitung number card"));
    } finally {
      setBusy(null);
    }
  };

  const completeStep = async (moduleName: string, stepName: string) => {
    setBusy(`step-${stepName}`);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.completeOnboardingStep(moduleName, stepName);
      setNotice(
        `Langkah selesai (${String(result.completed_steps ?? 0)}/${String(result.total_steps ?? 0)}).`,
      );
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal menandai langkah onboarding"));
    } finally {
      setBusy(null);
    }
  };

  const dashboardCharts = Array.isArray(dashboard?.charts)
    ? (dashboard?.charts as Record<string, unknown>[])
    : [];
  const dashboardCards = Array.isArray(dashboard?.cards)
    ? (dashboard?.cards as Record<string, unknown>[])
    : [];

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="analytics">
      <PageHeader
        title="Dashboard, Chart, Number Card & Onboarding"
        subtitle="Pantau analitik operasional dan selesaikan panduan onboarding modul Bahasa Indonesia."
        onReload={() => void load()}
        loading={loading}
      />
      <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <Field label="Perusahaan (untuk chart & kartu)">
          <input
            list="phase3-analytics-companies"
            value={company}
            onChange={(e) => setCompany(e.target.value)}
            style={inputStyle}
          />
          <datalist id="phase3-analytics-companies">
            {companies.map((name) => (
              <option key={name} value={name} />
            ))}
          </datalist>
        </Field>
        <div className="md:col-span-2 flex items-end">
          <TabButtons tabs={TABS} active={tab} onSelect={setTab} />
        </div>
      </section>
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        <StatCard label="Dashboard" value={formatNumber(dashboards.length)} />
        <StatCard label="Chart" value={formatNumber(charts.length)} />
        <StatCard label="Number Card" value={formatNumber(cards.length)} />
        <StatCard label="Modul Onboarding" value={formatNumber(modules.length)} />
      </div>

      {tab === "dashboard" && (
        <>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">Daftar Dashboard</div>
            <DataTable
              rows={dashboards}
              emptyText="Belum ada dashboard."
              columns={[
                { key: "name", label: "Nama" },
                { key: "dashboard_name", label: "Judul" },
                { key: "module", label: "Modul" },
              ]}
              actions={(row) => {
                const name = String(row.name ?? "");
                return (
                  <GhostButton onClick={() => void openDashboard(name)} disabled={busy !== null}>
                    Buka
                  </GhostButton>
                );
              }}
            />
          </section>
          {dashboard && (
            <section className="countimo-card p-4 space-y-2">
              <div className="font-semibold text-[13px]">
                {String(dashboard.dashboard_name ?? dashboard.name ?? "Dashboard")}
              </div>
              <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
                {formatNumber(dashboardCharts.length)} chart dan{" "}
                {formatNumber(dashboardCards.length)} number card.
              </div>
              {[...dashboardCharts, ...dashboardCards].map((entry, index) => (
                <pre
                  key={String(entry.chart ?? entry.card ?? index)}
                  className="text-[11px] overflow-x-auto m-0 p-2 rounded-[8px]"
                  style={{ backgroundColor: "var(--bg-subtle)" }}
                >
                  {JSON.stringify(entry, null, 2)}
                </pre>
              ))}
            </section>
          )}
        </>
      )}

      {tab === "charts" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="font-semibold text-[13px]">Dashboard Chart</div>
          <DataTable
            rows={charts}
            emptyText="Belum ada dashboard chart."
            columns={[
              { key: "name", label: "Nama" },
              { key: "chart_name", label: "Judul" },
              { key: "chart_type", label: "Tipe" },
              { key: "document_type", label: "DocType" },
            ]}
            actions={(row) => {
              const name = String(row.name ?? "");
              return (
                <GhostButton onClick={() => void syncChart(name)} disabled={busy !== null}>
                  Sinkronkan
                </GhostButton>
              );
            }}
          />
        </section>
      )}

      {tab === "cards" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="font-semibold text-[13px]">Number Card</div>
          <DataTable
            rows={cards}
            emptyText="Belum ada number card."
            columns={[
              { key: "name", label: "Nama" },
              { key: "label", label: "Label" },
              { key: "type", label: "Tipe" },
              { key: "document_type", label: "DocType" },
              {
                key: "value",
                label: "Nilai",
                render: (row) =>
                  renderStructured(cardValues[String(row.name ?? "")]?.value ?? "—"),
              },
            ]}
            actions={(row) => {
              const name = String(row.name ?? "");
              return (
                <GhostButton onClick={() => void loadCardValue(name)} disabled={busy !== null}>
                  Hitung
                </GhostButton>
              );
            }}
          />
        </section>
      )}

      {tab === "onboarding" && (
        <div className="space-y-3">
          {modules.length === 0 ? (
            <section className="countimo-card p-4 text-[12.5px]" style={{ color: "var(--text-muted)" }}>
              {loading ? "Memuat onboarding..." : "Belum ada modul onboarding."}
            </section>
          ) : (
            modules.map((module) => {
              const moduleName = String(module.name ?? "");
              const steps = Array.isArray(module.steps)
                ? (module.steps as Record<string, unknown>[])
                : [];
              return (
                <section key={moduleName} className="countimo-card p-4 space-y-2">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="font-semibold text-[13px]">
                      {String(module.title ?? moduleName)}
                    </div>
                    <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                      {String(module.completed_steps ?? 0)}/{String(module.total_steps ?? steps.length)} langkah
                    </div>
                  </div>
                  <DataTable
                    rows={steps}
                    emptyText="Tidak ada langkah."
                    columns={[
                      { key: "title", label: "Langkah" },
                      { key: "description", label: "Penjelasan" },
                      { key: "is_complete", label: "Selesai" },
                    ]}
                    actions={(step) => {
                      const stepName = String(step.name ?? "");
                      if (Boolean(step.is_complete)) return null;
                      return (
                        <GhostButton
                          onClick={() => void completeStep(moduleName, stepName)}
                          disabled={busy !== null}
                        >
                          Tandai Selesai
                        </GhostButton>
                      );
                    }}
                  />
                </section>
              );
            })
          )}
        </div>
      )}
    </div>
  );
}
