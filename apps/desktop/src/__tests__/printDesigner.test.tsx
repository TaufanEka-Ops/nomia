import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PrintFormatDesigner } from "../components/PrintFormatDesigner";
import { apiClient } from "../engine/apiClient";

afterEach(() => {
  vi.restoreAllMocks();
});

describe("PrintFormatDesigner (Phase A/B/C)", () => {
  it("loads fields, adds behind-text watermark, toggles in-front layer, and saves format", async () => {
    vi.spyOn(apiClient, "listPrintFormats").mockResolvedValue({
      items: [],
      total: 0,
    });
    vi.spyOn(apiClient, "listPrintFields").mockResolvedValue({
      slug: "sales_invoice",
      fields: [
        {
          key: "company.npwp",
          label: "NPWP Perusahaan",
          category: "Perusahaan",
          example: "02.345.678.9-056.000",
        },
      ],
    });
    const previewSpy = vi
      .spyOn(apiClient, "previewPrintLayout")
      .mockResolvedValue({ html: "<html><body>OK</body></html>" });
    const createSpy = vi
      .spyOn(apiClient, "createPrintFormat")
      .mockImplementation(async (body) => ({
        name: body.name,
        doc_type: body.doc_type,
        slug: body.doc_type,
        paper_size: "A4",
        standard: "No",
        disabled: false,
        custom_format: true,
        layout: body.layout,
      }));

    render(<PrintFormatDesigner />);

    // Switch to dynamic fields tab and insert {{company.npwp}} into header
    fireEvent.click(screen.getByRole("button", { name: /Field/i }));
    await waitFor(() => expect(screen.getByText("NPWP Perusahaan")).toBeTruthy());
    const npwpCard = screen.getByTestId("curated-field-company.npwp");
    fireEvent.click(within(npwpCard).getByRole("button", { name: "→ Header" }));

    // Switch to Canvas Layer tab, add watermark (behind_text) and switch to in_front
    fireEvent.click(screen.getByRole("button", { name: /Kanvas Layer/i }));
    fireEvent.click(screen.getByRole("button", { name: /\+ Watermark DRAFT/i }));
    expect(screen.getByText(/Di Belakang Teks •/i)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Di Depan Teks" }));
    expect(screen.getByText(/Di Depan Teks •/i)).toBeTruthy();

    // Save format
    fireEvent.click(screen.getByRole("button", { name: /Simpan Format/i }));
    await waitFor(() => expect(createSpy).toHaveBeenCalledTimes(1));

    const saved = createSpy.mock.calls[0][0];
    expect(saved.doc_type).toBe("sales_invoice");
    expect(saved.layout.letter_head.header_lines.join("\n")).toContain("{{company.npwp}}");
    expect(saved.layout.canvas_elements?.[0].layer).toBe("in_front");
    expect(saved.layout.canvas_elements?.[0].text).toBe("DRAFT");

    await waitFor(() => expect(previewSpy).toHaveBeenCalled());
  });

  it("drags a core block locally, avoids preview reloads during pointermove, commits once, and clamps to page bounds", async () => {
    vi.spyOn(apiClient, "listPrintFormats").mockResolvedValue({ items: [], total: 0 });
    vi.spyOn(apiClient, "listPrintFields").mockResolvedValue({ slug: "sales_invoice", fields: [] });
    const previewSpy = vi
      .spyOn(apiClient, "previewPrintLayout")
      .mockResolvedValue({ html: "<html><body>OK</body></html>" });

    render(<PrintFormatDesigner />);
    await waitFor(() => expect(previewSpy).toHaveBeenCalledTimes(1));

    const block = screen.getByTestId("canvas-core-block-title");
    const initialLeft = parseFloat((block as HTMLElement).style.left);

    fireEvent.pointerDown(block, { clientX: 100, clientY: 100, pointerId: 1 });
    expect(screen.getByTestId("core-block-inspector")).toBeInTheDocument();
    const inspectorOverlay = screen.getByTestId("canvas-inspector-overlay");
    expect(inspectorOverlay.className).toContain("absolute");

    for (let i = 1; i <= 10; i += 1) {
      fireEvent.pointerMove(window, {
        clientX: 100 + i * 600,
        clientY: 100 + i * 300,
        pointerId: 1,
      });
    }

    // No layout mutation / backend preview request while dragging.
    expect(previewSpy).toHaveBeenCalledTimes(1);
    // Draft box already moved visually while dragging (rAF-throttled draft overlay).
    await waitFor(() =>
      expect(parseFloat((block as HTMLElement).style.left)).toBeGreaterThan(initialLeft),
    );
    expect(previewSpy).toHaveBeenCalledTimes(1);

    fireEvent.pointerUp(window, { pointerId: 1 });

    await waitFor(() => expect(previewSpy).toHaveBeenCalledTimes(2));
    const finalLeft = parseFloat((block as HTMLElement).style.left);
    const finalWidth = parseFloat((block as HTMLElement).style.width);
    const pxPerMm = 3.7795 * 0.68;
    // Clamped to (page width - block width) = 210mm - 186mm = 24mm.
    expect(finalLeft).toBeCloseTo(24 * pxPerMm, 1);
    expect(finalLeft + finalWidth).toBeLessThanOrEqual(210 * pxPerMm + 0.1);
    expect(screen.getByTestId("canvas-inspector-overlay")).toBeInTheDocument();
  });

  it("shows curated Indonesian fields and hides technical fields in the add-field modal", async () => {
    vi.spyOn(apiClient, "listPrintFormats").mockResolvedValue({ items: [], total: 0 });
    vi.spyOn(apiClient, "listPrintFields").mockResolvedValue({
      slug: "sales_invoice",
      fields: [
        { key: "doc.no", label: "Nomor Dokumen", category: "Dokumen", example: "INV-1" },
        { key: "party.name", label: "Nama Pelanggan / Pemasok", category: "Pihak", example: "CV A" },
        { key: "doc.total", label: "Grand Total", category: "Keuangan", example: "Rp 100" },
        { key: "doc.amended_from", label: "Amended From", category: "Dokumen", example: "INV-0" },
        { key: "doc.naming_series", label: "Naming Series", category: "Dokumen", example: "INV-" },
      ],
    });
    vi.spyOn(apiClient, "previewPrintLayout").mockResolvedValue({ html: "<html></html>" });

    render(<PrintFormatDesigner />);
    fireEvent.click(screen.getByRole("button", { name: /Field/i }));

    expect(await screen.findByText("Nomor Dokumen")).toBeInTheDocument();
    expect(screen.getByText("Nama Pelanggan")).toBeInTheDocument();
    expect(screen.queryByText("Amended From")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /\+ Tambah Field/i }));
    expect(screen.getByRole("dialog", { name: "Tambah Field" })).toBeInTheDocument();
    expect(screen.getByText("Keuangan & Pajak")).toBeInTheDocument();
    expect(screen.queryByText("Amended From")).not.toBeInTheDocument();

    fireEvent.click(screen.getByLabelText("Tampilkan field teknis lanjutan"));
    expect(await screen.findByText("Amended From")).toBeInTheDocument();
  });
});
