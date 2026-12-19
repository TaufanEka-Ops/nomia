import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { errorMessage, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  PageHeader,
  StatCard,
  TabButtons,
} from "./Phase3Shared";

const TABS = [
  { id: "summary", label: "Ringkasan" },
  { id: "inspections", label: "Inspeksi" },
  { id: "procedures", label: "Prosedur" },
  { id: "goals", label: "Tujuan Mutu" },
];

function mapCount(value: unknown): number {
  if (!value || typeof value !== "object") return 0;
  return Object.values(value as Record<string, unknown>).reduce<number>(
    (sum, entry) => sum + Number(entry ?? 0),
    0,
  );
}

export function Phase3QualityView() {
  const [tab, setTab] = useState("summary");
  const [summary, setSummary] = useState<Record<string, unknown>>({});
  const [procedures, setProcedures] = useState<Record<string, unknown>[]>([]);
  const [inspections, setInspections] = useState<Record<string, unknown>[]>([]);
  const [goals, setGoals] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [summaryRes, procedureRes, inspectionRes, goalRes] = await Promise.all([
        apiClient.phase3.qualitySummary(),
        apiClient.phase3.qualityProcedures(),
        apiClient.listDocs("quality_inspection"),
        apiClient.listDocs("quality_goal"),
      ]);
      setSummary(summaryRes);
      setProcedures(procedureRes.items);
      setInspections(inspectionRes.items);
      setGoals(goalRes.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat data manajemen mutu"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const evaluate = async (name: string) => {
    setBusy(name);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.evaluateQualityInspection(name);
      setNotice(`Inspeksi ${name} dievaluasi: ${String(result.status ?? "Selesai")}.`);
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal mengevaluasi inspeksi"));
    } finally {
      setBusy(null);
    }
  };

  const reviewGoal = async (name: string) => {
    setBusy(name);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.reviewQualityGoal(name, { status: "Passed" });
      setNotice(`Review tujuan ${name} dicatat (${String(result.status ?? "Passed")}).`);
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal meninjau tujuan mutu"));
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="quality">
      <PageHeader
        title="Manajemen Mutu"
        subtitle="Evaluasi inspeksi mutu, prosedur, non-conformance, dan review tujuan mutu."
        onReload={() => void load()}
        loading={loading}
      />
      <TabButtons tabs={TABS} active={tab} onSelect={setTab} />
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}
      {tab === "summary" && (
        <>
          <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
            <StatCard label="Inspeksi" value={formatNumber(mapCount(summary.inspections))} />
            <StatCard
              label="Non-Conformance"
              value={formatNumber(mapCount(summary.non_conformances))}
            />
            <StatCard label="Tindakan Mutu" value={formatNumber(mapCount(summary.actions))} />
            <StatCard label="Tujuan Mutu" value={formatNumber(summary.goals_total)} />
          </div>
          <section className="countimo-card p-4 text-[12.5px]" style={{ color: "var(--text-secondary)" }}>
            Ringkasan dihitung langsung dari dokumen inspeksi, non-conformance, dan tindakan
            korektif/preventif yang tersimpan di server.
          </section>
        </>
      )}
      {tab === "inspections" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="font-semibold text-[13px]">Inspeksi Mutu</div>
          <DataTable
            rows={inspections}
            emptyText={loading ? "Memuat inspeksi..." : "Belum ada inspeksi mutu."}
            columns={[
              { key: "name", label: "Nomor" },
              { key: "item_name", label: "Barang" },
              { key: "status", label: "Status" },
              { key: "report_date", label: "Tanggal" },
            ]}
            actions={(row) => {
              const name = String(row.name ?? "");
              if (!name) return null;
              return (
                <button
                  type="button"
                  onClick={() => void evaluate(name)}
                  disabled={busy !== null}
                  className="px-2.5 py-1 rounded-[8px] text-[11.5px] cursor-pointer disabled:opacity-60"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    border: "1px solid var(--border-default)",
                    color: "var(--text-primary)",
                  }}
                >
                  Evaluasi Pembacaan
                </button>
              );
            }}
          />
        </section>
      )}
      {tab === "procedures" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="font-semibold text-[13px]">Prosedur Mutu</div>
          <DataTable
            rows={procedures}
            emptyText="Belum ada prosedur mutu."
            columns={[
              { key: "name", label: "Kode" },
              { key: "quality_procedure_name", label: "Nama Prosedur" },
              { key: "parent_quality_procedure", label: "Induk" },
              { key: "is_group", label: "Grup" },
            ]}
          />
        </section>
      )}
      {tab === "goals" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="font-semibold text-[13px]">Tujuan Mutu</div>
          <DataTable
            rows={goals}
            emptyText="Belum ada tujuan mutu."
            columns={[
              { key: "name", label: "Kode" },
              { key: "goal", label: "Tujuan" },
              { key: "procedure", label: "Prosedur" },
              { key: "frequency", label: "Frekuensi" },
            ]}
            actions={(row) => {
              const name = String(row.name ?? "");
              if (!name) return null;
              return (
                <button
                  type="button"
                  onClick={() => void reviewGoal(name)}
                  disabled={busy !== null}
                  className="px-2.5 py-1 rounded-[8px] text-[11.5px] cursor-pointer disabled:opacity-60"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    border: "1px solid var(--border-default)",
                    color: "var(--text-primary)",
                  }}
                >
                  Tandai Lulus Review
                </button>
              );
            }}
          />
        </section>
      )}
    </div>
  );
}
