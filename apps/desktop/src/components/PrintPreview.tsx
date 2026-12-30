import { useCallback, useEffect, useRef, useState } from "react";
import { FileText, Palette, Printer, RefreshCw } from "lucide-react";
import {
  ApiHttpError,
  apiClient,
  type PrintFormatItem,
} from "../engine/apiClient";
import { errorMessage } from "./domainViewUtils";
import { ErrorBanner, PageHeader, inputStyle } from "./phase3/Phase3Shared";

const DOC_SLUGS = [
  { value: "pos_invoice", label: "Struk Kasir (POS Invoice)" },
  { value: "sales_invoice", label: "Faktur Penjualan" },
  { value: "delivery_note", label: "Surat Jalan" },
  { value: "work_order", label: "Surat Perintah Kerja (SPK / Job Order)" },
  { value: "sales_order", label: "Pesanan Penjualan (SO)" },
  { value: "quotation", label: "Penawaran (Quotation)" },
  { value: "purchase_order", label: "Pesanan Pembelian (PO)" },
  { value: "purchase_receipt", label: "Penerimaan Barang" },
  { value: "purchase_invoice", label: "Faktur Pembelian" },
  { value: "payment_entry", label: "Bukti Pembayaran" },
  { value: "stock_entry", label: "Mutasi Stok" },
];

interface PrintPreviewProps {
  initialSlug?: string;
  initialName?: string;
  onOpenDesigner?: () => void;
}

export function PrintPreview({
  initialSlug = "pos_invoice",
  initialName = "",
  onOpenDesigner,
}: PrintPreviewProps) {
  const [slug, setSlug] = useState(initialSlug);
  const [name, setName] = useState(initialName);
  const [paper, setPaper] = useState("80");
  const [selectedFormat, setSelectedFormat] = useState("");
  const [formats, setFormats] = useState<PrintFormatItem[]>([]);
  const [pdfUrl, setPdfUrl] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const requestSeq = useRef(0);

  useEffect(() => {
    let cancelled = false;
    apiClient
      .listPrintFormats()
      .then((res) => {
        if (!cancelled) setFormats(res.items);
      })
      .catch(() => {
        // Format catalog is informational; PDF rendering still works without it.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    return () => {
      if (pdfUrl) URL.revokeObjectURL(pdfUrl);
    };
  }, [pdfUrl]);

  const loadPdf = useCallback(async () => {
    if (!slug.trim() || !name.trim()) {
      setError("Isi jenis dokumen dan nomor dokumen terlebih dahulu.");
      return;
    }
    setLoading(true);
    setError(null);
    const seq = ++requestSeq.current;
    try {
      const blob = await apiClient.printDocPdf(slug.trim(), name.trim(), {
        paper: slug === "pos_invoice" ? paper : undefined,
        format: selectedFormat || undefined,
      });
      if (seq !== requestSeq.current) return;
      setPdfUrl(URL.createObjectURL(blob));
    } catch (err) {
      if (seq !== requestSeq.current) return;
      setPdfUrl(null);
      if (err instanceof ApiHttpError && err.status === 404) {
        setError("Dokumen tidak ditemukan pada server.");
      } else if (err instanceof ApiHttpError && err.status === 403) {
        setError("Anda tidak memiliki izin mencetak dokumen ini.");
      } else {
        setError(errorMessage(err, "Gagal memuat pratinjau cetak"));
      }
    } finally {
      if (seq === requestSeq.current) setLoading(false);
    }
  }, [slug, name, paper, selectedFormat]);

  const visibleFormats = formats.slice(0, 24);

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="print">
      <PageHeader
        title="Cetak Dokumen"
        subtitle="Pilih jenis dokumen, nomor dokumen, dan ukuran kertas untuk pratinjau PDF."
      />

      <section className="countimo-card p-5 space-y-4">
        <div
          className={`grid grid-cols-1 md:grid-cols-2 ${
            slug === "pos_invoice" ? "xl:grid-cols-4" : "xl:grid-cols-3"
          } gap-3`}
        >
          <label className="flex flex-col gap-1 text-[12px] min-w-0">
            <span style={{ color: "var(--text-secondary)" }}>Jenis Dokumen</span>
            <select
              value={slug}
              onChange={(e) => setSlug(e.target.value)}
              className="h-9 px-3 rounded-[10px]"
              style={inputStyle}
            >
              {DOC_SLUGS.map((doc) => (
                <option key={doc.value} value={doc.value}>
                  {doc.label}
                </option>
              ))}
            </select>
          </label>

          <label className="flex flex-col gap-1 text-[12px] min-w-0">
            <span style={{ color: "var(--text-secondary)" }}>Nomor Dokumen</span>
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="mis. POS-INV-0001"
              className="h-9 px-3 rounded-[10px]"
              style={inputStyle}
            />
          </label>

          {slug === "pos_invoice" && (
            <label className="flex flex-col gap-1 text-[12px] min-w-0">
              <span style={{ color: "var(--text-secondary)" }}>Ukuran Kertas</span>
              <select
                value={paper}
                onChange={(e) => setPaper(e.target.value)}
                className="h-9 px-3 rounded-[10px]"
                style={inputStyle}
              >
                <option value="58">58 mm</option>
                <option value="80">80 mm</option>
              </select>
            </label>
          )}

          <label className="flex flex-col gap-1 text-[12px] min-w-0">
            <span style={{ color: "var(--text-secondary)" }}>Format Cetak</span>
            <select
              value={selectedFormat}
              onChange={(e) => setSelectedFormat(e.target.value)}
              className="h-9 px-3 rounded-[10px]"
              style={inputStyle}
            >
              <option value="">Otomatis (Default)</option>
              {formats
                .filter((f) => !f.disabled)
                .map((f) => (
                  <option key={f.name} value={f.name}>
                    {f.name}
                    {f.doc_type ? ` (${f.doc_type})` : ""}
                  </option>
                ))}
            </select>
          </label>
        </div>

        <div className="flex flex-wrap items-center justify-end gap-2.5 pt-3 border-t border-black/[0.06] dark:border-white/[0.08]">
          {onOpenDesigner && (
            <button
              type="button"
              onClick={onOpenDesigner}
              data-countimo-action="open-print-designer"
              className="countimo-btn-secondary inline-flex items-center justify-center gap-2 px-5 h-9 whitespace-nowrap shrink-0 cursor-pointer"
            >
              <Palette size={14} />
              <span>Desain Format</span>
            </button>
          )}
          <button
            type="button"
            onClick={() => void loadPdf()}
            disabled={loading}
            className="countimo-btn-primary inline-flex items-center justify-center gap-2 px-5 h-9 whitespace-nowrap shrink-0 cursor-pointer disabled:opacity-60"
          >
            {loading ? <RefreshCw size={14} className="animate-spin" /> : <Printer size={14} />}
            <span>{loading ? "Memuat..." : "Muat Pratinjau PDF"}</span>
          </button>
        </div>
      </section>

      <ErrorBanner message={error} />

      <section className="countimo-card p-4 space-y-2">
        <div className="flex items-center gap-2 font-semibold text-[13px]">
          <FileText size={14} className="text-brand-500 dark:text-brand-400" />
          <span>Format Cetak Tersedia</span>
        </div>
        {visibleFormats.length === 0 ? (
          <div className="text-[12px]" style={{ color: "var(--text-muted)" }}>
            Tidak ada format cetak khusus; server memakai format standar.
          </div>
        ) : (
          <ul className="m-0 p-0 list-none flex flex-wrap gap-1.5">
            {visibleFormats.map((format) => (
              <li
                key={format.name}
                className="px-2.5 py-1 rounded-full text-[11px]"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-hairline)",
                  color: format.disabled ? "var(--text-muted)" : "var(--text-primary)",
                }}
              >
                {format.name}
                {format.paper_size ? ` · ${format.paper_size}` : ""}
                {format.doc_type ? ` · ${format.doc_type}` : ""}
              </li>
            ))}
          </ul>
        )}
      </section>

      {pdfUrl && (
        <section className="countimo-card p-3 space-y-2">
          <div className="text-[12px] font-semibold">Pratinjau PDF</div>
          <iframe
            title="Pratinjau PDF"
            src={pdfUrl}
            data-countimo-print-preview
            className="w-full rounded-[10px]"
            style={{ height: "560px", border: "1px solid var(--border-default)" }}
          />
        </section>
      )}
    </div>
  );
}
