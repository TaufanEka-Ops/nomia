import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Building2,
  ChevronDown,
  ChevronUp,
  Plus,
  Printer,
  RefreshCw,
  RotateCcw,
  Save,
  Trash2,
} from "lucide-react";
import { apiClient } from "../engine/apiClient";
import { previewNumberingPattern } from "../engine/numberingPreview";
export { previewNumberingPattern } from "../engine/numberingPreview";
import type {
  BlueprintSnapshotItem,
  CompanyBlueprint,
  CompanyBlueprintPreset,
  DocFormBlueprintConfig,
  DocumentNumberingRule,
  WorkflowBlueprintRules,
  WorkflowProductionStage,
} from "../engine/contracts";

export interface CompanySetupStudioProps {
  company?: string;
  tier?: string | null;
  canEdit?: boolean;
  onBlueprintChanged?: () => void | Promise<void>;
  onOpenPrintDesigner?: (slug?: string) => void;
}

const DEFAULT_NUMBERING_RULES: Record<string, DocumentNumberingRule> = {
  purchase_order: { pattern: "PO/{YYYY}/{MM}/{####}", allow_manual: false, reset_period: "monthly" },
  purchase_receipt: { pattern: "LPB/{YYYY}/{MM}/{####}", allow_manual: false, reset_period: "monthly" },
  sales_order: { pattern: "SO/{YYYY}/{MM}/{####}", allow_manual: false, reset_period: "monthly" },
  delivery_note: { pattern: "SJ/{YYYY}/{MM}/{####}", allow_manual: false, reset_period: "monthly" },
  sales_invoice: { pattern: "INV/{YYYY}/{ROMAN_MM}/{####}", allow_manual: false, reset_period: "monthly" },
  work_order: { pattern: "SPK/{YYYY}/{####}", allow_manual: false, reset_period: "yearly" },
  customer: { pattern: "CUST-{####}", allow_manual: false, reset_period: "never" },
  supplier: { pattern: "SUP-{####}", allow_manual: false, reset_period: "never" },
};

export const NUMBERING_DOCUMENTS: Array<{ slug: string; label: string }> = [
  { slug: "purchase_order", label: "Pesanan Pembelian (PO)" },
  { slug: "purchase_receipt", label: "Penerimaan Barang (LPB)" },
  { slug: "sales_order", label: "Pesanan Penjualan (SO)" },
  { slug: "delivery_note", label: "Surat Jalan (SJ)" },
  { slug: "sales_invoice", label: "Faktur Penjualan (INV)" },
  { slug: "work_order", label: "Perintah Kerja (SPK)" },
  { slug: "customer", label: "Pelanggan" },
  { slug: "supplier", label: "Pemasok" },
];

const AREA_OPTIONS: Array<{ id: string; label: string }> = [
  { id: "penjualan", label: "Penjualan" },
  { id: "pembelian", label: "Pembelian" },
  { id: "persediaan", label: "Persediaan" },
  { id: "manufaktur", label: "Manufaktur" },
  { id: "kas_bank", label: "Kas & Bank" },
  { id: "buku_besar", label: "Buku Besar & Akuntansi" },
  { id: "aset_tetap", label: "Aset Tetap" },
  { id: "laporan_pajak", label: "Pajak & CoreTax" },
  { id: "modul_lain", label: "CRM & Proyek" },
];

const DASHBOARD_TAB_OPTIONS: Array<{ id: string; label: string }> = [
  { id: "ringkasan", label: "Ringkasan" },
  { id: "penjualan", label: "Penjualan (Pemasukan)" },
  { id: "pembelian", label: "Pembelian (Pengeluaran)" },
  { id: "persediaan", label: "Persediaan (Stok)" },
];

const FORM_DOCUMENTS: Array<{ slug: string; label: string }> = [
  { slug: "purchase_order", label: "Pesanan Beli" },
  { slug: "purchase_receipt", label: "Penerimaan Barang" },
  { slug: "sales_order", label: "Pesanan Jual" },
  { slug: "delivery_note", label: "Surat Jalan" },
  { slug: "sales_invoice", label: "Faktur Penjualan" },
  { slug: "stock_entry", label: "Mutasi Stok" },
];

const CORE_FIELDS: Record<string, Array<{ key: string; label: string }>> = {
  purchase_order: [
    { key: "company", label: "Perusahaan" },
    { key: "supplier", label: "Pemasok" },
    { key: "transaction_date", label: "Tanggal PO" },
    { key: "items", label: "Daftar Barang" },
  ],
  purchase_receipt: [
    { key: "company", label: "Perusahaan" },
    { key: "supplier", label: "Pemasok" },
    { key: "posting_date", label: "Tanggal Terima" },
    { key: "items", label: "Daftar Barang" },
  ],
  sales_order: [
    { key: "company", label: "Perusahaan" },
    { key: "customer", label: "Pelanggan" },
    { key: "transaction_date", label: "Tanggal Pesanan" },
    { key: "items", label: "Daftar Barang" },
  ],
  delivery_note: [
    { key: "company", label: "Perusahaan" },
    { key: "customer", label: "Pelanggan" },
    { key: "posting_date", label: "Tanggal Surat Jalan" },
    { key: "items", label: "Daftar Barang" },
  ],
  sales_invoice: [
    { key: "company", label: "Perusahaan" },
    { key: "customer", label: "Pelanggan" },
    { key: "posting_date", label: "Tanggal Faktur" },
    { key: "items", label: "Daftar Barang" },
  ],
  stock_entry: [
    { key: "company", label: "Perusahaan" },
    { key: "posting_date", label: "Tanggal Mutasi" },
    { key: "items", label: "Daftar Barang" },
  ],
};

const OPTIONAL_FIELDS: Record<string, Array<{ key: string; label: string }>> = {
  purchase_order: [
    { key: "schedule_date", label: "Target Tiba" },
    { key: "po_no", label: "No. PO Pelanggan" },
    { key: "set_warehouse", label: "Gudang Tujuan" },
  ],
  purchase_receipt: [
    { key: "supplier_delivery_note", label: "No. Surat Jalan Pemasok" },
    { key: "set_warehouse", label: "Gudang Penerimaan" },
    { key: "transporter_name", label: "Ekspedisi & No. Resi" },
    { key: "lr_no", label: "No. Resi / Plat Kendaraan" },
  ],
  sales_order: [
    { key: "delivery_date", label: "Tanggal Kirim" },
    { key: "po_no", label: "No. PO Pelanggan" },
    { key: "set_warehouse", label: "Gudang Pengiriman" },
  ],
  delivery_note: [
    { key: "shipping_address_name", label: "Alamat Pengiriman" },
    { key: "set_warehouse", label: "Gudang Asal" },
    { key: "transporter_name", label: "Ekspedisi" },
    { key: "lr_no", label: "No. Resi" },
    { key: "delivery_date", label: "Tanggal Kirim" },
  ],
  sales_invoice: [
    { key: "due_date", label: "Jatuh Tempo" },
    { key: "po_no", label: "No. PO Pelanggan" },
    { key: "set_warehouse", label: "Gudang" },
  ],
  stock_entry: [
    { key: "from_warehouse", label: "Gudang Asal" },
    { key: "to_warehouse", label: "Gudang Tujuan" },
    { key: "work_order", label: "No. Perintah Kerja (SPK)" },
  ],
};

const DEFAULT_WORKFLOW: WorkflowBlueprintRules = {
  sales_flow: ["Pesanan Penjualan", "Surat Jalan", "Faktur Penjualan", "Pembayaran"],
  purchase_flow: ["Pesanan Pembelian", "Penerimaan Barang", "Faktur Pembelian", "Pembayaran"],
  default_payment_terms_days: 30,
  approval_threshold_amount: "50000000",
  require_delivery_note_before_invoice: true,
  production_stages: [],
  disabled_flow_steps: [],
};

const PRINT_FORMATS = [
  { label: "Faktur Penjualan", slug: "sales_invoice" },
  { label: "Surat Jalan", slug: "delivery_note" },
  { label: "Pesanan Pembelian", slug: "purchase_order" },
  { label: "SPK", slug: "work_order" },
];

function ensureArrayUnique(values: string[], locked: string[]): string[] {
  const out: string[] = [];
  for (const item of [...locked, ...values]) {
    const trimmed = item.trim();
    if (trimmed && !out.includes(trimmed)) out.push(trimmed);
  }
  return out;
}

function defaultDocConfig(slug: string): DocFormBlueprintConfig {
  return {
    visible_header_fields: (CORE_FIELDS[slug] ?? []).map((f) => f.key),
    optional_fields: (OPTIONAL_FIELDS[slug] ?? []).map((f) => f.key),
    required_fields: (CORE_FIELDS[slug] ?? []).map((f) => f.key),
    hide_prices: slug === "delivery_note",
    require_supplier_delivery_note: slug === "purchase_receipt",
    enable_roll_calculator: false,
  };
}

function normalizeBlueprint(item: CompanyBlueprint, fallbackCompany: string): CompanyBlueprint {
  const workflow = item.workflow_rules_json ?? ({} as WorkflowBlueprintRules);
  const numbering = { ...DEFAULT_NUMBERING_RULES };
  for (const [slug, rule] of Object.entries(item.numbering_rules_json ?? {})) {
    numbering[slug] = {
      pattern: rule?.pattern ?? DEFAULT_NUMBERING_RULES[slug]?.pattern ?? "",
      allow_manual: Boolean(rule?.allow_manual),
      reset_period: rule?.reset_period,
      ...(rule?.example ? { example: rule.example } : {}),
    };
  }
  const formConfig: Record<string, DocFormBlueprintConfig> = {};
  for (const [slug, cfg] of Object.entries(item.form_config_json ?? {})) {
    const merged = { ...cfg };
    const core = (CORE_FIELDS[slug] ?? []).map((f) => f.key);
    if (core.length > 0 && Array.isArray(merged.required_fields)) {
      merged.required_fields = ensureArrayUnique(merged.required_fields, core);
    }
    formConfig[slug] = merged;
  }
  for (const doc of FORM_DOCUMENTS) {
    if (!formConfig[doc.slug]) {
      formConfig[doc.slug] = defaultDocConfig(doc.slug);
    } else {
      formConfig[doc.slug] = {
        ...defaultDocConfig(doc.slug),
        ...formConfig[doc.slug],
        required_fields: ensureArrayUnique(
          formConfig[doc.slug].required_fields ?? [],
          (CORE_FIELDS[doc.slug] ?? []).map((f) => f.key),
        ),
      };
    }
  }
  const itemCompany = item.company?.trim() || fallbackCompany || "Perusahaan Utama";
  const profile = item.company_profile_json ?? {};
  if (!profile.company_name) {
    profile.company_name = itemCompany;
  }
  return {
    ...item,
    company: itemCompany,
    preset_id: item.preset_id || "dagang_distribusi",
    company_profile_json: {
      country: "Indonesia",
      currency: "IDR",
      tax_enabled: true,
      ppn_rate: 11,
      ...profile,
    },
    enabled_areas_json: ensureArrayUnique(item.enabled_areas_json ?? [], [
      "beranda",
      "setelan",
    ]),
    enabled_dashboard_tabs_json: ensureArrayUnique(item.enabled_dashboard_tabs_json ?? [], [
      "ringkasan",
    ]),
    numbering_rules_json: numbering,
    form_config_json: formConfig,
    workflow_rules_json: {
      ...DEFAULT_WORKFLOW,
      ...workflow,
      sales_flow: Array.isArray(workflow.sales_flow)
        ? workflow.sales_flow
        : DEFAULT_WORKFLOW.sales_flow,
      purchase_flow: Array.isArray(workflow.purchase_flow)
        ? workflow.purchase_flow
        : DEFAULT_WORKFLOW.purchase_flow,
      default_payment_terms_days:
        typeof workflow.default_payment_terms_days === "number"
          ? workflow.default_payment_terms_days
          : 30,
      approval_threshold_amount: String(
        workflow.approval_threshold_amount ?? "50000000",
      ),
      require_delivery_note_before_invoice:
        workflow.require_delivery_note_before_invoice ?? true,
      production_stages: Array.isArray(workflow.production_stages)
        ? workflow.production_stages.map((stage) => ({
            name: String(stage?.name ?? ""),
            sub_processes: Array.isArray(stage?.sub_processes)
              ? stage.sub_processes.map(String)
              : [],
          }))
        : [],
      disabled_flow_steps: Array.isArray(workflow.disabled_flow_steps)
        ? workflow.disabled_flow_steps.map(String)
        : [],
    },
  };
}

function FieldCheckbox({
  checked,
  disabled,
  label,
  onChange,
  testId,
}: {
  checked: boolean;
  disabled?: boolean;
  label: string;
  onChange: (next: boolean) => void;
  testId?: string;
}) {
  return (
    <label
      className={`inline-flex items-center gap-2 text-[12.5px] ${
        disabled ? "opacity-70" : "cursor-pointer"
      }`}
      style={{ color: "var(--text-primary)" }}
    >
      <input
        type="checkbox"
        data-testid={testId}
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
        className="w-4 h-4 accent-[#2E6B9E] dark:accent-[#7CC4FA]"
      />
      <span>{label}</span>
    </label>
  );
}

export function CompanySetupStudio({
  company,
  tier,
  canEdit,
  onBlueprintChanged,
  onOpenPrintDesigner,
}: CompanySetupStudioProps) {
  const editable =
    canEdit ??
    (tier ? tier === "tier0_admin_server" || tier === "tier1_admin_ops" : true);
  const [presets, setPresets] = useState<CompanyBlueprintPreset[]>([]);
  const [blueprint, setBlueprint] = useState<CompanyBlueprint | null>(null);
  const [snapshots, setSnapshots] = useState<BlueprintSnapshotItem[]>([]);
  const [activeStep, setActiveStep] = useState(1);
  const [activeFormDoc, setActiveFormDoc] = useState("purchase_order");
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [stageSubDrafts, setStageSubDrafts] = useState<Record<number, string>>({});

  const loadSnapshots = useCallback(
    async (targetCompany?: string) => {
      if (!editable) {
        setSnapshots([]);
        return;
      }
      try {
        const res = await apiClient.setupBlueprint.listSnapshots(targetCompany);
        setSnapshots(Array.isArray(res.items) ? res.items : []);
      } catch {
        setSnapshots([]);
      }
    },
    [editable],
  );

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    void Promise.allSettled([
      apiClient.setupBlueprint.getPresets(),
      apiClient.setupBlueprint.get(company),
    ])
      .then(([presetsRes, blueprintRes]) => {
        if (cancelled) return;
        if (presetsRes.status === "fulfilled") {
          setPresets(Array.isArray(presetsRes.value.items) ? presetsRes.value.items : []);
        }
        if (blueprintRes.status === "fulfilled" && blueprintRes.value?.item) {
          const normalized = normalizeBlueprint(
            blueprintRes.value.item,
            company ?? blueprintRes.value.item.company,
          );
          setBlueprint(normalized);
          void loadSnapshots(normalized.company);
        } else if (blueprintRes.status === "rejected") {
          setError(
            blueprintRes.reason instanceof Error
              ? blueprintRes.reason.message
              : "Gagal memuat blueprint perusahaan",
          );
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [company, editable, loadSnapshots]);

  const updateBlueprint = useCallback(
    (updater: (prev: CompanyBlueprint) => CompanyBlueprint) => {
      setBlueprint((prev) => (prev ? updater(prev) : prev));
    },
    [],
  );

  const applyPreset = (preset: CompanyBlueprintPreset) => {
    if (!editable) return;
    setStatus(null);
    updateBlueprint((prev) => {
      const presetProfile = preset.company_profile_json ?? {};
      return normalizeBlueprint(
        {
          company: prev.company,
          preset_id: preset.preset_id,
          company_profile_json: {
            ...presetProfile,
            company_name:
              prev.company_profile_json?.company_name || prev.company || company || "",
            npwp: prev.company_profile_json?.npwp ?? presetProfile.npwp ?? "",
            tax_enabled:
              prev.company_profile_json?.tax_enabled ?? presetProfile.tax_enabled ?? true,
          },
          enabled_areas_json: preset.enabled_areas_json,
          enabled_dashboard_tabs_json: preset.enabled_dashboard_tabs_json,
          numbering_rules_json: preset.numbering_rules_json,
          form_config_json: preset.form_config_json,
          workflow_rules_json: preset.workflow_rules_json,
          version: prev.version,
          setup_completed: prev.setup_completed,
        },
        prev.company,
      );
    });
  };

  const updateNumberingRule = (slug: string, patch: Partial<DocumentNumberingRule>) => {
    updateBlueprint((prev) => {
      const current =
        prev.numbering_rules_json[slug] ??
        DEFAULT_NUMBERING_RULES[slug] ?? {
          pattern: "",
          allow_manual: false,
        };
      return {
        ...prev,
        numbering_rules_json: {
          ...prev.numbering_rules_json,
          [slug]: { ...current, ...patch },
        },
      };
    });
  };

  const updateFormConfig = (
    slug: string,
    updater: (cfg: DocFormBlueprintConfig) => DocFormBlueprintConfig,
  ) => {
    updateBlueprint((prev) => {
      const current = prev.form_config_json[slug] ?? defaultDocConfig(slug);
      const next = updater({ ...current });
      const core = (CORE_FIELDS[slug] ?? []).map((f) => f.key);
      const required = ensureArrayUnique(next.required_fields ?? [], core);
      for (const coreField of core) {
        if (!required.includes(coreField)) required.push(coreField);
      }
      return {
        ...prev,
        form_config_json: {
          ...prev.form_config_json,
          [slug]: { ...next, required_fields: required },
        },
      };
    });
  };

  const updateWorkflow = (updater: (prev: WorkflowBlueprintRules) => WorkflowBlueprintRules) => {
    updateBlueprint((prev) => ({
      ...prev,
      workflow_rules_json: updater(prev.workflow_rules_json),
    }));
  };

  const currentFormConfig = useMemo(() => {
    if (!blueprint) return null;
    return blueprint.form_config_json[activeFormDoc] ?? defaultDocConfig(activeFormDoc);
  }, [blueprint, activeFormDoc]);

  const activeAreas = blueprint?.enabled_areas_json ?? [];
  const activeTabs = blueprint?.enabled_dashboard_tabs_json ?? [];

  const saveBlueprint = async () => {
    if (!blueprint || !editable) return;
    setSaving(true);
    setError(null);
    setStatus(null);
    try {
      const normalized = normalizeBlueprint(blueprint, company ?? blueprint.company);
      const payload = {
        ...normalized,
        enabled_areas_json: ensureArrayUnique(normalized.enabled_areas_json, [
          "beranda",
          "setelan",
        ]),
        enabled_dashboard_tabs_json: ensureArrayUnique(
          normalized.enabled_dashboard_tabs_json,
          ["ringkasan"],
        ),
        setup_completed: true,
        apply_production_stages: true,
      };
      const res = await apiClient.setupBlueprint.save(payload);
      const item = res?.item ? normalizeBlueprint(res.item, normalized.company) : normalized;
      setBlueprint(item);
      await loadSnapshots(item.company);
      await onBlueprintChanged?.();
      setStatus("Blueprint berhasil disimpan dan diterapkan ke server & semua klien.");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal menyimpan blueprint perusahaan.");
    } finally {
      setSaving(false);
    }
  };

  const rollbackSnapshot = async (snapshotId: string) => {
    if (!editable) return;
    setSaving(true);
    setError(null);
    setStatus(null);
    try {
      const res = await apiClient.setupBlueprint.rollback(snapshotId);
      if (res?.item) {
        const item = normalizeBlueprint(res.item, company ?? res.item.company);
        setBlueprint(item);
        await loadSnapshots(item.company);
      }
      await onBlueprintChanged?.();
      setStatus("Konfigurasi perusahaan berhasil dikembalikan dari riwayat.");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Gagal melakukan rollback blueprint.");
    } finally {
      setSaving(false);
    }
  };

  const toggleArea = (id: string, enabled: boolean) => {
    if (id === "beranda" || id === "setelan") return;
    updateBlueprint((prev) => ({
      ...prev,
      enabled_areas_json: enabled
        ? ensureArrayUnique([...prev.enabled_areas_json, id], ["beranda", "setelan"])
        : prev.enabled_areas_json.filter((a) => a !== id || a === "beranda" || a === "setelan"),
    }));
  };

  const toggleTab = (id: string, enabled: boolean) => {
    if (id === "ringkasan") return;
    updateBlueprint((prev) => ({
      ...prev,
      enabled_dashboard_tabs_json: enabled
        ? ensureArrayUnique([...prev.enabled_dashboard_tabs_json, id], ["ringkasan"])
        : prev.enabled_dashboard_tabs_json.filter((t) => t !== id || t === "ringkasan"),
    }));
  };

  const updateStage = (index: number, patch: Partial<WorkflowProductionStage>) => {
    updateWorkflow((prev) => {
      const stages = [...prev.production_stages];
      stages[index] = { ...stages[index], ...patch };
      return { ...prev, production_stages: stages };
    });
  };

  const reorderStage = (index: number, delta: number) => {
    updateWorkflow((prev) => {
      const target = index + delta;
      if (target < 0 || target >= prev.production_stages.length) return prev;
      const stages = [...prev.production_stages];
      [stages[index], stages[target]] = [stages[target], stages[index]];
      return { ...prev, production_stages: stages };
    });
  };

  const removeStage = (index: number) => {
    updateWorkflow((prev) => ({
      ...prev,
      production_stages: prev.production_stages.filter((_, i) => i !== index),
    }));
  };

  const addStage = () => {
    updateWorkflow((prev) => ({
      ...prev,
      production_stages: [...prev.production_stages, { name: "", sub_processes: [] }],
    }));
  };

  const reorderFlowStep = (flowKey: "sales_flow" | "purchase_flow", index: number, delta: number) => {
    updateWorkflow((prev) => {
      const list = [...(prev[flowKey] ?? [])];
      const target = index + delta;
      if (target < 0 || target >= list.length) return prev;
      [list[index], list[target]] = [list[target], list[index]];
      return { ...prev, [flowKey]: list };
    });
  };

  const toggleFlowStep = (flowKey: "sales_flow" | "purchase_flow", step: string) => {
    updateWorkflow((prev) => {
      const key = `${flowKey === "sales_flow" ? "sales" : "purchase"}:${step}`;
      const disabled = new Set(prev.disabled_flow_steps ?? []);
      if (disabled.has(key)) disabled.delete(key);
      else disabled.add(key);
      return { ...prev, disabled_flow_steps: Array.from(disabled) };
    });
  };

  if (loading && !blueprint) {
    return (
      <div className="countimo-card p-6 text-[13px]" style={{ color: "var(--text-secondary)" }}>
        Memuat Studio Setup Perusahaan...
      </div>
    );
  }

  if (!blueprint) {
    return (
      <div className="countimo-card p-6 space-y-3">
        <div className="text-[14px] font-semibold" style={{ color: "var(--text-primary)" }}>
          Studio Setup Perusahaan belum dapat dimuat.
        </div>
        {error && (
          <div
            className="px-3 py-2 rounded-lg text-[12.5px]"
            style={{
              backgroundColor: "var(--status-danger-soft)",
              color: "var(--status-danger)",
            }}
          >
            {error}
          </div>
        )}
      </div>
    );
  }

  const workflow = blueprint.workflow_rules_json;
  const tenorDays = workflow.default_payment_terms_days ?? 30;
  const standardTenors = [0, 7, 14, 30];
  const tenorValue = standardTenors.includes(tenorDays) ? String(tenorDays) : "custom";
  const profile = blueprint.company_profile_json;

  return (
    <div
      className="flex flex-col gap-4 h-full min-h-0"
      data-countimo-route="/setelan/setup_perusahaan"
      data-testid="company-setup-studio"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <span
              className="inline-flex h-9 w-9 items-center justify-center rounded-xl"
              style={{
                backgroundColor: "var(--status-info-soft)",
                color: "var(--status-info)",
              }}
            >
              <Building2 size={18} />
            </span>
            <h1
              className="m-0 font-semibold"
              style={{ fontSize: "var(--fs-h1)", color: "var(--text-primary)" }}
            >
              Studio Setup Perusahaan
            </h1>
          </div>
          <p
            className="m-0 mt-1 text-[13px]"
            style={{ color: "var(--text-secondary)" }}
          >
            Atur profil, modul, penomoran surat, kolom form, alur kerja, dan format cetak sekali di
            server — semua PC klien ikut tersinkron otomatis.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <span
            className="px-2.5 py-1 rounded-full text-[11.5px] font-medium"
            style={{
              backgroundColor: "var(--bg-subtle)",
              color: "var(--text-secondary)",
              border: "1px solid var(--border-default)",
            }}
          >
            Versi {blueprint.version ?? 0} • {blueprint.company}
          </span>
          <button
            type="button"
            aria-label="Muat ulang setup perusahaan"
            onClick={() => {
              void onBlueprintChanged?.();
              setStatus("Konfigurasi perusahaan dimuat ulang dari server.");
            }}
            className="countimo-btn-secondary inline-flex items-center gap-1.5 h-9 px-3 cursor-pointer"
          >
            <RefreshCw size={14} />
            <span>Muat Ulang</span>
          </button>
        </div>
      </div>

      {!editable && (
        <div
          data-testid="setup-readonly-banner"
          className="px-3.5 py-2.5 rounded-xl text-[12.5px]"
          style={{
            backgroundColor: "var(--status-info-soft)",
            color: "var(--status-info)",
          }}
        >
          Mode baca saja — hanya Admin Server (Tier 0) dan Admin Operasional (Tier 1) yang dapat
          mengubah Setup Perusahaan.
        </div>
      )}

      {error && (
        <div
          role="alert"
          className="px-3.5 py-2.5 rounded-xl text-[12.5px]"
          style={{
            backgroundColor: "var(--status-danger-soft)",
            color: "var(--status-danger)",
          }}
        >
          {error}
        </div>
      )}
      {status && (
        <div
          data-testid="setup-status"
          className="px-3.5 py-2.5 rounded-xl text-[12.5px]"
          style={{
            backgroundColor: "var(--status-success-soft, var(--accent-emerald-soft))",
            color: "var(--accent-emerald)",
          }}
        >
          {status}
        </div>
      )}

      {/* Quick Preset Bar */}
      <div className="countimo-card p-4">
        <div className="flex items-center justify-between gap-2 mb-3">
          <div>
            <h2 className="m-0 text-[14px] font-semibold" style={{ color: "var(--text-primary)" }}>
              Quick Preset Perusahaan
            </h2>
            <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
              Pilih satu kali klik untuk mengisi seluruh 5 langkah, lalu sesuaikan detailnya.
            </p>
          </div>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-5 gap-2.5">
          {presets.map((preset) => {
            const active = blueprint.preset_id === preset.preset_id;
            return (
              <button
                key={preset.preset_id}
                type="button"
                data-testid={`setup-preset-${preset.preset_id}`}
                disabled={!editable}
                onClick={() => applyPreset(preset)}
                className={`text-left p-3 rounded-xl border cursor-pointer transition-colors disabled:opacity-60 disabled:cursor-not-allowed ${
                  active
                    ? "border-brand-500 bg-brand-50/60 dark:bg-brand-500/10"
                    : "border-gray-200 dark:border-gray-800 bg-white dark:bg-white/[0.02] hover:border-brand-300"
                }`}
              >
                <div className="text-[12.5px] font-semibold" style={{ color: "var(--text-primary)" }}>
                  {preset.label}
                </div>
                <div className="mt-1 text-[11.5px] leading-snug" style={{ color: "var(--text-muted)" }}>
                  {preset.description}
                </div>
              </button>
            );
          })}
        </div>
      </div>

      {/* 5 Guided Steps */}
      <div className="flex flex-wrap items-center gap-1.5">
        {[
          { step: 1, label: "Profil, Modul & Dashboard" },
          { step: 2, label: "Penomoran Surat & Kode" },
          { step: 3, label: "Kolom Form & Aturan" },
          { step: 4, label: "Alur Kerja & Produksi" },
          { step: 5, label: "Format Cetak & Simpan" },
        ].map((item) => {
          const active = activeStep === item.step;
          return (
            <button
              key={item.step}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => setActiveStep(item.step)}
              className={`px-3 py-2 rounded-xl border text-[12.5px] font-medium cursor-pointer transition-colors ${
                active
                  ? "border-brand-500 bg-brand-50 text-brand-600 dark:bg-brand-500/15 dark:text-brand-400"
                  : "border-gray-200 dark:border-gray-800 bg-white dark:bg-white/[0.02] text-gray-600 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-white/[0.04]"
              }`}
            >
              {item.step}. {item.label}
            </button>
          );
        })}
      </div>

      <div className="countimo-card p-5 flex-1 min-h-0 overflow-y-auto space-y-5">
        {activeStep === 1 && (
          <div className="space-y-5">
            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Profil Perusahaan
              </h2>
              <div className="grid grid-cols-1 md:grid-cols-3 gap-3 mt-3">
                <label className="block text-[12px] font-medium" style={{ color: "var(--text-secondary)" }}>
                  Nama Perusahaan
                  <input
                    type="text"
                    data-testid="setup-company-name"
                    disabled={!editable}
                    value={String(profile.company_name ?? blueprint.company ?? "")}
                    onChange={(e) =>
                      updateBlueprint((prev) => ({
                        ...prev,
                        company_profile_json: {
                          ...prev.company_profile_json,
                          company_name: e.target.value,
                        },
                      }))
                    }
                    className="countimo-input mt-1 w-full h-10 px-3"
                  />
                </label>
                <label className="block text-[12px] font-medium" style={{ color: "var(--text-secondary)" }}>
                  NPWP Perusahaan
                  <input
                    type="text"
                    data-testid="setup-company-npwp"
                    disabled={!editable}
                    value={String(profile.npwp ?? "")}
                    onChange={(e) =>
                      updateBlueprint((prev) => ({
                        ...prev,
                        company_profile_json: {
                          ...prev.company_profile_json,
                          npwp: e.target.value,
                        },
                      }))
                    }
                    placeholder="16 digit NPWP / NITKU"
                    className="countimo-input mt-1 w-full h-10 px-3"
                  />
                </label>
                <div className="flex flex-col justify-end gap-1.5 pb-1">
                  <FieldCheckbox
                    checked={profile.tax_enabled !== false}
                    disabled={!editable}
                    label="PKP — aktifkan PPN 11%"
                    testId="setup-ppn-toggle"
                    onChange={(checked) =>
                      updateBlueprint((prev) => ({
                        ...prev,
                        company_profile_json: {
                          ...prev.company_profile_json,
                          tax_enabled: checked,
                          ppn_rate: checked ? 11 : 0,
                        },
                      }))
                    }
                  />
                  <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                    Tarif PPN Indonesia: 11% (opsional bila non-PKP).
                  </span>
                </div>
              </div>
            </div>

            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Modul Sidebar Aktif
              </h2>
              <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                Beranda &amp; Setelan selalu aktif agar pengguna tidak pernah terkunci.
              </p>
              <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2 mt-3">
                <FieldCheckbox
                  checked
                  disabled
                  label="Beranda (selalu aktif)"
                  onChange={() => {}}
                  testId="setup-area-beranda"
                />
                <FieldCheckbox
                  checked
                  disabled
                  label="Setelan (selalu aktif)"
                  onChange={() => {}}
                  testId="setup-area-setelan"
                />
                {AREA_OPTIONS.map((area) => (
                  <FieldCheckbox
                    key={area.id}
                    checked={activeAreas.includes(area.id)}
                    disabled={!editable}
                    label={area.label}
                    testId={`setup-area-${area.id}`}
                    onChange={(checked) => toggleArea(area.id, checked)}
                  />
                ))}
              </div>
            </div>

            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Tab Dashboard Beranda
              </h2>
              <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2 mt-3">
                {DASHBOARD_TAB_OPTIONS.map((tab) => (
                  <FieldCheckbox
                    key={tab.id}
                    checked={activeTabs.includes(tab.id)}
                    disabled={!editable || tab.id === "ringkasan"}
                    label={tab.id === "ringkasan" ? `${tab.label} (selalu aktif)` : tab.label}
                    testId={`setup-tab-${tab.id}`}
                    onChange={(checked) => toggleTab(tab.id, checked)}
                  />
                ))}
              </div>
            </div>
          </div>
        )}

        {activeStep === 2 && (
          <div className="space-y-4">
            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Penomoran Surat &amp; Kode Dokumen
              </h2>
              <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                Gunakan token {"{YYYY}"}, {"{YY}"}, {"{MM}"}, {"{DD}"}, {"{ROMAN_MM}"}, dan {"{####}"}.
                Perubahan langsung terlihat pada pratinjau.
              </p>
            </div>
            <div className="space-y-2.5">
              {NUMBERING_DOCUMENTS.map((doc) => {
                const rule = blueprint.numbering_rules_json[doc.slug] ?? {
                  pattern: DEFAULT_NUMBERING_RULES[doc.slug]?.pattern ?? "",
                  allow_manual: false,
                };
                const preview = previewNumberingPattern(rule.pattern, 1);
                return (
                  <div
                    key={doc.slug}
                    data-testid={`numbering-row-${doc.slug}`}
                    className="rounded-xl border p-3.5"
                    style={{
                      borderColor: "var(--border-default)",
                      backgroundColor: "var(--bg-subtle)",
                    }}
                  >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="text-[12.5px] font-semibold" style={{ color: "var(--text-primary)" }}>
                        {doc.label}
                      </div>
                      <FieldCheckbox
                        checked={Boolean(rule.allow_manual)}
                        disabled={!editable}
                        label="Izinkan nomor manual"
                        testId={`numbering-manual-${doc.slug}`}
                        onChange={(checked) =>
                          updateNumberingRule(doc.slug, { allow_manual: checked })
                        }
                      />
                    </div>
                    <div className="flex flex-wrap items-center gap-2 mt-2.5">
                      <input
                        type="text"
                        aria-label={`Pola nomor ${doc.label}`}
                        data-testid={`numbering-input-${doc.slug}`}
                        disabled={!editable}
                        value={rule.pattern}
                        onChange={(e) =>
                          updateNumberingRule(doc.slug, { pattern: e.target.value })
                        }
                        className="countimo-input h-9 px-3 flex-1 min-w-[220px] font-mono text-[12px]"
                      />
                      {["{YYYY}", "{MM}", "{ROMAN_MM}", "{####}"].map((token) => (
                        <button
                          key={token}
                          type="button"
                          disabled={!editable}
                          aria-label={`Sisipkan token ${token} ke ${doc.label}`}
                          onClick={() =>
                            updateNumberingRule(doc.slug, {
                              pattern: `${rule.pattern}${token}`,
                            })
                          }
                          className="h-8 px-2 rounded-lg border text-[11px] font-mono cursor-pointer disabled:opacity-50"
                          style={{
                            borderColor: "var(--border-default)",
                            backgroundColor: "var(--bg-surface)",
                            color: "var(--text-secondary)",
                          }}
                        >
                          + {token}
                        </button>
                      ))}
                    </div>
                    <div
                      className="mt-2 text-[11.5px]"
                      style={{ color: "var(--text-secondary)" }}
                    >
                      Pratinjau:{" "}
                      <span
                        data-testid={`numbering-preview-${doc.slug}`}
                        className="font-mono font-semibold"
                        style={{ color: "var(--accent-emerald)" }}
                      >
                        {preview}
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {activeStep === 3 && currentFormConfig && (
          <div className="space-y-4">
            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Checklist Kolom Form &amp; Aturan Dokumen
              </h2>
              <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                Field inti pembukuan/stok berstatus <strong>Wajib Sistem (Terkunci)</strong> agar
                HPP dan Buku Besar selalu akurat.
              </p>
            </div>
            <div className="grid grid-cols-1 lg:grid-cols-[220px_1fr] gap-4">
              <div className="space-y-1.5">
                {FORM_DOCUMENTS.map((doc) => {
                  const active = activeFormDoc === doc.slug;
                  return (
                    <button
                      key={doc.slug}
                      type="button"
                      data-testid={`form-doc-tab-${doc.slug}`}
                      onClick={() => setActiveFormDoc(doc.slug)}
                      className={`w-full text-left px-3 py-2.5 rounded-xl border text-[12.5px] font-medium cursor-pointer ${
                        active
                          ? "border-brand-500 bg-brand-50 text-brand-600 dark:bg-brand-500/15 dark:text-brand-400"
                          : "border-gray-200 dark:border-gray-800 bg-white dark:bg-white/[0.02]"
                      }`}
                    >
                      {doc.label}
                    </button>
                  );
                })}
              </div>
              <div
                className="rounded-xl border p-4 space-y-3"
                style={{
                  borderColor: "var(--border-default)",
                  backgroundColor: "var(--bg-subtle)",
                }}
              >
                <div className="text-[13px] font-semibold" style={{ color: "var(--text-primary)" }}>
                  {(FORM_DOCUMENTS.find((d) => d.slug === activeFormDoc)?.label ?? activeFormDoc)}
                </div>
                {(CORE_FIELDS[activeFormDoc] ?? []).map((field) => (
                  <div
                    key={field.key}
                    data-testid={`field-locked-${activeFormDoc}-${field.key}`}
                    className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg"
                    style={{
                      backgroundColor: "var(--bg-surface)",
                      border: "1px solid var(--border-hairline)",
                    }}
                  >
                    <label className="inline-flex items-center gap-2 text-[12.5px]" style={{ color: "var(--text-primary)" }}>
                      <input type="checkbox" checked disabled className="w-4 h-4 accent-[#2E6B9E] dark:accent-[#7CC4FA]" />
                      <span>{field.label}</span>
                    </label>
                    <span
                      className="px-2 py-0.5 rounded-full text-[10.5px] font-semibold"
                      style={{
                        backgroundColor: "var(--status-info-soft)",
                        color: "var(--status-info)",
                      }}
                    >
                      Wajib Sistem (Terkunci)
                    </span>
                  </div>
                ))}
                {(OPTIONAL_FIELDS[activeFormDoc] ?? []).map((field) => {
                  const visible = (currentFormConfig.visible_header_fields ?? []).includes(field.key);
                  const required = (currentFormConfig.required_fields ?? []).includes(field.key);
                  return (
                    <div
                      key={field.key}
                      data-testid={`field-optional-${activeFormDoc}-${field.key}`}
                      className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg"
                      style={{
                        backgroundColor: "var(--bg-surface)",
                        border: "1px solid var(--border-hairline)",
                      }}
                    >
                      <span className="text-[12.5px]" style={{ color: "var(--text-primary)" }}>
                        {field.label}
                      </span>
                      <div className="flex items-center gap-3">
                        <FieldCheckbox
                          checked={visible}
                          disabled={!editable}
                          label="Tampil"
                          testId={`field-visible-${activeFormDoc}-${field.key}`}
                          onChange={(checked) =>
                            updateFormConfig(activeFormDoc, (cfg) => ({
                              ...cfg,
                              visible_header_fields: checked
                                ? ensureArrayUnique([...(cfg.visible_header_fields ?? []), field.key], [])
                                : (cfg.visible_header_fields ?? []).filter((f) => f !== field.key),
                            }))
                          }
                        />
                        <FieldCheckbox
                          checked={required}
                          disabled={!editable}
                          label="Wajib"
                          testId={`field-required-${activeFormDoc}-${field.key}`}
                          onChange={(checked) =>
                            updateFormConfig(activeFormDoc, (cfg) => ({
                              ...cfg,
                              required_fields: checked
                                ? ensureArrayUnique([...(cfg.required_fields ?? []), field.key], [])
                                : (cfg.required_fields ?? []).filter((f) => f !== field.key),
                            }))
                          }
                        />
                      </div>
                    </div>
                  );
                })}
                <FieldCheckbox
                  checked={Boolean(currentFormConfig.enable_roll_calculator)}
                  disabled={!editable}
                  label="Kalkulator Roll (konversi berat ↔ meter)"
                  testId={`field-roll-${activeFormDoc}`}
                  onChange={(checked) =>
                    updateFormConfig(activeFormDoc, (cfg) => ({
                      ...cfg,
                      enable_roll_calculator: checked,
                    }))
                  }
                />
                {activeFormDoc === "delivery_note" && (
                  <FieldCheckbox
                    checked={currentFormConfig.hide_prices !== false}
                    disabled={!editable}
                    label="Sembunyikan Harga & Pajak di Layar Operasional"
                    testId="delivery-hide-prices-toggle"
                    onChange={(checked) =>
                      updateFormConfig("delivery_note", (cfg) => ({
                        ...cfg,
                        hide_prices: checked,
                      }))
                    }
                  />
                )}
                {activeFormDoc === "purchase_receipt" && (
                  <FieldCheckbox
                    checked={Boolean(currentFormConfig.require_supplier_delivery_note)}
                    disabled={!editable}
                    label="Wajibkan No. Surat Jalan Pemasok"
                    testId="require-supplier-delivery-note-toggle"
                    onChange={(checked) =>
                      updateFormConfig("purchase_receipt", (cfg) => ({
                        ...cfg,
                        require_supplier_delivery_note: checked,
                      }))
                    }
                  />
                )}
              </div>
            </div>
          </div>
        )}

        {activeStep === 4 && (
          <div className="space-y-5">
            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Alur Kerja Visual
              </h2>
              <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                Geser urutan kartu dengan panah atau nonaktifkan tahap yang tidak dipakai perusahaan.
              </p>
              {(
                [
                  { key: "sales_flow", title: "Alur Penjualan", prefix: "sales" },
                  { key: "purchase_flow", title: "Alur Pembelian", prefix: "purchase" },
                ] as const
              ).map((flow) => {
                const steps = workflow[flow.key] ?? [];
                return (
                  <div key={flow.key} className="mt-3">
                    <div className="text-[12px] font-semibold mb-2" style={{ color: "var(--text-secondary)" }}>
                      {flow.title}
                    </div>
                    <div className="flex flex-wrap items-stretch gap-2">
                      {steps.map((step, idx) => {
                        const disabled = (workflow.disabled_flow_steps ?? []).includes(
                          `${flow.prefix}:${step}`,
                        );
                        return (
                          <div key={`${flow.key}-${step}-${idx}`} className="flex items-center gap-1.5">
                            <div
                              data-testid={`flow-card-${flow.prefix}-${idx}`}
                              className={`rounded-xl border px-3 py-2 min-w-[160px] ${
                                disabled ? "opacity-50" : ""
                              }`}
                              style={{
                                borderColor: "var(--border-default)",
                                backgroundColor: "var(--bg-subtle)",
                              }}
                            >
                              <div className="text-[12px] font-medium" style={{ color: "var(--text-primary)" }}>
                                {step}
                              </div>
                              <div className="flex items-center gap-1 mt-1.5">
                                <button
                                  type="button"
                                  disabled={!editable || idx === 0}
                                  aria-label={`Geser ${step} ke kiri`}
                                  onClick={() => reorderFlowStep(flow.key, idx, -1)}
                                  className="p-1 rounded border-0 bg-transparent cursor-pointer disabled:opacity-30"
                                  style={{ color: "var(--text-secondary)" }}
                                >
                                  <ArrowLeft size={12} />
                                </button>
                                <button
                                  type="button"
                                  disabled={!editable || idx === steps.length - 1}
                                  aria-label={`Geser ${step} ke kanan`}
                                  onClick={() => reorderFlowStep(flow.key, idx, 1)}
                                  className="p-1 rounded border-0 bg-transparent cursor-pointer disabled:opacity-30"
                                  style={{ color: "var(--text-secondary)" }}
                                >
                                  <ArrowRight size={12} />
                                </button>
                                <button
                                  type="button"
                                  disabled={!editable}
                                  onClick={() => toggleFlowStep(flow.key, step)}
                                  className="ml-1 px-2 py-0.5 rounded-full border-0 text-[10.5px] cursor-pointer disabled:opacity-50"
                                  style={{
                                    backgroundColor: "var(--bg-surface)",
                                    color: "var(--text-secondary)",
                                  }}
                                >
                                  {disabled ? "Aktifkan" : "Nonaktifkan"}
                                </button>
                              </div>
                            </div>
                            {idx < steps.length - 1 && (
                              <ArrowRight size={14} style={{ color: "var(--text-muted)" }} />
                            )}
                          </div>
                        );
                      })}
                    </div>
                  </div>
                );
              })}
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              <label className="block text-[12px] font-medium" style={{ color: "var(--text-secondary)" }}>
                Tenor Pembayaran Default
                <select
                  aria-label="Tenor pembayaran default"
                  data-testid="setup-tenor-select"
                  disabled={!editable}
                  value={tenorValue}
                  onChange={(e) => {
                    const val = e.target.value;
                    updateWorkflow((prev) => ({
                      ...prev,
                      default_payment_terms_days: val === "custom" ? 45 : Number(val),
                    }));
                  }}
                  className="countimo-input mt-1 w-full h-10 px-3"
                >
                  <option value="0">Tunai (0 hari)</option>
                  <option value="7">NET 7</option>
                  <option value="14">NET 14</option>
                  <option value="30">NET 30</option>
                  <option value="custom">Kustom</option>
                </select>
                {tenorValue === "custom" && (
                  <input
                    type="number"
                    min={0}
                    max={365}
                    aria-label="Jumlah hari tenor kustom"
                    value={tenorDays}
                    disabled={!editable}
                    onChange={(e) =>
                      updateWorkflow((prev) => ({
                        ...prev,
                        default_payment_terms_days: Math.max(
                          0,
                          Math.min(365, Number(e.target.value) || 0),
                        ),
                      }))
                    }
                    className="countimo-input mt-2 w-full h-10 px-3"
                  />
                )}
              </label>
              <label className="block text-[12px] font-medium" style={{ color: "var(--text-secondary)" }}>
                Batas Nominal Persetujuan Atasan (Rp)
                <input
                  type="text"
                  inputMode="numeric"
                  aria-label="Batas nominal persetujuan atasan"
                  data-testid="setup-approval-threshold"
                  disabled={!editable}
                  value={workflow.approval_threshold_amount ?? ""}
                  onChange={(e) =>
                    updateWorkflow((prev) => ({
                      ...prev,
                      approval_threshold_amount: e.target.value.replace(/[^\d]/g, ""),
                    }))
                  }
                  className="countimo-input mt-1 w-full h-10 px-3"
                />
              </label>
            </div>

            <div>
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                    Tahapan &amp; Mesin Produksi
                  </h2>
                  <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                    Tersinkron ke master Tracking Produksi saat blueprint disimpan.
                  </p>
                </div>
                <button
                  type="button"
                  data-testid="add-production-stage"
                  disabled={!editable}
                  onClick={addStage}
                  className="countimo-btn-secondary inline-flex items-center gap-1.5 h-9 px-3 cursor-pointer disabled:opacity-50"
                >
                  <Plus size={14} />
                  <span>Tambah Tahap Produksi</span>
                </button>
              </div>
              <div className="space-y-2 mt-3">
                {workflow.production_stages.length === 0 && (
                  <div
                    className="py-5 rounded-xl border border-dashed text-center text-[12px]"
                    style={{
                      borderColor: "var(--border-default)",
                      color: "var(--text-muted)",
                    }}
                  >
                    Belum ada tahap produksi. Klik &ldquo;Tambah Tahap Produksi&rdquo; bila perusahaan
                    memakai manufaktur.
                  </div>
                )}
                {workflow.production_stages.map((stage, idx) => (
                  <div
                    key={idx}
                    className="grid grid-cols-1 md:grid-cols-[1fr_1.5fr_auto] gap-2 items-center rounded-xl border p-3"
                    style={{
                      borderColor: "var(--border-default)",
                      backgroundColor: "var(--bg-subtle)",
                    }}
                  >
                    <input
                      type="text"
                      aria-label={`Nama tahap ${idx + 1}`}
                      disabled={!editable}
                      value={stage.name}
                      placeholder={`Nama tahap ${idx + 1}`}
                      onChange={(e) => updateStage(idx, { name: e.target.value })}
                      className="countimo-input h-9 px-3 text-[12.5px]"
                    />
                    <input
                      type="text"
                      aria-label={`Sub-proses tahap ${idx + 1}`}
                      disabled={!editable}
                      value={stageSubDrafts[idx] ?? stage.sub_processes.join(", ")}
                      placeholder="Pisahkan dengan koma: Desain, Plat, Mesin Potong"
                      onChange={(e) => {
                        const raw = e.target.value;
                        setStageSubDrafts((prev) => ({ ...prev, [idx]: raw }));
                        updateStage(idx, {
                          sub_processes: raw
                            .split(",")
                            .map((s) => s.trim())
                            .filter(Boolean),
                        });
                      }}
                      onBlur={() => {
                        setStageSubDrafts((prev) => {
                          const next = { ...prev };
                          delete next[idx];
                          return next;
                        });
                      }}
                      className="countimo-input h-9 px-3 text-[12.5px]"
                    />
                    <div className="flex items-center gap-1">
                      <button
                        type="button"
                        disabled={!editable || idx === 0}
                        aria-label={`Naikkan tahap ${idx + 1}`}
                        onClick={() => reorderStage(idx, -1)}
                        className="p-2 rounded-lg border-0 bg-transparent cursor-pointer disabled:opacity-30"
                        style={{ color: "var(--text-secondary)" }}
                      >
                        <ChevronUp size={14} />
                      </button>
                      <button
                        type="button"
                        disabled={!editable || idx === workflow.production_stages.length - 1}
                        aria-label={`Turunkan tahap ${idx + 1}`}
                        onClick={() => reorderStage(idx, 1)}
                        className="p-2 rounded-lg border-0 bg-transparent cursor-pointer disabled:opacity-30"
                        style={{ color: "var(--text-secondary)" }}
                      >
                        <ChevronDown size={14} />
                      </button>
                      <button
                        type="button"
                        disabled={!editable}
                        aria-label={`Hapus tahap ${idx + 1}`}
                        onClick={() => removeStage(idx)}
                        className="p-2 rounded-lg border-0 bg-transparent cursor-pointer disabled:opacity-30"
                        style={{ color: "var(--status-danger)" }}
                      >
                        <Trash2 size={14} />
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {activeStep === 5 && (
          <div className="space-y-5">
            <div>
              <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                Format Cetak Utama
              </h2>
              <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                Sesuaikan kop, logo, watermark, dan tata letak dokumen di Print Designer.
              </p>
              <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-2.5 mt-3">
                {PRINT_FORMATS.map((fmt) => (
                  <div
                    key={fmt.slug}
                    className="flex items-center justify-between gap-2 rounded-xl border p-3"
                    style={{
                      borderColor: "var(--border-default)",
                      backgroundColor: "var(--bg-subtle)",
                    }}
                  >
                    <span className="inline-flex items-center gap-2 text-[12.5px] font-medium" style={{ color: "var(--text-primary)" }}>
                      <Printer size={14} style={{ color: "var(--text-muted)" }} />
                      {fmt.label}
                    </span>
                    <button
                      type="button"
                      onClick={() => onOpenPrintDesigner?.(fmt.slug)}
                      className="countimo-btn-secondary h-8 px-2.5 text-[11px] cursor-pointer"
                    >
                      Buka di Print Designer
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <div
              className="rounded-xl border p-4 flex flex-wrap items-center justify-between gap-3"
              style={{
                borderColor: "var(--border-default)",
                backgroundColor: "var(--bg-subtle)",
              }}
            >
              <div>
                <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                  Ringkasan Siap Terapkan
                </h2>
                <p className="m-0 mt-0.5 text-[12px]" style={{ color: "var(--text-muted)" }}>
                  {blueprint.enabled_areas_json.length} modul aktif •{" "}
                  {Object.keys(blueprint.numbering_rules_json).length} pola nomor •{" "}
                  {workflow.production_stages.length} tahap produksi • Tenor{" "}
                  {workflow.default_payment_terms_days} hari
                </p>
              </div>
              <button
                type="button"
                data-testid="setup-save-btn"
                disabled={!editable || saving}
                onClick={() => void saveBlueprint()}
                className="countimo-btn-primary inline-flex items-center gap-2 h-10 px-4 cursor-pointer disabled:opacity-50"
              >
                <Save size={15} />
                <span>
                  {saving
                    ? "Menyimpan..."
                    : "Simpan & Terapkan ke Server & Semua Klien"}
                </span>
              </button>
            </div>

            <div className="rounded-xl border p-4" style={{ borderColor: "var(--border-default)" }}>
              <div className="flex items-center justify-between gap-2 mb-3">
                <h2 className="m-0 text-[15px] font-semibold" style={{ color: "var(--text-primary)" }}>
                  Riwayat &amp; Rollback
                </h2>
                <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                  {snapshots.length} snapshot tersimpan
                </span>
              </div>
              {snapshots.length === 0 ? (
                <div className="text-[12.5px]" style={{ color: "var(--text-muted)" }}>
                  Belum ada riwayat perubahan. Setiap penyimpanan berikutnya akan otomatis membuat
                  snapshot versi sebelumnya.
                </div>
              ) : (
                <div className="space-y-2" data-testid="snapshot-list">
                  {snapshots.map((snap) => (
                    <div
                      key={snap.id}
                      className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg"
                      style={{
                        backgroundColor: "var(--bg-subtle)",
                        border: "1px solid var(--border-hairline)",
                      }}
                    >
                      <div>
                        <div className="text-[12.5px] font-medium" style={{ color: "var(--text-primary)" }}>
                          Versi {snap.version} • {snap.summary}
                        </div>
                        <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                          {snap.created_by} • {snap.created_at}
                        </div>
                      </div>
                      <button
                        type="button"
                        disabled={!editable || saving}
                        data-testid={`rollback-${snap.id}`}
                        onClick={() => void rollbackSnapshot(snap.id)}
                        className="countimo-btn-secondary inline-flex items-center gap-1.5 h-8 px-3 text-[11.5px] cursor-pointer disabled:opacity-50"
                      >
                        <RotateCcw size={13} />
                        <span>Kembalikan (Rollback)</span>
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
