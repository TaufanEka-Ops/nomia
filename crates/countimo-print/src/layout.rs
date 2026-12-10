//! Page geometry helpers (millimeters to PDF points).

use crate::error::PrintError;
use crate::types::{Orientation, PrintLayoutSpec};

pub const PT_PER_MM: f32 = 72.0 / 25.4;

/// Converts millimeters to PDF points.
pub const fn mm_to_pt(mm: f32) -> f32 {
    mm * 72.0 / 25.4
}

/// Returns `(width_mm, height_mm)` after applying the layout orientation.
pub fn oriented_mm(layout: &PrintLayoutSpec) -> (f32, f32) {
    let dims = layout.paper_size.dimensions_mm();
    match layout.orientation {
        Orientation::Portrait => (dims.width_mm, dims.height_mm),
        Orientation::Landscape => (dims.height_mm, dims.width_mm),
    }
}

/// Resolved page geometry in PDF points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    pub width_pt: f32,
    pub height_pt: f32,
    pub margin_top_pt: f32,
    pub margin_right_pt: f32,
    pub margin_bottom_pt: f32,
    pub margin_left_pt: f32,
}

impl PageGeometry {
    pub fn from_layout(layout: &PrintLayoutSpec) -> Result<Self, PrintError> {
        layout.validate()?;
        let (width_mm, height_mm) = oriented_mm(layout);
        Ok(Self {
            width_pt: mm_to_pt(width_mm),
            height_pt: mm_to_pt(height_mm),
            margin_top_pt: mm_to_pt(layout.margins_mm.top),
            margin_right_pt: mm_to_pt(layout.margins_mm.right),
            margin_bottom_pt: mm_to_pt(layout.margins_mm.bottom),
            margin_left_pt: mm_to_pt(layout.margins_mm.left),
        })
    }

    pub fn content_width_pt(&self) -> f32 {
        self.width_pt - self.margin_left_pt - self.margin_right_pt
    }

    pub fn content_height_pt(&self) -> f32 {
        self.height_pt - self.margin_top_pt - self.margin_bottom_pt
    }

    pub fn left_pt(&self) -> f32 {
        self.margin_left_pt
    }

    pub fn right_pt(&self) -> f32 {
        self.width_pt - self.margin_right_pt
    }

    /// Y coordinate of the printable top edge (PDF origin is bottom-left).
    pub fn top_pt(&self) -> f32 {
        self.height_pt - self.margin_top_pt
    }

    pub fn bottom_pt(&self) -> f32 {
        self.margin_bottom_pt
    }
}
