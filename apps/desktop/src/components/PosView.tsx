import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Plus, Printer, Receipt, ShoppingCart, Trash2 } from "lucide-react";
import {
  apiClient,
  type PosSubmitOutcome,
} from "../engine/apiClient";
import {
  addDecimal,
  compareDecimal,
  docOptions,
  errorMessage,
  formatCurrency,
  multiplyDecimal,
  percentageDecimal,
  subtractDecimal,
  type DocOption,
} from "./domainViewUtils";

const inputStyle = {
  backgroundColor: "var(--bg-subtle)",
  border: "1px solid var(--border-default)",
  color: "var(--text-primary)",
} as const;

interface ItemRow {
  key: number;
  item_code: string;
  qty: string;
  rate: string;
}

interface TenderRow {
  key: number;
  mode_of_payment: string;
  account: string;
  amount: string;
}

interface TaxRow {
  key: number;
  account_head: string;
  rate: string;
}

function todayIso(): string {
  return new Date().toISOString().slice(0, 10);
}

export function PosView() {
  const nextKey = useRef(2);
  const [customers, setCustomers] = useState<DocOption[]>([]);
  const [accounts, setAccounts] = useState<DocOption[]>([]);
  const [items, setItems] = useState<DocOption[]>([]);
  const [paymentModes, setPaymentModes] = useState<DocOption[]>([]);
  const [masterError, setMasterError] = useState<string | null>(null);

  const [company, setCompany] = useState("");
  const [customer, setCustomer] = useState("");
  const [postingDate, setPostingDate] = useState(todayIso);
  const [debitTo, setDebitTo] = useState("");
  const [cashAccount, setCashAccount] = useState("");
  const [incomeAccount, setIncomeAccount] = useState("");
  const [warehouse, setWarehouse] = useState("");
  const [updateStock, setUpdateStock] = useState(true);
  const [payments, setPayments] = useState<TenderRow[]>([
    { key: 1, mode_of_payment: "Cash", account: "", amount: "" },
  ]);
  const [taxes, setTaxes] = useState<TaxRow[]>([]);
  const [rows, setRows] = useState<ItemRow[]>([{ key: 1, item_code: "", qty: "1", rate: "" }]);

  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [outcome, setOutcome] = useState<PosSubmitOutcome | null>(null);
  const [pendingInvoice, setPendingInvoice] = useState<string | null>(null);
  const [receiptUrl, setReceiptUrl] = useState<string | null>(null);
  const [receiptError, setReceiptError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const loads = [
      apiClient.listDocs("customer").then((res) => {
        if (cancelled) return;
        const options = docOptions(res.items, "customer_name");
        setCustomers(options);
        setCustomer((prev) => prev || options[0]?.value || "");
      }),
      apiClient.listDocs("account").then((res) => {
        if (cancelled) return;
        const options = docOptions(res.items, "account_name");
        setAccounts(options);
        const receivable = res.items.find(
          (item) => String(item.account_type ?? "") === "Receivable",
        )?.name;
        const cashOrBank = res.items.find((item) =>
          ["Cash", "Bank"].includes(String(item.account_type ?? "")),
        )?.name;
        const income = res.items.find(
          (item) =>
            String(item.root_type ?? "") === "Income" ||
            String(item.account_type ?? "") === "Income Account",
        )?.name;
        // Never guess: leave a field empty when no account of the right kind exists.
        setDebitTo((prev) => prev || String(receivable ?? ""));
        setCashAccount((prev) => prev || String(cashOrBank ?? ""));
        setIncomeAccount((prev) => prev || String(income ?? ""));
        setPayments((prev) =>
          prev.map((payment, index) =>
            index === 0
              ? {
                  ...payment,
                  mode_of_payment: payment.mode_of_payment || "Cash",
                  account: payment.account || String(cashOrBank ?? ""),
                }
              : payment,
          ),
        );
      }),
      apiClient.listDocs("item").then((res) => {
        if (cancelled) return;
        setItems(docOptions(res.items, "item_name"));
      }),
      apiClient.listDocs("mode_of_payment").then((res) => {
        if (cancelled) return;
        const options = docOptions(res.items, "mode_of_payment");
        setPaymentModes(options);
        setPayments((prev) =>
          prev.map((payment, index) =>
            index === 0 && !payment.mode_of_payment
              ? { ...payment, mode_of_payment: options[0]?.value || "Cash" }
              : payment,
          ),
        );
      }),
    ];
    void Promise.allSettled(loads).then((results) => {
      if (cancelled) return;
      const failed = results.find((result) => result.status === "rejected");
      if (failed && failed.status === "rejected") {
        setMasterError(errorMessage(failed.reason, "Sebagian data induk gagal dimuat"));
      }
    });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    return () => {
      if (receiptUrl) URL.revokeObjectURL(receiptUrl);
    };
  }, [receiptUrl]);

  const lineAmounts = useMemo(
    () => rows.map((row) => multiplyDecimal(row.qty || "0", row.rate || "0")),
    [rows],
  );
  const netTotal = useMemo(() => addDecimal(lineAmounts), [lineAmounts]);
  const taxLines = useMemo(
    () =>
      taxes.map((tax) => {
        const rate = tax.rate.trim() || "0";
        return {
          account_head: tax.account_head,
          rate,
          tax_amount: percentageDecimal(netTotal, rate),
        };
      }),
    [taxes, netTotal],
  );
  const taxTotal = useMemo(
    () => addDecimal(taxLines.map((line) => line.tax_amount)),
    [taxLines],
  );
  const grandTotal = useMemo(
    () => addDecimal([netTotal, taxTotal]),
    [netTotal, taxTotal],
  );
  const paid = useMemo(
    () => addDecimal(payments.map((payment) => payment.amount.trim() || "0")),
    [payments],
  );
  const change = useMemo(() => subtractDecimal(paid, grandTotal), [paid, grandTotal]);
  const underpaid = compareDecimal(paid, grandTotal) < 0;

  const updateRow = (key: number, patch: Partial<ItemRow>) => {
    setRows((prev) => prev.map((row) => (row.key === key ? { ...row, ...patch } : row)));
  };

  const addRow = () => {
    setRows((prev) => [...prev, { key: nextKey.current++, item_code: "", qty: "1", rate: "" }]);
  };

  const removeRow = (key: number) => {
    setRows((prev) => (prev.length === 1 ? prev : prev.filter((row) => row.key !== key)));
  };

  const updatePayment = (key: number, patch: Partial<TenderRow>) => {
    setPayments((prev) =>
      prev.map((payment) => (payment.key === key ? { ...payment, ...patch } : payment)),
    );
  };

  const addPayment = () => {
    setPayments((prev) => [
      ...prev,
      {
        key: nextKey.current++,
        mode_of_payment: prev[0]?.mode_of_payment || "Cash",
        account: prev[0]?.account || cashAccount,
        amount: "",
      },
    ]);
  };

  const removePayment = (key: number) => {
    setPayments((prev) =>
      prev.length === 1 ? prev : prev.filter((payment) => payment.key !== key),
    );
  };

  const updateTax = (key: number, patch: Partial<TaxRow>) => {
    setTaxes((prev) => prev.map((tax) => (tax.key === key ? { ...tax, ...patch } : tax)));
  };

  const addTax = () => {
    setTaxes((prev) => [...prev, { key: nextKey.current++, account_head: "", rate: "" }]);
  };

  const removeTax = (key: number) => {
    setTaxes((prev) => prev.filter((tax) => tax.key !== key));
  };

  const submitExisting = useCallback(async (name: string) => {
    setSaving(true);
    setError(null);
    setReceiptError(null);
    try {
      const result = await apiClient.submitPosInvoice(name);
      setOutcome(result);
      setPendingInvoice(null);
    } catch (err) {
      setError(
        `POS Invoice ${name} sudah dibuat tetapi gagal dibayar: ${errorMessage(
          err,
          "submit gagal",
        )}. Gunakan "Coba submit lagi".`,
      );
    } finally {
      setSaving(false);
    }
  }, []);

  const submit = useCallback(async () => {
    setError(null);
    setReceiptError(null);
    if (pendingInvoice) {
      await submitExisting(pendingInvoice);
      return;
    }
    setOutcome(null);
    const cleanItems = rows.filter(
      (row) => row.item_code.trim() && compareDecimal(row.qty || "0", "0") > 0,
    );
    if (!company.trim() || !customer.trim() || cleanItems.length === 0) {
      setError("Perusahaan, pelanggan, dan minimal satu item wajib diisi.");
      return;
    }
    if (
      !debitTo ||
      !cashAccount ||
      !incomeAccount ||
      payments.some((payment) => !payment.mode_of_payment.trim() || !payment.account.trim())
    ) {
      setError("Akun piutang, kas/bank, pendapatan item, dan akun pembayaran wajib dipilih.");
      return;
    }
    if (taxes.some((tax) => !tax.account_head.trim())) {
      setError("Akun pajak wajib dipilih untuk setiap baris pajak.");
      return;
    }
    if (updateStock && !warehouse.trim()) {
      setError("Gudang wajib diisi saat opsi Kurangi stok aktif.");
      return;
    }
    if (compareDecimal(paid, grandTotal) < 0) {
      setError(
        `Nominal pembayaran (${formatCurrency(paid)}) kurang dari total (${formatCurrency(grandTotal)}).`,
      );
      return;
    }
    setSaving(true);
    let createdName: string;
    try {
      const tenderPayload = payments
        .filter((payment) => compareDecimal(payment.amount.trim() || "0", "0") > 0)
        .map((payment) => ({
          mode_of_payment: payment.mode_of_payment,
          account: payment.account,
          amount: payment.amount.trim(),
        }));
      const created = await apiClient.createDoc("pos_invoice", {
        company: company.trim(),
        customer: customer.trim(),
        posting_date: postingDate,
        currency: "IDR",
        conversion_rate: 1,
        debit_to: debitTo,
        cash_bank_account: cashAccount,
        update_stock: updateStock,
        grand_total: grandTotal,
        ...(compareDecimal(change, "0") > 0
          ? { account_for_change_amount: cashAccount }
          : {}),
        ...(taxLines.length > 0
          ? {
              taxes: taxLines.map((line) => ({
                charge_type: "On Net Total",
                account_head: line.account_head,
                rate: line.rate,
                tax_amount: line.tax_amount,
                description: `Pajak ${line.rate}%`,
              })),
            }
          : {}),
        items: cleanItems.map((row) => ({
          item_code: row.item_code.trim(),
          qty: row.qty.trim(),
          rate: row.rate.trim(),
          income_account: incomeAccount,
          warehouse: warehouse.trim() || undefined,
        })),
        payments: tenderPayload,
      });
      createdName = String(created.name);
      setPendingInvoice(createdName);
    } catch (err) {
      setError(errorMessage(err, "Gagal membuat POS Invoice"));
      setSaving(false);
      return;
    }
    try {
      const result = await apiClient.submitPosInvoice(createdName);
      setOutcome(result);
      setPendingInvoice(null);
    } catch (err) {
      setError(
        `POS Invoice ${createdName} sudah dibuat tetapi gagal dibayar: ${errorMessage(
          err,
          "submit gagal",
        )}. Gunakan "Coba submit lagi".`,
      );
    } finally {
      setSaving(false);
    }
  }, [
    company,
    customer,
    postingDate,
    debitTo,
    cashAccount,
    grandTotal,
    rows,
    incomeAccount,
    warehouse,
    updateStock,
    payments,
    taxes,
    taxLines,
    paid,
    change,
    pendingInvoice,
    submitExisting,
  ]);

  const printReceipt = useCallback(
    async (paper: "58" | "80") => {
      if (!outcome) return;
      setReceiptError(null);
      try {
        const blob = await apiClient.printDocPdf("pos_invoice", outcome.voucher_no, { paper });
        if (receiptUrl) URL.revokeObjectURL(receiptUrl);
        setReceiptUrl(URL.createObjectURL(blob));
      } catch (err) {
        setReceiptError(errorMessage(err, "Gagal mencetak struk"));
      }
    },
    [outcome, receiptUrl],
  );

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="pos">
      <div>
        <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
          Kasir (POS)
        </h1>
        <p className="m-0 mt-0.5" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
          Buat POS Invoice, terima pembayaran, lalu cetak struk 58/80 mm.
        </p>
      </div>

      {masterError && (
        <div className="countimo-card p-2.5 text-[12px]" style={{ color: "var(--status-warn)" }}>
          {masterError}
        </div>
      )}

      <section className="countimo-card p-4 space-y-3">
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-3">
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Perusahaan</span>
            <input
              value={company}
              onChange={(e) => setCompany(e.target.value)}
              placeholder="Nama perusahaan"
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            />
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Pelanggan</span>
            <select
              value={customer}
              onChange={(e) => setCustomer(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            >
              <option value="">Pilih pelanggan...</option>
              {customers.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Tanggal</span>
            <input
              type="date"
              value={postingDate}
              onChange={(e) => setPostingDate(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            />
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Gudang</span>
            <input
              value={warehouse}
              onChange={(e) => setWarehouse(e.target.value)}
              placeholder="Gudang pengeluaran stok"
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            />
          </label>
          <label className="flex items-center gap-2 text-[12px] pt-5">
            <input
              type="checkbox"
              checked={updateStock}
              onChange={(e) => setUpdateStock(e.target.checked)}
              className="h-4 w-4 cursor-pointer"
            />
            <span style={{ color: "var(--text-secondary)" }}>Kurangi stok</span>
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Akun Piutang</span>
            <select
              value={debitTo}
              onChange={(e) => setDebitTo(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            >
              <option value="">Pilih akun...</option>
              {accounts.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Akun Kas/Bank</span>
            <select
              value={cashAccount}
              onChange={(e) => setCashAccount(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            >
              <option value="">Pilih akun...</option>
              {accounts.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Akun Pendapatan Item</span>
            <select
              value={incomeAccount}
              onChange={(e) => setIncomeAccount(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={inputStyle}
            >
              <option value="">Pilih akun...</option>
              {accounts.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
        </div>
      </section>

      <section className="countimo-card p-4 space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2 font-semibold text-[13px]">
            <ShoppingCart size={14} style={{ color: "var(--accent-emerald)" }} />
            <span>Keranjang</span>
          </div>
          <button
            type="button"
            onClick={addRow}
            className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11.5px] cursor-pointer"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            <Plus size={12} /> Tambah Baris
          </button>
        </div>

        <div className="space-y-2">
          {rows.map((row) => (
            <div key={row.key} className="grid grid-cols-[minmax(0,2fr)_70px_110px_32px] gap-2 items-end">
              <label className="flex flex-col gap-1 text-[11px]">
                <span style={{ color: "var(--text-muted)" }}>Barang</span>
                <select
                  value={row.item_code}
                  onChange={(e) => updateRow(row.key, { item_code: e.target.value })}
                  className="px-2 py-1.5 rounded-[8px]"
                  style={inputStyle}
                >
                  <option value="">Pilih barang...</option>
                  {items.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex flex-col gap-1 text-[11px]">
                <span style={{ color: "var(--text-muted)" }}>Qty</span>
                <input
                  type="number"
                  min="0"
                  step="0.01"
                  value={row.qty}
                  onChange={(e) => updateRow(row.key, { qty: e.target.value })}
                  className="px-2 py-1.5 rounded-[8px] tabular-nums"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[11px]">
                <span style={{ color: "var(--text-muted)" }}>Harga</span>
                <input
                  type="number"
                  min="0"
                  step="0.01"
                  value={row.rate}
                  onChange={(e) => updateRow(row.key, { rate: e.target.value })}
                  className="px-2 py-1.5 rounded-[8px] tabular-nums"
                  style={inputStyle}
                />
              </label>
              <button
                type="button"
                onClick={() => removeRow(row.key)}
                disabled={rows.length === 1}
                aria-label="Hapus baris"
                className="h-[30px] rounded-[8px] cursor-pointer disabled:opacity-40"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-default)",
                  color: "var(--status-danger)",
                }}
              >
                <Trash2 size={13} className="mx-auto" />
              </button>
            </div>
          ))}
        </div>

        <div className="flex justify-end text-[13px] font-semibold">
          Total:&nbsp;
          <span className="tabular-nums" style={{ color: "var(--accent-emerald)" }}>
            {formatCurrency(grandTotal)}
          </span>
        </div>
      </section>

      <section className="countimo-card p-4 space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2 font-semibold text-[13px]">
            <Receipt size={14} style={{ color: "var(--accent-emerald)" }} />
            <span>Pajak</span>
          </div>
          <button
            type="button"
            onClick={addTax}
            className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11.5px] cursor-pointer"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            <Plus size={12} /> Tambah Pajak
          </button>
        </div>

        {taxes.length === 0 ? (
          <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
            Belum ada pajak. Total hanya menghitung harga item.
          </div>
        ) : (
          <div className="space-y-2">
            {taxes.map((tax) => {
              const rate = tax.rate.trim() || "0";
              return (
                <div
                  key={tax.key}
                  className="grid grid-cols-1 md:grid-cols-[minmax(0,2fr)_120px_140px_32px] gap-2 items-end"
                >
                  <label className="flex flex-col gap-1 text-[11px]">
                    <span style={{ color: "var(--text-muted)" }}>Akun Pajak</span>
                    <select
                      value={tax.account_head}
                      onChange={(e) => updateTax(tax.key, { account_head: e.target.value })}
                      className="px-2 py-1.5 rounded-[8px]"
                      style={inputStyle}
                    >
                      <option value="">Pilih akun pajak...</option>
                      {accounts.map((option) => (
                        <option key={option.value} value={option.value}>
                          {option.label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="flex flex-col gap-1 text-[11px]">
                    <span style={{ color: "var(--text-muted)" }}>Tarif Pajak (%)</span>
                    <input
                      type="number"
                      min="0"
                      step="0.01"
                      value={tax.rate}
                      onChange={(e) => updateTax(tax.key, { rate: e.target.value })}
                      className="px-2 py-1.5 rounded-[8px] tabular-nums"
                      style={inputStyle}
                    />
                  </label>
                  <div className="flex flex-col gap-1 text-[11px]">
                    <span style={{ color: "var(--text-muted)" }}>Nilai Pajak</span>
                    <div
                      className="px-2 py-1.5 rounded-[8px] tabular-nums text-right font-semibold"
                      style={{ ...inputStyle, color: "var(--text-primary)" }}
                    >
                      {formatCurrency(percentageDecimal(netTotal, rate))}
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => removeTax(tax.key)}
                    aria-label="Hapus pajak"
                    className="h-[30px] rounded-[8px] cursor-pointer"
                    style={{
                      backgroundColor: "var(--bg-subtle)",
                      border: "1px solid var(--border-default)",
                      color: "var(--status-danger)",
                    }}
                  >
                    <Trash2 size={13} className="mx-auto" />
                  </button>
                </div>
              );
            })}
          </div>
        )}
      </section>

      <section className="countimo-card p-4 space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div className="font-semibold text-[13px]">Pembayaran</div>
          <button
            type="button"
            onClick={addPayment}
            className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11.5px] cursor-pointer"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            <Plus size={12} /> Tambah Pembayaran
          </button>
        </div>
        <div className="space-y-2">
          {payments.map((payment) => (
            <div
              key={payment.key}
              className="grid grid-cols-1 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,1fr)_32px] gap-3 items-end"
            >
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Metode Bayar</span>
                <select
                  value={payment.mode_of_payment}
                  onChange={(e) => updatePayment(payment.key, { mode_of_payment: e.target.value })}
                  className="px-2.5 py-1.5 rounded-[10px]"
                  style={inputStyle}
                >
                  {paymentModes.length === 0 && <option value="Cash">Cash</option>}
                  {paymentModes.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Akun Pembayaran</span>
                <select
                  value={payment.account}
                  onChange={(e) => updatePayment(payment.key, { account: e.target.value })}
                  className="px-2.5 py-1.5 rounded-[10px]"
                  style={inputStyle}
                >
                  <option value="">Ikuti akun kas/bank</option>
                  {accounts.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Nominal Dibayar</span>
                <input
                  type="number"
                  min="0"
                  step="0.01"
                  value={payment.amount}
                  onChange={(e) => updatePayment(payment.key, { amount: e.target.value })}
                  className="px-2.5 py-1.5 rounded-[10px] tabular-nums"
                  style={inputStyle}
                />
              </label>
              <button
                type="button"
                onClick={() => removePayment(payment.key)}
                disabled={payments.length === 1}
                aria-label="Hapus pembayaran"
                className="h-[32px] rounded-[8px] cursor-pointer disabled:opacity-40"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-default)",
                  color: "var(--status-danger)",
                }}
              >
                <Trash2 size={13} className="mx-auto" />
              </button>
            </div>
          ))}
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
            Kembalian:&nbsp;
            <span
              className="font-semibold tabular-nums"
              style={{ color: underpaid ? "var(--status-danger)" : "var(--accent-emerald)" }}
            >
              {formatCurrency(change)}
            </span>
          </div>
          <div className="flex items-center gap-2">
            {pendingInvoice && (
              <button
                type="button"
                onClick={() => void submitExisting(pendingInvoice)}
                disabled={saving}
                data-countimo-action="retry_pos_submit"
                className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-semibold cursor-pointer disabled:opacity-60"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--status-warn)",
                  color: "var(--text-primary)",
                }}
              >
                <Receipt size={13} />
                Coba submit lagi ({pendingInvoice})
              </button>
            )}
            <button
              type="button"
              onClick={() => void submit()}
              disabled={saving || pendingInvoice !== null || underpaid}
              className="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-full text-[12px] font-semibold cursor-pointer disabled:opacity-60"
              style={{ backgroundColor: "var(--accent-emerald)", color: "#FFFFFF", border: "none" }}
            >
              <Receipt size={13} />
              {saving ? "Memproses..." : "Buat & Bayar"}
            </button>
          </div>
        </div>

        {error && (
          <div role="alert" className="text-[12.5px]" style={{ color: "var(--status-danger)" }}>
            {error}
          </div>
        )}
      </section>

      {outcome && (
        <section className="countimo-card p-4 space-y-3" data-countimo-outcome="pos_submit">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="font-semibold text-[13px]">POS Invoice {outcome.voucher_no} berhasil dibayar</div>
              <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                Total {formatCurrency(outcome.grand_total)} · Dibayar {formatCurrency(outcome.paid_amount)}
              </div>
            </div>
            <div className="text-right">
              <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                Kembalian
              </div>
              <div className="font-semibold tabular-nums text-[15px]" style={{ color: "var(--accent-emerald)" }}>
                {formatCurrency(outcome.change_amount)}
              </div>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <span className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
              Cetak struk:
            </span>
            {(["58", "80"] as const).map((paper) => (
              <button
                key={paper}
                type="button"
                onClick={() => void printReceipt(paper)}
                data-countimo-action={`print_receipt_${paper}`}
                className="inline-flex items-center gap-1 px-3 py-1 rounded-full text-[11.5px] cursor-pointer"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-default)",
                  color: "var(--text-primary)",
                }}
              >
                <Printer size={12} /> {paper} mm
              </button>
            ))}
          </div>

          {receiptError && (
            <div role="alert" className="text-[12px]" style={{ color: "var(--status-danger)" }}>
              {receiptError}
            </div>
          )}

          {receiptUrl && (
            <iframe
              title="Struk PDF"
              src={receiptUrl}
              data-countimo-receipt-preview
              className="w-full rounded-[10px]"
              style={{ height: "360px", border: "1px solid var(--border-default)" }}
            />
          )}
        </section>
      )}
    </div>
  );
}
