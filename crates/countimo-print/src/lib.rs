//! Pure-Rust customizable print IR and PDF/ESC-POS/XLSX/HTML renderers for Countimo (zero `sqlx`).
//!
//! Planned seam (`M2.5`): `PrintDocument`, `PrintLayoutSpec`, `render_pdf`, `render_escpos`,
//! `render_xlsx`, `render_csv`, and `render_html_preview`.

/// Pure-Rust print renderer marker (implemented in Milestone M2.5).
#[derive(Debug, Default, Clone, Copy)]
pub struct PrintEngine;
