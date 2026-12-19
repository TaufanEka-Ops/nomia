import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { errorMessage, formatCurrency, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  Field,
  GhostButton,
  PageHeader,
  PrimaryButton,
  StatCard,
  inputStyle,
  useCompanyOptions,
} from "./Phase3Shared";

export function Phase3AssetsView() {
  const { companies, company, setCompany } = useCompanyOptions();
  const [assets, setAssets] = useState<Record<string, unknown>[]>([]);
  const [depreciation, setDepreciation] = useState<Record<string, unknown>[]>([]);
  const [report, setReport] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [assetRes, reportRes, ledgerRes] = await Promise.all([
        apiClient.listDocs("asset"),
        company
          ? apiClient.runReport("fixed_asset_register", { company })
          : Promise.resolve({ items: [] }),
        company
          ? apiClient.runReport("asset_depreciation_ledger", { company })
          : Promise.resolve({ items: [] }),
      ]);
      setAssets(assetRes.items);
      setReport(
        Array.isArray(reportRes.items)
          ? (reportRes.items as Record<string, unknown>[])
          : [],
      );
      setDepreciation(
        Array.isArray(ledgerRes.items)
          ? (ledgerRes.items as Record<string, unknown>[])
          : [],
      );
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat data aset tetap"));
    } finally {
      setLoading(false);
    }
  }, [company]);

  useEffect(() => {
    void load();
  }, [load]);

  const act = async (row: Record<string, unknown>, action: "submit" | "cancel") => {
    const name = String(row.name ?? "");
    if (!name) return;
    setBusy(name);
    setError(null);
    try {
      if (action === "submit") {
        await apiClient.submitDoc("asset", name);
      } else {
        await apiClient.cancelDoc("asset", name);
      }
      await load();
    } catch (err) {
      setError(errorMessage(err, "Gagal memperbarui status aset"));
    } finally {
      setBusy(null);
    }
  };

  const totalCost = report.reduce(
    (sum, row) => sum + Number(row.total_asset_cost ?? 0),
    0,
  );

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="assets">
      <PageHeader
        title="Aset Tetap & Penyusutan"
        subtitle="Pantau daftar aset, jadwal penyusutan, dan lifecycle submit/cancel aset."
        onReload={() => void load()}
        loading={loading}
      />
      <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <Field label="Perusahaan">
          <input
            list="phase3-asset-companies"
            value={company}
            onChange={(e) => setCompany(e.target.value)}
            placeholder="Nama perusahaan"
            style={inputStyle}
          />
          <datalist id="phase3-asset-companies">
            {companies.map((name) => (
              <option key={name} value={name} />
            ))}
          </datalist>
        </Field>
        <div className="flex items-end">
          <PrimaryButton onClick={() => void load()} disabled={loading || !company}>
            Jalankan Laporan Aset
          </PrimaryButton>
        </div>
      </section>
      <ErrorBanner message={error} />
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        <StatCard label="Dokumen Aset" value={formatNumber(assets.length)} />
        <StatCard label="Baris Register" value={formatNumber(report.length)} />
        <StatCard label="Total Perolehan" value={formatCurrency(totalCost)} />
        <StatCard label="Baris Penyusutan" value={formatNumber(depreciation.length)} />
      </div>
      <section className="countimo-card p-4 space-y-2">
        <div className="font-semibold text-[13px]">Daftar Aset</div>
        <DataTable
          rows={assets}
          emptyText={loading ? "Memuat aset..." : "Belum ada dokumen aset."}
          columns={[
            { key: "name", label: "Nama" },
            { key: "asset_name", label: "Nama Aset" },
            { key: "status", label: "Status" },
            { key: "total_asset_cost", label: "Nilai Perolehan" },
          ]}
          actions={(row) => {
            const name = String(row.name ?? "");
            const docstatus = Number(row.docstatus ?? 0);
            return (
              <div className="flex gap-1.5">
                {docstatus === 0 && (
                  <GhostButton onClick={() => void act(row, "submit")} disabled={busy === name}>
                    Submit
                  </GhostButton>
                )}
                {docstatus === 1 && (
                  <GhostButton onClick={() => void act(row, "cancel")} disabled={busy === name}>
                    Cancel
                  </GhostButton>
                )}
              </div>
            );
          }}
        />
      </section>
      <section className="countimo-card p-4 space-y-2">
        <div className="font-semibold text-[13px]">Register Aset Tetap</div>
        <DataTable
          rows={report}
          emptyText="Belum ada data register aset untuk perusahaan ini."
          columns={[
            { key: "asset", label: "Aset" },
            { key: "asset_name", label: "Nama" },
            { key: "purchase_date", label: "Tanggal Beli" },
            { key: "total_asset_cost", label: "Perolehan" },
            { key: "value_after_depreciation", label: "Nilai Sisa" },
            { key: "status", label: "Status" },
          ]}
        />
      </section>
    </div>
  );
}
