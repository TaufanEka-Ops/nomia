//! `PrintDocument` IR and `PrintLayoutSpec` aligned with `doc_print_format.paper_size`.

use chrono::NaiveDate;
use countimo_types::{Money, PaperSize, Quantity};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::PrintError;
use crate::format::parse_hex_color;
use crate::image::{MAX_LOGO_BYTES, detect_logo_format};

/// Page orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

/// Horizontal alignment for a table column or letterhead block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Page margins in millimeters (top, right, bottom, left).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MarginsMm {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Default for MarginsMm {
    fn default() -> Self {
        Self::uniform(12.0)
    }
}

impl MarginsMm {
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    pub const fn uniform(all: f32) -> Self {
        Self::new(all, all, all, all)
    }
}

/// Company letterhead: optional PNG/JPEG logo (≤ 2 MB), header copy, and footer copy.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LetterHeadSpec {
    pub logo: Option<Vec<u8>>,
    /// Rendered logo width in millimeters; height follows the image aspect ratio.
    pub logo_width_mm: f32,
    pub logo_position: Align,
    pub header_lines: Vec<String>,
    pub footer_lines: Vec<String>,
}

/// One configurable table column. `label_id` maps to the document field
/// (`description`, `qty`, `uom`, `unit_price`, `amount`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableColumn {
    pub label: String,
    pub label_id: String,
    /// Share of the printable width, in percent.
    pub width_pct: f32,
    pub align: Align,
    pub visible: bool,
}

impl TableColumn {
    pub fn new(
        label: impl Into<String>,
        label_id: impl Into<String>,
        width_pct: f32,
        align: Align,
    ) -> Self {
        Self {
            label: label.into(),
            label_id: label_id.into(),
            width_pct,
            align,
            visible: true,
        }
    }
}

/// Signature block rendered near the bottom of the document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SignatureBlock {
    pub title: String,
    pub name: String,
}

/// Full printable layout specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrintLayoutSpec {
    pub paper_size: PaperSize,
    pub orientation: Orientation,
    pub margins_mm: MarginsMm,
    pub letter_head: LetterHeadSpec,
    pub columns: Vec<TableColumn>,
    /// Accent color in `#RRGGBB` form.
    pub accent_hex: String,
    pub font_name: String,
    pub font_size_pt: f32,
    pub show_page_numbers: bool,
    pub signatures: Vec<SignatureBlock>,
}

impl Default for PrintLayoutSpec {
    fn default() -> Self {
        Self {
            paper_size: PaperSize::A4,
            orientation: Orientation::Portrait,
            margins_mm: MarginsMm::default(),
            letter_head: LetterHeadSpec {
                logo: None,
                logo_width_mm: 24.0,
                logo_position: Align::Left,
                header_lines: Vec::new(),
                footer_lines: Vec::new(),
            },
            columns: default_item_columns(),
            accent_hex: "#2F5D50".to_owned(),
            font_name: "Helvetica".to_owned(),
            font_size_pt: 10.0,
            show_page_numbers: true,
            signatures: Vec::new(),
        }
    }
}

impl PrintLayoutSpec {
    /// Validates paper geometry, margins, columns, accent color, and logo constraints.
    pub fn validate(&self) -> Result<(), PrintError> {
        if !self.paper_size.dimensions_mm().is_valid() {
            return Err(PrintError::InvalidLayout(
                "dimensi kertas harus > 0 mm".to_owned(),
            ));
        }
        let (width_mm, height_mm) = crate::layout::oriented_mm(self);
        let visible = self.columns.iter().filter(|column| column.visible).count();
        if visible == 0 {
            return Err(PrintError::InvalidLayout(
                "minimal satu kolom tabel harus terlihat".to_owned(),
            ));
        }
        let margins = &self.margins_mm;
        for (name, value) in [
            ("top", margins.top),
            ("right", margins.right),
            ("bottom", margins.bottom),
            ("left", margins.left),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(PrintError::InvalidLayout(format!(
                    "margin {name} harus berupa angka >= 0"
                )));
            }
        }
        if width_mm - margins.left - margins.right <= 1.0
            || height_mm - margins.top - margins.bottom <= 1.0
        {
            return Err(PrintError::InvalidLayout(
                "margin menghabiskan seluruh area cetak".to_owned(),
            ));
        }
        if !self.font_size_pt.is_finite() || !(4.0..=72.0).contains(&self.font_size_pt) {
            return Err(PrintError::InvalidLayout(
                "ukuran font harus antara 4 dan 72 pt".to_owned(),
            ));
        }
        if parse_hex_color(&self.accent_hex).is_none() {
            return Err(PrintError::InvalidLayout(format!(
                "warna aksen '{}' bukan #RRGGBB",
                self.accent_hex
            )));
        }
        for column in &self.columns {
            if !column.width_pct.is_finite() || column.width_pct < 0.0 {
                return Err(PrintError::InvalidLayout(format!(
                    "lebar kolom '{}' tidak valid",
                    column.label_id
                )));
            }
        }
        if let Some(logo) = &self.letter_head.logo {
            if logo.len() > MAX_LOGO_BYTES {
                return Err(PrintError::LogoTooLarge(logo.len()));
            }
            detect_logo_format(logo)?;
        }
        Ok(())
    }
}

/// Default five-column item table, ordered for Indonesian sales documents.
pub fn default_item_columns() -> Vec<TableColumn> {
    vec![
        TableColumn::new("Deskripsi", "description", 46.0, Align::Left),
        TableColumn::new("Qty", "qty", 10.0, Align::Right),
        TableColumn::new("Satuan", "uom", 10.0, Align::Left),
        TableColumn::new("Harga", "unit_price", 17.0, Align::Right),
        TableColumn::new("Jumlah", "amount", 17.0, Align::Right),
    ]
}

/// Document header metadata.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DocumentMeta {
    pub title: String,
    pub document_no: String,
    pub date: Option<NaiveDate>,
    pub party_label: String,
    pub party_name: String,
    pub notes: Vec<String>,
}

/// One invoice/receipt line.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LineItem {
    pub description: String,
    pub qty: Quantity,
    pub uom: String,
    pub unit_price: Money,
    pub amount: Money,
}

/// Neutral document IR rendered by every output format.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PrintDocument {
    pub meta: DocumentMeta,
    pub items: Vec<LineItem>,
    pub subtotal: Money,
    pub discount: Money,
    pub tax: Money,
    pub total: Money,
}

/// Typed spreadsheet cell (numbers stay `Decimal` until the XLSX boundary).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SheetCell {
    Text(String),
    Number(Decimal),
}

impl From<&str> for SheetCell {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for SheetCell {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Decimal> for SheetCell {
    fn from(value: Decimal) -> Self {
        Self::Number(value)
    }
}

/// Tabular report data for XLSX/CSV export.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SheetData {
    pub title: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<SheetCell>>,
    pub totals: Option<Vec<SheetCell>>,
}
