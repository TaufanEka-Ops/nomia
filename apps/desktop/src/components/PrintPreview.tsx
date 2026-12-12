import { useCallback, useEffect, useRef, useState } from "react";
import { FileText, Printer, RefreshCw } from "lucide-react";
import {
  ApiHttpError,
  apiClient,
  type PrintFormatItem,
} from "../engine/apiClient";
import { errorMessage } from "./domainViewUtils";

const DOC_SLUGS = [
  { value: "pos_invoice", label: "Struk Kasir (POS Invoice)" },
  { value: "sales_invoice", label: "Faktur Penjualan" },
  { value: "delivery_note", label: "Surat Jalan" },
  { value: "purchase_receipt", label: "Penerimaan Barang" },
  { value: "stock_entry", label: "Mutasi Stok" },
];

interface PrintPreviewProps {
  initialSlug?: string;
  initialName?: string;
}

export function PrintPreview({ initialSlug = "pos_invoice", initialName = "" }: PrintPreviewProps) {
  const [slug, setSlug] = useState(initialSlug);
  const [name, setName] = useState(initialName);
  const [paper, setPaper] = useState("80");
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
  }, [slug, name, paper]);

  const visibleFormats = formats.slice(0, 24);

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="print">
      <div>
        <h1 className="m-0 font-semibold" style={{ fontSize: "var(--fs-h1)" }}>
          Cetak Dokumen
        </h1>
        <p className="m-0 mt-0.5" style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}>
          Pilih jenis dokumen, nomor dokumen, dan ukuran kertas untuk pratinjau PDF.
        </p>
      </div>

      <section className="countimo-card p-4 space-y-3">
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-3">
          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Jenis Dokumen</span>
            <select
              value={slug}
              onChange={(e) => setSlug(e.target.value)}
              className="px-2.5 py-1.5 rounded-[10px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              {DOC_SLUGS.map((doc) => (
                <option key={doc.value} value={doc.value}>
                  {doc.label}
                </option>
              ))}
            </select>
          </label>

          <label className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: "var(--text-secondary)" }}>Nomor Dokumen</span>
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="mis. POS-INV-0001"
              className="px-2.5 py-1.5 rounded-[10px]"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            />
          </label>

          {slug === "pos_invoice" && (
            <label className="flex flex-col gap-1 text-[12px]">
              <span style={{ color: "var(--text-secondary)" }}>Ukuran Kertas</span>
              <select
                value={paper}
                onChange={(e) => setPaper(e.target.value)}
                className="px-2.5 py-1.5 rounded-[10px]"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-default)",
                  color: "var(--text-primary)",
                }}
              >
                <option value="58">58 mm</option>
                <option value="80">80 mm</option>
              </select>
            </label>
          )}

          <div className="flex items-end">
            <button
              type="button"
              onClick={() => void loadPdf()}
              disabled={loading}
              className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12px] font-semibold cursor-pointer disabled:opacity-60"
              style={{ backgroundColor: "var(--accent-emerald)", color: "#FFFFFF", border: "none" }}
            >
              {loading ? <RefreshCw size={13} className="animate-spin" /> : <Printer size={13} />}
              {loading ? "Memuat..." : "Muat Pratinjau PDF"}
            </button>
          </div>
        </div>
      </section>

      {error && (
        <div
          role="alert"
          className="countimo-card p-3 text-[12.5px]"
          style={{ color: "var(--status-danger)", borderColor: "var(--status-danger)" }}
        >
          {error}
        </div>
      )}

      <section className="countimo-card p-4 space-y-2">
        <div className="flex items-center gap-2 font-semibold text-[13px]">
          <FileText size={14} style={{ color: "var(--accent-emerald)" }} />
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
