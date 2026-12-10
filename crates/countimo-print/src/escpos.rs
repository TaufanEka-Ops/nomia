//! ESC/POS renderer for 58 mm (32 columns) and 80 mm (48 columns) thermal printers.

use countimo_types::PaperSize;

use crate::error::PrintError;
use crate::format::{ascii_safe, format_quantity, format_rupiah};
use crate::image::{RasterImage, decode_image, rasterize_monochrome};
use crate::types::{PrintDocument, PrintLayoutSpec};

const ESC_INIT: &[u8] = b"\x1b@";
const ESC_ALIGN_LEFT: &[u8] = b"\x1ba\x00";
const ESC_ALIGN_CENTER: &[u8] = b"\x1ba\x01";
const ESC_BOLD_ON: &[u8] = b"\x1bE\x01";
const ESC_BOLD_OFF: &[u8] = b"\x1bE\x00";
const FEED: &[u8] = b"\x1bd\x03";
const CUT: &[u8] = b"\x1dV\x42\x00";

fn columns_for(paper: PaperSize) -> Result<(usize, u32), PrintError> {
    match paper {
        PaperSize::Thermal58 => Ok((32, 384)),
        PaperSize::Thermal80 => Ok((48, 576)),
        other => Err(PrintError::UnsupportedPaper(format!(
            "{other} bukan kertas thermal 58/80 mm"
        ))),
    }
}

fn push_line(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(ascii_safe(text).as_bytes());
    out.push(b'\n');
}

fn fit(text: &str, cols: usize) -> String {
    let safe = ascii_safe(text);
    let mut out: String = safe.chars().take(cols).collect();
    while out.chars().count() < cols {
        out.push(' ');
    }
    out
}

fn push_centered(out: &mut Vec<u8>, text: &str, cols: usize) {
    let safe = ascii_safe(text);
    let len = safe.chars().count();
    let pad = cols.saturating_sub(len) / 2;
    push_line(out, &format!("{}{}", " ".repeat(pad), safe));
}

fn push_pair(out: &mut Vec<u8>, left: &str, right: &str, cols: usize) {
    let right = ascii_safe(right);
    let right_len = right.chars().count();
    let left = if left.chars().count() + right_len >= cols {
        let keep = cols.saturating_sub(right_len + 1);
        let mut value: String = left.chars().take(keep).collect();
        value.push(' ');
        value
    } else {
        left.to_owned()
    };
    let spaces = cols.saturating_sub(left.chars().count() + right_len);
    push_line(out, &format!("{left}{}{right}", " ".repeat(spaces)));
}

fn separator(out: &mut Vec<u8>, cols: usize) {
    push_line(out, &"-".repeat(cols));
}

fn emit_raster(out: &mut Vec<u8>, raster: &RasterImage) {
    let bytes_per_row = raster.bytes_per_row();
    out.extend_from_slice(&[0x1d, b'v', b'0', 0]);
    out.push((bytes_per_row & 0xff) as u8);
    out.push((bytes_per_row >> 8) as u8);
    out.push((raster.height & 0xff) as u8);
    out.push((raster.height >> 8) as u8);
    out.extend_from_slice(&raster.data);
    out.push(b'\n');
}

/// Renders `doc` as an ESC/POS command stream.
pub fn render_escpos(doc: &PrintDocument, layout: &PrintLayoutSpec) -> Result<Vec<u8>, PrintError> {
    let (cols, max_dots) = columns_for(layout.paper_size)?;
    layout.validate()?;

    let mut out = Vec::new();
    out.extend_from_slice(ESC_INIT);

    if let Some(logo) = &layout.letter_head.logo {
        let image = decode_image(logo)?;
        let raster = rasterize_monochrome(&image, max_dots)?;
        out.extend_from_slice(ESC_ALIGN_CENTER);
        emit_raster(&mut out, &raster);
    }

    out.extend_from_slice(ESC_ALIGN_CENTER);
    for line in &layout.letter_head.header_lines {
        push_centered(&mut out, line, cols);
    }
    out.extend_from_slice(ESC_BOLD_ON);
    push_centered(&mut out, &doc.meta.title, cols);
    out.extend_from_slice(ESC_BOLD_OFF);
    out.extend_from_slice(ESC_ALIGN_LEFT);
    push_line(&mut out, &format!("No : {}", doc.meta.document_no));
    if let Some(date) = doc.meta.date {
        push_line(&mut out, &format!("Tgl: {}", date.format("%d-%m-%Y")));
    }
    if !doc.meta.party_name.is_empty() {
        push_line(
            &mut out,
            &format!("{}: {}", doc.meta.party_label, doc.meta.party_name),
        );
    }
    separator(&mut out, cols);

    for item in &doc.items {
        for line in wrap_ascii(&item.description, cols) {
            push_line(&mut out, &line);
        }
        let left = format!(
            "  {} {} x {}",
            format_quantity(item.qty),
            item.uom,
            format_rupiah(item.unit_price)
        );
        push_pair(&mut out, &left, &format_rupiah(item.amount), cols);
    }
    separator(&mut out, cols);

    for (label, value) in [
        ("Subtotal", doc.subtotal),
        ("Diskon", doc.discount),
        ("Pajak", doc.tax),
    ] {
        if value.as_decimal().is_zero() && label != "Subtotal" {
            continue;
        }
        push_pair(&mut out, label, &format_rupiah(value), cols);
    }
    out.extend_from_slice(ESC_BOLD_ON);
    push_pair(&mut out, "TOTAL", &format_rupiah(doc.total), cols);
    out.extend_from_slice(ESC_BOLD_OFF);

    for note in &doc.meta.notes {
        for line in wrap_ascii(note, cols) {
            push_line(&mut out, &line);
        }
    }
    out.extend_from_slice(ESC_ALIGN_CENTER);
    for line in &layout.letter_head.footer_lines {
        push_centered(&mut out, line, cols);
    }
    out.extend_from_slice(FEED);
    out.extend_from_slice(CUT);
    Ok(out)
}

fn wrap_ascii(text: &str, cols: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in ascii_safe(text).split_whitespace() {
        let word: String = word.chars().take(cols).collect();
        if current.is_empty() {
            current = word;
        } else if current.chars().count() + 1 + word.chars().count() <= cols {
            current.push(' ');
            current.push_str(&word);
        } else {
            lines.push(fit(&current, cols).trim_end().to_owned());
            current = word;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}
