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
  { id: "contacts", label: "Kontak & Alamat" },
  { id: "bulk", label: "Bulk Transaction" },
  { id: "edi", label: "EDI" },
];

export function Phase3ContactsView({ isTier0 = false }: { isTier0?: boolean } = {}) {
  const { companies, company, setCompany } = useCompanyOptions();
  const [tab, setTab] = useState("contacts");
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [contacts, setContacts] = useState<Record<string, unknown>[]>([]);
  const [searchQuery, setSearchQuery] = useState("");
  const [fullName, setFullName] = useState("");
  const [emailId, setEmailId] = useState("");
  const [phone, setPhone] = useState("");
  const [companyName, setCompanyName] = useState("");
  const [bulkDocType, setBulkDocType] = useState("sales_invoice");
  const [bulkField, setBulkField] = useState("status");
  const [bulkValue, setBulkValue] = useState("");
  const [bulkNames, setBulkNames] = useState("");
  const [bulkLogs, setBulkLogs] = useState<Record<string, unknown>[]>([]);
  const [ediListName, setEdiListName] = useState("SATUAN");
  const [ediTitle, setEdiTitle] = useState("");
  const [ediCodeTitle, setEdiCodeTitle] = useState("");
  const [ediCommonCode, setEdiCommonCode] = useState("");
  const [ediLookupList, setEdiLookupList] = useState("SATUAN");
  const [ediLookupCode, setEdiLookupCode] = useState("");
  const [ediResult, setEdiResult] = useState<Record<string, unknown> | null>(null);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const loadContacts = useCallback(async (query = "") => {
    setLoading(true);
    setError(null);
    try {
      const res = await apiClient.phase3.searchContacts(query, 50);
      setContacts(res.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal mencari kontak"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadContacts("");
  }, [loadContacts]);

  const loadBulkLogs = useCallback(async () => {
    try {
      const res = await apiClient.phase3.listBulkLogs();
      setBulkLogs(res.items);
    } catch {
      // Log bulk bersifat best-effort.
    }
  }, []);

  useEffect(() => {
    if (tab === "bulk") void loadBulkLogs();
  }, [tab, loadBulkLogs]);

  const saveContact = async () => {
    if (!fullName.trim() && !emailId.trim()) {
      setError("Nama lengkap atau email kontak wajib diisi.");
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const payload: Record<string, unknown> = {};
      if (fullName.trim()) payload.full_name = fullName.trim();
      if (emailId.trim()) payload.email_id = emailId.trim();
      if (phone.trim()) payload.phone = phone.trim();
      if (companyName.trim()) payload.company_name = companyName.trim();
      const result = await apiClient.phase3.upsertContact(payload);
      setNotice(`Kontak ${String(result.name ?? "")} berhasil disimpan.`);
      setFullName("");
      setEmailId("");
      setPhone("");
      setCompanyName("");
      await loadContacts(searchQuery);
    } catch (err) {
      setError(errorMessage(err, "Gagal menyimpan kontak"));
    } finally {
      setBusy(false);
    }
  };

  const submitBulk = async () => {
    if (!bulkDocType.trim() || !bulkField.trim() || !bulkValue.trim()) {
      setError("DocType, field, dan nilai update wajib diisi.");
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const names = bulkNames
        .split(",")
        .map((item) => item.trim())
        .filter(Boolean);
      const payload: Record<string, unknown> = {
        document_type: bulkDocType.trim(),
        field: bulkField.trim(),
        update_value: bulkValue.trim(),
        limit: 200,
      };
      if (names.length > 0) payload.names = names;
      if (company.trim()) payload.company = company.trim();
      const result = await apiClient.phase3.bulkUpdate(payload);
      setNotice(
        `Bulk update selesai: ${String(result.updated ?? 0)} berhasil, ${String(result.failed ?? 0)} gagal.`,
      );
      await loadBulkLogs();
    } catch (err) {
      setError(errorMessage(err, "Gagal menjalankan bulk update"));
    } finally {
      setBusy(false);
    }
  };

  const importEdi = async () => {
    if (!ediListName.trim() || !ediCodeTitle.trim() || !ediCommonCode.trim()) {
      setError("Nama daftar, judul kode, dan common_code wajib diisi.");
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.importEdiCodeList({
        name: ediListName.trim(),
        title: ediTitle.trim() || ediListName.trim(),
        codes: [{ title: ediCodeTitle.trim(), common_code: ediCommonCode.trim() }],
      });
      setEdiResult(result);
      setNotice(
        `Daftar kode ${String(result.code_list ?? "")} diimpor: ${String(result.imported ?? 0)} baru, ${String(result.updated ?? 0)} diperbarui.`,
      );
    } catch (err) {
      setError(errorMessage(err, "Gagal mengimpor daftar kode EDI"));
    } finally {
      setBusy(false);
    }
  };

  const lookupEdi = async () => {
    if (!ediLookupCode.trim()) {
      setError("Kode EDI yang dicari wajib diisi.");
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.lookupEdiCode(
        ediLookupList.trim(),
        ediLookupCode.trim(),
      );
      setEdiResult(result);
      setNotice(`Kode ${ediLookupCode} ditemukan: ${String(result.title ?? "")}.`);
    } catch (err) {
      setError(errorMessage(err, "Kode EDI tidak ditemukan"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="contacts">
      <PageHeader
        title="Kontak, Bulk Update & EDI"
        subtitle="Cari/upsert kontak, ubah banyak dokumen sekaligus, dan kelola daftar kode EDI."
        loading={loading}
      />
      <div className="flex flex-wrap items-center gap-2">
        <TabButtons
          tabs={
            showAdvanced && isTier0 ? TABS : TABS.filter((item) => item.id !== "edi")
          }
          active={tab}
          onSelect={setTab}
        />
        {isTier0 && (
          <label className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-gray-200 dark:border-gray-700 text-[11.5px] text-gray-600 dark:text-gray-300 cursor-pointer">
            <input
              type="checkbox"
              checked={showAdvanced}
              onChange={(e) => {
                const checked = e.target.checked;
                setShowAdvanced(checked);
                if (!checked && tab === "edi") setTab("contacts");
              }}
            />
            Mode Lanjutan (Admin Server)
          </label>
        )}
      </div>
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}

      {tab === "contacts" && (
        <>
          <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-4 gap-3">
            <Field label="Cari Kontak">
              <input
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Nama, email, telepon"
                style={inputStyle}
              />
            </Field>
            <div className="flex items-end">
              <PrimaryButton onClick={() => void loadContacts(searchQuery)} disabled={loading}>
                Cari
              </PrimaryButton>
            </div>
          </section>
          <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-5 gap-3">
            <Field label="Nama Lengkap">
              <input value={fullName} onChange={(e) => setFullName(e.target.value)} style={inputStyle} />
            </Field>
            <Field label="Email">
              <input value={emailId} onChange={(e) => setEmailId(e.target.value)} style={inputStyle} />
            </Field>
            <Field label="Telepon">
              <input value={phone} onChange={(e) => setPhone(e.target.value)} style={inputStyle} />
            </Field>
            <Field label="Perusahaan Kontak">
              <input
                value={companyName}
                onChange={(e) => setCompanyName(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <div className="flex items-end">
              <PrimaryButton onClick={() => void saveContact()} disabled={busy}>
                Simpan Kontak
              </PrimaryButton>
            </div>
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">
              Hasil Pencarian ({formatNumber(contacts.length)})
            </div>
            <DataTable
              rows={contacts}
              emptyText={loading ? "Memuat kontak..." : "Belum ada kontak yang cocok."}
              columns={[
                { key: "name", label: "Kode" },
                { key: "full_name", label: "Nama Lengkap" },
                { key: "email_id", label: "Email" },
                { key: "phone", label: "Telepon" },
                { key: "company_name", label: "Perusahaan" },
              ]}
            />
          </section>
        </>
      )}

      {tab === "bulk" && (
        <>
          <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
            <Field label="DocType">
              <input
                value={bulkDocType}
                onChange={(e) => setBulkDocType(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <Field label="Field">
              <input
                value={bulkField}
                onChange={(e) => setBulkField(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <Field label="Nilai Baru">
              <input
                value={bulkValue}
                onChange={(e) => setBulkValue(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <Field label="Nama Dokumen (pisahkan koma, opsional)">
              <input
                value={bulkNames}
                onChange={(e) => setBulkNames(e.target.value)}
                placeholder="SI-0001, SI-0002"
                style={inputStyle}
              />
            </Field>
            <Field label="Perusahaan">
              <input
                list="phase3-bulk-companies"
                value={company}
                onChange={(e) => setCompany(e.target.value)}
                style={inputStyle}
              />
              <datalist id="phase3-bulk-companies">
                {companies.map((name) => (
                  <option key={name} value={name} />
                ))}
              </datalist>
            </Field>
            <div className="flex items-end">
              <PrimaryButton onClick={() => void submitBulk()} disabled={busy}>
                Jalankan Bulk Update
              </PrimaryButton>
            </div>
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">Log Bulk Transaction</div>
            <DataTable
              rows={bulkLogs}
              emptyText="Belum ada log bulk update."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "from_doctype", label: "DocType" },
                { key: "transaction_name", label: "Dokumen" },
                { key: "transaction_status", label: "Status" },
                { key: "error_description", label: "Keterangan" },
              ]}
            />
          </section>
        </>
      )}

      {tab === "edi" && (
        <>
          <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-4 gap-3">
            <Field label="Nama Daftar Kode">
              <input value={ediListName} onChange={(e) => setEdiListName(e.target.value)} style={inputStyle} />
            </Field>
            <Field label="Judul Daftar">
              <input value={ediTitle} onChange={(e) => setEdiTitle(e.target.value)} style={inputStyle} />
            </Field>
            <Field label="Judul Kode">
              <input value={ediCodeTitle} onChange={(e) => setEdiCodeTitle(e.target.value)} style={inputStyle} />
            </Field>
            <Field label="Common Code">
              <input
                value={ediCommonCode}
                onChange={(e) => setEdiCommonCode(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <div className="md:col-span-4">
              <PrimaryButton onClick={() => void importEdi()} disabled={busy}>
                Impor Daftar Kode
              </PrimaryButton>
            </div>
          </section>
          <section className="countimo-card p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
            <Field label="Daftar Kode (lookup)">
              <input
                value={ediLookupList}
                onChange={(e) => setEdiLookupList(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <Field label="Kode Dicari">
              <input
                value={ediLookupCode}
                onChange={(e) => setEdiLookupCode(e.target.value)}
                style={inputStyle}
              />
            </Field>
            <div className="flex items-end">
              <PrimaryButton onClick={() => void lookupEdi()} disabled={busy}>
                Cari Kode
              </PrimaryButton>
            </div>
          </section>
          {ediResult && (
            <section className="countimo-card p-4">
              <pre className="text-[11.5px] overflow-x-auto m-0">
                {JSON.stringify(ediResult, null, 2)}
              </pre>
            </section>
          )}
        </>
      )}
    </div>
  );
}
