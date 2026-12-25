//! `PrintDocument` IR and `PrintLayoutSpec` aligned with `doc_print_format.paper_size`.

use chrono::NaiveDate;
use countimo_types::{Money, PaperSize, Quantity};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

use crate::error::PrintError;
use crate::format::parse_hex_color;
use crate::image::{MAX_LOGO_BYTES, detect_logo_format};
use crate::template::validate_optional_hex;
use base64::Engine;

fn default_true() -> bool {
    true
}

fn default_opacity() -> f32 {
    1.0
}

/// Stacking layer for a free-positioned canvas element (Word-like behind/in-front text).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementLayer {
    /// Rendered behind the document text and table (background letterhead, watermark).
    BehindText,
    /// Rendered above the document text and table (stamps, signatures, floating labels).
    #[default]
    InFront,
}

/// Free-positioned canvas element kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasElementKind {
    #[default]
    Text,
    Image,
    Rect,
    /// Label + bordered input box for custom form fields (e.g. No. Polisi, Catatan Gudang).
    Textbox,
    /// Printable checkbox square + label (e.g. Lunas, QC Lolos, Tunai/Transfer).
    Checkbox,
    /// Independent signature box (editable role title + signature line + editable name).
    SignatureBox,
}

/// Free-positioned element rendered using millimeter coordinates from the page top-left.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasElement {
    pub id: String,
    #[serde(default)]
    pub kind: CanvasElementKind,
    #[serde(default)]
    pub layer: ElementLayer,
    pub x_mm: f32,
    pub y_mm: f32,
    pub width_mm: f32,
    pub height_mm: f32,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default)]
    pub rotation_deg: f32,
    /// Static text, label, or `{{placeholder}}` template (for `Text`, `Textbox`, `Checkbox`, `SignatureBox` title).
    #[serde(default)]
    pub text: Option<String>,
    /// Secondary value/name (e.g., value inside `Textbox` or signer name in `SignatureBox`).
    #[serde(default)]
    pub subtext: Option<String>,
    /// Checked state for `Checkbox` elements.
    #[serde(default)]
    pub checked: bool,
    #[serde(default)]
    pub font_size_pt: Option<f32>,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub align: Align,
    #[serde(default)]
    pub color_hex: Option<String>,
    #[serde(default)]
    pub fill_hex: Option<String>,
    #[serde(default)]
    pub border_width_mm: Option<f32>,
    /// Raw base64 or `data:image/...;base64,...` PNG/JPEG payload (<= 2 MB decoded).
    #[serde(default)]
    pub image_base64: Option<String>,
    #[serde(default = "default_true")]
    pub repeat_on_all_pages: bool,
}

impl CanvasElement {
    /// Decodes `image_base64` (stripping optional `data:` URI prefix) and validates format/size.
    pub fn decode_image_bytes(&self) -> Result<Option<Vec<u8>>, PrintError> {
        let Some(raw) = self.image_base64.as_deref() else {
            return Ok(None);
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        let b64 = if let Some(idx) = trimmed.find("base64,") {
            &trimmed[idx + 7..]
        } else {
            trimmed
        };
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .map_err(|err| PrintError::InvalidLogo(format!("base64 gambar tidak valid: {err}")))?;
        if bytes.len() > MAX_LOGO_BYTES {
            return Err(PrintError::LogoTooLarge(bytes.len()));
        }
        detect_logo_format(&bytes)?;
        Ok(Some(bytes))
    }
}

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

/// Explicit CorelDRAW-style millimeter placement for a non-deletable core document block.
/// Keys: `header`, `title`, `meta`, `items_table`, `totals`, `signatures`, `footer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockBoxMm {
    pub x_mm: f32,
    pub y_mm: f32,
    pub width_mm: f32,
    #[serde(default)]
    pub height_mm: Option<f32>,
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
    /// Optional custom document title (supports `{{placeholders}}`).
    #[serde(default)]
    pub custom_title: Option<String>,
    #[serde(default = "default_true")]
    pub show_header_section: bool,
    #[serde(default = "default_true")]
    pub show_meta_section: bool,
    #[serde(default = "default_true")]
    pub show_totals_section: bool,
    #[serde(default = "default_true")]
    pub show_signatures_section: bool,
    /// Optional explicit millimeter placements for core non-deletable blocks (`header`, `title`,
    /// `meta`, `items_table`, `totals`, `signatures`, `footer`). Empty = standard flowing layout.
    #[serde(default)]
    pub block_layouts: BTreeMap<String, BlockBoxMm>,
    /// Free-positioned canvas elements (text, images, watermarks, stamps, shapes).
    #[serde(default)]
    pub canvas_elements: Vec<CanvasElement>,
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
            custom_title: None,
            show_header_section: true,
            show_meta_section: true,
            show_totals_section: true,
            show_signatures_section: true,
            block_layouts: BTreeMap::new(),
            canvas_elements: Vec::new(),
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
        for (key, b) in &self.block_layouts {
            if !b.x_mm.is_finite()
                || !b.y_mm.is_finite()
                || !b.width_mm.is_finite()
                || b.width_mm <= 0.0
            {
                return Err(PrintError::InvalidLayout(format!(
                    "posisi blok inti '{key}' tidak valid"
                )));
            }
            if let Some(h) = b.height_mm
                && (!h.is_finite() || h <= 0.0)
            {
                return Err(PrintError::InvalidLayout(format!(
                    "tinggi blok inti '{key}' harus > 0 mm"
                )));
            }
        }
        for el in &self.canvas_elements {
            if !el.x_mm.is_finite()
                || !el.y_mm.is_finite()
                || !el.width_mm.is_finite()
                || !el.height_mm.is_finite()
                || el.width_mm <= 0.0
                || el.height_mm <= 0.0
            {
                return Err(PrintError::InvalidLayout(format!(
                    "geometri elemen kanvas '{}' tidak valid",
                    el.id
                )));
            }
            if !el.opacity.is_finite() || !(0.0..=1.0).contains(&el.opacity) {
                return Err(PrintError::InvalidLayout(format!(
                    "opacity elemen '{}' harus antara 0.0 dan 1.0",
                    el.id
                )));
            }
            if !el.rotation_deg.is_finite() {
                return Err(PrintError::InvalidLayout(format!(
                    "rotasi elemen '{}' tidak valid",
                    el.id
                )));
            }
            if let Some(size) = el.font_size_pt
                && (!size.is_finite() || !(4.0..=144.0).contains(&size))
            {
                return Err(PrintError::InvalidLayout(format!(
                    "ukuran font elemen '{}' harus antara 4 dan 144 pt",
                    el.id
                )));
            }
            validate_optional_hex(el.color_hex.as_deref(), "warna elemen")
                .map_err(PrintError::InvalidLayout)?;
            validate_optional_hex(el.fill_hex.as_deref(), "warna isi elemen")
                .map_err(PrintError::InvalidLayout)?;
            if el.kind == CanvasElementKind::Image {
                el.decode_image_bytes()?;
            }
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
