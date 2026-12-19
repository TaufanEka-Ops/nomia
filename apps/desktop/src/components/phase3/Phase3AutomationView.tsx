import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { errorMessage, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  Field,
  PageHeader,
  PrimaryButton,
  StatCard,
  inputStyle,
} from "./Phase3Shared";

export function Phase3AutomationView() {
  const [jobs, setJobs] = useState<Record<string, unknown>[]>([]);
  const [pending, setPending] = useState<Record<string, unknown>>({});
  const [workflows, setWorkflows] = useState<Record<string, unknown>[]>([]);
  const [wfSlug, setWfSlug] = useState("sales_order");
  const [wfName, setWfName] = useState("");
  const [wfState, setWfState] = useState<string>("");
  const [transitions, setTransitions] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [jobRes, pendingRes, workflowRes] = await Promise.all([
        apiClient.phase3.listAutomationJobs(),
        apiClient.phase3.listPendingAutomationJobs(),
        apiClient.listDocs("workflow"),
      ]);
      setJobs(jobRes.items);
      setPending(pendingRes);
      setWorkflows(workflowRes.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat otomasi dan workflow"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const drain = async () => {
    setBusy("drain");
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.drainAutomationJobs();
      const succeeded = Number(result.succeeded ?? 0);
      const failed = Number(result.failed ?? 0);
      setNotice(`Drain selesai: ${succeeded} job sukses, ${failed} job gagal.`);
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal menjalankan antrean job"));
    } finally {
      setBusy(null);
    }
  };

  const loadTransitions = async () => {
    if (!wfSlug.trim() || !wfName.trim()) {
      setError("Slug DocType dan nama dokumen wajib diisi untuk memeriksa transisi.");
      return;
    }
    setBusy("transitions");
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.workflowTransitions(
        wfSlug.trim(),
        wfName.trim(),
      );
      const list = Array.isArray(result.transitions)
        ? (result.transitions as Record<string, unknown>[])
        : [];
      setTransitions(list);
      setWfState(String(result.current_state ?? ""));
      if (list.length === 0) {
        setNotice("Tidak ada transisi yang diizinkan untuk Anda pada state saat ini.");
      }
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat transisi workflow"));
    } finally {
      setBusy(null);
    }
  };

  const applyTransition = async (action: string) => {
    setBusy(`apply-${action}`);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.applyWorkflowTransition(
        wfSlug.trim(),
        wfName.trim(),
        action,
      );
      setNotice(
        `Transisi '${action}' diterapkan; state baru: ${String(result.state ?? "-")}.`,
      );
      await loadTransitions();
    } catch (err) {
      setError(errorMessage(err, "Gagal menerapkan transisi workflow"));
    } finally {
      setBusy(null);
    }
  };

  const autoRepeats = Array.isArray(pending.auto_repeats)
    ? (pending.auto_repeats as Record<string, unknown>[])
    : [];
  const dueJobs = jobs.filter((job) => Boolean(job.due));

  return (
    <div
      className="space-y-4 overflow-y-auto h-full pr-1"
      data-countimo-view="automation"
    >
      <PageHeader
        title="Workflow & Otomasi"
        subtitle="Jalankan job terjadwal (Auto Repeat, Assignment, Email/Webhook) dan terapkan transisi workflow."
        onReload={() => void load()}
        loading={loading}
      />
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        <StatCard label="Job Terdaftar" value={formatNumber(jobs.length)} />
        <StatCard label="Job Jatuh Tempo" value={formatNumber(dueJobs.length)} />
        <StatCard label="Auto Repeat Aktif" value={formatNumber(autoRepeats.length)} />
        <StatCard label="Workflow" value={formatNumber(workflows.length)} />
      </div>
      <section className="countimo-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div className="text-[12.5px]" style={{ color: "var(--text-secondary)" }}>
          Jalankan satu siklus drain deterministik atas job yang sudah jatuh tempo.
        </div>
        <PrimaryButton onClick={() => void drain()} disabled={busy !== null}>
          Jalankan Drain
        </PrimaryButton>
      </section>
      <section className="countimo-card p-4 space-y-2">
        <div className="font-semibold text-[13px]">Job Terjadwal</div>
        <DataTable
          rows={jobs}
          emptyText={loading ? "Memuat job..." : "Belum ada job terjadwal."}
          columns={[
            { key: "name", label: "Nama" },
            { key: "method", label: "Method" },
            { key: "frequency", label: "Frekuensi" },
            { key: "due", label: "Jatuh Tempo" },
            { key: "last_execution", label: "Eksekusi Terakhir" },
          ]}
        />
      </section>
      <section className="countimo-card p-4 space-y-3">
        <div className="font-semibold text-[13px]">Transisi Workflow</div>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <Field label="Slug DocType">
            <input
              value={wfSlug}
              onChange={(e) => setWfSlug(e.target.value)}
              placeholder="sales_order"
              style={inputStyle}
            />
          </Field>
          <Field label="Nama Dokumen">
            <input
              value={wfName}
              onChange={(e) => setWfName(e.target.value)}
              placeholder="SO-0001"
              style={inputStyle}
            />
          </Field>
          <div className="flex items-end">
            <PrimaryButton onClick={() => void loadTransitions()} disabled={busy !== null}>
              Periksa Transisi
            </PrimaryButton>
          </div>
        </div>
        {wfState && (
          <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
            State saat ini: <strong>{wfState}</strong>
          </div>
        )}
        {transitions.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {transitions.map((tr) => {
              const action = String(tr.action ?? "");
              return (
                <button
                  key={action || String(tr.next_state ?? "")}
                  type="button"
                  onClick={() => void applyTransition(action)}
                  disabled={busy !== null || !action}
                  className="px-3 py-1.5 rounded-full text-[12px] cursor-pointer disabled:opacity-60"
                  style={{
                    backgroundColor: "var(--accent-emerald-soft)",
                    color: "var(--accent-emerald)",
                    border: "1px solid var(--accent-emerald)",
                  }}
                >
                  {action} → {String(tr.next_state ?? "")}
                </button>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
