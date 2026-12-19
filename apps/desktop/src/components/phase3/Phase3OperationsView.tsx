import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { errorMessage, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  Field,
  PageHeader,
  PrimaryButton,
  TabButtons,
  inputStyle,
  useCompanyOptions,
} from "./Phase3Shared";

const TABS = [
  { id: "crm", label: "CRM" },
  { id: "projects", label: "Proyek" },
  { id: "timesheet", label: "Timesheet" },
  { id: "maintenance", label: "Pemeliharaan" },
];

export function Phase3OperationsView() {
  const { companies, company, setCompany } = useCompanyOptions();
  const [tab, setTab] = useState("crm");
  const [leads, setLeads] = useState<Record<string, unknown>[]>([]);
  const [opportunities, setOpportunities] = useState<Record<string, unknown>[]>([]);
  const [projects, setProjects] = useState<Record<string, unknown>[]>([]);
  const [timesheets, setTimesheets] = useState<Record<string, unknown>[]>([]);
  const [issues, setIssues] = useState<Record<string, unknown>[]>([]);
  const [visits, setVisits] = useState<Record<string, unknown>[]>([]);
  const [projectReport, setProjectReport] = useState<Record<string, unknown>[]>([]);
  const [timesheetReport, setTimesheetReport] = useState<Record<string, unknown>[]>([]);
  const [sourceLead, setSourceLead] = useState("");
  const [sourceIssue, setSourceIssue] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [leadRes, oppRes, projectRes, timesheetRes, issueRes, visitRes] =
        await Promise.all([
          apiClient.listDocs("lead"),
          apiClient.listDocs("opportunity"),
          apiClient.listDocs("project"),
          apiClient.listDocs("timesheet"),
          apiClient.listDocs("issue"),
          apiClient.listDocs("maintenance_visit"),
        ]);
      setLeads(leadRes.items);
      setOpportunities(oppRes.items);
      setProjects(projectRes.items);
      setTimesheets(timesheetRes.items);
      setIssues(issueRes.items);
      setVisits(visitRes.items);
      if (company.trim()) {
        const [projReport, tsReport] = await Promise.all([
          apiClient.runReport("project_summary", { company: company.trim() }),
          apiClient.runReport("daily_timesheet_summary", { company: company.trim() }),
        ]);
        setProjectReport(
          Array.isArray(projReport.items)
            ? (projReport.items as Record<string, unknown>[])
            : [],
        );
        setTimesheetReport(
          Array.isArray(tsReport.items)
            ? (tsReport.items as Record<string, unknown>[])
            : [],
        );
      }
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat data operasional"));
    } finally {
      setLoading(false);
    }
  }, [company]);

  useEffect(() => {
    void load();
  }, [load]);

  const convertLead = async () => {
    if (!company.trim() || !sourceLead.trim()) {
      setError("Perusahaan dan nomor Lead wajib diisi.");
      return;
    }
    setError(null);
    setNotice(null);
    try {
      await apiClient.phase3.mapDocument("make_opportunity_from_lead", {
        company: company.trim(),
        source_name: sourceLead.trim(),
      });
      setNotice("Peluang berhasil dibuat dari Lead.");
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal membuat peluang dari lead"));
    }
  };

  const createVisit = async () => {
    if (!company.trim() || !sourceIssue.trim()) {
      setError("Perusahaan dan nomor Issue wajib diisi.");
      return;
    }
    setError(null);
    setNotice(null);
    try {
      await apiClient.phase3.mapDocument("make_maintenance_visit_from_issue", {
        company: company.trim(),
        source_name: sourceIssue.trim(),
      });
      setNotice("Kunjungan pemeliharaan berhasil dibuat dari Issue.");
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal membuat kunjungan pemeliharaan"));
    }
  };

  return (
    <div
      className="space-y-4 overflow-y-auto h-full pr-1"
      data-countimo-view="operations"
    >
      <PageHeader
        title="CRM, Proyek, Timesheet & Pemeliharaan"
        subtitle="Kelola prospek, proyek, jam kerja, dan layanan pemeliharaan dalam satu layar."
        onReload={() => void load()}
        loading={loading}
      />
      <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <Field label="Perusahaan">
          <input
            list="phase3-ops-companies"
            value={company}
            onChange={(e) => setCompany(e.target.value)}
            style={inputStyle}
          />
          <datalist id="phase3-ops-companies">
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

      {tab === "crm" && (
        <>
          <section className="countimo-card p-4 flex flex-wrap items-end gap-3">
            <Field label="Lead Sumber (konversi ke Opportunity)">
              <input
                value={sourceLead}
                onChange={(e) => setSourceLead(e.target.value)}
                placeholder="LEAD-0001"
                style={inputStyle}
              />
            </Field>
            <PrimaryButton onClick={() => void convertLead()} disabled={loading}>
              Buat Peluang
            </PrimaryButton>
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Prospek ({formatNumber(leads.length)})
            </div>
            <DataTable
              rows={leads}
              emptyText="Belum ada prospek."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "lead_name", label: "Nama" },
                { key: "status", label: "Status" },
                { key: "email_id", label: "Email" },
              ]}
            />
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Peluang ({formatNumber(opportunities.length)})
            </div>
            <DataTable
              rows={opportunities}
              emptyText="Belum ada peluang."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "customer_name", label: "Pelanggan" },
                { key: "status", label: "Status" },
                { key: "sales_stage", label: "Tahap" },
                { key: "opportunity_amount", label: "Nilai" },
              ]}
            />
          </section>
        </>
      )}

      {tab === "projects" && (
        <>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Daftar Proyek ({formatNumber(projects.length)})
            </div>
            <DataTable
              rows={projects}
              emptyText="Belum ada proyek."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "project_name", label: "Nama Proyek" },
                { key: "status", label: "Status" },
                { key: "percent_complete", label: "Progres %" },
              ]}
            />
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">Ringkasan Proyek</div>
            <DataTable
              rows={projectReport}
              emptyText="Belum ada ringkasan proyek."
              columns={[
                { key: "project", label: "Proyek" },
                { key: "status", label: "Status" },
                { key: "percent_complete", label: "Progres %" },
                { key: "total_sales_amount", label: "Penjualan" },
              ]}
            />
          </section>
        </>
      )}

      {tab === "timesheet" && (
        <>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Timesheet ({formatNumber(timesheets.length)})
            </div>
            <DataTable
              rows={timesheets}
              emptyText="Belum ada timesheet."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "parent_project", label: "Proyek" },
                { key: "employee_name", label: "Karyawan" },
                { key: "total_hours", label: "Jam" },
                { key: "status", label: "Status" },
              ]}
            />
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">Ringkasan Timesheet Harian</div>
            <DataTable
              rows={timesheetReport}
              emptyText="Belum ada ringkasan timesheet."
              columns={[
                { key: "start_date", label: "Tanggal" },
                { key: "project", label: "Proyek" },
                { key: "hours", label: "Jam" },
                { key: "billing_amount", label: "Tagihan" },
              ]}
            />
          </section>
        </>
      )}

      {tab === "maintenance" && (
        <>
          <section className="countimo-card p-4 flex flex-wrap items-end gap-3">
            <Field label="Issue Sumber (buat kunjungan pemeliharaan)">
              <input
                value={sourceIssue}
                onChange={(e) => setSourceIssue(e.target.value)}
                placeholder="ISS-0001"
                style={inputStyle}
              />
            </Field>
            <PrimaryButton onClick={() => void createVisit()} disabled={loading}>
              Buat Kunjungan
            </PrimaryButton>
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Issue ({formatNumber(issues.length)})
            </div>
            <DataTable
              rows={issues}
              emptyText="Belum ada issue."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "subject", label: "Subjek" },
                { key: "status", label: "Status" },
                { key: "priority", label: "Prioritas" },
              ]}
            />
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Kunjungan Pemeliharaan ({formatNumber(visits.length)})
            </div>
            <DataTable
              rows={visits}
              emptyText="Belum ada kunjungan pemeliharaan."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "customer_name", label: "Pelanggan" },
                { key: "mntc_date", label: "Tanggal" },
                { key: "status", label: "Status" },
              ]}
            />
          </section>
        </>
      )}
    </div>
  );
}
