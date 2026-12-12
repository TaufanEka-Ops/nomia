import type { ReactNode } from "react";

export interface DocOption {
  value: string;
  label: string;
}

/** Parses decimal strings (the API serializes `Decimal` as text) into numbers. */
export function toNumber(value: unknown): number {
  if (typeof value === "number") return Number.isFinite(value) ? value : 0;
  if (typeof value === "string") {
    const parsed = Number(value.replace(/,/g, ""));
    return Number.isFinite(parsed) ? parsed : 0;
  }
  return 0;
}

export function formatNumber(value: unknown, maxFractionDigits = 2): string {
  return new Intl.NumberFormat("id-ID", { maximumFractionDigits: maxFractionDigits }).format(
    toNumber(value),
  );
}

export function formatCurrency(value: unknown): string {
  return new Intl.NumberFormat("id-ID", {
    style: "currency",
    currency: "IDR",
    maximumFractionDigits: 2,
  }).format(toNumber(value));
}

const KEY_LABELS: Record<string, string> = {
  account: "Akun",
  debit: "Debit",
  credit: "Kredit",
  balance: "Saldo",
  posting_date: "Tanggal",
  voucher_type: "Jenis Voucher",
  voucher_no: "Nomor Voucher",
  remarks: "Keterangan",
  party_type: "Jenis Pihak",
  party: "Pihak",
  work_order: "Perintah Kerja",
  production_item: "Barang Produksi",
  status: "Status",
  planned_qty: "Qty Rencana",
  produced_qty: "Qty Produksi",
  passed_qty: "Qty Lolos",
  rejected_qty: "Qty Reject",
  pending_qty: "Qty Sisa",
  total_time_in_mins: "Total Menit",
  operation_cost: "Biaya Operasi",
  progress_percent: "Progres (%)",
  total_debit: "Total Debit",
  total_credit: "Total Kredit",
  balanced: "Seimbang",
  net_profit: "Laba Bersih",
  income: "Pendapatan",
  expense: "Beban",
  assets: "Aset",
  liabilities: "Kewajiban",
  equity: "Ekuitas",
  provisional_profit_or_loss: "Laba/Rugi Sementara",
  operating: "Operasional",
  investing: "Investasi",
  financing: "Pendanaan",
  net_change: "Perubahan Bersih",
  qty: "Qty",
  material_cost: "Biaya Bahan",
  additional_cost: "Biaya Tambahan",
  corrective_cost: "Biaya Koreksi",
  total_cost: "Total Biaya",
  hpp_per_unit: "HPP per Unit",
  bank_account: "Rekening Bank",
  deposit: "Setoran",
  withdrawal: "Penarikan",
  reference_number: "Nomor Referensi",
  description: "Deskripsi",
};

export function labelForKey(key: string): string {
  return KEY_LABELS[key] ?? key.replace(/_/g, " ");
}

export function docOptions(
  items: Record<string, unknown>[],
  labelField: string,
): DocOption[] {
  const out: DocOption[] = [];
  for (const item of items) {
    const value = String(item.name ?? "").trim();
    if (!value) continue;
    const label = String(item[labelField] ?? value).trim();
    out.push({ value, label: label && label !== value ? `${value} · ${label}` : value });
  }
  return out;
}

export function cellText(value: unknown): ReactNode {
  if (value === null || value === undefined || value === "") return "—";
  if (typeof value === "boolean") return value ? "Ya" : "Tidak";
  if (typeof value === "number") return formatNumber(value);
  if (typeof value === "string" && /^-?\d+(\.\d+)?$/.test(value.trim())) {
    return formatNumber(value);
  }
  return String(value);
}

export function errorMessage(err: unknown, fallback: string): string {
  if (err instanceof Error && err.message.trim()) return err.message;
  return fallback;
}
