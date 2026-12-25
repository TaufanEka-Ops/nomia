import { useCallback, useEffect, useMemo, useState, type FormEvent, type ReactNode } from "react";
import {
  ClipboardCopy,
  Factory,
  History,
  ListChecks,
  Pencil,
  Plus,
  Save,
  Settings2,
  Trash2,
  X,
} from "lucide-react";
import {
  apiClient,
  type ProductionOrderLog,
  type ProductionOrdersResponse,
  type ProductionReferences,
  type ProductionStageMaster,
  type ProductionTemplateItem,
  type ProductionTrackerOrder,
  type ProductionTrackerSummary,
  type ProductionTrackingStatus,
  type ProductionTrackingStep,
  type ProductionUpdatePayload,
} from "../engine/apiClient";
import { errorMessage } from "./domainViewUtils";
import { ErrorBanner, PageHeader, inputStyle } from "./phase3/Phase3Shared";

const STATUS_OPTIONS: Array<{ value: ProductionTrackingStatus; label: string }> = [
  { value: "disiapkan", label: "Disiapkan" },
  { value: "berjalan", label: "Berjalan" },
  { value: "selesai", label: "Selesai" },
  { value: "terkendala", label: "Terkendala" },
];

const STATUS_LABEL: Record<string, string> = {
  disiapkan: "Disiapkan",
  berjalan: "Berjalan",
  selesai: "Selesai",
  terkendala: "Terkendala",
};

const FILTERS: Array<{ id: string; label: string }> = [
  { id: "semua", label: "Semua" },
  { id: "berjalan", label: "Berjalan" },
  { id: "disiapkan", label: "Disiapkan" },
  { id: "terkendala", label: "Terkendala" },
  { id: "selesai", label: "Selesai" },
  { id: "pending", label: "Pending Konfirmasi" },
];

function emptySummary(): ProductionTrackerSummary {
  return {
    total: 0,
    disiapkan: 0,
    berjalan: 0,
    selesai: 0,
    terkendala: 0,
    pending_confirmation: 0,
  };
}

function computeSummary(items: ProductionTrackerOrder[]): ProductionTrackerSummary {
  const summary = emptySummary();
  for (const item of items) {
    summary.total += 1;
    if (item.status === "disiapkan") summary.disiapkan += 1;
    else if (item.status === "berjalan") summary.berjalan += 1;
    else if (item.status === "selesai") summary.selesai += 1;
    else if (item.status === "terkendala") summary.terkendala += 1;
    if (item.pending_update_json) summary.pending_confirmation += 1;
  }
  return summary;
}

function parseSubprocessInput(raw: string): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const part of raw.split(/[\n,;]+/)) {
    const trimmed = part.trim();
    if (!trimmed || seen.has(trimmed)) continue;
    seen.add(trimmed);
    out.push(trimmed);
  }
  return out;
}

function formatDate(value: string | null | undefined): string {
  if (!value) return "—";
  const text = String(value);
  return text.length >= 10 ? text.slice(0, 10) : text;
}

function formatDateTime(value: string | null | undefined): string {
  if (!value) return "—";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString("id-ID", { dateStyle: "medium", timeStyle: "short" });
}

function statusTone(status: string, issueAlert = false) {
  if (issueAlert || status === "terkendala") {
    return {
      solid: "var(--status-danger)",
      text: "var(--status-danger)",
      soft: "var(--status-danger-soft)",
      border: "var(--status-danger)",
    };
  }
  if (status === "selesai") {
    return {
      solid: "var(--status-success)",
      text: "var(--status-success)",
      soft: "var(--status-success-soft)",
      border: "var(--status-success)",
    };
  }
  if (status === "berjalan") {
    return {
      solid: "var(--status-info)",
      text: "var(--status-info)",
      soft: "var(--status-info-soft)",
      border: "var(--status-info)",
    };
  }
  return {
    solid: "var(--status-warn)",
    text: "var(--status-warn)",
    soft: "var(--status-warn-soft)",
    border: "var(--status-warn)",
  };
}

function logActionLabel(action: string): string {
  switch (action) {
    case "created":
      return "Order dibuat";
    case "submitted":
      return "Update dikirim";
    case "confirmed":
      return "Update dikonfirmasi";
    case "rejected":
      return "Update ditolak";
    case "direct_updated":
      return "Update langsung";
    case "issue_flagged":
      return "Kendala dilaporkan";
    default:
      return action;
  }
}

function ModalShell({
  title,
  children,
  onClose,
  testId,
  wide = false,
}: {
  title: string;
  children: ReactNode;
  onClose: () => void;
  testId?: string;
  wide?: boolean;
}) {
  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto bg-black/40 p-4"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      data-testid={testId}
    >
      <div
        className={`countimo-card w-full ${wide ? "max-w-4xl" : "max-w-2xl"} my-6 space-y-4 p-4`}
        style={{ backgroundColor: "var(--bg-surface)" }}
      >
        <div className="flex items-center justify-between gap-2">
          <h2 className="m-0 text-[15px] font-semibold">{title}</h2>
          <button
            type="button"
            aria-label="Tutup"
            onClick={onClose}
            className="countimo-btn-secondary inline-flex h-8 w-8 items-center justify-center"
          >
            <X size={15} />
          </button>
        </div>
        {children}
      </div>
    </div>
  );
}

function SmallButton({
  children,
  onClick,
  disabled = false,
  testId,
  tone = "secondary",
  type = "button",
}: {
  children: ReactNode;
  onClick?: () => void;
  disabled?: boolean;
  testId?: string;
  tone?: "primary" | "secondary" | "danger";
  type?: "button" | "submit";
}) {
  const style: React.CSSProperties | undefined =
    tone === "danger"
      ? {
          backgroundColor: "var(--status-danger-soft)",
          color: "var(--status-danger)",
          border: "1px solid var(--status-danger)",
          borderRadius: "8px",
        }
      : undefined;
  const baseClass =
    tone === "primary"
      ? "countimo-btn-primary inline-flex h-8 items-center gap-1.5 px-3 text-[11.5px]"
      : tone === "danger"
        ? "inline-flex h-8 items-center gap-1.5 px-3 text-[11.5px]"
        : "countimo-btn-secondary inline-flex h-8 items-center gap-1.5 px-3 text-[11.5px]";
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={disabled}
      data-testid={testId}
      className={`${baseClass} cursor-pointer disabled:opacity-60`}
      style={style}
    >
      {children}
    </button>
  );
}

export function ProductionTrackingView() {
  const [stages, setStages] = useState<ProductionStageMaster[]>([]);
  const [templates, setTemplates] = useState<ProductionTemplateItem[]>([]);
  const [orders, setOrders] = useState<ProductionTrackerOrder[]>([]);
  const [summary, setSummary] = useState<ProductionTrackerSummary>(emptySummary);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState("semua");

  // Master divisi/tahap modal
  const [stageModalOpen, setStageModalOpen] = useState(false);
  const [stageError, setStageError] = useState<string | null>(null);
  const [stageForm, setStageForm] = useState({
    id: null as string | null,
    name: "",
    sort_order: "0",
    subProcessesText: "",
    head_user_id: "",
    head_role: "",
  });

  // Tambah order modal
  const [orderModalOpen, setOrderModalOpen] = useState(false);
  const [orderError, setOrderError] = useState<string | null>(null);
  const [references, setReferences] = useState<ProductionReferences | null>(null);
  const [selectedSalesOrder, setSelectedSalesOrder] = useState("");
  const [selectedWorkOrder, setSelectedWorkOrder] = useState("");
  const [orderForm, setOrderForm] = useState({
    order_no: "",
    spk_no: "",
    spk_issued: false,
    customer_name: "",
    product_name: "",
    qty: "1",
    uom: "Pcs",
    due_date: "",
  });
  const [stageSelection, setStageSelection] = useState<
    Record<string, { included: boolean; subprocesses: string[] }>
  >({});
  const [selectedTemplateId, setSelectedTemplateId] = useState("");
  const [templateName, setTemplateName] = useState("");

  // Update proses modal
  const [updateTarget, setUpdateTarget] = useState<ProductionTrackerOrder | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [updateForm, setUpdateForm] = useState({
    stageKey: "",
    subprocess: "",
    status: "berjalan" as ProductionTrackingStatus,
    note: "",
    spk_issued: false,
    spk_no: "",
  });

  // Riwayat / laporan modal
  const [historyTarget, setHistoryTarget] = useState<ProductionTrackerOrder | null>(null);
  const [historyLogs, setHistoryLogs] = useState<ProductionOrderLog[]>([]);
  const [historyLoading, setHistoryLoading] = useState(false);
  const [historyError, setHistoryError] = useState<string | null>(null);

  const loadData = useCallback(async (showSpinner = true) => {
    if (showSpinner) setLoading(true);
    setError(null);
    try {
      const [stageRes, orderRes, templateRes] = await Promise.all([
        apiClient.productionTracking.listStages(),
        apiClient.productionTracking.listOrders(),
        apiClient.productionTracking.listTemplates(),
      ]);
      const stageItems = Array.isArray(stageRes?.items) ? stageRes.items : [];
      const templateItems = Array.isArray(templateRes?.items) ? templateRes.items : [];
      const orderItems = Array.isArray(orderRes?.items) ? orderRes.items : [];
      setStages(stageItems);
      setTemplates(templateItems);
      setOrders(orderItems);
      setSummary(orderRes?.summary ?? computeSummary(orderItems));
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat data Tracking Produksi"));
    } finally {
      if (showSpinner) setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadData();
  }, [loadData]);

  const reloadOrdersOnly = useCallback(async () => {
    try {
      const res: ProductionOrdersResponse = await apiClient.productionTracking.listOrders();
      const orderItems = Array.isArray(res?.items) ? res.items : [];
      setOrders(orderItems);
      setSummary(res?.summary ?? computeSummary(orderItems));
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat ulang antrean produksi"));
    }
  }, []);

  const filteredOrders = useMemo(() => {
    const query = search.trim().toLowerCase();
    return orders.filter((order) => {
      if (filter === "pending") {
        if (!order.pending_update_json) return false;
      } else if (filter !== "semua" && order.status !== filter) {
        return false;
      }
      if (!query) return true;
      const haystack = [
        order.customer_name,
        order.order_no ?? "",
        order.spk_no ?? "",
        order.product_name,
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(query);
    });
  }, [orders, search, filter]);

  const pendingStageLabel = useCallback(
    (order: ProductionTrackerOrder) => {
      const stage = stages.find((item) => item.id === order.pending_stage_id);
      if (stage?.name) return stage.name;
      const pendingPayload = order.pending_update_json as { stage_name?: unknown } | null;
      if (pendingPayload && typeof pendingPayload.stage_name === "string") {
        return pendingPayload.stage_name;
      }
      return "Divisi";
    },
    [stages],
  );

  const openManageStages = () => {
    setStageError(null);
    setStageModalOpen(true);
  };

  const startEditStage = (stage: ProductionStageMaster) => {
    setStageError(null);
    setStageForm({
      id: stage.id,
      name: stage.name,
      sort_order: String(stage.sort_order ?? 0),
      subProcessesText: Array.isArray(stage.sub_processes) ? stage.sub_processes.join(", ") : "",
      head_user_id: stage.head_user_id ?? "",
      head_role: stage.head_role ?? "",
    });
  };

  const resetStageForm = () => {
    setStageForm({
      id: null,
      name: "",
      sort_order: "0",
      subProcessesText: "",
      head_user_id: "",
      head_role: "",
    });
    setStageError(null);
  };

  const saveStage = async (event?: FormEvent) => {
    event?.preventDefault();
    setStageError(null);
    const name = stageForm.name.trim();
    if (!name) {
      setStageError("Nama divisi/tahap wajib diisi.");
      return;
    }
    const sortOrder = Number.parseInt(stageForm.sort_order || "0", 10);
    const payload = {
      name,
      sort_order: Number.isFinite(sortOrder) ? sortOrder : 0,
      sub_processes: parseSubprocessInput(stageForm.subProcessesText),
      head_user_id: stageForm.head_user_id.trim() || null,
      head_role: stageForm.head_role.trim() || null,
    };
    setBusy(true);
    try {
      if (stageForm.id) {
        await apiClient.productionTracking.updateStage(stageForm.id, payload);
        setNotice(`Divisi/tahap "${name}" berhasil diperbarui.`);
      } else {
        await apiClient.productionTracking.createStage(payload);
        setNotice(`Divisi/tahap "${name}" berhasil ditambahkan.`);
      }
      resetStageForm();
      await loadData(false);
    } catch (err) {
      setStageError(errorMessage(err, "Gagal menyimpan divisi/tahap"));
    } finally {
      setBusy(false);
    }
  };

  const deleteStage = async (stage: ProductionStageMaster) => {
    if (
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(`Hapus divisi/tahap "${stage.name}"?`)
    ) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await apiClient.productionTracking.deleteStage(stage.id);
      if (stageForm.id === stage.id) resetStageForm();
      setNotice(`Divisi/tahap "${stage.name}" dihapus.`);
      await loadData(false);
    } catch (err) {
      setError(errorMessage(err, "Gagal menghapus divisi/tahap"));
    } finally {
      setBusy(false);
    }
  };

  const openOrderModal = () => {
    setOrderError(null);
    setNotice(null);
    setOrderForm({
      order_no: "",
      spk_no: "",
      spk_issued: false,
      customer_name: "",
      product_name: "",
      qty: "1",
      uom: "Pcs",
      due_date: "",
    });
    const selection: Record<string, { included: boolean; subprocesses: string[] }> = {};
    for (const stage of stages) {
      selection[stage.id] = { included: false, subprocesses: [] };
    }
    setStageSelection(selection);
    setSelectedSalesOrder("");
    setSelectedWorkOrder("");
    setSelectedTemplateId("");
    setTemplateName("");
    setReferences(null);
    setOrderModalOpen(true);
    void apiClient.productionTracking
      .getReferences()
      .then((res) => {
        setReferences({
          sales_orders: Array.isArray(res?.sales_orders) ? res.sales_orders : [],
          work_orders: Array.isArray(res?.work_orders) ? res.work_orders : [],
        });
      })
      .catch(() => {
        setReferences({ sales_orders: [], work_orders: [] });
      });
  };

  const toggleStageSelection = (stageId: string) => {
    setStageSelection((prev) => {
      const current = prev[stageId] ?? { included: false, subprocesses: [] };
      return {
        ...prev,
        [stageId]: { ...current, included: !current.included },
      };
    });
  };

  const toggleSubprocessSelection = (stageId: string, subprocess: string) => {
    setStageSelection((prev) => {
      const current = prev[stageId] ?? { included: false, subprocesses: [] };
      const exists = current.subprocesses.includes(subprocess);
      return {
        ...prev,
        [stageId]: {
          included: current.included,
          subprocesses: exists
            ? current.subprocesses.filter((item) => item !== subprocess)
            : [...current.subprocesses, subprocess],
        },
      };
    });
  };

  const buildSelectedSteps = (): ProductionTrackingStep[] =>
    stages
      .filter((stage) => stageSelection[stage.id]?.included)
      .map((stage) => ({
        stage_id: stage.id,
        stage_name: stage.name,
        selected_subprocesses: stageSelection[stage.id]?.subprocesses ?? [],
        active_subprocess: null,
        status: "disiapkan",
        note: "",
      }));

  const applyTemplate = () => {
    setOrderError(null);
    if (!selectedTemplateId) {
      setOrderError("Pilih template alur terlebih dahulu.");
      return;
    }
    const template = templates.find((item) => item.id === selectedTemplateId);
    if (!template) {
      setOrderError("Template alur tidak ditemukan.");
      return;
    }
    const next: Record<string, { included: boolean; subprocesses: string[] }> = {};
    for (const stage of stages) {
      next[stage.id] = { included: false, subprocesses: [] };
    }
    const steps = Array.isArray(template.steps_json) ? template.steps_json : [];
    for (const step of steps) {
      const stage = stages.find(
        (item) =>
          (step.stage_id && item.id === step.stage_id) || item.name === step.stage_name,
      );
      if (!stage) continue;
      const wanted = Array.isArray(step.selected_subprocesses)
        ? step.selected_subprocesses.filter(
            (sub) => Array.isArray(stage.sub_processes) && stage.sub_processes.includes(sub),
          )
        : [];
      next[stage.id] = { included: true, subprocesses: wanted };
    }
    setStageSelection(next);
  };

  const saveSelectionAsTemplate = async () => {
    setOrderError(null);
    const name = templateName.trim();
    if (!name) {
      setOrderError("Nama template alur wajib diisi.");
      return;
    }
    const steps = buildSelectedSteps();
    if (steps.length === 0) {
      setOrderError("Pilih minimal satu tahap sebelum menyimpan template alur.");
      return;
    }
    setBusy(true);
    try {
      const res = await apiClient.productionTracking.createTemplate({ name, steps_json: steps });
      setTemplates((prev) => [res.item, ...prev.filter((item) => item.id !== res.item.id)]);
      setTemplateName("");
      setNotice(`Template alur "${name}" berhasil disimpan.`);
    } catch (err) {
      setOrderError(errorMessage(err, "Gagal menyimpan template alur"));
    } finally {
      setBusy(false);
    }
  };

  const handleCreateOrder = async (event?: FormEvent) => {
    event?.preventDefault();
    setOrderError(null);
    const customerName = orderForm.customer_name.trim();
    const productName = orderForm.product_name.trim();
    if (!customerName) {
      setOrderError("Nama customer wajib diisi.");
      return;
    }
    if (!productName) {
      setOrderError("Nama produk wajib diisi.");
      return;
    }
    const steps = buildSelectedSteps();
    if (steps.length === 0) {
      setOrderError("Pilih minimal satu tahap produksi untuk order ini.");
      return;
    }
    const qtyNumber = Number(orderForm.qty || "1");
    if (!Number.isFinite(qtyNumber) || qtyNumber <= 0) {
      setOrderError("Qty harus berupa angka lebih besar dari 0.");
      return;
    }
    setBusy(true);
    try {
      await apiClient.productionTracking.createOrder({
        order_no: orderForm.order_no.trim() || null,
        spk_no: orderForm.spk_no.trim() || null,
        spk_issued: orderForm.spk_issued,
        customer_name: customerName,
        product_name: productName,
        qty: orderForm.qty.trim() || "1",
        uom: orderForm.uom.trim() || "Pcs",
        due_date: orderForm.due_date || null,
        steps_json: steps,
      });
      setOrderModalOpen(false);
      setNotice("Order tracking berhasil dibuat.");
      await loadData(false);
    } catch (err) {
      setOrderError(errorMessage(err, "Gagal menyimpan order tracking"));
    } finally {
      setBusy(false);
    }
  };

  const updateStageOptions = useMemo(() => {
    if (!updateTarget) return [];
    const steps = Array.isArray(updateTarget.steps_json) ? updateTarget.steps_json : [];
    if (steps.length > 0) {
      return steps.map((step, index) => ({
        key: step.stage_id || step.stage_name || String(index),
        stage_id: step.stage_id,
        name: step.stage_name,
        subprocesses: Array.isArray(step.selected_subprocesses)
          ? step.selected_subprocesses
          : [],
      }));
    }
    return stages.map((stage) => ({
      key: stage.id,
      stage_id: stage.id,
      name: stage.name,
      subprocesses: Array.isArray(stage.sub_processes) ? stage.sub_processes : [],
    }));
  }, [updateTarget, stages]);

  const selectedUpdateStage = useMemo(
    () => updateStageOptions.find((item) => item.key === updateForm.stageKey) ?? null,
    [updateStageOptions, updateForm.stageKey],
  );

  const updateSubprocessOptions = useMemo(() => {
    const base = selectedUpdateStage?.subprocesses ?? [];
    const values = new Set(base);
    if (updateForm.subprocess.trim()) values.add(updateForm.subprocess.trim());
    return Array.from(values);
  }, [selectedUpdateStage, updateForm.subprocess]);

  const openUpdateModal = (order: ProductionTrackerOrder) => {
    const steps = Array.isArray(order.steps_json) ? order.steps_json : [];
    const firstStep = steps[0];
    const currentStep =
      steps.find(
        (step) =>
          (order.current_stage_id && step.stage_id === order.current_stage_id) ||
          (order.current_stage_name && step.stage_name === order.current_stage_name),
      ) ?? firstStep;
    setUpdateTarget(order);
    setUpdateError(null);
    setUpdateForm({
      stageKey: currentStep
        ? currentStep.stage_id || currentStep.stage_name
        : stages[0]?.id ?? "",
      subprocess: order.current_subprocess ?? currentStep?.active_subprocess ?? "",
      status: order.status,
      note: "",
      spk_issued: order.spk_issued,
      spk_no: order.spk_no ?? "",
    });
  };

  const handleUpdateSubmit = async (event?: FormEvent) => {
    event?.preventDefault();
    setUpdateError(null);
    if (!updateTarget) return;
    if (updateForm.status === "terkendala" && !updateForm.note.trim()) {
      setUpdateError("Keterangan wajib diisi jika status Terkendala.");
      return;
    }
    const stageName = selectedUpdateStage?.name ?? updateTarget.current_stage_name ?? "";
    const existingSteps = Array.isArray(updateTarget.steps_json) ? updateTarget.steps_json : [];
    let matched = false;
    const nextSteps: ProductionTrackingStep[] = existingSteps.map((step) => {
      const sameStage =
        (selectedUpdateStage?.stage_id && step.stage_id === selectedUpdateStage.stage_id) ||
        (stageName && step.stage_name === stageName);
      if (!sameStage) return step;
      matched = true;
      const sub = updateForm.subprocess.trim();
      const selected = Array.isArray(step.selected_subprocesses)
        ? [...step.selected_subprocesses]
        : [];
      if (sub && !selected.includes(sub)) selected.push(sub);
      return {
        ...step,
        stage_name: stageName || step.stage_name,
        active_subprocess: sub || null,
        selected_subprocesses: selected,
        status: updateForm.status,
        note: updateForm.note.trim(),
      };
    });
    if (!matched && stageName) {
      nextSteps.push({
        stage_id: selectedUpdateStage?.stage_id ?? "",
        stage_name: stageName,
        selected_subprocesses: updateForm.subprocess.trim() ? [updateForm.subprocess.trim()] : [],
        active_subprocess: updateForm.subprocess.trim() || null,
        status: updateForm.status,
        note: updateForm.note.trim(),
      });
    }
    const payload: ProductionUpdatePayload = {
      stage_id: selectedUpdateStage?.stage_id ?? null,
      stage_name: stageName,
      subprocess: updateForm.subprocess.trim() || null,
      status: updateForm.status,
      note: updateForm.note.trim(),
      spk_issued: updateForm.spk_issued,
      spk_no: updateForm.spk_no.trim() || null,
      steps_json: nextSteps,
    };
    setBusy(true);
    try {
      const res = await apiClient.productionTracking.submitOrderUpdate(updateTarget.id, payload);
      setUpdateTarget(null);
      setNotice(
        res.requires_confirmation
          ? "Update dikirim dan menunggu konfirmasi Kepala Divisi."
          : "Update proses berhasil disimpan.",
      );
      await loadData(false);
    } catch (err) {
      setUpdateError(errorMessage(err, "Gagal mengirim update proses"));
    } finally {
      setBusy(false);
    }
  };

  const handleConfirmUpdate = async (
    order: ProductionTrackerOrder,
    decision: "approve" | "reject",
  ) => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      await apiClient.productionTracking.confirmOrderUpdate(order.id, {
        decision,
        ...(decision === "reject" ? { note: "Ditolak oleh Kepala Divisi" } : {}),
      });
      setNotice(
        decision === "approve"
          ? "Update proses telah dikonfirmasi Kepala Divisi."
          : "Update proses ditolak oleh Kepala Divisi.",
      );
      await reloadOrdersOnly();
    } catch (err) {
      setError(errorMessage(err, "Gagal memproses konfirmasi Kepala Divisi"));
    } finally {
      setBusy(false);
    }
  };

  const copyCustomerUpdate = async (order: ProductionTrackerOrder) => {
    setError(null);
    setNotice(null);
    const text = [
      `No. Order: ${order.order_no || "-"}`,
      `Produk: ${order.product_name}`,
      `Customer: ${order.customer_name}`,
      `Antrean: #${order.queue_no}`,
      `Tahap saat ini: ${order.current_stage_name || "-"}${
        order.current_subprocess ? ` (${order.current_subprocess})` : ""
      }`,
      `Status: ${STATUS_LABEL[order.status] ?? order.status}`,
      `Keterangan: ${order.status_note?.trim() || "-"}`,
    ].join("\n");
    try {
      if (typeof navigator !== "undefined" && navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      } else if (typeof document !== "undefined") {
        const area = document.createElement("textarea");
        area.value = text;
        area.style.position = "fixed";
        area.style.opacity = "0";
        document.body.appendChild(area);
        area.select();
        document.execCommand("copy");
        document.body.removeChild(area);
      }
      setNotice("Ringkasan update customer berhasil disalin.");
    } catch (err) {
      setError(errorMessage(err, "Gagal menyalin ringkasan update customer"));
    }
  };

  const openHistory = async (order: ProductionTrackerOrder) => {
    setHistoryTarget(order);
    setHistoryLogs([]);
    setHistoryError(null);
    setHistoryLoading(true);
    try {
      const res = await apiClient.productionTracking.listOrderLogs(order.id);
      setHistoryLogs(Array.isArray(res?.items) ? res.items : []);
    } catch (err) {
      setHistoryError(errorMessage(err, "Gagal memuat riwayat order"));
    } finally {
      setHistoryLoading(false);
    }
  };

  const onPickSalesOrder = (name: string) => {
    setSelectedSalesOrder(name);
    const selected = references?.sales_orders.find((item) => item.name === name);
    if (!selected) return;
    setOrderForm((prev) => ({
      ...prev,
      order_no: selected.name,
      customer_name: selected.customer_name ?? prev.customer_name,
      due_date: selected.delivery_date ?? prev.due_date,
    }));
  };

  const onPickWorkOrder = (name: string) => {
    setSelectedWorkOrder(name);
    const selected = references?.work_orders.find((item) => item.name === name);
    if (!selected) return;
    const linkedSales = selected.sales_order
      ? references?.sales_orders.find((item) => item.name === selected.sales_order)
      : undefined;
    setOrderForm((prev) => ({
      ...prev,
      spk_no: selected.name,
      spk_issued: true,
      product_name: selected.production_item ?? prev.product_name,
      qty: selected.qty || prev.qty,
      order_no: selected.sales_order ?? prev.order_no,
      customer_name: linkedSales?.customer_name ?? prev.customer_name,
      due_date: linkedSales?.delivery_date ?? prev.due_date,
    }));
  };

  return (
    <div className="h-full space-y-4 overflow-y-auto pr-1" data-countimo-view="production_tracking">
      <PageHeader
        title="Tracking Produksi"
        subtitle="Antrean order, tahapan divisi kustom, laporan kendala, dan konfirmasi Kepala Divisi."
        onReload={() => void loadData()}
        loading={loading}
      />

      <ErrorBanner message={error} />
      {notice && (
        <div
          role="status"
          className="countimo-card p-3 text-[12.5px]"
          style={{ color: "var(--status-success)" }}
        >
          {notice}
        </div>
      )}

      {loading && stages.length === 0 ? (
        <section className="countimo-card p-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
          Memuat data tracking produksi...
        </section>
      ) : stages.length === 0 ? (
        <section
          className="countimo-card flex flex-col items-center gap-3 p-8 text-center"
          data-testid="production-empty-state"
        >
          <Factory size={30} style={{ color: "var(--brand-primary)" }} />
          <div>
            <h2 className="m-0 text-[15px] font-semibold">
              Belum ada Divisi & Tahapan Kerja
            </h2>
            <p className="m-0 mt-1 max-w-xl text-[12.5px]" style={{ color: "var(--text-secondary)" }}>
              Master tahapan sengaja kosong. Buat divisi, tahap, dan sub-proses sesuai alur
              perusahaan Anda sendiri, lalu mulai catat order produksi.
            </p>
          </div>
          <button
            type="button"
            onClick={openManageStages}
            data-testid="production-empty-manage-stages-btn"
            className="countimo-btn-primary inline-flex h-9 cursor-pointer items-center gap-1.5 px-4 text-[12.5px]"
          >
            <Settings2 size={14} />
            Atur Divisi & Tahapan Kerja
          </button>
        </section>
      ) : (
        <>
          <div className="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-6">
            {[
              {
                key: "total",
                label: "Total Antrean",
                value: summary.total,
                color: "var(--text-primary)",
                bg: "var(--bg-surface)",
              },
              {
                key: "berjalan",
                label: "Sedang Berjalan",
                value: summary.berjalan,
                color: "var(--status-info)",
                bg: "var(--status-info-soft)",
              },
              {
                key: "disiapkan",
                label: "Disiapkan",
                value: summary.disiapkan,
                color: "var(--status-warn)",
                bg: "var(--status-warn-soft)",
              },
              {
                key: "terkendala",
                label: "Terkendala",
                value: summary.terkendala,
                color: "var(--status-danger)",
                bg: "var(--status-danger-soft)",
              },
              {
                key: "pending",
                label: "Menunggu Konfirmasi",
                value: summary.pending_confirmation,
                color: "var(--status-warn)",
                bg: "var(--status-warn-soft)",
              },
              {
                key: "selesai",
                label: "Selesai",
                value: summary.selesai,
                color: "var(--status-success)",
                bg: "var(--status-success-soft)",
              },
            ].map((card) => (
              <div
                key={card.key}
                className="countimo-card p-3.5"
                data-testid={`production-kpi-${card.key}`}
                style={{ backgroundColor: card.bg }}
              >
                <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                  {card.label}
                </div>
                <div
                  className="text-[18px] font-semibold tabular-nums"
                  style={{ color: card.color }}
                >
                  {card.value}
                </div>
              </div>
            ))}
          </div>

          <section className="countimo-card space-y-3 p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex flex-wrap items-center gap-2">
                <input
                  data-testid="production-search-input"
                  value={search}
                  onChange={(event) => setSearch(event.target.value)}
                  placeholder="Cari customer, No. Order, No. SPK, atau produk..."
                  className="h-9 w-full min-w-[240px] rounded-[10px] px-3 text-[12.5px] md:w-80"
                  style={inputStyle}
                />
                <div className="flex flex-wrap gap-1.5">
                  {FILTERS.map((item) => {
                    const active = filter === item.id;
                    return (
                      <button
                        key={item.id}
                        type="button"
                        data-testid={`production-filter-${item.id}`}
                        onClick={() => setFilter(item.id)}
                        aria-pressed={active}
                        className={`h-8 cursor-pointer rounded-[8px] px-2.5 text-[11.5px] ${
                          active ? "countimo-btn-primary" : "countimo-btn-secondary"
                        }`}
                      >
                        {item.label}
                      </button>
                    );
                  })}
                </div>
              </div>
              <div className="flex flex-wrap gap-2">
                <SmallButton onClick={openManageStages}>
                  <Settings2 size={13} />
                  Atur Divisi & Tahapan
                </SmallButton>
                <SmallButton tone="primary" onClick={openOrderModal} testId="production-add-order-btn">
                  <Plus size={13} />
                  Tambah Order
                </SmallButton>
              </div>
            </div>
          </section>

          <section className="space-y-3">
            {loading ? (
              <div className="countimo-card p-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
                Memuat antrean produksi...
              </div>
            ) : filteredOrders.length === 0 ? (
              <div className="countimo-card p-6 text-center text-[12.5px]" style={{ color: "var(--text-muted)" }}>
                {orders.length === 0
                  ? "Belum ada order tracking. Klik Tambah Order untuk mulai mencatat antrean."
                  : "Tidak ada order yang cocok dengan pencarian atau filter ini."}
              </div>
            ) : (
              filteredOrders.map((order) => {
                const steps = Array.isArray(order.steps_json) ? order.steps_json : [];
                const badgeTone = statusTone(order.status, order.issue_alert);
                const noteTone = statusTone(order.status, order.issue_alert);
                const isIssue = order.issue_alert || order.status === "terkendala";
                return (
                  <article
                    key={order.id}
                    data-testid={`production-order-${order.id}`}
                    className="countimo-card space-y-3 p-4"
                    style={{
                      borderColor: order.issue_alert ? "var(--status-danger)" : undefined,
                    }}
                  >
                    <div className="flex flex-wrap items-start justify-between gap-3">
                      <div className="flex items-start gap-3">
                        <span
                          data-testid="production-queue-badge"
                          className="inline-flex min-w-[38px] items-center justify-center rounded-[10px] px-2 py-1 text-[12px] font-semibold tabular-nums"
                          style={{
                            backgroundColor: "var(--brand-soft)",
                            color: "var(--brand-fg)",
                            border: "1px solid var(--brand-soft-border)",
                          }}
                        >
                          #{order.queue_no}
                        </span>
                        <div>
                          <div className="text-[13.5px] font-semibold">{order.product_name}</div>
                          <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
                            {order.customer_name} · {order.qty} {order.uom} · Deadline{" "}
                            {formatDate(order.due_date)}
                          </div>
                          <div className="mt-1 flex flex-wrap gap-2 text-[11px]" style={{ color: "var(--text-muted)" }}>
                            <span>No. Order: {order.order_no || "—"}</span>
                            <span>
                              SPK:{" "}
                              {order.spk_issued
                                ? `Sudah Terbit${order.spk_no ? ` · ${order.spk_no}` : ""}`
                                : "Belum Terbit"}
                            </span>
                          </div>
                        </div>
                      </div>
                      <span
                        className="rounded-full px-2.5 py-1 text-[11px] font-semibold"
                        style={{
                          backgroundColor: badgeTone.soft,
                          color: badgeTone.text,
                          border: `1px solid ${badgeTone.border}`,
                        }}
                      >
                        {STATUS_LABEL[order.status] ?? order.status}
                      </span>
                    </div>

                    {steps.length > 0 ? (
                      <div
                        className="flex items-stretch gap-2 overflow-x-auto pb-1"
                        data-testid="production-stepper"
                      >
                        {steps.map((step, index) => {
                          const tone = statusTone(step.status);
                          return (
                            <div
                              key={`${step.stage_id || step.stage_name}-${index}`}
                              data-testid={`production-step-${index}`}
                              data-status={step.status}
                              className="min-w-[170px] flex-1 rounded-[10px] p-2.5"
                              style={{
                                backgroundColor: tone.soft,
                                border: `1px solid ${tone.border}`,
                              }}
                            >
                              <div
                                className="flex items-center gap-2 text-[11.5px] font-semibold"
                                style={{ color: tone.text }}
                              >
                                <span
                                  className="inline-flex h-5 w-5 items-center justify-center rounded-full text-[10px] font-bold"
                                  style={{ backgroundColor: tone.solid, color: "#fff" }}
                                >
                                  {index + 1}
                                </span>
                                <span>{step.stage_name}</span>
                              </div>
                              {Array.isArray(step.selected_subprocesses) &&
                                step.selected_subprocesses.length > 0 && (
                                  <div
                                    className="mt-1 text-[11px]"
                                    style={{ color: "var(--text-secondary)" }}
                                  >
                                    Sub-proses: {step.selected_subprocesses.join(", ")}
                                  </div>
                                )}
                              {step.active_subprocess && (
                                <div className="mt-0.5 text-[10.5px]" style={{ color: tone.text }}>
                                  Aktif: {step.active_subprocess}
                                </div>
                              )}
                              <div className="mt-1 text-[10.5px] font-medium" style={{ color: tone.text }}>
                                {STATUS_LABEL[step.status] ?? step.status}
                              </div>
                            </div>
                          );
                        })}
                      </div>
                    ) : (
                      <div className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
                        Belum ada tahapan yang dipilih untuk order ini.
                      </div>
                    )}

                    <div
                      data-testid={`production-note-${order.id}`}
                      className="rounded-[10px] p-2.5 text-[12px]"
                      style={{
                        backgroundColor: isIssue
                          ? "var(--status-danger-soft)"
                          : order.status === "disiapkan"
                            ? "var(--status-warn-soft)"
                            : "var(--bg-subtle)",
                        border: `1px solid ${isIssue ? "var(--status-danger)" : noteTone.border}`,
                        color: isIssue ? "var(--status-danger)" : "var(--text-secondary)",
                      }}
                    >
                      <span className="font-semibold">Keterangan Kendala / Kesiapan: </span>
                      <span>{order.status_note?.trim() || "Belum ada keterangan."}</span>
                    </div>

                    {order.pending_update_json && (
                      <div
                        data-testid={`production-pending-${order.id}`}
                        className="flex flex-wrap items-center justify-between gap-2 rounded-[10px] p-3"
                        style={{
                          backgroundColor: "var(--status-warn-soft)",
                          border: "1px solid var(--status-warn)",
                        }}
                      >
                        <div>
                          <div
                            className="text-[12px] font-semibold"
                            style={{ color: "var(--status-warn)" }}
                          >
                            Menunggu Konfirmasi Kepala {pendingStageLabel(order)}
                          </div>
                          <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                            Dikirim oleh {order.pending_by || "staf"} · belum menjadi status resmi
                            sampai dikonfirmasi.
                          </div>
                        </div>
                        <div className="flex gap-2">
                          <SmallButton
                            tone="primary"
                            testId={`production-confirm-${order.id}`}
                            disabled={busy}
                            onClick={() => void handleConfirmUpdate(order, "approve")}
                          >
                            Konfirmasi
                          </SmallButton>
                          <SmallButton
                            tone="danger"
                            testId={`production-reject-${order.id}`}
                            disabled={busy}
                            onClick={() => void handleConfirmUpdate(order, "reject")}
                          >
                            Tolak
                          </SmallButton>
                        </div>
                      </div>
                    )}

                    <div className="flex flex-wrap gap-2">
                      <SmallButton onClick={() => void copyCustomerUpdate(order)}>
                        <ClipboardCopy size={13} />
                        Salin Update Customer
                      </SmallButton>
                      <SmallButton
                        onClick={() => openUpdateModal(order)}
                        testId={`production-update-${order.id}`}
                      >
                        <Pencil size={13} />
                        Update Proses
                      </SmallButton>
                      <SmallButton
                        onClick={() => void openHistory(order)}
                        testId={`production-history-${order.id}`}
                      >
                        <History size={13} />
                        Riwayat / Laporan
                      </SmallButton>
                    </div>
                  </article>
                );
              })
            )}
          </section>
        </>
      )}

      {stageModalOpen && (
        <ModalShell
          title="Atur Divisi & Tahapan Kerja"
          onClose={() => {
            setStageModalOpen(false);
            setStageError(null);
          }}
          wide
          testId="production-stage-modal"
        >
          <ErrorBanner message={stageError} />
          <form className="space-y-3" onSubmit={(event) => void saveStage(event)}>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Nama Divisi / Tahap</span>
                <input
                  data-testid="production-stage-name-input"
                  value={stageForm.name}
                  onChange={(event) =>
                    setStageForm((prev) => ({ ...prev, name: event.target.value }))
                  }
                  placeholder="Contoh: Produksi, Finishing, QC"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Urutan Tampil</span>
                <input
                  type="number"
                  data-testid="production-stage-order-input"
                  value={stageForm.sort_order}
                  onChange={(event) =>
                    setStageForm((prev) => ({ ...prev, sort_order: event.target.value }))
                  }
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
            </div>
            <label className="flex flex-col gap-1 text-[12px]">
              <span style={{ color: "var(--text-secondary)" }}>
                Sub-proses (pisahkan dengan koma)
              </span>
              <input
                data-testid="production-stage-subprocess-input"
                value={stageForm.subProcessesText}
                onChange={(event) =>
                  setStageForm((prev) => ({ ...prev, subProcessesText: event.target.value }))
                }
                placeholder="Contoh: Potong, Jahit, Packing"
                className="rounded-[10px] px-2.5 py-1.5"
                style={inputStyle}
              />
              {parseSubprocessInput(stageForm.subProcessesText).length > 0 && (
                <div className="mt-1 flex flex-wrap gap-1.5">
                  {parseSubprocessInput(stageForm.subProcessesText).map((sub) => (
                    <span
                      key={sub}
                      className="rounded-full px-2 py-0.5 text-[10.5px]"
                      style={{
                        backgroundColor: "var(--bg-subtle)",
                        border: "1px solid var(--border-hairline)",
                      }}
                    >
                      {sub}
                    </span>
                  ))}
                </div>
              )}
            </label>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>
                  User ID Kepala Divisi (opsional)
                </span>
                <input
                  data-testid="production-stage-head-user-input"
                  value={stageForm.head_user_id}
                  onChange={(event) =>
                    setStageForm((prev) => ({ ...prev, head_user_id: event.target.value }))
                  }
                  placeholder="email/user id kepala divisi"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>
                  atau Nama Role Kepala Divisi (opsional)
                </span>
                <input
                  data-testid="production-stage-head-role-input"
                  value={stageForm.head_role}
                  onChange={(event) =>
                    setStageForm((prev) => ({ ...prev, head_role: event.target.value }))
                  }
                  placeholder="Contoh: Kepala Produksi"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
            </div>
            <div className="flex flex-wrap gap-2">
              <SmallButton tone="primary" type="submit" disabled={busy}>
                <Save size={13} />
                {stageForm.id ? "Simpan Perubahan" : "Tambah Divisi/Tahap"}
              </SmallButton>
              {stageForm.id && (
                <SmallButton onClick={resetStageForm}>
                  <X size={13} />
                  Batal Edit
                </SmallButton>
              )}
            </div>
          </form>

          <div className="space-y-2">
            <div className="text-[12.5px] font-semibold">
              Daftar Divisi & Tahapan ({stages.length})
            </div>
            {stages.length === 0 ? (
              <div className="text-[12px]" style={{ color: "var(--text-muted)" }}>
                Belum ada divisi/tahap. Tambahkan yang pertama di atas.
              </div>
            ) : (
              stages.map((stage) => (
                <div
                  key={stage.id}
                  data-testid={`production-stage-row-${stage.id}`}
                  className="flex flex-wrap items-start justify-between gap-2 rounded-[10px] p-3"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    border: "1px solid var(--border-hairline)",
                  }}
                >
                  <div>
                    <div className="text-[12.5px] font-semibold">
                      {stage.name}{" "}
                      <span className="text-[10.5px] font-normal" style={{ color: "var(--text-muted)" }}>
                        urutan {stage.sort_order}
                      </span>
                    </div>
                    <div className="mt-1 flex flex-wrap gap-1.5 text-[11px]">
                      {(stage.sub_processes ?? []).length > 0 ? (
                        stage.sub_processes.map((sub) => (
                          <span
                            key={sub}
                            className="rounded-full px-2 py-0.5"
                            style={{
                              backgroundColor: "var(--bg-surface)",
                              border: "1px solid var(--border-hairline)",
                            }}
                          >
                            {sub}
                          </span>
                        ))
                      ) : (
                        <span style={{ color: "var(--text-muted)" }}>Tanpa sub-proses</span>
                      )}
                    </div>
                    <div className="mt-1 text-[11px]" style={{ color: "var(--text-secondary)" }}>
                      Kepala Divisi:{" "}
                      {stage.head_user_id || stage.head_role
                        ? [stage.head_user_id, stage.head_role].filter(Boolean).join(" · ")
                        : "belum diatur"}
                    </div>
                  </div>
                  <div className="flex gap-2">
                    <SmallButton onClick={() => startEditStage(stage)} disabled={busy}>
                      <Pencil size={12} />
                      Ubah
                    </SmallButton>
                    <SmallButton
                      tone="danger"
                      onClick={() => void deleteStage(stage)}
                      disabled={busy}
                    >
                      <Trash2 size={12} />
                      Hapus
                    </SmallButton>
                  </div>
                </div>
              ))
            )}
          </div>
        </ModalShell>
      )}

      {orderModalOpen && (
        <ModalShell
          title="Tambah Order Tracking"
          onClose={() => setOrderModalOpen(false)}
          wide
          testId="production-order-modal"
        >
          <ErrorBanner message={orderError} />
          <form className="space-y-4" onSubmit={(event) => void handleCreateOrder(event)}>
            <div className="rounded-[10px] p-3 space-y-2" style={{ backgroundColor: "var(--bg-subtle)", border: "1px solid var(--border-hairline)" }}>
              <div className="text-[12px] font-semibold">Tarik Data dari ERP (opsional)</div>
              <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                <label className="flex flex-col gap-1 text-[12px]">
                  <span style={{ color: "var(--text-secondary)" }}>Sales Order</span>
                  <select
                    data-testid="production-ref-sales-order"
                    value={selectedSalesOrder}
                    onChange={(event) => onPickSalesOrder(event.target.value)}
                    className="rounded-[10px] px-2.5 py-1.5"
                    style={inputStyle}
                  >
                    <option value="">— Pilih Sales Order —</option>
                    {(references?.sales_orders ?? []).map((item) => (
                      <option key={item.name} value={item.name}>
                        {item.name} · {item.customer_name || "-"}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="flex flex-col gap-1 text-[12px]">
                  <span style={{ color: "var(--text-secondary)" }}>Work Order / SPK</span>
                  <select
                    data-testid="production-ref-work-order"
                    value={selectedWorkOrder}
                    onChange={(event) => onPickWorkOrder(event.target.value)}
                    className="rounded-[10px] px-2.5 py-1.5"
                    style={inputStyle}
                  >
                    <option value="">— Pilih Work Order —</option>
                    {(references?.work_orders ?? []).map((item) => (
                      <option key={item.name} value={item.name}>
                        {item.name} · {item.production_item || "-"}
                      </option>
                    ))}
                  </select>
                </label>
              </div>
            </div>

            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Nama Customer *</span>
                <input
                  data-testid="production-order-customer-input"
                  value={orderForm.customer_name}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, customer_name: event.target.value }))
                  }
                  placeholder="Nama customer"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Nama Produk *</span>
                <input
                  data-testid="production-order-product-input"
                  value={orderForm.product_name}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, product_name: event.target.value }))
                  }
                  placeholder="Nama produk"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>No. Order</span>
                <input
                  data-testid="production-order-no-input"
                  value={orderForm.order_no}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, order_no: event.target.value }))
                  }
                  placeholder="Opsional"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>No. SPK</span>
                <input
                  data-testid="production-order-spk-no-input"
                  value={orderForm.spk_no}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, spk_no: event.target.value }))
                  }
                  placeholder="Opsional"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Qty</span>
                <input
                  data-testid="production-order-qty-input"
                  value={orderForm.qty}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, qty: event.target.value }))
                  }
                  inputMode="decimal"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Satuan (UOM)</span>
                <input
                  data-testid="production-order-uom-input"
                  value={orderForm.uom}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, uom: event.target.value }))
                  }
                  placeholder="Pcs"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Deadline</span>
                <input
                  type="date"
                  data-testid="production-order-due-date-input"
                  value={orderForm.due_date}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, due_date: event.target.value }))
                  }
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
              <label className="flex items-center gap-2 self-end pb-2 text-[12px]">
                <input
                  type="checkbox"
                  data-testid="production-order-spk-issued-input"
                  checked={orderForm.spk_issued}
                  onChange={(event) =>
                    setOrderForm((prev) => ({ ...prev, spk_issued: event.target.checked }))
                  }
                />
                <span>SPK Sudah Terbit</span>
              </label>
            </div>

            <div className="space-y-2">
              <div className="text-[12.5px] font-semibold">
                Pilih Tahapan & Sub-proses untuk Order Ini
              </div>
              {stages.map((stage) => {
                const selection = stageSelection[stage.id] ?? {
                  included: false,
                  subprocesses: [],
                };
                return (
                  <div
                    key={stage.id}
                    className="rounded-[10px] p-2.5"
                    style={{
                      backgroundColor: "var(--bg-subtle)",
                      border: "1px solid var(--border-hairline)",
                    }}
                  >
                    <label className="flex items-start gap-2 text-[12px]">
                      <input
                        type="checkbox"
                        data-testid={`production-order-stage-${stage.id}`}
                        checked={selection.included}
                        onChange={() => toggleStageSelection(stage.id)}
                      />
                      <div>
                        <div className="font-semibold">{stage.name}</div>
                        {stage.head_user_id || stage.head_role ? (
                          <div className="text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                            Kepala: {[stage.head_user_id, stage.head_role].filter(Boolean).join(" · ")}
                          </div>
                        ) : null}
                      </div>
                    </label>
                    {selection.included && (stage.sub_processes ?? []).length > 0 && (
                      <div className="mt-2 flex flex-wrap gap-2 pl-6">
                        {stage.sub_processes.map((sub) => (
                          <label
                            key={sub}
                            className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px]"
                            style={{
                              backgroundColor: "var(--bg-surface)",
                              border: "1px solid var(--border-hairline)",
                            }}
                          >
                            <input
                              type="checkbox"
                              data-testid={`production-order-sub-${stage.id}-${sub}`}
                              checked={selection.subprocesses.includes(sub)}
                              onChange={() => toggleSubprocessSelection(stage.id, sub)}
                            />
                            {sub}
                          </label>
                        ))}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>

            <div className="rounded-[10px] p-3 space-y-2" style={{ backgroundColor: "var(--bg-subtle)", border: "1px solid var(--border-hairline)" }}>
              <div className="text-[12px] font-semibold">Template Alur Perusahaan (opsional)</div>
              <div className="flex flex-wrap items-center gap-2">
                <select
                  data-testid="production-template-select"
                  value={selectedTemplateId}
                  onChange={(event) => setSelectedTemplateId(event.target.value)}
                  className="min-w-[200px] flex-1 rounded-[10px] px-2.5 py-1.5 text-[12px]"
                  style={inputStyle}
                >
                  <option value="">— Pilih Template Tersimpan —</option>
                  {templates.map((template) => (
                    <option key={template.id} value={template.id}>
                      {template.name}
                    </option>
                  ))}
                </select>
                <SmallButton onClick={applyTemplate} disabled={busy || templates.length === 0}>
                  <ListChecks size={13} />
                  Muat Template
                </SmallButton>
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <input
                  data-testid="production-template-name-input"
                  value={templateName}
                  onChange={(event) => setTemplateName(event.target.value)}
                  placeholder="Nama template baru"
                  className="min-w-[200px] flex-1 rounded-[10px] px-2.5 py-1.5 text-[12px]"
                  style={inputStyle}
                />
                <SmallButton onClick={() => void saveSelectionAsTemplate()} disabled={busy}>
                  <Save size={13} />
                  Simpan sebagai Template
                </SmallButton>
              </div>
            </div>

            <div className="flex flex-wrap justify-end gap-2">
              <SmallButton onClick={() => setOrderModalOpen(false)}>Batal</SmallButton>
              <SmallButton tone="primary" type="submit" disabled={busy} testId="production-order-submit-btn">
                <Plus size={13} />
                Simpan Order Tracking
              </SmallButton>
            </div>
          </form>
        </ModalShell>
      )}

      {updateTarget && (
        <ModalShell
          title="Update Proses & Lapor Kendala"
          onClose={() => setUpdateTarget(null)}
          testId="production-update-modal"
        >
          <ErrorBanner message={updateError} />
          <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
            Order #{updateTarget.queue_no} · {updateTarget.product_name} —{" "}
            {updateTarget.customer_name}
          </div>
          <form className="space-y-3" onSubmit={(event) => void handleUpdateSubmit(event)}>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Tahap / Divisi</span>
                <select
                  data-testid="production-update-stage-select"
                  value={updateForm.stageKey}
                  onChange={(event) => {
                    const value = event.target.value;
                    const option = updateStageOptions.find((item) => item.key === value);
                    setUpdateForm((prev) => ({
                      ...prev,
                      stageKey: value,
                      subprocess: option?.subprocesses[0] ?? "",
                    }));
                  }}
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                >
                  {updateStageOptions.length === 0 && <option value="">—</option>}
                  {updateStageOptions.map((option) => (
                    <option key={option.key} value={option.key}>
                      {option.name}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Sub-proses</span>
                <select
                  data-testid="production-update-subprocess-select"
                  value={updateForm.subprocess}
                  onChange={(event) =>
                    setUpdateForm((prev) => ({ ...prev, subprocess: event.target.value }))
                  }
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                >
                  <option value="">— Tanpa sub-proses —</option>
                  {updateSubprocessOptions.map((sub) => (
                    <option key={sub} value={sub}>
                      {sub}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>Status</span>
                <select
                  data-testid="production-update-status-select"
                  value={updateForm.status}
                  onChange={(event) =>
                    setUpdateForm((prev) => ({
                      ...prev,
                      status: event.target.value as ProductionTrackingStatus,
                    }))
                  }
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                >
                  {STATUS_OPTIONS.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex flex-col gap-1 text-[12px]">
                <span style={{ color: "var(--text-secondary)" }}>No. SPK</span>
                <input
                  data-testid="production-update-spk-no-input"
                  value={updateForm.spk_no}
                  onChange={(event) =>
                    setUpdateForm((prev) => ({ ...prev, spk_no: event.target.value }))
                  }
                  placeholder="Opsional"
                  className="rounded-[10px] px-2.5 py-1.5"
                  style={inputStyle}
                />
              </label>
            </div>
            <label className="flex items-center gap-2 text-[12px]">
              <input
                type="checkbox"
                data-testid="production-update-spk-issued-input"
                checked={updateForm.spk_issued}
                onChange={(event) =>
                  setUpdateForm((prev) => ({ ...prev, spk_issued: event.target.checked }))
                }
              />
              <span>SPK Sudah Terbit</span>
            </label>
            <label className="flex flex-col gap-1 text-[12px]">
              <span style={{ color: "var(--text-secondary)" }}>
                Keterangan Kesiapan / Kendala{" "}
                {updateForm.status === "terkendala" ? "(wajib diisi)" : "(opsional)"}
              </span>
              <textarea
                data-testid="production-update-note-input"
                rows={3}
                value={updateForm.note}
                onChange={(event) =>
                  setUpdateForm((prev) => ({ ...prev, note: event.target.value }))
                }
                placeholder={
                  updateForm.status === "terkendala"
                    ? "Jelaskan kendala yang ditemukan..."
                    : "Contoh: Bahan sudah siap, menunggu jadwal produksi"
                }
                className="rounded-[10px] px-2.5 py-1.5"
                style={inputStyle}
              />
            </label>
            <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
              Jika tahap ini memiliki Kepala Divisi, update akan tercatat menunggu konfirmasi.
              Laporan kendala langsung ditandai merah di dashboard.
            </div>
            <div className="flex flex-wrap justify-end gap-2">
              <SmallButton onClick={() => setUpdateTarget(null)}>Batal</SmallButton>
              <SmallButton
                tone="primary"
                type="submit"
                disabled={busy}
                testId="production-update-submit-btn"
              >
                <Save size={13} />
                Kirim Update Proses
              </SmallButton>
            </div>
          </form>
        </ModalShell>
      )}

      {historyTarget && (
        <ModalShell
          title="Riwayat / Laporan Proses"
          onClose={() => setHistoryTarget(null)}
          testId="production-history-modal"
          wide
        >
          <div className="text-[12px]" style={{ color: "var(--text-secondary)" }}>
            Order #{historyTarget.queue_no} · {historyTarget.product_name} —{" "}
            {historyTarget.customer_name}
          </div>
          <ErrorBanner message={historyError} />
          {historyLoading ? (
            <div className="py-4 text-center text-[12px]" style={{ color: "var(--text-muted)" }}>
              Memuat riwayat...
            </div>
          ) : historyLogs.length === 0 ? (
            <div className="py-4 text-center text-[12px]" style={{ color: "var(--text-muted)" }}>
              Belum ada riwayat untuk order ini.
            </div>
          ) : (
            <div className="space-y-2" data-testid="production-history-list">
              {historyLogs.map((log) => (
                <div
                  key={log.id}
                  className="rounded-[10px] p-3"
                  style={{
                    backgroundColor: "var(--bg-subtle)",
                    border: "1px solid var(--border-hairline)",
                  }}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="text-[12px] font-semibold">
                      {logActionLabel(log.action)}
                      {log.status ? ` · ${STATUS_LABEL[log.status] ?? log.status}` : ""}
                    </div>
                    <div className="text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                      {formatDateTime(log.created_at)}
                    </div>
                  </div>
                  <div className="mt-1 text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
                    Tahap: {log.stage_name || "—"}
                    {log.subprocess ? ` · Sub-proses: ${log.subprocess}` : ""}
                  </div>
                  {log.note && (
                    <div className="mt-1 text-[12px]">
                      {log.action === "rejected" ? "Catatan penolakan: " : "Keterangan: "}
                      {log.note}
                    </div>
                  )}
                  <div className="mt-1 text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                    Oleh: {log.actor_user_id}
                    {log.confirmed_by ? ` · Dikonfirmasi oleh: ${log.confirmed_by}` : ""}
                  </div>
                </div>
              ))}
            </div>
          )}
          <div className="flex justify-end">
            <SmallButton onClick={() => setHistoryTarget(null)}>Tutup</SmallButton>
          </div>
        </ModalShell>
      )}
    </div>
  );
}
