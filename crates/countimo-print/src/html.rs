//! HTML + inline-CSS preview renderer with strict escaping and `@page` millimeter sizing.

use base64::Engine;

use crate::error::PrintError;
use crate::format::{escape_html, format_quantity, format_rupiah, parse_hex_color};
use crate::image::detect_logo_format;
use crate::layout::oriented_mm;
use crate::types::{Align, PrintDocument, PrintLayoutSpec};

fn mime(format: crate::image::LogoFormat) -> &'static str {
    match format {
        crate::image::LogoFormat::Png => "image/png",
        crate::image::LogoFormat::Jpeg => "image/jpeg",
    }
}

fn align_class(align: Align) -> &'static str {
    match align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    }
}

fn cell_value(item: &crate::types::LineItem, label_id: &str) -> String {
    match label_id {
        "description" => item.description.clone(),
        "qty" => format_quantity(item.qty),
        "uom" => item.uom.clone(),
        "unit_price" => format_rupiah(item.unit_price),
        "amount" => format_rupiah(item.amount),
        _ => String::new(),
    }
}

/// Renders the document as a self-contained HTML print preview.
pub fn render_html_preview(
    doc: &PrintDocument,
    layout: &PrintLayoutSpec,
) -> Result<String, PrintError> {
    layout.validate()?;
    let accent = parse_hex_color(&layout.accent_hex).ok_or_else(|| {
        PrintError::InvalidLayout(format!("warna aksen '{}' tidak valid", layout.accent_hex))
    })?;
    let accent_hex = format!("#{:02X}{:02X}{:02X}", accent.0, accent.1, accent.2);
    let (width_mm, height_mm) = oriented_mm(layout);
    let margins = &layout.margins_mm;

    let mut html = String::new();
    html.push_str("<!DOCTYPE html><html lang=\"id\"><head><meta charset=\"utf-8\">");
    html.push_str("<title>");
    html.push_str(&escape_html(&doc.meta.title));
    html.push_str("</title><style>");
    html.push_str(&format!(
        "@page {{ size: {width_mm}mm {height_mm}mm; margin: {}mm {}mm {}mm {}mm; }}",
        margins.top, margins.right, margins.bottom, margins.left
    ));
    html.push_str(&format!(
        "body{{font-family:'{}',Arial,sans-serif;font-size:{}pt;color:#1c1c1c;margin:0;}}",
        escape_html(&layout.font_name),
        layout.font_size_pt
    ));
    html.push_str(&format!(
        ".accent{{color:{accent_hex};}} th{{background:{accent_hex};color:#fff;}}"
    ));
    html.push_str("table{width:100%;border-collapse:collapse;margin-top:8px;}");
    html.push_str("th,td{padding:4px 6px;border-bottom:1px solid #d9d9d9;vertical-align:top;}");
    html.push_str(".right{text-align:right}.center{text-align:center}.left{text-align:left}");
    html.push_str(
        ".muted{color:#666}.header{white-space:pre-line}.logos{width:100%;margin-bottom:8px}",
    );
    html.push_str(".totals{margin-left:auto;width:45%;margin-top:10px}");
    html.push_str(".totals td{border:0;padding:2px 4px}.totals .grand{font-weight:700;border-top:1px solid #333}");
    html.push_str(
        ".signatures{display:flex;gap:24px;margin-top:36px;justify-content:space-between}",
    );
    html.push_str(".signature{flex:1;text-align:center}.signature .line{border-top:1px solid #333;margin:28px 8px 4px}");
    html.push_str("footer{margin-top:18px;font-size:8pt;color:#666}");
    html.push_str("</style></head><body>");

    if let Some(logo) = &layout.letter_head.logo {
        let format = detect_logo_format(logo)?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(logo);
        html.push_str(&format!(
            "<div class=\"logos {}\"><img alt=\"Logo\" style=\"width:{}mm;height:auto\" src=\"data:{};base64,{encoded}\"></div>",
            align_class(layout.letter_head.logo_position),
            layout.letter_head.logo_width_mm,
            mime(format)
        ));
    }
    if !layout.letter_head.header_lines.is_empty() {
        html.push_str(&format!(
            "<div class=\"header\">{}</div>",
            layout
                .letter_head
                .header_lines
                .iter()
                .map(|line| escape_html(line))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }

    html.push_str(&format!(
        "<h2 class=\"accent center\">{}</h2>",
        escape_html(&doc.meta.title)
    ));
    html.push_str("<table class=\"meta\"><tr><td>No. ");
    html.push_str(&escape_html(&doc.meta.document_no));
    html.push_str("</td><td class=\"right\">");
    if let Some(date) = doc.meta.date {
        html.push_str(&format!("Tanggal: {}", date.format("%d-%m-%Y")));
    }
    html.push_str("</td></tr><tr><td colspan=\"2\">");
    html.push_str(&escape_html(&doc.meta.party_label));
    html.push_str(": ");
    html.push_str(&escape_html(&doc.meta.party_name));
    html.push_str("</td></tr></table>");

    html.push_str("<table><thead><tr>");
    for column in layout.columns.iter().filter(|column| column.visible) {
        html.push_str(&format!(
            "<th class=\"{}\" style=\"width:{}%\">{}</th>",
            align_class(column.align),
            column.width_pct,
            escape_html(&column.label)
        ));
    }
    html.push_str("</tr></thead><tbody>");
    for item in &doc.items {
        html.push_str("<tr>");
        for column in layout.columns.iter().filter(|column| column.visible) {
            html.push_str(&format!(
                "<td class=\"{}\">{}</td>",
                align_class(column.align),
                escape_html(&cell_value(item, &column.label_id))
            ));
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table>");

    html.push_str("<table class=\"totals\">");
    for (label, value) in [
        ("Subtotal", doc.subtotal),
        ("Diskon", doc.discount),
        ("Pajak", doc.tax),
    ] {
        html.push_str(&format!(
            "<tr><td>{}</td><td class=\"right\">{}</td></tr>",
            label,
            format_rupiah(value)
        ));
    }
    html.push_str(&format!(
        "<tr class=\"grand\"><td>Total</td><td class=\"right\">{}</td></tr></table>",
        format_rupiah(doc.total)
    ));

    for note in &doc.meta.notes {
        html.push_str(&format!("<p class=\"muted\">{}</p>", escape_html(note)));
    }
    if !layout.signatures.is_empty() {
        html.push_str("<div class=\"signatures\">");
        for signature in &layout.signatures {
            html.push_str(&format!(
                "<div class=\"signature\"><div>{}</div><div class=\"line\"></div><div>{}</div></div>",
                escape_html(&signature.title),
                escape_html(&signature.name)
            ));
        }
        html.push_str("</div>");
    }
    html.push_str("<footer>");
    html.push_str(
        &layout
            .letter_head
            .footer_lines
            .iter()
            .map(|line| escape_html(line))
            .collect::<Vec<_>>()
            .join(" • "),
    );
    html.push_str("</footer></body></html>");
    Ok(html)
}
