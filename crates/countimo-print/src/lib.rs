//! Pure-Rust customizable print IR and PDF/ESC-POS/XLSX/CSV/HTML renderers (zero `sqlx`).
//!
//! Seam (`M2.5`):
//! - [`PrintEngine::render_pdf`]
//! - [`PrintEngine::render_escpos`]
//! - [`PrintEngine::render_xlsx`] & [`PrintEngine::render_csv`]
//! - [`PrintEngine::render_html_preview`]
//! - [`presets`] for Faktur Penjualan, Surat Jalan, PO, Work Order, Faktur Pajak, POS 58/80 mm.

pub mod error;
pub mod escpos;
pub mod format;
pub mod html;
pub mod image;
pub mod layout;
pub mod pdf;
pub mod presets;
pub mod sheet;
pub mod types;

#[cfg(test)]
mod tests;

pub use error::PrintError;
pub use types::{
    Align, DocumentMeta, LetterHeadSpec, LineItem, MarginsMm, Orientation, PrintDocument,
    PrintLayoutSpec, SheetCell, SheetData, SignatureBlock, TableColumn, default_item_columns,
};

/// Pure-Rust print renderer entrypoint.
#[derive(Debug, Default, Clone, Copy)]
pub struct PrintEngine;

impl PrintEngine {
    /// Renders a PDF with millimeter-accurate `MediaBox` and embedded PNG/JPEG logos.
    pub fn render_pdf(
        &self,
        doc: &PrintDocument,
        layout: &PrintLayoutSpec,
    ) -> Result<Vec<u8>, PrintError> {
        pdf::render_pdf(doc, layout)
    }

    /// Renders an ESC/POS byte stream for 58 mm (32 cols) or 80 mm (48 cols) printers.
    pub fn render_escpos(
        &self,
        doc: &PrintDocument,
        layout: &PrintLayoutSpec,
    ) -> Result<Vec<u8>, PrintError> {
        escpos::render_escpos(doc, layout)
    }

    /// Renders an `.xlsx` workbook with frozen header and Decimal numbers.
    pub fn render_xlsx(&self, sheet: &SheetData, accent_hex: &str) -> Result<Vec<u8>, PrintError> {
        sheet::render_xlsx(sheet, accent_hex)
    }

    /// Renders RFC 4180 CSV.
    pub fn render_csv(&self, sheet: &SheetData) -> String {
        sheet::render_csv(sheet)
    }

    /// Renders a self-contained, XSS-safe HTML preview with `@page` millimeter sizing.
    pub fn render_html_preview(
        &self,
        doc: &PrintDocument,
        layout: &PrintLayoutSpec,
    ) -> Result<String, PrintError> {
        html::render_html_preview(doc, layout)
    }
}
