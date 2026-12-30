import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { motion } from "framer-motion";
import {
  ArrowDown,
  ArrowUp,
  CheckSquare,
  Copy,
  Download,
  Eye,
  EyeOff,
  FilePlus2,
  FormInput,
  Image as ImageIcon,
  Layers,
  Lock,
  Move,
  Palette,
  PenLine,
  Plus,
  RefreshCw,
  RotateCcw,
  Save,
  Search,
  Square,
  Stamp,
  Trash2,
  Type,
  Upload,
} from "lucide-react";
import {
  apiClient,
  type PrintAlign,
  type PrintBlockBoxMm,
  type PrintCanvasElement,
  type PrintElementLayer,
  type PrintFieldOption,
  type PrintFormatItem,
  type PrintLayoutSpec,
  type PrintPaperSize,
  type PrintTableColumn,
} from "../engine/apiClient";
import { errorMessage } from "./domainViewUtils";
import { ErrorBanner, PageHeader, inputStyle } from "./phase3/Phase3Shared";
import { PILL_SPRING } from "../theme/motion";

type EditorTab = "paper" | "letterhead" | "columns" | "fields" | "canvas";

const DOC_TYPE_OPTIONS = [
  { slug: "sales_invoice", label: "Faktur Penjualan" },
  { slug: "delivery_note", label: "Surat Jalan" },
  { slug: "work_order", label: "Surat Perintah Kerja (SPK / Job Order)" },
  { slug: "quotation", label: "Penawaran (Quotation)" },
  { slug: "sales_order", label: "Pesanan Penjualan (SO)" },
  { slug: "purchase_order", label: "Pesanan Pembelian (PO)" },
  { slug: "purchase_receipt", label: "Penerimaan Barang" },
  { slug: "purchase_invoice", label: "Faktur Pembelian" },
  { slug: "payment_entry", label: "Bukti Pembayaran" },
  { slug: "pos_invoice", label: "Struk Kasir (POS)" },
  { slug: "stock_entry", label: "Mutasi Stok" },
  { slug: "credit_note", label: "Nota Kredit" },
  { slug: "journal_entry", label: "Jurnal Umum" },
  { slug: "dunning", label: "Surat Tagihan (Dunning)" },
  { slug: "statement_of_account", label: "Rekening Koran Pelanggan" },
  { slug: "subcontracting_order", label: "Pesanan Maklon" },
  { slug: "contract", label: "Kontrak B2B" },
];

const PAPER_DIMS_MM: Record<string, { w: number; h: number }> = {
  A4: { w: 210, h: 297 },
  A5: { w: 148, h: 210 },
  F4: { w: 215, h: 330 },
  Letter: { w: 215.9, h: 279.4 },
  Thermal58: { w: 58, h: 210 },
  Thermal80: { w: 80, h: 297 },
};

const FONT_OPTIONS = ["Helvetica", "Arial", "Times New Roman", "Courier New", "Outfit"];

interface CoreBlockMeta {
  key: string;
  label: string;
}

const CORE_BLOCKS: CoreBlockMeta[] = [
  { key: "header", label: "Kop & Logo" },
  { key: "title", label: "Judul Dokumen" },
  { key: "meta", label: "Info Dokumen" },
  { key: "items_table", label: "Tabel Barang" },
  { key: "totals", label: "Total & Pajak" },
  { key: "signatures", label: "Tanda Tangan" },
  { key: "footer", label: "Footer" },
];

const CURATED_FIELD_DEFS: PrintFieldOption[] = [
  { key: "doc.no", label: "Nomor Dokumen", category: "Dokumen", example: "INV-2026-0001" },
  { key: "doc.date", label: "Tanggal", category: "Dokumen", example: "24-12-2026" },
  { key: "doc.due_date", label: "Jatuh Tempo", category: "Dokumen", example: "23-01-2027" },
  { key: "doc.title", label: "Judul Dokumen", category: "Dokumen", example: "Faktur Penjualan" },
  {
    key: "party.name",
    label: "Nama Pelanggan",
    category: "Pihak (Pelanggan/Pemasok)",
    example: "CV Nusantara Abadi",
  },
  {
    key: "party.address",
    label: "Alamat",
    category: "Pihak (Pelanggan/Pemasok)",
    example: "Jl. Sudirman No. 45, Jakarta",
  },
  {
    key: "company.name",
    label: "Nama Perusahaan",
    category: "Perusahaan",
    example: "PT Maju Bersama Sejahtera",
  },
  {
    key: "company.npwp",
    label: "NPWP Perusahaan",
    category: "Perusahaan",
    example: "02.345.678.9-056.000",
  },
  { key: "doc.tax", label: "PPN", category: "Keuangan & Pajak", example: "Rp 110.000" },
  { key: "doc.total", label: "Grand Total", category: "Keuangan & Pajak", example: "Rp 1.110.000" },
];

const FIELD_CATEGORY_TABS = [
  "Dokumen",
  "Pihak (Pelanggan/Pemasok)",
  "Perusahaan",
  "Keuangan & Pajak",
  "Pengguna",
  "Kustom",
] as const;

const TECHNICAL_FIELD_KEYS = new Set([
  "amended_from",
  "docstatus",
  "idx",
  "lft",
  "rgt",
  "owner",
  "modified_by",
  "naming_series",
  "creation",
  "modified",
]);

function fieldCategoryLabel(raw: string): string {
  if (raw === "Pihak") return "Pihak (Pelanggan/Pemasok)";
  if (raw === "Keuangan") return "Keuangan & Pajak";
  return raw;
}

function isTechnicalField(field: PrintFieldOption): boolean {
  const tail = field.key.split(".").pop() ?? field.key;
  return TECHNICAL_FIELD_KEYS.has(tail);
}

function defaultCoreBlockBoxes(dims: { w: number; h: number }): Record<string, PrintBlockBoxMm> {
  const cw = Math.max(40, dims.w - 24);
  return {
    header: { x_mm: 12, y_mm: 12, width_mm: cw, height_mm: 22 },
    title: { x_mm: 12, y_mm: 38, width_mm: cw, height_mm: 10 },
    meta: { x_mm: 12, y_mm: 52, width_mm: cw, height_mm: 20 },
    items_table: { x_mm: 12, y_mm: 76, width_mm: cw, height_mm: 60 },
    totals: { x_mm: Math.max(12, dims.w - 12 - Math.min(82, cw)), y_mm: 140, width_mm: Math.min(82, cw), height_mm: 28 },
    signatures: { x_mm: 12, y_mm: 176, width_mm: cw, height_mm: 30 },
    footer: { x_mm: 12, y_mm: Math.max(0, dims.h - 18), width_mm: cw, height_mm: 10 },
  };
}

function defaultLayout(): PrintLayoutSpec {
  return {
    paper_size: "A4",
    orientation: "Portrait",
    margins_mm: { top: 14, right: 12, bottom: 14, left: 12 },
    letter_head: {
      logo: null,
      logo_width_mm: 24,
      logo_position: "Left",
      header_lines: ["{{company.name}}", "{{company.address}} | Telp: {{company.phone}}"],
      footer_lines: ["Dicetak oleh {{user.name}} • NPWP: {{company.npwp}}"],
    },
    columns: [
      { label: "Deskripsi Barang / Jasa", label_id: "description", width_pct: 46, align: "Left", visible: true },
      { label: "Qty", label_id: "qty", width_pct: 10, align: "Right", visible: true },
      { label: "Satuan", label_id: "uom", width_pct: 10, align: "Left", visible: true },
      { label: "Harga Satuan", label_id: "unit_price", width_pct: 17, align: "Right", visible: true },
      { label: "Jumlah", label_id: "amount", width_pct: 17, align: "Right", visible: true },
    ],
    accent_hex: "#2F5D50",
    font_name: "Helvetica",
    font_size_pt: 10,
    show_page_numbers: true,
    signatures: [
      { title: "Dibuat oleh", name: "{{user.name}}" },
      { title: "Diterima oleh", name: "{{party.name}}" },
    ],
    custom_title: "",
    show_header_section: true,
    show_meta_section: true,
    show_totals_section: true,
    show_signatures_section: true,
    block_layouts: {},
    canvas_elements: [],
  };
}

function paperKey(size: PrintPaperSize): string {
  if (typeof size === "string") return size;
  return "Custom";
}

function pageDimsMm(layout: PrintLayoutSpec): { w: number; h: number } {
  const base =
    typeof layout.paper_size === "string"
      ? (PAPER_DIMS_MM[layout.paper_size] ?? PAPER_DIMS_MM.A4)
      : {
          w: layout.paper_size.Custom.width_mm,
          h: layout.paper_size.Custom.height_mm,
        };
  return layout.orientation === "Landscape"
    ? { w: base.h, h: base.w }
    : { w: base.w, h: base.h };
}

function bytesFromDataUrl(dataUrl: string): number[] {
  const idx = dataUrl.indexOf("base64,");
  const raw = idx >= 0 ? dataUrl.slice(idx + 7) : dataUrl;
  const bin = atob(raw);
  const out: number[] = new Array(bin.length);
  for (let i = 0; i < bin.length; i += 1) out[i] = bin.charCodeAt(i);
  return out;
}

function newElId(prefix: string): string {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`;
}

function scheduleFrame(cb: () => void): number {
  if (typeof requestAnimationFrame === "function") return requestAnimationFrame(cb);
  return window.setTimeout(cb, 0);
}

function cancelFrame(id: number): void {
  if (typeof cancelAnimationFrame === "function") cancelAnimationFrame(id);
  else window.clearTimeout(id);
}

export function PrintFormatDesigner() {
  const [formats, setFormats] = useState<PrintFormatItem[]>([]);
  const [selectedName, setSelectedName] = useState<string>("");
  const [formatName, setFormatName] = useState<string>("Faktur B2B Kustom");
  const [isExisting, setIsExisting] = useState(false);
  const [isStandard, setIsStandard] = useState(false);
  const [docType, setDocType] = useState<string>("sales_invoice");
  const [disabled, setDisabled] = useState(false);
  const [layout, setLayout] = useState<PrintLayoutSpec>(defaultLayout);
  const [tab, setTab] = useState<EditorTab>("paper");

  const [fields, setFields] = useState<PrintFieldOption[]>([]);
  const [fieldSearch, setFieldSearch] = useState("");
  const [fieldModalOpen, setFieldModalOpen] = useState(false);
  const [fieldCategory, setFieldCategory] = useState<string>("Dokumen");
  const [fieldInsertTarget, setFieldInsertTarget] = useState<
    "canvas" | "header" | "footer" | "title" | "element"
  >("canvas");
  const [showTechnicalFields, setShowTechnicalFields] = useState(false);
  const [selectedElId, setSelectedElId] = useState<string | null>(null);
  const [selectedBlockKey, setSelectedBlockKey] = useState<string | null>(null);
  const [dragMode, setDragMode] = useState(true);
  const [snapToGrid, setSnapToGrid] = useState(true);
  const [zoom, setZoom] = useState(0.68);
  const [activeDragBox, setActiveDragBox] = useState<{
    targetKind: "element" | "block";
    id: string;
    box: PrintBlockBoxMm;
  } | null>(null);

  const [previewHtml, setPreviewHtml] = useState<string>("");
  const [previewLoading, setPreviewLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const previewSeq = useRef(0);
  const activeDragRef = useRef<{
    targetKind: "element" | "block";
    id: string;
    box: PrintBlockBoxMm;
  } | null>(null);
  const rafRef = useRef<number | null>(null);
  const dragState = useRef<{
    targetKind: "element" | "block";
    action: "move" | "resize-e" | "resize-w" | "resize-s" | "resize-n" | "resize-se" | "resize-sw" | "resize-ne" | "resize-nw";
    id: string;
    startX: number;
    startY: number;
    origX: number;
    origY: number;
    origW: number;
    origH: number;
    pxPerMm: number;
  } | null>(null);

  const dims = useMemo(() => pageDimsMm(layout), [layout]);
  const canvasEls = useMemo(() => layout.canvas_elements ?? [], [layout.canvas_elements]);
  const selectedEl = useMemo(
    () => canvasEls.find((e) => e.id === selectedElId) ?? null,
    [canvasEls, selectedElId],
  );

  const loadFormatsList = useCallback(async () => {
    try {
      const res = await apiClient.listPrintFormats();
      setFormats(res.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat daftar format dokumen."));
    }
  }, []);

  useEffect(() => {
    void loadFormatsList();
  }, [loadFormatsList]);

  useEffect(() => {
    let cancelled = false;
    apiClient
      .listPrintFields(docType)
      .then((res) => {
        if (!cancelled) setFields(res.fields);
      })
      .catch(() => {
        if (!cancelled) setFields([]);
      });
    return () => {
      cancelled = true;
    };
  }, [docType]);

  // Live backend HTML preview (debounced 250ms)
  useEffect(() => {
    const seq = ++previewSeq.current;
    const timer = window.setTimeout(() => {
      setPreviewLoading(true);
      apiClient
        .previewPrintLayout({ slug: docType, layout })
        .then((res) => {
          if (seq === previewSeq.current) {
            setPreviewHtml(res.html);
            setError(null);
          }
        })
        .catch((err) => {
          if (seq === previewSeq.current) {
            setError(errorMessage(err, "Gagal merender pratinjau layout."));
          }
        })
        .finally(() => {
          if (seq === previewSeq.current) setPreviewLoading(false);
        });
    }, 250);
    return () => window.clearTimeout(timer);
  }, [docType, layout]);

  const handleLoadFormat = async (name: string) => {
    if (!name) return;
    setError(null);
    setStatusMsg(null);
    try {
      const detail = await apiClient.getPrintFormat(name);
      setSelectedName(detail.name);
      setFormatName(detail.name);
      setDocType(detail.slug || "sales_invoice");
      setDisabled(detail.disabled);
      setIsExisting(true);
      setIsStandard(detail.standard === "Yes");
      setLayout({
        ...defaultLayout(),
        ...detail.layout,
        canvas_elements: detail.layout.canvas_elements ?? [],
      });
      setSelectedElId(null);
      setStatusMsg(`Format "${detail.name}" dimuat.`);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat detail format."));
    }
  };

  const handleNew = () => {
    setSelectedName("");
    setFormatName("Format Kustom Baru");
    setIsExisting(false);
    setIsStandard(false);
    setDisabled(false);
    setLayout(defaultLayout());
    setSelectedElId(null);
    setStatusMsg("Template baru siap diedit. Klik Simpan untuk menyimpan.");
    setError(null);
  };

  const handleSave = async () => {
    const trimmed = formatName.trim();
    if (!trimmed) {
      setError("Nama format wajib diisi.");
      return;
    }
    setSaving(true);
    setError(null);
    setStatusMsg(null);
    try {
      const payload = {
        name: trimmed,
        doc_type: docType,
        disabled,
        layout,
      };
      if (isExisting && selectedName === trimmed) {
        await apiClient.updatePrintFormat(selectedName, payload);
        setStatusMsg(`Format "${trimmed}" berhasil diperbarui.`);
      } else {
        await apiClient.createPrintFormat(payload);
        setSelectedName(trimmed);
        setIsExisting(true);
        setIsStandard(false);
        setStatusMsg(`Format baru "${trimmed}" berhasil disimpan.`);
      }
      await loadFormatsList();
    } catch (err) {
      setError(errorMessage(err, "Gagal menyimpan format dokumen."));
    } finally {
      setSaving(false);
    }
  };

  const handleDuplicate = async () => {
    if (!selectedName) {
      setFormatName(`${formatName.trim()} (Salinan)`);
      setIsExisting(false);
      setIsStandard(false);
      setStatusMsg("Salinan dibuat di editor. Klik Simpan untuk menyimpan.");
      return;
    }
    const target = `${selectedName} (Salinan)`;
    setSaving(true);
    setError(null);
    try {
      const created = await apiClient.duplicatePrintFormat(selectedName, target);
      await loadFormatsList();
      setSelectedName(created.name);
      setFormatName(created.name);
      setIsExisting(true);
      setIsStandard(false);
      setStatusMsg(`Format diduplikasi menjadi "${created.name}".`);
    } catch (err) {
      setError(errorMessage(err, "Gagal menduplikasi format."));
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async () => {
    if (!isExisting || !selectedName || isStandard) return;
    setSaving(true);
    setError(null);
    try {
      await apiClient.deletePrintFormat(selectedName);
      await loadFormatsList();
      handleNew();
      setStatusMsg(`Format "${selectedName}" berhasil dihapus.`);
    } catch (err) {
      setError(errorMessage(err, "Gagal menghapus format."));
    } finally {
      setSaving(false);
    }
  };

  const handleExportPdf = async () => {
    setError(null);
    try {
      const blob = await apiClient.previewPrintLayoutPdf({ slug: docType, layout });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${formatName.trim().replace(/\s+/g, "_") || "format"}.pdf`;
      a.click();
      window.setTimeout(() => URL.revokeObjectURL(url), 5000);
      setStatusMsg("PDF uji berhasil diunduh.");
    } catch (err) {
      setError(errorMessage(err, "Gagal mengekspor PDF uji."));
    }
  };

  const updateLayout = (patch: Partial<PrintLayoutSpec>) => {
    setLayout((prev) => ({ ...prev, ...patch }));
  };

  const updateColumn = (index: number, patch: Partial<PrintTableColumn>) => {
    setLayout((prev) => {
      const next = [...prev.columns];
      next[index] = { ...next[index], ...patch };
      return { ...prev, columns: next };
    });
  };

  const moveColumn = (index: number, delta: number) => {
    setLayout((prev) => {
      const target = index + delta;
      if (target < 0 || target >= prev.columns.length) return prev;
      const next = [...prev.columns];
      const [item] = next.splice(index, 1);
      next.splice(target, 0, item);
      return { ...prev, columns: next };
    });
  };

  const handleLogoFile = (file: File | null) => {
    if (!file) return;
    if (file.size > 2 * 1024 * 1024) {
      setError("Ukuran logo melebihi batas 2 MB.");
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        const bytes = bytesFromDataUrl(reader.result);
        setLayout((prev) => ({
          ...prev,
          letter_head: { ...prev.letter_head, logo: bytes },
        }));
        setStatusMsg(`Logo "${file.name}" dimuat (${Math.round(file.size / 1024)} KB).`);
      }
    };
    reader.readAsDataURL(file);
  };

  const addCanvasElement = (el: PrintCanvasElement) => {
    setLayout((prev) => ({
      ...prev,
      canvas_elements: [...(prev.canvas_elements ?? []), el],
    }));
    setSelectedElId(el.id);
    setTab("canvas");
  };

  const updateCanvasElement = (id: string, patch: Partial<PrintCanvasElement>) => {
    setLayout((prev) => ({
      ...prev,
      canvas_elements: (prev.canvas_elements ?? []).map((el) =>
        el.id === id ? { ...el, ...patch } : el,
      ),
    }));
  };

  const removeCanvasElement = (id: string) => {
    setLayout((prev) => ({
      ...prev,
      canvas_elements: (prev.canvas_elements ?? []).filter((el) => el.id !== id),
    }));
    if (selectedElId === id) setSelectedElId(null);
  };

  const handleCanvasImageUpload = (file: File | null, layer: PrintElementLayer = "in_front") => {
    if (!file) return;
    if (file.size > 2 * 1024 * 1024) {
      setError("Ukuran gambar melebihi batas 2 MB.");
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        addCanvasElement({
          id: newElId("img"),
          kind: "image",
          layer,
          x_mm: layer === "behind_text" ? 0 : 140,
          y_mm: layer === "behind_text" ? 0 : 210,
          width_mm: layer === "behind_text" ? dims.w : 38,
          height_mm: layer === "behind_text" ? dims.h : 38,
          opacity: layer === "behind_text" ? 0.18 : 0.9,
          rotation_deg: 0,
          image_base64: reader.result,
          repeat_on_all_pages: true,
        });
        setStatusMsg(`Gambar "${file.name}" ditambahkan ke kanvas.`);
      }
    };
    reader.readAsDataURL(file);
  };

  const insertToken = (tokenKey: string, target: "header" | "footer" | "title" | "element") => {
    const token = `{{${tokenKey}}}`;
    if (target === "header") {
      setLayout((prev) => {
        const lines = [...prev.letter_head.header_lines];
        if (lines.length === 0) lines.push(token);
        else lines[lines.length - 1] = `${lines[lines.length - 1]} ${token}`;
        return { ...prev, letter_head: { ...prev.letter_head, header_lines: lines } };
      });
    } else if (target === "footer") {
      setLayout((prev) => {
        const lines = [...prev.letter_head.footer_lines];
        if (lines.length === 0) lines.push(token);
        else lines[lines.length - 1] = `${lines[lines.length - 1]} ${token}`;
        return { ...prev, letter_head: { ...prev.letter_head, footer_lines: lines } };
      });
    } else if (target === "title") {
      updateLayout({ custom_title: `${layout.custom_title ?? ""}${token}` });
    } else if (
      target === "element" &&
      (selectedEl?.kind === "text" ||
        selectedEl?.kind === "textbox" ||
        selectedEl?.kind === "signature_box")
    ) {
      updateCanvasElement(selectedEl.id, { text: `${selectedEl.text ?? ""}${token}` });
    }
    setStatusMsg(`Field ${token} disisipkan.`);
  };

  const curatedFields = useMemo<PrintFieldOption[]>(
    () =>
      CURATED_FIELD_DEFS.map((def) => {
        const found = fields.find((f) => f.key === def.key);
        return found ? { ...def, example: found.example || def.example } : def;
      }),
    [fields],
  );

  const allModalFields = useMemo<PrintFieldOption[]>(() => {
    const seen = new Set<string>();
    const merged: PrintFieldOption[] = [];
    for (const f of fields) {
      if (seen.has(f.key)) continue;
      seen.add(f.key);
      merged.push({ ...f, category: fieldCategoryLabel(f.category) });
    }
    for (const curated of curatedFields) {
      if (seen.has(curated.key)) continue;
      seen.add(curated.key);
      merged.push(curated);
    }
    return merged;
  }, [curatedFields, fields]);

  const modalFields = useMemo(() => {
    const q = fieldSearch.trim().toLowerCase();
    return allModalFields.filter((f) => {
      if (fieldCategory !== "Kustom" && f.category !== fieldCategory) return false;
      if (!showTechnicalFields && isTechnicalField(f)) return false;
      if (!q) return true;
      return (
        f.key.toLowerCase().includes(q) ||
        f.label.toLowerCase().includes(q) ||
        f.category.toLowerCase().includes(q)
      );
    });
  }, [allModalFields, fieldCategory, fieldSearch, showTechnicalFields]);

  const addFieldToCanvas = (f: PrintFieldOption) => {
    addCanvasElement({
      id: newElId("fld"),
      kind: "text",
      layer: "in_front",
      x_mm: 14,
      y_mm: 56 + (canvasEls.length % 6) * 10,
      width_mm: 78,
      height_mm: 10,
      opacity: 1,
      rotation_deg: 0,
      text: `${f.label}: {{${f.key}}}`,
      font_size_pt: 9.5,
      bold: false,
      align: "Left",
      color_hex: "#1C1C1C",
      repeat_on_all_pages: false,
    });
    setDragMode(true);
    setStatusMsg(`Field "${f.label}" ditaruh di kanvas — siap digeser & diedit.`);
  };

  const insertFieldAtTarget = (f: PrintFieldOption) => {
    if (fieldInsertTarget === "canvas") {
      addFieldToCanvas(f);
    } else if (fieldInsertTarget === "element") {
      if (
        selectedEl?.kind === "text" ||
        selectedEl?.kind === "textbox" ||
        selectedEl?.kind === "signature_box"
      ) {
        insertToken(f.key, "element");
      } else {
        addFieldToCanvas(f);
      }
    } else {
      insertToken(f.key, fieldInsertTarget);
    }
    setFieldModalOpen(false);
  };

  const addCustomFreeText = () => {
    addCanvasElement({
      id: newElId("txt"),
      kind: "text",
      layer: "in_front",
      x_mm: 20,
      y_mm: 30,
      width_mm: 70,
      height_mm: 14,
      opacity: 1,
      rotation_deg: 0,
      text: "Teks bebas",
      font_size_pt: 11,
      bold: true,
      align: "Left",
      color_hex: "#1C1C1C",
      repeat_on_all_pages: false,
    });
    setFieldModalOpen(false);
  };

  const addCustomLabelTextbox = () => {
    addCanvasElement({
      id: newElId("tb"),
      kind: "textbox",
      layer: "in_front",
      x_mm: 16,
      y_mm: 140,
      width_mm: 68,
      height_mm: 18,
      opacity: 1,
      rotation_deg: 0,
      text: "Label",
      subtext: "",
      font_size_pt: 9.5,
      bold: false,
      align: "Left",
      color_hex: "#1C1C1C",
      repeat_on_all_pages: false,
    });
    setFieldModalOpen(false);
  };

  const addCustomCheckbox = () => {
    addCanvasElement({
      id: newElId("chk"),
      kind: "checkbox",
      layer: "in_front",
      x_mm: 16,
      y_mm: 164,
      width_mm: 52,
      height_mm: 8,
      opacity: 1,
      rotation_deg: 0,
      text: "Kotak Centang",
      checked: false,
      font_size_pt: 9.5,
      bold: false,
      align: "Left",
      color_hex: "#1C1C1C",
      repeat_on_all_pages: false,
    });
    setFieldModalOpen(false);
  };

  // 1mm at 96dpi ≈ 3.7795px
  const pxPerMm = 3.7795 * zoom;

  const defaultBoxes = useMemo(() => defaultCoreBlockBoxes(dims), [dims]);
  const getBlockBox = (key: string): PrintBlockBoxMm =>
    activeDragBox?.targetKind === "block" && activeDragBox.id === key
      ? activeDragBox.box
      : layout.block_layouts?.[key] ?? defaultBoxes[key];

  const updateCoreBlock = useCallback((key: string, patch: Partial<PrintBlockBoxMm>) => {
    setLayout((prev) => {
      const defaults = defaultCoreBlockBoxes(pageDimsMm(prev));
      // Materialize ALL 7 core blocks on first edit so untouched blocks never collapse to (0, 0).
      const baseMap: Record<string, PrintBlockBoxMm> = { ...defaults, ...(prev.block_layouts ?? {}) };
      const current = baseMap[key] ?? defaults[key];
      const next: PrintBlockBoxMm = {
        x_mm: patch.x_mm ?? current.x_mm,
        y_mm: patch.y_mm ?? current.y_mm,
        width_mm: Math.max(15, patch.width_mm ?? current.width_mm),
        height_mm:
          patch.height_mm !== undefined
            ? patch.height_mm
              ? Math.max(6, patch.height_mm)
              : null
            : current.height_mm,
      };
      return {
        ...prev,
        block_layouts: { ...baseMap, [key]: next },
      };
    });
  }, []);

  const resetCoreBlockPositions = () => {
    setLayout((prev) => ({ ...prev, block_layouts: {} }));
    setSelectedBlockKey(null);
    setStatusMsg("Posisi semua blok inti dikembalikan ke tata letak standar.");
  };

  const snapMm = useCallback(
    (val: number) => (snapToGrid ? Math.round(val / 2) * 2 : Math.round(val * 2) / 2),
    [snapToGrid],
  );

  // Window-level pointer listeners for rock-solid drag & 8-handle resize in WebKitGTK/Tauri.
  // During pointermove we only mutate a local draft box (rAF-throttled); layout is committed once on pointerup.
  useEffect(() => {
    const finishDrag = (commit: boolean) => {
      const st = dragState.current;
      if (!st) return;
      dragState.current = null;
      if (rafRef.current !== null) {
        cancelFrame(rafRef.current);
        rafRef.current = null;
      }
      const draft = activeDragRef.current;
      activeDragRef.current = null;
      if (commit && draft) {
        if (draft.targetKind === "block") {
          setLayout((prev) => {
            const defaults = defaultCoreBlockBoxes(pageDimsMm(prev));
            const baseMap: Record<string, PrintBlockBoxMm> = {
              ...defaults,
              ...(prev.block_layouts ?? {}),
            };
            return {
              ...prev,
              block_layouts: { ...baseMap, [draft.id]: draft.box },
            };
          });
        } else {
          setLayout((prev) => ({
            ...prev,
            canvas_elements: (prev.canvas_elements ?? []).map((el) =>
              el.id === draft.id
                ? {
                    ...el,
                    x_mm: draft.box.x_mm,
                    y_mm: draft.box.y_mm,
                    width_mm: draft.box.width_mm,
                    height_mm: draft.box.height_mm ?? el.height_mm,
                  }
                : el,
            ),
          }));
        }
      }
      setActiveDragBox(null);
    };

    const onMove = (e: PointerEvent) => {
      const st = dragState.current;
      if (!st) return;
      const dxMm = (e.clientX - st.startX) / st.pxPerMm;
      const dyMm = (e.clientY - st.startY) / st.pxPerMm;
      let nx = st.origX;
      let ny = st.origY;
      let nw = st.origW;
      let nh = st.origH;
      if (st.action === "move") {
        nx = Math.min(
          Math.max(0, snapMm(st.origX + dxMm)),
          Math.max(0, dims.w - st.origW),
        );
        ny = Math.min(
          Math.max(0, snapMm(st.origY + dyMm)),
          Math.max(0, dims.h - st.origH),
        );
      } else {
        if (st.action.includes("e")) {
          nw = Math.min(
            Math.max(15, snapMm(st.origW + dxMm)),
            Math.max(15, dims.w - st.origX),
          );
        }
        if (st.action.includes("s")) {
          nh = Math.min(
            Math.max(6, snapMm(st.origH + dyMm)),
            Math.max(6, dims.h - st.origY),
          );
        }
        if (st.action.includes("w")) {
          const right = st.origX + st.origW;
          nw = Math.min(
            Math.max(15, snapMm(st.origW - dxMm)),
            Math.max(15, right),
          );
          nx = Math.min(Math.max(0, snapMm(right - nw)), Math.max(0, right - 15));
          nw = right - nx;
        }
        if (st.action.includes("n")) {
          const bottom = st.origY + st.origH;
          nh = Math.min(
            Math.max(6, snapMm(st.origH - dyMm)),
            Math.max(6, bottom),
          );
          ny = Math.min(Math.max(0, snapMm(bottom - nh)), Math.max(0, bottom - 6));
          nh = bottom - ny;
        }
        nx = Math.min(Math.max(0, nx), Math.max(0, dims.w - nw));
        ny = Math.min(Math.max(0, ny), Math.max(0, dims.h - nh));
      }
      const draft = {
        targetKind: st.targetKind,
        id: st.id,
        box: { x_mm: nx, y_mm: ny, width_mm: nw, height_mm: nh },
      };
      activeDragRef.current = draft;
      if (rafRef.current === null) {
        rafRef.current = scheduleFrame(() => {
          rafRef.current = null;
          if (activeDragRef.current) setActiveDragBox(activeDragRef.current);
        });
      }
    };
    const onUp = () => finishDrag(true);
    const onCancel = () => finishDrag(false);
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
    };
  }, [dims.h, dims.w, snapMm]);

  const startDrag = (
    e: React.PointerEvent,
    targetKind: "element" | "block",
    action: "move" | "resize-e" | "resize-w" | "resize-s" | "resize-n" | "resize-se" | "resize-sw" | "resize-ne" | "resize-nw",
    id: string,
    box: { x_mm: number; y_mm: number; width_mm: number; height_mm: number },
  ) => {
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    if (targetKind === "block") {
      setSelectedBlockKey(id);
      setSelectedElId(null);
    } else {
      setSelectedElId(id);
      setSelectedBlockKey(null);
    }
    dragState.current = {
      targetKind,
      action,
      id,
      startX: e.clientX,
      startY: e.clientY,
      origX: box.x_mm,
      origY: box.y_mm,
      origW: box.width_mm,
      origH: box.height_mm,
      pxPerMm,
    };
  };

  const renderResizeHandles = (
    targetKind: "element" | "block",
    id: string,
    box: { x_mm: number; y_mm: number; width_mm: number; height_mm: number },
    colorClass: string,
  ) => {
    const handles: Array<{
      action: "resize-e" | "resize-w" | "resize-s" | "resize-n" | "resize-se" | "resize-sw" | "resize-ne" | "resize-nw";
      cls: string;
      title: string;
    }> = [
      { action: "resize-nw", cls: "-left-1.5 -top-1.5 w-3 h-3 cursor-nwse-resize", title: "Ubah ukuran" },
      { action: "resize-n", cls: "left-1/2 -top-1 -translate-x-1/2 w-4 h-2 cursor-ns-resize", title: "Ubah tinggi" },
      { action: "resize-ne", cls: "-right-1.5 -top-1.5 w-3 h-3 cursor-nesw-resize", title: "Ubah ukuran" },
      { action: "resize-e", cls: "-right-1 top-1/2 -translate-y-1/2 w-2 h-4 cursor-ew-resize", title: "Ubah lebar" },
      { action: "resize-se", cls: "-right-1.5 -bottom-1.5 w-3 h-3 cursor-nwse-resize", title: "Ubah ukuran" },
      { action: "resize-s", cls: "left-1/2 -bottom-1 -translate-x-1/2 w-4 h-2 cursor-ns-resize", title: "Ubah tinggi" },
      { action: "resize-sw", cls: "-left-1.5 -bottom-1.5 w-3 h-3 cursor-nesw-resize", title: "Ubah ukuran" },
      { action: "resize-w", cls: "-left-1 top-1/2 -translate-y-1/2 w-2 h-4 cursor-ew-resize", title: "Ubah lebar" },
    ];
    return handles.map((h) => (
      <div
        key={h.action}
        onPointerDown={(e) => startDrag(e, targetKind, h.action, id, box)}
        className={`absolute ${h.cls} ${colorClass} border border-white rounded-sm shadow-sm z-40`}
        title={h.title}
      />
    ));
  };

  const tabBtn = (id: EditorTab, label: string, icon: React.ReactNode) => (
    <button
      type="button"
      onClick={() => setTab(id)}
      data-countimo-action={`designer-tab-${id}`}
      className={`relative inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[11px] font-medium cursor-pointer transition-colors ${
        tab === id
          ? "text-[#F5F9FD] dark:text-[#0D1622]"
          : "text-[var(--text-secondary)] hover:bg-[var(--bg-subtle)]"
      }`}
    >
      {tab === id && (
        <motion.span
          layoutId="nomia-print-tab-pill"
          transition={PILL_SPRING}
          aria-hidden="true"
          className="absolute inset-0 rounded-full bg-[#182B40] dark:bg-[#7CC4FA] shadow-xs pointer-events-none"
        />
      )}
      <span className="relative z-10 inline-flex items-center gap-1.5">
        {icon}
        {label}
      </span>
    </button>
  );

  return (
    <div
      className="flex flex-col h-full min-h-0 gap-3 overflow-hidden"
      data-countimo-view="print_designer"
    >
      <div className="shrink-0 space-y-2.5">
        <PageHeader
          title="Desainer Format Dokumen"
          subtitle="Kustomisasi penuh layout, kop surat, logo, field dinamis {{...}}, dan layer gambar/watermark (behind/in-front text) untuk semua dokumen B2B."
        />

        {/* Toolbar */}
        <div className="countimo-card px-3 py-2.5 flex flex-wrap items-center gap-2">
          <select
            value={selectedName}
            onChange={(e) => void handleLoadFormat(e.target.value)}
            className="px-3 h-9 rounded-[10px] text-[12.5px] min-w-[240px]"
            style={inputStyle}
            aria-label="Pilih Format Tersimpan"
          >
            <option value="">-- Format Baru / Pilih Tersimpan --</option>
            {formats.map((f) => (
              <option key={f.name} value={f.name}>
                {f.name}
                {f.doc_type ? ` (${f.doc_type})` : ""}
                {f.standard === "Yes" ? " • Standar" : ""}
              </option>
            ))}
          </select>

          <button
            type="button"
            onClick={handleNew}
            className="inline-flex items-center justify-center gap-1.5 px-3.5 h-9 rounded-[10px] text-[12.5px] font-medium whitespace-nowrap cursor-pointer border"
            style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
          >
            <FilePlus2 size={13} /> Baru
          </button>
          <button
            type="button"
            onClick={() => void handleDuplicate()}
            disabled={saving}
            className="inline-flex items-center justify-center gap-1.5 px-3.5 h-9 rounded-[10px] text-[12.5px] font-medium whitespace-nowrap cursor-pointer border disabled:opacity-50"
            style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
          >
            <Copy size={13} /> Duplikasi
          </button>
          {isExisting && !isStandard && (
            <button
              type="button"
              onClick={() => void handleDelete()}
              disabled={saving}
              className="inline-flex items-center justify-center gap-1.5 px-3.5 h-9 rounded-[10px] text-[12.5px] font-medium whitespace-nowrap cursor-pointer border border-red-300 text-red-600 dark:border-red-800 dark:text-red-400"
            >
              <Trash2 size={13} /> Hapus
            </button>
          )}

          <div className="flex-1" />

          <span
            data-testid="active-print-format-badge"
            className="hidden sm:inline-flex items-center gap-1.5 px-3.5 h-8 rounded-full text-[11.5px] font-semibold bg-[#DCEBFA] text-[#1D4567] dark:bg-[#7CC4FA]/18 dark:text-[#7CC4FA] border border-[#2E6B9E]/20 dark:border-[#7CC4FA]/30 whitespace-nowrap"
            title={`Format aktif: ${formatName || selectedName || "Format Baru"} (${docType})`}
          >
            <span className="w-1.5 h-1.5 rounded-full bg-[#2E6B9E] dark:bg-[#7CC4FA]" />
            Aktif: {formatName || selectedName || "Format Baru"} · {docType}
          </span>

          <button
            type="button"
            onClick={() => void handleExportPdf()}
            className="inline-flex items-center justify-center gap-1.5 px-3.5 h-9 rounded-[10px] text-[12.5px] font-medium whitespace-nowrap cursor-pointer border"
            style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
          >
            <Download size={13} /> Unduh PDF Uji
          </button>
          <button
            type="button"
            onClick={() => void handleSave()}
            disabled={saving}
            data-countimo-action="save-print-format"
            className="countimo-btn-primary inline-flex items-center justify-center gap-1.5 px-4 h-9 text-[12.5px] whitespace-nowrap cursor-pointer disabled:opacity-60"
          >
            {saving ? <RefreshCw size={13} className="animate-spin" /> : <Save size={13} />}
            Simpan Format
          </button>
        </div>

        <ErrorBanner message={error} />
        {statusMsg && (
          <div className="px-3 py-1.5 rounded-lg text-[12px] bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/40 dark:text-emerald-300 dark:border-emerald-800">
            {statusMsg}
          </div>
        )}
      </div>

      {/* Main 2-panel workspace */}
      <div className="flex-1 min-h-0 grid grid-cols-1 lg:grid-cols-12 gap-3 overflow-hidden">
        {/* Left Editor Panel */}
        <section className="lg:col-span-5 countimo-card flex flex-col min-h-0 overflow-hidden">
          <div
            className="shrink-0 p-2 flex flex-wrap gap-1 border-b"
            style={{ borderColor: "var(--border-hairline)" }}
          >
            {tabBtn("paper", "Kertas", <Palette size={12} />)}
            {tabBtn("letterhead", "Kop & Logo", <ImageIcon size={12} />)}
            {tabBtn("columns", "Kolom & TTD", <Layers size={12} />)}
            {tabBtn("fields", "Field {{...}}", <Plus size={12} />)}
            {tabBtn("canvas", "Kanvas Layer", <Move size={12} />)}
          </div>

          <div className="flex-1 min-h-0 overflow-y-auto p-3 space-y-3 text-[12px]">
            {tab === "paper" && (
              <div className="space-y-3">
                <label className="flex flex-col gap-1">
                  <span style={{ color: "var(--text-secondary)" }}>Nama Format</span>
                  <input
                    value={formatName}
                    onChange={(e) => setFormatName(e.target.value)}
                    disabled={isStandard}
                    className="px-2.5 h-8 rounded-[9px]"
                    style={inputStyle}
                    placeholder="mis. Faktur B2B Kop Resmi"
                  />
                  {isStandard && (
                    <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                      Format standar tidak bisa ditimpa langsung — klik Duplikasi untuk modifikasi.
                    </span>
                  )}
                </label>

                <label className="flex flex-col gap-1">
                  <span style={{ color: "var(--text-secondary)" }}>Jenis Dokumen</span>
                  <select
                    value={docType}
                    onChange={(e) => setDocType(e.target.value)}
                    className="px-3 h-9 rounded-[10px]"
                    style={inputStyle}
                  >
                    {DOC_TYPE_OPTIONS.map((d) => (
                      <option key={d.slug} value={d.slug}>
                        {d.label} ({d.slug})
                      </option>
                    ))}
                  </select>
                </label>

                <label className="flex flex-col gap-1">
                  <span style={{ color: "var(--text-secondary)" }}>
                    Judul Dokumen Kustom (mendukung {"{{...}}"})
                  </span>
                  <input
                    value={layout.custom_title ?? ""}
                    onChange={(e) => updateLayout({ custom_title: e.target.value })}
                    className="px-2.5 h-8 rounded-[9px]"
                    style={inputStyle}
                    placeholder="mis. SURAT JALAN — {{company.name}}"
                  />
                </label>

                <div className="grid grid-cols-2 gap-2">
                  <label className="flex flex-col gap-1">
                    <span style={{ color: "var(--text-secondary)" }}>Ukuran Kertas</span>
                    <select
                      value={paperKey(layout.paper_size)}
                      onChange={(e) => {
                        const val = e.target.value;
                        if (val === "Custom") {
                          updateLayout({ paper_size: { Custom: { width_mm: 210, height_mm: 148 } } });
                        } else {
                          updateLayout({ paper_size: val as PrintPaperSize });
                        }
                      }}
                      className="px-2.5 h-9 rounded-[10px]"
                      style={inputStyle}
                    >
                      <option value="A4">A4 (210 × 297 mm)</option>
                      <option value="A5">A5 (148 × 210 mm)</option>
                      <option value="F4">F4 (215 × 330 mm)</option>
                      <option value="Letter">Letter (216 × 279 mm)</option>
                      <option value="Thermal58">Struk 58 mm</option>
                      <option value="Thermal80">Struk 80 mm</option>
                      <option value="Custom">Kustom (mm)</option>
                    </select>
                  </label>
                  <label className="flex flex-col gap-1">
                    <span style={{ color: "var(--text-secondary)" }}>Orientasi</span>
                    <select
                      value={layout.orientation}
                      onChange={(e) =>
                        updateLayout({ orientation: e.target.value as "Portrait" | "Landscape" })
                      }
                      className="px-2.5 h-9 rounded-[10px]"
                      style={inputStyle}
                    >
                      <option value="Portrait">Portrait (Tegak)</option>
                      <option value="Landscape">Landscape (Mendatar)</option>
                    </select>
                  </label>
                </div>

                {typeof layout.paper_size !== "string" && (
                  <div className="grid grid-cols-2 gap-2">
                    <label className="flex flex-col gap-1">
                      <span style={{ color: "var(--text-secondary)" }}>Lebar Kustom (mm)</span>
                      <input
                        type="number"
                        min={20}
                        max={600}
                        value={layout.paper_size.Custom.width_mm}
                        onChange={(e) =>
                          updateLayout({
                            paper_size: {
                              Custom: {
                                width_mm: Number(e.target.value) || 210,
                                height_mm:
                                  typeof layout.paper_size === "string"
                                    ? 297
                                    : layout.paper_size.Custom.height_mm,
                              },
                            },
                          })
                        }
                        className="px-2 h-8 rounded-[9px]"
                        style={inputStyle}
                      />
                    </label>
                    <label className="flex flex-col gap-1">
                      <span style={{ color: "var(--text-secondary)" }}>Tinggi Kustom (mm)</span>
                      <input
                        type="number"
                        min={20}
                        max={1000}
                        value={layout.paper_size.Custom.height_mm}
                        onChange={(e) =>
                          updateLayout({
                            paper_size: {
                              Custom: {
                                width_mm:
                                  typeof layout.paper_size === "string"
                                    ? 210
                                    : layout.paper_size.Custom.width_mm,
                                height_mm: Number(e.target.value) || 297,
                              },
                            },
                          })
                        }
                        className="px-2 h-8 rounded-[9px]"
                        style={inputStyle}
                      />
                    </label>
                  </div>
                )}

                <div>
                  <div className="mb-1" style={{ color: "var(--text-secondary)" }}>
                    Margin (mm)
                  </div>
                  <div className="grid grid-cols-4 gap-2">
                    {(["top", "right", "bottom", "left"] as const).map((side) => (
                      <label key={side} className="flex flex-col gap-0.5 text-[11px]">
                        <span style={{ color: "var(--text-muted)" }}>
                          {side === "top"
                            ? "Atas"
                            : side === "right"
                              ? "Kanan"
                              : side === "bottom"
                                ? "Bawah"
                                : "Kiri"}
                        </span>
                        <input
                          type="number"
                          min={0}
                          max={60}
                          step={1}
                          value={layout.margins_mm[side]}
                          onChange={(e) =>
                            updateLayout({
                              margins_mm: {
                                ...layout.margins_mm,
                                [side]: Math.max(0, Number(e.target.value) || 0),
                              },
                            })
                          }
                          className="px-2 h-7 rounded-lg"
                          style={inputStyle}
                        />
                      </label>
                    ))}
                  </div>
                </div>

                <div className="grid grid-cols-3 gap-2">
                  <label className="flex flex-col gap-1">
                    <span style={{ color: "var(--text-secondary)" }}>Font</span>
                    <select
                      value={layout.font_name}
                      onChange={(e) => updateLayout({ font_name: e.target.value })}
                      className="px-2.5 h-9 rounded-[10px]"
                      style={inputStyle}
                    >
                      {FONT_OPTIONS.map((f) => (
                        <option key={f} value={f}>
                          {f}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="flex flex-col gap-1">
                    <span style={{ color: "var(--text-secondary)" }}>Ukuran (pt)</span>
                    <input
                      type="number"
                      min={6}
                      max={24}
                      step={0.5}
                      value={layout.font_size_pt}
                      onChange={(e) =>
                        updateLayout({
                          font_size_pt: Math.min(24, Math.max(6, Number(e.target.value) || 10)),
                        })
                      }
                      className="px-2 h-8 rounded-[9px]"
                      style={inputStyle}
                    />
                  </label>
                  <label className="flex flex-col gap-1">
                    <span style={{ color: "var(--text-secondary)" }}>Warna Aksen</span>
                    <div className="flex items-center gap-1">
                      <input
                        type="color"
                        value={layout.accent_hex}
                        onChange={(e) => updateLayout({ accent_hex: e.target.value })}
                        className="w-8 h-8 rounded border cursor-pointer"
                      />
                      <input
                        value={layout.accent_hex}
                        onChange={(e) => updateLayout({ accent_hex: e.target.value })}
                        className="px-1.5 h-8 w-full rounded-[9px] text-[11px]"
                        style={inputStyle}
                      />
                    </div>
                  </label>
                </div>

                <div className="space-y-1.5 pt-1 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="font-semibold text-[11px]" style={{ color: "var(--text-secondary)" }}>
                    Bagian Dokumen yang Ditampilkan
                  </div>
                  {(
                    [
                      ["show_header_section", "Kop Surat & Logo"],
                      ["show_meta_section", "Info Dokumen (No, Tanggal, Pelanggan/Pemasok)"],
                      ["show_totals_section", "Ringkasan Total (Subtotal, Diskon, Pajak, Total)"],
                      ["show_signatures_section", "Blok Tanda Tangan"],
                      ["show_page_numbers", "Nomor Halaman"],
                    ] as const
                  ).map(([key, label]) => (
                    <label key={key} className="flex items-center gap-2 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={layout[key] !== false}
                        onChange={(e) => updateLayout({ [key]: e.target.checked })}
                      />
                      <span>{label}</span>
                    </label>
                  ))}
                  <label className="flex items-center gap-2 cursor-pointer pt-1">
                    <input
                      type="checkbox"
                      checked={disabled}
                      onChange={(e) => setDisabled(e.target.checked)}
                    />
                    <span style={{ color: "var(--text-muted)" }}>Nonaktifkan format ini</span>
                  </label>
                </div>
              </div>
            )}

            {tab === "letterhead" && (
              <div className="space-y-3">
                <div className="p-3 rounded-xl space-y-2" style={{ backgroundColor: "var(--bg-subtle)" }}>
                  <div className="font-semibold">Logo Perusahaan (PNG / JPEG ≤ 2 MB)</div>
                  <div className="flex flex-wrap items-center gap-2">
                    <label className="inline-flex items-center gap-1.5 px-3 h-8 rounded-[9px] text-[12px] font-medium cursor-pointer bg-brand-500 text-white">
                      <Upload size={13} /> Upload Logo
                      <input
                        type="file"
                        accept="image/png,image/jpeg"
                        className="hidden"
                        onChange={(e) => handleLogoFile(e.target.files?.[0] ?? null)}
                      />
                    </label>
                    {layout.letter_head.logo && (
                      <button
                        type="button"
                        onClick={() =>
                          setLayout((prev) => ({
                            ...prev,
                            letter_head: { ...prev.letter_head, logo: null },
                          }))
                        }
                        className="inline-flex items-center gap-1 px-2.5 h-8 rounded-[9px] text-[12px] border cursor-pointer text-red-600 border-red-300"
                      >
                        <Trash2 size={12} /> Hapus Logo
                      </button>
                    )}
                  </div>
                  <div className="grid grid-cols-2 gap-2 pt-1">
                    <label className="flex flex-col gap-1">
                      <span style={{ color: "var(--text-secondary)" }}>Lebar Logo (mm)</span>
                      <input
                        type="number"
                        min={5}
                        max={120}
                        value={layout.letter_head.logo_width_mm}
                        onChange={(e) =>
                          setLayout((prev) => ({
                            ...prev,
                            letter_head: {
                              ...prev.letter_head,
                              logo_width_mm: Math.max(5, Number(e.target.value) || 24),
                            },
                          }))
                        }
                        className="px-2 h-8 rounded-[9px]"
                        style={inputStyle}
                      />
                    </label>
                    <label className="flex flex-col gap-1">
                      <span style={{ color: "var(--text-secondary)" }}>Posisi Logo</span>
                      <select
                        value={layout.letter_head.logo_position}
                        onChange={(e) =>
                          setLayout((prev) => ({
                            ...prev,
                            letter_head: {
                              ...prev.letter_head,
                              logo_position: e.target.value as PrintAlign,
                            },
                          }))
                        }
                        className="px-2 h-8 rounded-[9px]"
                        style={inputStyle}
                      >
                        <option value="Left">Kiri</option>
                        <option value="Center">Tengah</option>
                        <option value="Right">Kanan</option>
                      </select>
                    </label>
                  </div>
                </div>

                <label className="flex flex-col gap-1">
                  <span style={{ color: "var(--text-secondary)" }}>
                    Baris Header / Kop Surat (1 baris per line, dukung {"{{...}}"})
                  </span>
                  <textarea
                    rows={4}
                    value={layout.letter_head.header_lines.join("\n")}
                    onChange={(e) =>
                      setLayout((prev) => ({
                        ...prev,
                        letter_head: {
                          ...prev.letter_head,
                          header_lines: e.target.value.split("\n"),
                        },
                      }))
                    }
                    className="p-2 rounded-[9px]"
                    style={inputStyle}
                  />
                  <div className="flex flex-wrap gap-1 pt-0.5">
                    {["company.name", "company.address", "company.phone", "company.npwp"].map((k) => (
                      <button
                        key={k}
                        type="button"
                        onClick={() => insertToken(k, "header")}
                        className="px-2 py-0.5 rounded-full text-[10px] border cursor-pointer"
                        style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
                      >
                        + {`{{${k}}}`}
                      </button>
                    ))}
                  </div>
                </label>

                <label className="flex flex-col gap-1">
                  <span style={{ color: "var(--text-secondary)" }}>
                    Baris Footer (1 baris per line, dukung {"{{...}}"})
                  </span>
                  <textarea
                    rows={3}
                    value={layout.letter_head.footer_lines.join("\n")}
                    onChange={(e) =>
                      setLayout((prev) => ({
                        ...prev,
                        letter_head: {
                          ...prev.letter_head,
                          footer_lines: e.target.value.split("\n"),
                        },
                      }))
                    }
                    className="p-2 rounded-[9px]"
                    style={inputStyle}
                  />
                  <div className="flex flex-wrap gap-1 pt-0.5">
                    {["user.name", "company.email", "doc.terms", "doc.due_date"].map((k) => (
                      <button
                        key={k}
                        type="button"
                        onClick={() => insertToken(k, "footer")}
                        className="px-2 py-0.5 rounded-full text-[10px] border cursor-pointer"
                        style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
                      >
                        + {`{{${k}}}`}
                      </button>
                    ))}
                  </div>
                </label>
              </div>
            )}

            {tab === "columns" && (
              <div className="space-y-4">
                <div className="space-y-2">
                  <div className="font-semibold">Kolom Tabel Barang</div>
                  <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                    Tip: sembunyikan kolom Harga & Jumlah untuk membuat <b>Surat Jalan Tanpa Harga</b>.
                  </div>
                  {layout.columns.map((col, idx) => (
                    <div
                      key={`${col.label_id}-${idx}`}
                      className="p-2 rounded-xl border space-y-1.5"
                      style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}
                    >
                      <div className="flex items-center gap-1.5">
                        <button
                          type="button"
                          onClick={() => updateColumn(idx, { visible: !col.visible })}
                          className="p-1 rounded cursor-pointer"
                          title={col.visible ? "Sembunyikan kolom" : "Tampilkan kolom"}
                        >
                          {col.visible ? <Eye size={13} /> : <EyeOff size={13} className="opacity-40" />}
                        </button>
                        <input
                          value={col.label}
                          onChange={(e) => updateColumn(idx, { label: e.target.value })}
                          className="px-2 h-7 rounded-lg flex-1 text-[11px]"
                          style={inputStyle}
                        />
                        <button
                          type="button"
                          onClick={() => moveColumn(idx, -1)}
                          className="p-1 rounded cursor-pointer"
                          aria-label="Naikkan kolom"
                        >
                          <ArrowUp size={12} />
                        </button>
                        <button
                          type="button"
                          onClick={() => moveColumn(idx, 1)}
                          className="p-1 rounded cursor-pointer"
                          aria-label="Turunkan kolom"
                        >
                          <ArrowDown size={12} />
                        </button>
                      </div>
                      <div className="grid grid-cols-2 gap-2 text-[11px]">
                        <label className="flex items-center gap-1">
                          <span style={{ color: "var(--text-muted)" }}>Lebar %</span>
                          <input
                            type="number"
                            min={1}
                            max={100}
                            value={col.width_pct}
                            onChange={(e) =>
                              updateColumn(idx, { width_pct: Number(e.target.value) || 10 })
                            }
                            className="px-2 h-8 rounded-lg w-16"
                            style={inputStyle}
                          />
                        </label>
                        <label className="flex items-center gap-1">
                          <span style={{ color: "var(--text-muted)" }}>Rata</span>
                          <select
                            value={col.align}
                            onChange={(e) =>
                              updateColumn(idx, { align: e.target.value as PrintAlign })
                            }
                            className="px-2 h-8 rounded-lg flex-1 min-w-[78px]"
                            style={inputStyle}
                          >
                            <option value="Left">Kiri</option>
                            <option value="Center">Tengah</option>
                            <option value="Right">Kanan</option>
                          </select>
                        </label>
                      </div>
                    </div>
                  ))}
                </div>

                <div className="space-y-2 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="flex items-center justify-between">
                    <span className="font-semibold">Blok Tanda Tangan</span>
                    <button
                      type="button"
                      onClick={() =>
                        updateLayout({
                          signatures: [
                            ...layout.signatures,
                            { title: "Disetujui oleh", name: "{{user.name}}" },
                          ],
                        })
                      }
                      className="inline-flex items-center gap-1 px-2 py-1 rounded-lg text-[11px] bg-brand-500 text-white cursor-pointer"
                    >
                      <Plus size={11} /> Tambah
                    </button>
                  </div>
                  {layout.signatures.map((sig, idx) => (
                    <div key={idx} className="grid grid-cols-12 gap-1.5 items-center">
                      <input
                        value={sig.title}
                        onChange={(e) => {
                          const next = [...layout.signatures];
                          next[idx] = { ...next[idx], title: e.target.value };
                          updateLayout({ signatures: next });
                        }}
                        placeholder="Jabatan"
                        className="col-span-5 px-2 h-7 rounded-lg text-[11px]"
                        style={inputStyle}
                      />
                      <input
                        value={sig.name}
                        onChange={(e) => {
                          const next = [...layout.signatures];
                          next[idx] = { ...next[idx], name: e.target.value };
                          updateLayout({ signatures: next });
                        }}
                        placeholder="Nama / {{user.name}}"
                        className="col-span-5 px-2 h-7 rounded-lg text-[11px]"
                        style={inputStyle}
                      />
                      <button
                        type="button"
                        onClick={() =>
                          updateLayout({
                            signatures: layout.signatures.filter((_, i) => i !== idx),
                          })
                        }
                        className="col-span-2 flex justify-center text-red-500 cursor-pointer"
                      >
                        <Trash2 size={13} />
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            )}

            {tab === "fields" && (
              <div className="space-y-3">
                <div className="flex items-center justify-between gap-2">
                  <div>
                    <div className="font-semibold">Field Penting</div>
                    <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                      Pilih field harian yang sering dipakai, atau tambah field lain dari katalog.
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => setFieldModalOpen(true)}
                    className="inline-flex items-center gap-1 px-2.5 h-8 rounded-[9px] text-[11.5px] font-medium bg-brand-500 text-white cursor-pointer shrink-0"
                  >
                    <Plus size={12} /> Tambah Field
                  </button>
                </div>

                <div className="space-y-1.5">
                  {curatedFields.map((f) => (
                    <div
                      key={f.key}
                      data-testid={`curated-field-${f.key}`}
                      className="p-2 rounded-lg border flex flex-col gap-1"
                      style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-medium text-[11.5px]">{f.label}</span>
                        <code
                          title={`Placeholder: {{${f.key}}}`}
                          className="text-[9.5px] px-1.5 py-0.5 rounded bg-black/5 dark:bg-white/10 opacity-70"
                        >
                          {`{{${f.key}}}`}
                        </code>
                      </div>
                      <div className="flex flex-wrap items-center gap-1">
                        <button
                          type="button"
                          onClick={() => addFieldToCanvas(f)}
                          className="px-2 py-0.5 rounded text-[10px] bg-brand-500 text-white font-medium cursor-pointer"
                        >
                          + Taruh di Kanvas
                        </button>
                        <button
                          type="button"
                          onClick={() => insertToken(f.key, "header")}
                          className="px-1.5 py-0.5 rounded text-[10px] border cursor-pointer"
                          style={{ borderColor: "var(--border-default)" }}
                        >
                          → Header
                        </button>
                        <button
                          type="button"
                          onClick={() => insertToken(f.key, "footer")}
                          className="px-1.5 py-0.5 rounded text-[10px] border cursor-pointer"
                          style={{ borderColor: "var(--border-default)" }}
                        >
                          → Footer
                        </button>
                      </div>
                    </div>
                  ))}
                </div>

                {fieldModalOpen &&
                  createPortal(
                  <div className="fixed inset-0 z-[70] flex items-center justify-center p-4">
                    <div
                      className="absolute inset-0 bg-gray-900/50"
                      onClick={() => setFieldModalOpen(false)}
                    />
                    <div
                      role="dialog"
                      aria-modal="true"
                      aria-label="Tambah Field"
                      className="relative z-10 w-full max-w-2xl max-h-[82vh] flex flex-col rounded-2xl border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-900 shadow-2xl overflow-hidden"
                    >
                      <div className="flex items-center justify-between gap-2 px-4 py-3 border-b border-gray-200 dark:border-gray-700">
                        <div>
                          <div className="font-semibold text-[14px]">Tambah Field</div>
                          <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                            Cari field, pilih kategori, lalu tentukan tujuan sisip.
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={() => setFieldModalOpen(false)}
                          aria-label="Tutup Tambah Field"
                          className="w-8 h-8 rounded-lg border border-gray-200 dark:border-gray-700 flex items-center justify-center cursor-pointer"
                        >
                          ✕
                        </button>
                      </div>

                      <div className="p-3 space-y-2.5 overflow-y-auto">
                        <div className="relative">
                          <Search size={13} className="absolute left-2.5 top-2.5 opacity-50" />
                          <input
                            value={fieldSearch}
                            onChange={(e) => setFieldSearch(e.target.value)}
                            placeholder="Cari field (pelanggan, npwp, tanggal, total)..."
                            className="w-full pl-8 pr-2 h-8 rounded-[9px]"
                            style={inputStyle}
                            autoFocus
                          />
                        </div>

                        <div className="flex flex-wrap gap-1">
                          {FIELD_CATEGORY_TABS.map((cat) => (
                            <button
                              key={cat}
                              type="button"
                              onClick={() => setFieldCategory(cat)}
                              className={`px-2.5 py-1 rounded-full text-[11px] font-medium cursor-pointer border ${
                                fieldCategory === cat
                                  ? "bg-brand-500 text-white border-brand-500"
                                  : "border-[var(--border-default)]"
                              }`}
                            >
                              {cat}
                            </button>
                          ))}
                        </div>

                        <div className="flex flex-wrap items-center gap-2">
                          <span className="text-[11px] font-medium">Sisipkan ke:</span>
                          {(
                            [
                              ["canvas", "Taruh di Kanvas"],
                              ["header", "Kop/Header"],
                              ["footer", "Footer"],
                              ["title", "Judul"],
                              ["element", "Elemen Aktif"],
                            ] as const
                          ).map(([value, label]) => (
                            <label key={value} className="inline-flex items-center gap-1 text-[11px] cursor-pointer">
                              <input
                                type="radio"
                                name="field-insert-target"
                                value={value}
                                checked={fieldInsertTarget === value}
                                onChange={() => setFieldInsertTarget(value)}
                              />
                              {label}
                            </label>
                          ))}
                        </div>

                        <label className="inline-flex items-center gap-1.5 text-[11px] cursor-pointer">
                          <input
                            type="checkbox"
                            checked={showTechnicalFields}
                            onChange={(e) => setShowTechnicalFields(e.target.checked)}
                          />
                          Tampilkan field teknis lanjutan
                        </label>

                        {fieldCategory === "Kustom" ? (
                          <div className="grid grid-cols-1 sm:grid-cols-3 gap-2 pt-1">
                            <button
                              type="button"
                              onClick={addCustomFreeText}
                              className="inline-flex items-center justify-center gap-1.5 px-3 h-10 rounded-xl text-[12px] font-medium bg-brand-500 text-white cursor-pointer"
                            >
                              <Type size={13} /> Kotak Teks Bebas
                            </button>
                            <button
                              type="button"
                              onClick={addCustomLabelTextbox}
                              className="inline-flex items-center justify-center gap-1.5 px-3 h-10 rounded-xl text-[12px] font-medium bg-indigo-600 text-white cursor-pointer"
                            >
                              <FormInput size={13} /> Label + Isian
                            </button>
                            <button
                              type="button"
                              onClick={addCustomCheckbox}
                              className="inline-flex items-center justify-center gap-1.5 px-3 h-10 rounded-xl text-[12px] font-medium bg-emerald-600 text-white cursor-pointer"
                            >
                              <CheckSquare size={13} /> Kotak Centang
                            </button>
                          </div>
                        ) : modalFields.length === 0 ? (
                          <div className="py-6 text-center text-[12px]" style={{ color: "var(--text-muted)" }}>
                            Tidak ada field yang cocok dengan pencarian.
                          </div>
                        ) : (
                          <div className="space-y-1.5">
                            {modalFields.map((f) => (
                              <button
                                key={f.key}
                                type="button"
                                onClick={() => insertFieldAtTarget(f)}
                                className="w-full text-left p-2 rounded-lg border flex items-center justify-between gap-2 hover:bg-brand-50/60 dark:hover:bg-brand-500/10 cursor-pointer"
                                style={{ borderColor: "var(--border-hairline)" }}
                              >
                                <span className="min-w-0">
                                  <span className="block font-medium text-[11.5px] truncate">{f.label}</span>
                                  <span className="block text-[10px] truncate" style={{ color: "var(--text-muted)" }}>
                                    {f.example || f.category}
                                  </span>
                                </span>
                                <span className="inline-flex items-center gap-1.5 shrink-0">
                                  <code className="text-[9.5px] px-1.5 py-0.5 rounded bg-black/5 dark:bg-white/10">
                                    {`{{${f.key}}}`}
                                  </code>
                                  <span className="text-[10px] font-medium text-brand-600 dark:text-brand-400">
                                    + Sisipkan
                                  </span>
                                </span>
                              </button>
                            ))}
                          </div>
                        )}
                      </div>
                    </div>
                  </div>,
                  document.body,
                  )}
              </div>
            )}

            {tab === "canvas" && (
              <div className="space-y-3">
                <div className="flex flex-wrap gap-1.5">
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("txt"),
                        kind: "text",
                        layer: "in_front",
                        x_mm: 20,
                        y_mm: 30,
                        width_mm: 70,
                        height_mm: 14,
                        opacity: 1,
                        rotation_deg: 0,
                        text: "Teks bebas: {{party.name}}",
                        font_size_pt: 11,
                        bold: true,
                        align: "Left",
                        color_hex: "#1C1C1C",
                        repeat_on_all_pages: false,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] bg-brand-500 text-white cursor-pointer"
                  >
                    <Type size={12} /> Teks Bebas
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("tb"),
                        kind: "textbox",
                        layer: "in_front",
                        x_mm: 16,
                        y_mm: 140,
                        width_mm: 68,
                        height_mm: 18,
                        opacity: 1,
                        rotation_deg: 0,
                        text: "No. Kendaraan / Catatan",
                        subtext: "",
                        font_size_pt: 9.5,
                        bold: false,
                        align: "Left",
                        color_hex: "#1C1C1C",
                        repeat_on_all_pages: false,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] bg-indigo-600 text-white cursor-pointer"
                  >
                    <FormInput size={12} /> Textbox
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("chk"),
                        kind: "checkbox",
                        layer: "in_front",
                        x_mm: 16,
                        y_mm: 164,
                        width_mm: 52,
                        height_mm: 8,
                        opacity: 1,
                        rotation_deg: 0,
                        text: "QC Lolos / Lunas",
                        checked: false,
                        font_size_pt: 9.5,
                        bold: false,
                        align: "Left",
                        color_hex: "#1C1C1C",
                        repeat_on_all_pages: false,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] bg-indigo-600 text-white cursor-pointer"
                  >
                    <CheckSquare size={12} /> Checkbox
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("sig"),
                        kind: "signature_box",
                        layer: "in_front",
                        x_mm: 14 + (canvasEls.filter((c) => c.kind === "signature_box").length % 4) * 46,
                        y_mm: Math.max(165, dims.h - 48),
                        width_mm: 42,
                        height_mm: 28,
                        opacity: 1,
                        rotation_deg: 0,
                        text: "Penandatangan",
                        subtext: "( ........................ )",
                        font_size_pt: 9,
                        bold: true,
                        align: "Center",
                        color_hex: "#1C1C1C",
                        repeat_on_all_pages: false,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] bg-emerald-600 text-white cursor-pointer"
                  >
                    <PenLine size={12} /> + Kotak TTD
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      const roles = [
                        { title: "Admin Accounting", name: "( ........................ )" },
                        { title: "Bagian Gudang", name: "( ........................ )" },
                        { title: "Pengirim", name: "( ........................ )" },
                        { title: "Penerima", name: "{{party.name}}" },
                      ];
                      const cw = Math.max(140, dims.w - 24);
                      const slotW = Math.floor((cw - 12) / 4);
                      const baseY = Math.max(170, dims.h - 50);
                      const created: PrintCanvasElement[] = roles.map((r, i) => ({
                        id: newElId(`sig4_${i}`),
                        kind: "signature_box",
                        layer: "in_front",
                        x_mm: 12 + i * (slotW + 4),
                        y_mm: baseY,
                        width_mm: slotW,
                        height_mm: 30,
                        opacity: 1,
                        rotation_deg: 0,
                        text: r.title,
                        subtext: r.name,
                        font_size_pt: 9,
                        bold: true,
                        align: "Center",
                        color_hex: "#1C1C1C",
                        repeat_on_all_pages: false,
                      }));
                      setLayout((prev) => ({
                        ...prev,
                        show_signatures_section: false,
                        canvas_elements: [...(prev.canvas_elements ?? []), ...created],
                      }));
                      setSelectedElId(created[0].id);
                      setDragMode(true);
                      setStatusMsg("4 kotak TTD mandiri ditambahkan — semua bebas digeser, diubah nama & dihapus.");
                    }}
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border border-emerald-400 text-emerald-700 dark:text-emerald-300 cursor-pointer"
                  >
                    + 4 TTD Surat Jalan
                  </button>
                  <label className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border cursor-pointer" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}>
                    <Stamp size={12} /> Stempel (Depan)
                    <input
                      type="file"
                      accept="image/png,image/jpeg"
                      className="hidden"
                      onChange={(e) => handleCanvasImageUpload(e.target.files?.[0] ?? null, "in_front")}
                    />
                  </label>
                  <label className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border cursor-pointer" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}>
                    <ImageIcon size={12} /> BG / Kop (Belakang)
                    <input
                      type="file"
                      accept="image/png,image/jpeg"
                      className="hidden"
                      onChange={(e) =>
                        handleCanvasImageUpload(e.target.files?.[0] ?? null, "behind_text")
                      }
                    />
                  </label>
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("rect"),
                        kind: "rect",
                        layer: "behind_text",
                        x_mm: 10,
                        y_mm: 10,
                        width_mm: dims.w - 20,
                        height_mm: dims.h - 20,
                        opacity: 1,
                        rotation_deg: 0,
                        color_hex: layout.accent_hex,
                        fill_hex: "",
                        border_width_mm: 0.6,
                        repeat_on_all_pages: true,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border cursor-pointer"
                    style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
                  >
                    <Square size={12} /> Bingkai / Kotak
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("wm"),
                        kind: "text",
                        layer: "behind_text",
                        x_mm: Math.max(0, dims.w / 2 - 75),
                        y_mm: Math.max(0, dims.h / 2 - 20),
                        width_mm: 150,
                        height_mm: 40,
                        opacity: 0.14,
                        rotation_deg: -32,
                        text: "DRAFT",
                        font_size_pt: 54,
                        bold: true,
                        align: "Center",
                        color_hex: "#DC2626",
                        repeat_on_all_pages: true,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border border-red-300 text-red-600 dark:border-red-800 dark:text-red-400 cursor-pointer"
                  >
                    + Watermark DRAFT
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      addCanvasElement({
                        id: newElId("wm"),
                        kind: "text",
                        layer: "in_front",
                        x_mm: Math.max(0, dims.w - 85),
                        y_mm: 45,
                        width_mm: 65,
                        height_mm: 24,
                        opacity: 0.78,
                        rotation_deg: -14,
                        text: "LUNAS",
                        font_size_pt: 28,
                        bold: true,
                        align: "Center",
                        color_hex: "#15803D",
                        repeat_on_all_pages: false,
                      })
                    }
                    className="inline-flex items-center gap-1 px-2.5 h-7 rounded-lg text-[11px] border border-emerald-300 text-emerald-700 dark:border-emerald-800 dark:text-emerald-400 cursor-pointer"
                  >
                    + Cap LUNAS
                  </button>
                </div>

                {/* Element list */}
                <div className="space-y-1.5">
                  <div className="text-[11px] font-semibold" style={{ color: "var(--text-secondary)" }}>
                    Daftar Elemen Kanvas ({canvasEls.length})
                  </div>
                  {canvasEls.length === 0 ? (
                    <div className="p-3 rounded-lg text-[11px]" style={{ backgroundColor: "var(--bg-subtle)", color: "var(--text-muted)" }}>
                      Belum ada elemen kanvas. Tambahkan watermark, background kop surat (di belakang teks), atau stempel/tanda tangan (di depan teks).
                    </div>
                  ) : (
                    canvasEls.map((el) => (
                      <div
                        key={el.id}
                        onClick={() => setSelectedElId(el.id)}
                        className={`p-2 rounded-lg border flex items-center justify-between gap-2 cursor-pointer ${
                          selectedElId === el.id
                            ? "border-brand-500 bg-brand-50/60 dark:bg-brand-950/30"
                            : ""
                        }`}
                        style={{ borderColor: selectedElId === el.id ? undefined : "var(--border-hairline)" }}
                      >
                        <div className="min-w-0">
                          <div className="font-medium text-[11px] truncate">
                            {el.kind === "text"
                              ? el.text || "(Teks kosong)"
                              : el.kind === "textbox"
                                ? `Textbox: ${el.text || "Label"}`
                                : el.kind === "checkbox"
                                  ? `${el.checked ? "☑" : "☐"} ${el.text || "Checkbox"}`
                                  : el.kind === "signature_box"
                                    ? `TTD: ${el.text || "Penandatangan"}`
                                    : el.kind === "image"
                                      ? "Gambar / Logo / Stempel"
                                      : "Kotak / Bingkai"}
                          </div>
                          <div className="text-[10px]" style={{ color: "var(--text-muted)" }}>
                            {el.layer === "behind_text" ? "Di Belakang Teks" : "Di Depan Teks"} • ({el.x_mm}, {el.y_mm}) mm
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            removeCanvasElement(el.id);
                          }}
                          className="text-red-500 p-1 cursor-pointer"
                        >
                          <Trash2 size={13} />
                        </button>
                      </div>
                    ))
                  )}
                </div>

                {/* Selected element inspector */}
                {selectedEl && (
                  <div
                    className="p-3 rounded-xl border space-y-2.5"
                    style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-subtle)" }}
                  >
                    <div className="font-semibold text-[11px]">Properti Elemen Terpilih</div>

                    <div className="grid grid-cols-2 gap-1.5">
                      <button
                        type="button"
                        onClick={() =>
                          updateCanvasElement(selectedEl.id, { layer: "behind_text" })
                        }
                        data-countimo-action="layer-behind-text"
                        className={`h-7 rounded-lg text-[11px] font-medium cursor-pointer border ${
                          selectedEl.layer === "behind_text"
                            ? "bg-brand-500 text-white border-brand-500"
                            : ""
                        }`}
                      >
                        Di Belakang Teks
                      </button>
                      <button
                        type="button"
                        onClick={() => updateCanvasElement(selectedEl.id, { layer: "in_front" })}
                        data-countimo-action="layer-in-front"
                        className={`h-7 rounded-lg text-[11px] font-medium cursor-pointer border ${
                          selectedEl.layer === "in_front"
                            ? "bg-brand-500 text-white border-brand-500"
                            : ""
                        }`}
                      >
                        Di Depan Teks
                      </button>
                    </div>

                    {(selectedEl.kind === "text" ||
                      selectedEl.kind === "textbox" ||
                      selectedEl.kind === "checkbox" ||
                      selectedEl.kind === "signature_box") && (
                      <>
                        <label className="flex flex-col gap-1">
                          <span className="text-[11px]">
                            {selectedEl.kind === "signature_box"
                              ? "Jabatan / Peran TTD (bebas edit)"
                              : selectedEl.kind === "textbox"
                                ? "Label Textbox (dukung {{...}})"
                                : selectedEl.kind === "checkbox"
                                  ? "Label Checkbox"
                                  : "Teks (dukung {{...}})"}
                          </span>
                          <textarea
                            rows={2}
                            value={selectedEl.text ?? ""}
                            onChange={(e) =>
                              updateCanvasElement(selectedEl.id, { text: e.target.value })
                            }
                            className="p-1.5 rounded-lg text-[11px]"
                            style={inputStyle}
                          />
                        </label>
                        {(selectedEl.kind === "textbox" ||
                          selectedEl.kind === "signature_box") && (
                          <label className="flex flex-col gap-1">
                            <span className="text-[11px]">
                              {selectedEl.kind === "signature_box"
                                ? "Nama Penandatangan / Placeholder"
                                : "Isi Awal Textbox (opsional, dukung {{...}})"}
                            </span>
                            <input
                              value={selectedEl.subtext ?? ""}
                              onChange={(e) =>
                                updateCanvasElement(selectedEl.id, { subtext: e.target.value })
                              }
                              className="px-2 h-7 rounded-lg text-[11px]"
                              style={inputStyle}
                            />
                          </label>
                        )}
                        {selectedEl.kind === "checkbox" && (
                          <label className="flex items-center gap-2 text-[11px] cursor-pointer">
                            <input
                              type="checkbox"
                              checked={!!selectedEl.checked}
                              onChange={(e) =>
                                updateCanvasElement(selectedEl.id, { checked: e.target.checked })
                              }
                            />
                            Tercentang (☑) secara default
                          </label>
                        )}
                        <div className="grid grid-cols-3 gap-1.5">
                          <label className="flex flex-col gap-0.5 text-[10px]">
                            <span>Font (pt)</span>
                            <input
                              type="number"
                              min={4}
                              max={144}
                              value={selectedEl.font_size_pt ?? 11}
                              onChange={(e) =>
                                updateCanvasElement(selectedEl.id, {
                                  font_size_pt: Number(e.target.value) || 11,
                                })
                              }
                              className="px-1.5 h-7 rounded"
                              style={inputStyle}
                            />
                          </label>
                          <label className="flex flex-col gap-0.5 text-[10px]">
                            <span>Rata</span>
                            <select
                              value={selectedEl.align ?? "Left"}
                              onChange={(e) =>
                                updateCanvasElement(selectedEl.id, {
                                  align: e.target.value as PrintAlign,
                                })
                              }
                              className="px-2 h-8 rounded-lg min-w-[78px]"
                              style={inputStyle}
                            >
                              <option value="Left">Kiri</option>
                              <option value="Center">Tengah</option>
                              <option value="Right">Kanan</option>
                            </select>
                          </label>
                          <label className="flex items-end gap-1.5 h-full pb-1 cursor-pointer text-[11px]">
                            <input
                              type="checkbox"
                              checked={!!selectedEl.bold}
                              onChange={(e) =>
                                updateCanvasElement(selectedEl.id, { bold: e.target.checked })
                              }
                            />
                            Bold
                          </label>
                        </div>
                      </>
                    )}

                    <div className="grid grid-cols-4 gap-1.5">
                      {(
                        [
                          ["x_mm", "X (mm)"],
                          ["y_mm", "Y (mm)"],
                          ["width_mm", "Lebar"],
                          ["height_mm", "Tinggi"],
                        ] as const
                      ).map(([k, lbl]) => (
                        <label key={k} className="flex flex-col gap-0.5 text-[10px]">
                          <span>{lbl}</span>
                          <input
                            type="number"
                            step={0.5}
                            value={selectedEl[k]}
                            onChange={(e) =>
                              updateCanvasElement(selectedEl.id, {
                                [k]: Number(e.target.value) || 0,
                              })
                            }
                            className="px-1.5 h-7 rounded"
                            style={inputStyle}
                          />
                        </label>
                      ))}
                    </div>

                    <div className="grid grid-cols-3 gap-1.5">
                      <label className="flex flex-col gap-0.5 text-[10px]">
                        <span>Opacity ({Math.round(selectedEl.opacity * 100)}%)</span>
                        <input
                          type="range"
                          min={0.05}
                          max={1}
                          step={0.05}
                          value={selectedEl.opacity}
                          onChange={(e) =>
                            updateCanvasElement(selectedEl.id, {
                              opacity: Number(e.target.value),
                            })
                          }
                        />
                      </label>
                      <label className="flex flex-col gap-0.5 text-[10px]">
                        <span>Rotasi (°)</span>
                        <input
                          type="number"
                          min={-180}
                          max={180}
                          value={selectedEl.rotation_deg}
                          onChange={(e) =>
                            updateCanvasElement(selectedEl.id, {
                              rotation_deg: Number(e.target.value) || 0,
                            })
                          }
                          className="px-1.5 h-7 rounded"
                          style={inputStyle}
                        />
                      </label>
                      {selectedEl.kind !== "image" && (
                        <label className="flex flex-col gap-0.5 text-[10px]">
                          <span>Warna</span>
                          <input
                            type="color"
                            value={selectedEl.color_hex || "#1C1C1C"}
                            onChange={(e) =>
                              updateCanvasElement(selectedEl.id, { color_hex: e.target.value })
                            }
                            className="w-full h-7 rounded border cursor-pointer"
                          />
                        </label>
                      )}
                    </div>

                    <label className="flex items-center gap-2 text-[11px] cursor-pointer">
                      <input
                        type="checkbox"
                        checked={selectedEl.repeat_on_all_pages !== false}
                        onChange={(e) =>
                          updateCanvasElement(selectedEl.id, {
                            repeat_on_all_pages: e.target.checked,
                          })
                        }
                      />
                      Ulangi di semua halaman
                    </label>
                  </div>
                )}
              </div>
            )}
          </div>
        </section>

        {/* Right Live Preview + Drag Overlay */}
        <section className="lg:col-span-7 countimo-card relative flex flex-col min-h-0 overflow-hidden">
          <div
            className="shrink-0 px-3 py-2 flex flex-wrap items-center justify-between gap-2 border-b"
            style={{ borderColor: "var(--border-hairline)" }}
          >
            <div className="flex items-center gap-2 text-[12px] font-semibold">
              <span>Pratinjau Live ({dims.w} × {dims.h} mm)</span>
              {previewLoading && <RefreshCw size={12} className="animate-spin text-brand-500" />}
            </div>
            <div className="flex items-center gap-2 text-[11px] flex-wrap">
              <button
                type="button"
                onClick={() => setDragMode((v) => !v)}
                className={`inline-flex items-center gap-1 px-2.5 h-7 rounded-lg font-medium cursor-pointer border ${
                  dragMode ? "bg-brand-500 text-white border-brand-500" : ""
                }`}
              >
                <Move size={12} />
                {dragMode ? "Drag & Resize Aktif" : "Geser Elemen"}
              </button>
              <label className="inline-flex items-center gap-1.5 px-2.5 h-8 rounded-lg border cursor-pointer whitespace-nowrap" style={{ borderColor: "var(--border-default)" }}>
                <input
                  type="checkbox"
                  checked={snapToGrid}
                  onChange={(e) => setSnapToGrid(e.target.checked)}
                />
                Snap 2mm
              </label>
              <button
                type="button"
                onClick={resetCoreBlockPositions}
                title="Reset posisi blok inti ke tata letak standar"
                className="inline-flex items-center gap-1.5 px-2.5 h-8 rounded-lg border cursor-pointer whitespace-nowrap"
                style={{ borderColor: "var(--border-default)" }}
              >
                <RotateCcw size={11} /> Reset Posisi
              </button>
              <select
                value={zoom}
                onChange={(e) => setZoom(Number(e.target.value))}
                className="px-2.5 h-8 min-w-[78px] rounded-lg text-[12px]"
                style={inputStyle}
                aria-label="Zoom pratinjau"
              >
                <option value={0.5}>50%</option>
                <option value={0.68}>68%</option>
                <option value={0.85}>85%</option>
                <option value={1}>100%</option>
              </select>
            </div>
          </div>

          {/* Quick-select bar for all non-deletable core blocks (never buried under stamps/BG) */}
          <div
            className="shrink-0 px-3 py-1.5 border-b flex flex-wrap items-center gap-1 text-[10px]"
            style={{ borderColor: "var(--border-hairline)", backgroundColor: "var(--bg-subtle)" }}
          >
            <span className="text-[10px] font-medium mr-1" style={{ color: "var(--text-muted)" }}>
              Pilih Blok:
            </span>
            {CORE_BLOCKS.map((meta) => (
              <button
                key={meta.key}
                type="button"
                onClick={() => {
                  setDragMode(true);
                  setSelectedBlockKey(meta.key);
                  setSelectedElId(null);
                }}
                className={`inline-flex items-center gap-0.5 px-2 h-6 rounded-full border cursor-pointer font-medium ${
                  selectedBlockKey === meta.key
                    ? "bg-indigo-600 text-white border-indigo-600"
                    : "bg-white dark:bg-gray-900 border-[var(--border-default)]"
                }`}
              >
                <Lock size={9} /> {meta.label}
              </button>
            ))}
          </div>

          {/* Floating inspector overlay keeps canvas flow height stable (zero layout shift on select/drag) */}
          {(selectedBlockKey || selectedEl) && (
            <div
              data-testid="canvas-inspector-overlay"
              className="absolute inset-x-3 bottom-3 z-50 flex justify-center pointer-events-none"
            >
              <div className="pointer-events-auto w-full max-h-72 overflow-y-auto rounded-2xl border border-gray-200 dark:border-gray-700 shadow-xl bg-white/95 dark:bg-gray-900/95">
          {/* CorelDRAW-style inline editor bar for selected core block OR custom element */}
          {selectedBlockKey && (
            <div
              data-testid="core-block-inspector"
              className="px-3 py-2 space-y-1.5 text-[11px] bg-indigo-50/90 dark:bg-indigo-950/70"
            >
              <div className="flex flex-wrap items-center gap-2">
                <span className="inline-flex items-center gap-1 font-semibold text-indigo-700 dark:text-indigo-300">
                  <Lock size={11} />
                  {CORE_BLOCKS.find((b) => b.key === selectedBlockKey)?.label} (Blok Inti)
                </span>
                {(["x_mm", "y_mm", "width_mm", "height_mm"] as const).map((field) => {
                  const box = getBlockBox(selectedBlockKey);
                  const lbl = field === "x_mm" ? "X" : field === "y_mm" ? "Y" : field === "width_mm" ? "L" : "T";
                  return (
                    <label key={field} className="inline-flex items-center gap-1">
                      <span className="text-[10px] font-medium">{lbl}:</span>
                      <input
                        type="number"
                        step={1}
                        value={Math.round((box[field] ?? 12) * 10) / 10}
                        onChange={(e) => updateCoreBlock(selectedBlockKey, { [field]: Number(e.target.value) || 0 })}
                        className="w-16 px-2 h-7 rounded-md border bg-white dark:bg-[#182638] text-[11px]"
                        style={{ borderColor: "var(--border-default)" }}
                      />
                    </label>
                  );
                })}
                <span className="text-[10px] text-gray-500">mm</span>
              </div>

              {selectedBlockKey === "title" && (
                <div className="flex items-center gap-2">
                  <span className="text-[10px] font-medium">Ubah Teks Judul:</span>
                  <input
                    value={layout.custom_title ?? ""}
                    onChange={(e) => updateLayout({ custom_title: e.target.value })}
                    placeholder="Ketik judul bebas (mis. SURAT JALAN — {{company.name}})"
                    className="flex-1 px-2 h-6 rounded border bg-white dark:bg-gray-900 text-[11px]"
                    style={{ borderColor: "var(--border-default)" }}
                  />
                </div>
              )}

              {selectedBlockKey === "signatures" && (
                <div className="space-y-1.5 pt-1 border-t border-indigo-200/70 dark:border-indigo-800/50">
                  <div className="flex items-center justify-between">
                    <span className="text-[10px] font-semibold">
                      Kolom Tanda Tangan ({layout.signatures.length}) — bebas tambah, edit tulisan & hapus:
                    </span>
                    <button
                      type="button"
                      onClick={() =>
                        updateLayout({
                          signatures: [
                            ...layout.signatures,
                            { title: "Penandatangan Baru", name: "( ........................ )" },
                          ],
                        })
                      }
                      className="inline-flex items-center gap-1 px-2 h-6 rounded bg-indigo-600 text-white text-[10px] cursor-pointer"
                    >
                      <Plus size={10} /> Tambah TTD
                    </button>
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {layout.signatures.map((sig, idx) => (
                      <div
                        key={idx}
                        className="inline-flex items-center gap-1 p-1 rounded border bg-white dark:bg-gray-900"
                        style={{ borderColor: "var(--border-default)" }}
                      >
                        <input
                          value={sig.title}
                          onChange={(e) => {
                            const next = [...layout.signatures];
                            next[idx] = { ...next[idx], title: e.target.value };
                            updateLayout({ signatures: next });
                          }}
                          placeholder="Jabatan"
                          className="w-28 px-1.5 h-5 rounded border text-[10px]"
                          style={{ borderColor: "var(--border-hairline)" }}
                        />
                        <input
                          value={sig.name}
                          onChange={(e) => {
                            const next = [...layout.signatures];
                            next[idx] = { ...next[idx], name: e.target.value };
                            updateLayout({ signatures: next });
                          }}
                          placeholder="Nama"
                          className="w-24 px-1.5 h-5 rounded border text-[10px]"
                          style={{ borderColor: "var(--border-hairline)" }}
                        />
                        <button
                          type="button"
                          onClick={() =>
                            updateLayout({
                              signatures: layout.signatures.filter((_, i) => i !== idx),
                            })
                          }
                          className="text-red-500 p-0.5 cursor-pointer"
                          title="Hapus kolom TTD ini"
                        >
                          <Trash2 size={11} />
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          {selectedEl && !selectedBlockKey && (
            <div
              data-testid="canvas-el-inline-inspector"
              className="px-3 py-1.5 flex flex-wrap items-center gap-2 text-[11px] bg-emerald-50/90 dark:bg-emerald-950/70"
            >
              <span className="font-semibold text-emerald-800 dark:text-emerald-300 uppercase text-[10px]">
                {selectedEl.kind}
              </span>
              {(selectedEl.kind === "text" ||
                selectedEl.kind === "textbox" ||
                selectedEl.kind === "checkbox" ||
                selectedEl.kind === "signature_box") && (
                <input
                  value={selectedEl.text ?? ""}
                  onChange={(e) => updateCanvasElement(selectedEl.id, { text: e.target.value })}
                  placeholder="Label / Jabatan / Teks"
                  className="w-40 px-2 h-6 rounded border bg-white dark:bg-gray-900 text-[11px]"
                  style={{ borderColor: "var(--border-default)" }}
                />
              )}
              {(selectedEl.kind === "textbox" || selectedEl.kind === "signature_box") && (
                <input
                  value={selectedEl.subtext ?? ""}
                  onChange={(e) => updateCanvasElement(selectedEl.id, { subtext: e.target.value })}
                  placeholder={selectedEl.kind === "signature_box" ? "Nama TTD" : "Isi awal"}
                  className="w-36 px-2 h-6 rounded border bg-white dark:bg-gray-900 text-[11px]"
                  style={{ borderColor: "var(--border-default)" }}
                />
              )}
              {selectedEl.kind === "checkbox" && (
                <label className="inline-flex items-center gap-1 text-[10px] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={!!selectedEl.checked}
                    onChange={(e) => updateCanvasElement(selectedEl.id, { checked: e.target.checked })}
                  />
                  Centang
                </label>
              )}
              <button
                type="button"
                onClick={() =>
                  updateCanvasElement(selectedEl.id, {
                    layer: selectedEl.layer === "behind_text" ? "in_front" : "behind_text",
                  })
                }
                className="px-2 h-6 rounded border text-[10px] bg-white dark:bg-gray-900 cursor-pointer"
                style={{ borderColor: "var(--border-default)" }}
              >
                {selectedEl.layer === "behind_text" ? "Layer: Belakang" : "Layer: Depan"}
              </button>
              <button
                type="button"
                onClick={() => removeCanvasElement(selectedEl.id)}
                className="inline-flex items-center gap-1 px-2 h-6 rounded bg-red-600 text-white text-[10px] cursor-pointer ml-auto"
              >
                <Trash2 size={10} /> Hapus
              </button>
            </div>
          )}
              </div>
            </div>
          )}

          <div className="flex-1 min-h-0 overflow-auto p-4 bg-gray-100 dark:bg-gray-900 flex justify-center items-start">
            <div
              className="relative shadow-lg bg-white shrink-0"
              style={{
                width: `${dims.w * pxPerMm}px`,
                height: `${dims.h * pxPerMm}px`,
              }}
            >
              <iframe
                title="Pratinjau Format Dokumen"
                srcDoc={previewHtml}
                sandbox=""
                className="border-0 block bg-white"
                style={{
                  width: `${dims.w * 3.7795}px`,
                  height: `${dims.h * 3.7795}px`,
                  transform: `scale(${zoom})`,
                  transformOrigin: "top left",
                  pointerEvents: dragMode ? "none" : "auto",
                }}
              />
              {dragMode && (
                <div
                  className="absolute inset-0"
                  style={{
                    backgroundImage:
                      "linear-gradient(to right, rgba(59,130,246,0.12) 1px, transparent 1px), linear-gradient(to bottom, rgba(59,130,246,0.12) 1px, transparent 1px)",
                    backgroundSize: `${10 * pxPerMm}px ${10 * pxPerMm}px`,
                  }}
                  onClick={() => {
                    setSelectedElId(null);
                    setSelectedBlockKey(null);
                  }}
                >
                  {/* Non-deletable Core Document Blocks (Judul, Kop, Info, Tabel, Total, TTD, Footer) */}
                  {CORE_BLOCKS.map((meta) => {
                    const box = getBlockBox(meta.key);
                    const isSel = selectedBlockKey === meta.key;
                    const hMm = box.height_mm ?? 14;
                    return (
                      <div
                        key={`core-${meta.key}`}
                        data-testid={`canvas-core-block-${meta.key}`}
                        onPointerDown={(e) =>
                          startDrag(e, "block", "move", meta.key, {
                            x_mm: box.x_mm,
                            y_mm: box.y_mm,
                            width_mm: box.width_mm,
                            height_mm: hMm,
                          })
                        }
                        onClick={(e) => e.stopPropagation()}
                        className={`absolute cursor-move select-none flex items-start justify-start p-0.5 text-[9px] font-semibold border border-dashed transition-colors ${
                          isSel
                            ? "border-2 border-indigo-600 bg-indigo-500/12 z-30"
                            : "border-indigo-400/75 bg-indigo-400/5 hover:border-indigo-600 z-10"
                        }`}
                        style={{
                          left: `${box.x_mm * pxPerMm}px`,
                          top: `${box.y_mm * pxPerMm}px`,
                          width: `${box.width_mm * pxPerMm}px`,
                          height: `${hMm * pxPerMm}px`,
                        }}
                      >
                        <span className="inline-flex items-center gap-0.5 px-1 rounded bg-indigo-700/85 text-white truncate max-w-full">
                          <Lock size={8} /> {meta.label}
                        </span>
                        {isSel &&
                          renderResizeHandles(
                            "block",
                            meta.key,
                            {
                              x_mm: box.x_mm,
                              y_mm: box.y_mm,
                              width_mm: box.width_mm,
                              height_mm: hMm,
                            },
                            "bg-indigo-600",
                          )}
                      </div>
                    );
                  })}

                  {/* Custom Canvas Elements (Watermark, Stempel, Foto, Teks Bebas — deletable) */}
                  {canvasEls.map((el) => {
                    const isSel = selectedElId === el.id;
                    const box: PrintBlockBoxMm =
                      activeDragBox?.targetKind === "element" && activeDragBox.id === el.id
                        ? activeDragBox.box
                        : {
                            x_mm: el.x_mm,
                            y_mm: el.y_mm,
                            width_mm: el.width_mm,
                            height_mm: el.height_mm,
                          };
                    return (
                      <div
                        key={el.id}
                        onPointerDown={(e) =>
                          startDrag(e, "element", "move", el.id, {
                            x_mm: box.x_mm,
                            y_mm: box.y_mm,
                            width_mm: box.width_mm,
                            height_mm: box.height_mm ?? el.height_mm,
                          })
                        }
                        onClick={(e) => e.stopPropagation()}
                        className={`absolute cursor-move select-none flex items-start justify-start p-0.5 text-[9px] font-bold border-2 border-dashed ${
                          isSel
                            ? "border-brand-600 bg-brand-500/18 z-30"
                            : el.layer === "behind_text"
                              ? "border-amber-500 bg-amber-400/10 z-0"
                              : "border-emerald-500 bg-emerald-400/10 z-20"
                        }`}
                        style={{
                          left: `${box.x_mm * pxPerMm}px`,
                          top: `${box.y_mm * pxPerMm}px`,
                          width: `${box.width_mm * pxPerMm}px`,
                          height: `${(box.height_mm ?? el.height_mm) * pxPerMm}px`,
                          transform: el.rotation_deg ? `rotate(${el.rotation_deg}deg)` : undefined,
                        }}
                      >
                        <span className="px-1 rounded bg-black/75 text-white truncate max-w-full">
                          {el.layer === "behind_text" ? "BG" : "FG"} • {el.kind}
                        </span>
                        {isSel &&
                          renderResizeHandles(
                            "element",
                            el.id,
                            {
                              x_mm: box.x_mm,
                              y_mm: box.y_mm,
                              width_mm: box.width_mm,
                              height_mm: box.height_mm ?? el.height_mm,
                            },
                            "bg-brand-600",
                          )}
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
