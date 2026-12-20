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

export interface ScaledDecimal {
  units: bigint;
  scale: number;
}

/** Parses a decimal string exactly (no float round-trip). */
export function parseDecimal(value: string): ScaledDecimal | null {
  const trimmed = value.trim();
  if (!/^-?\d+(\.\d+)?$/.test(trimmed)) return null;
  const negative = trimmed.startsWith("-");
  const body = negative ? trimmed.slice(1) : trimmed;
  const [intPart, fracPart = ""] = body.split(".");
  const digits = BigInt(`${intPart || "0"}${fracPart}`);
  return { units: negative ? -digits : digits, scale: fracPart.length };
}

function divRoundHalfUp(value: bigint, factor: bigint): bigint {
  if (factor === 1n) return value;
  const negative = value < 0n;
  const abs = negative ? -value : value;
  let quotient = abs / factor;
  const remainder = abs % factor;
  if (remainder * 2n >= factor) quotient += 1n;
  return negative ? -quotient : quotient;
}

function rescale(units: bigint, fromScale: number, toScale: number): bigint {
  if (fromScale === toScale) return units;
  if (toScale > fromScale) return units * 10n ** BigInt(toScale - fromScale);
  return divRoundHalfUp(units, 10n ** BigInt(fromScale - toScale));
}

export function formatScaled(units: bigint, scale = 2): string {
  const negative = units < 0n;
  const abs = negative ? -units : units;
  const factor = 10n ** BigInt(scale);
  const intPart = abs / factor;
  const fracPart = (abs % factor).toString().padStart(scale, "0");
  return `${negative ? "-" : ""}${intPart}${scale > 0 ? `.${fracPart}` : ""}`;
}

/** Exact qty × rate rounded half-up to `scale` decimals, returned as a string. */
export function multiplyDecimal(a: string, b: string, scale = 2): string {
  const left = parseDecimal(a);
  const right = parseDecimal(b);
  if (!left || !right) return formatScaled(0n, scale);
  const product = left.units * right.units;
  return formatScaled(rescale(product, left.scale + right.scale, scale), scale);
}

/** Exact sum of decimal strings, returned as a string at `scale` decimals. */
export function addDecimal(values: string[], scale = 2): string {
  let total = 0n;
  for (const value of values) {
    const parsed = parseDecimal(value);
    if (parsed) total += rescale(parsed.units, parsed.scale, scale);
  }
  return formatScaled(total, scale);
}

/** Compares two decimal strings exactly: -1, 0, or 1 (no rounding). */
export function compareDecimal(a: string, b: string): number {
  const left = parseDecimal(a) ?? { units: 0n, scale: 0 };
  const right = parseDecimal(b) ?? { units: 0n, scale: 0 };
  const commonScale = Math.max(left.scale, right.scale);
  const leftUnits = left.units * 10n ** BigInt(commonScale - left.scale);
  const rightUnits = right.units * 10n ** BigInt(commonScale - right.scale);
  if (leftUnits < rightUnits) return -1;
  if (leftUnits > rightUnits) return 1;
  return 0;
}

/** Exact `a - b` at `scale` decimals, returned as a string. */
export function subtractDecimal(a: string, b: string, scale = 2): string {
  const left = parseDecimal(a);
  const right = parseDecimal(b);
  const leftUnits = left ? rescale(left.units, left.scale, scale) : 0n;
  const rightUnits = right ? rescale(right.units, right.scale, scale) : 0n;
  return formatScaled(leftUnits - rightUnits, scale);
}

export function formatNumber(value: unknown, maxFractionDigits = 4): string {
  return formatExact(value, maxFractionDigits, true);
}

export function formatCurrency(value: unknown): string {
  const formatted = formatExact(value, 2, false);
  return formatted.startsWith("-") ? `-Rp ${formatted.slice(1)}` : `Rp ${formatted}`;
}

/** Exact percentage of a decimal base (`base × percent / 100`), as a decimal string. */
export function percentageDecimal(base: string, percent: string, scale = 2): string {
  const left = parseDecimal(decimalText(base));
  const right = parseDecimal(decimalText(percent));
  if (!left || !right) return formatScaled(0n, scale);
  const numerator = left.units * right.units * 10n ** BigInt(scale);
  const denominator = 10n ** BigInt(left.scale + right.scale) * 100n;
  return formatScaled(divRoundHalfUp(numerator, denominator), scale);
}

/** Exact `part / whole × 100` rounded half-up to `scale` decimals. */
export function percentDecimal(part: string, whole: string, scale = 1): string {
  const top = parseDecimal(decimalText(part));
  const bottom = parseDecimal(decimalText(whole));
  if (!top || !bottom || bottom.units === 0n) return formatScaled(0n, scale);
  const commonScale = Math.max(top.scale, bottom.scale);
  const topUnits = rescale(top.units, top.scale, commonScale);
  const bottomUnits = rescale(bottom.units, bottom.scale, commonScale);
  const numerator = topUnits * 100n * 10n ** BigInt(scale);
  return formatScaled(divRoundHalfUp(numerator, bottomUnits), scale);
}

function decimalText(value: unknown): string {
  if (typeof value === "number") return Number.isFinite(value) ? String(value) : "0";
  if (typeof value === "string") return value.trim().replace(/,/g, "") || "0";
  return "0";
}

function groupThousands(digits: string): string {
  let out = "";
  for (let index = 0; index < digits.length; index += 1) {
    if (index > 0 && (digits.length - index) % 3 === 0) out += ".";
    out += digits[index];
  }
  return out;
}

function formatExact(value: unknown, maxFractionDigits: number, trim: boolean): string {
  const parsed = parseDecimal(decimalText(value));
  if (!parsed) return trim ? "0" : formatScaled(0n, maxFractionDigits).replace(".", ",");
  const units = rescale(parsed.units, parsed.scale, maxFractionDigits);
  const negative = units < 0n;
  const abs = negative ? -units : units;
  const factor = 10n ** BigInt(maxFractionDigits);
  const intPart = groupThousands((abs / factor).toString());
  let fraction = (abs % factor).toString().padStart(maxFractionDigits, "0");
  if (trim) fraction = fraction.replace(/0+$/, "");
  const fractionPart = fraction ? `,${fraction}` : "";
  return `${negative ? "-" : ""}${intPart}${fractionPart}`;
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
