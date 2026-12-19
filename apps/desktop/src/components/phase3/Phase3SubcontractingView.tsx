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

export function Phase3SubcontractingView() {
  const { companies, company, setCompany } = useCompanyOptions();
  const [orders, setOrders] = useState<Record<string, unknown>[]>([]);
  const [receipts, setReceipts] = useState<Record<string, unknown>[]>([]);
  const [sourcePo, setSourcePo] = useState("");
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [orderRes, receiptRes] = await Promise.all([
        apiClient.listDocs("subcontracting_order"),
        apiClient.listDocs("subcontracting_receipt"),
      ]);
      setOrders(orderRes.items);
      setReceipts(receiptRes.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat dokumen maklon"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const runAction = async (label: string, fn: () => Promise<unknown>) => {
    setBusy(label);
    setError(null);
    setNotice(null);
    try {
      await fn();
      setNotice(`Aksi '${label}' berhasil dijalankan.`);
      await load();
    } catch (err) {
      setError(errorMessage(err, `Aksi '${label}' gagal`));
    } finally {
      setBusy(null);
    }
  };

  const createFromPo = () => {
    if (!company.trim() || !sourcePo.trim()) {
      setError("Perusahaan dan nomor Purchase Order wajib diisi.");
      return;
    }
    void runAction("Buat Pesanan Maklon", () =>
      apiClient.phase3.mapDocument("make_subcontracting_order_from_purchase_order", {
        company: company.trim(),
        source_name: sourcePo.trim(),
      }),
    );
  };

  const totalValue = orders.reduce(
    (sum, row) => sum + Number(row.total ?? 0),
    0,
  );

  return (
    <div
      className="space-y-4 overflow-y-auto h-full pr-1"
      data-countimo-view="subcontracting"
    >
      <PageHeader
        title="Maklon & Subkontrak"
        subtitle="Pesanan maklon dari Purchase Order, transfer bahan baku, dan penerimaan barang jadi."
        onReload={() => void load()}
        loading={loading}
      />
      <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-4 gap-3">
        <Field label="Perusahaan">
          <input
            list="phase3-sub-companies"
            value={company}
            onChange={(e) => setCompany(e.target.value)}
            style={inputStyle}
          />
          <datalist id="phase3-sub-companies">
            {companies.map((name) => (
              <option key={name} value={name} />
            ))}
          </datalist>
        </Field>
        <Field label="Nomor Purchase Order">
          <input
            value={sourcePo}
            onChange={(e) => setSourcePo(e.target.value)}
            placeholder="PO-0001"
            style={inputStyle}
          />
        </Field>
        <div className="flex items-end">
          <PrimaryButton onClick={createFromPo} disabled={busy !== null}>
            Buat Pesanan Maklon
          </PrimaryButton>
        </div>
      </section>
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        <StatCard label="Pesanan Maklon" value={formatNumber(orders.length)} />
        <StatCard label="Penerimaan Maklon" value={formatNumber(receipts.length)} />
        <StatCard label="Total Nilai Pesanan" value={formatCurrency(totalValue)} />
        <StatCard
          label="Pesanan Draft"
          value={formatNumber(orders.filter((row) => Number(row.docstatus ?? 0) === 0).length)}
        />
      </div>
      <section className="countimo-card p-4 space-y-2">
        <div className="font-semibold text-[13px]">Pesanan Maklon</div>
        <DataTable
          rows={orders}
          emptyText={loading ? "Memuat pesanan maklon..." : "Belum ada pesanan maklon."}
          columns={[
            { key: "name", label: "Nomor" },
            { key: "supplier_name", label: "Pemasok Maklon" },
            { key: "status", label: "Status" },
            { key: "total", label: "Total" },
          ]}
          actions={(row) => {
            const name = String(row.name ?? "");
            const docstatus = Number(row.docstatus ?? 0);
            if (!name) return null;
            return (
              <div className="flex gap-1.5">
                {docstatus === 0 && (
                  <GhostButton
                    onClick={() =>
                      void runAction("Submit Pesanan", () => apiClient.submitDoc("subcontracting_order", name))
                    }
                    disabled={busy !== null}
                  >
                    Submit
                  </GhostButton>
                )}
                {docstatus === 1 && (
                  <>
                    <GhostButton
                      onClick={() =>
                        void runAction("Buat Penerimaan Maklon", () =>
                          apiClient.phase3.mapDocument(
                            "make_subcontracting_receipt_from_subcontracting_order",
                            { company: company.trim(), source_name: name },
                          ),
                        )
                      }
                      disabled={busy !== null || !company.trim()}
                    >
                      Buat Penerimaan
                    </GhostButton>
                    <GhostButton
                      onClick={() =>
                        void runAction("Batalkan Pesanan", () =>
                          apiClient.cancelDoc("subcontracting_order", name),
                        )
                      }
                      disabled={busy !== null}
                    >
                      Cancel
                    </GhostButton>
                  </>
                )}
              </div>
            );
          }}
        />
      </section>
      <section className="countimo-card p-4 space-y-2">
        <div className="font-semibold text-[13px]">Penerimaan Maklon</div>
        <DataTable
          rows={receipts}
          emptyText="Belum ada penerimaan maklon."
          columns={[
            { key: "name", label: "Nomor" },
            { key: "supplier_name", label: "Pemasok" },
            { key: "status", label: "Status" },
            { key: "total", label: "Total" },
          ]}
        />
      </section>
    </div>
  );
}
