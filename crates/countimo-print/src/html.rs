//! HTML + inline-CSS preview renderer with strict escaping, `@page` millimeter sizing,
//! dynamic `{{placeholder}}` resolution, and Word-like `behind_text` / `in_front` canvas layers.

use base64::Engine;

use crate::error::PrintError;
use crate::format::{escape_html, format_quantity, format_rupiah, parse_hex_color};
use crate::image::detect_logo_format;
use crate::layout::oriented_mm;
use crate::template::{TemplateContext, resolve_placeholders};
use crate::types::{
    Align, CanvasElement, CanvasElementKind, ElementLayer, PrintDocument, PrintLayoutSpec,
};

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

fn safe_hex(raw: Option<&str>, fallback: &str) -> String {
    raw.and_then(parse_hex_color)
        .map(|(r, g, b)| format!("#{:02X}{:02X}{:02X}", r, g, b))
        .unwrap_or_else(|| fallback.to_owned())
}

fn render_canvas_element(
    el: &CanvasElement,
    ctx: &TemplateContext,
    accent_hex: &str,
) -> Result<String, PrintError> {
    let z_index = match el.layer {
        ElementLayer::BehindText => 0,
        ElementLayer::InFront => 2,
    };
    let transform = if el.rotation_deg.abs() > 0.01 {
        format!(
            "transform:rotate({}deg);transform-origin:center center;",
            el.rotation_deg
        )
    } else {
        String::new()
    };
    let base_style = format!(
        "position:absolute;left:{}mm;top:{}mm;width:{}mm;height:{}mm;opacity:{};z-index:{};pointer-events:none;box-sizing:border-box;{transform}",
        el.x_mm, el.y_mm, el.width_mm, el.height_mm, el.opacity, z_index
    );

    match el.kind {
        CanvasElementKind::Text => {
            let raw_text = el.text.as_deref().unwrap_or("");
            let resolved = resolve_placeholders(raw_text, ctx);
            let font_size = el.font_size_pt.unwrap_or(11.0);
            let weight = if el.bold { "700" } else { "400" };
            let color = safe_hex(el.color_hex.as_deref(), "#1C1C1C");
            let align = align_class(el.align);
            let bg = el
                .fill_hex
                .as_deref()
                .and_then(parse_hex_color)
                .map(|(r, g, b)| format!("background:#{r:02X}{g:02X}{b:02X};"))
                .unwrap_or_default();
            Ok(format!(
                "<div class=\"canvas-el canvas-text\" style=\"{base_style}font-size:{font_size}pt;font-weight:{weight};color:{color};text-align:{align};white-space:pre-wrap;display:flex;align-items:center;justify-content:{jc};{bg}padding:1mm;\">{}</div>",
                escape_html(&resolved),
                jc = match el.align {
                    Align::Left => "flex-start",
                    Align::Center => "center",
                    Align::Right => "flex-end",
                }
            ))
        }
        CanvasElementKind::Rect => {
            let stroke = safe_hex(el.color_hex.as_deref(), accent_hex);
            let border_w = el.border_width_mm.unwrap_or(0.4).max(0.0);
            let bg = el
                .fill_hex
                .as_deref()
                .and_then(parse_hex_color)
                .map(|(r, g, b)| format!("background:#{r:02X}{g:02X}{b:02X};"))
                .unwrap_or_default();
            let border = if border_w > 0.0 {
                format!("border:{border_w}mm solid {stroke};")
            } else {
                String::new()
            };
            Ok(format!(
                "<div class=\"canvas-el canvas-rect\" style=\"{base_style}{bg}{border}\"></div>"
            ))
        }
        CanvasElementKind::Image => {
            let Some(bytes) = el.decode_image_bytes()? else {
                return Ok(String::new());
            };
            let format = detect_logo_format(&bytes)?;
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            Ok(format!(
                "<div class=\"canvas-el canvas-img\" style=\"{base_style}overflow:hidden;\"><img alt=\"\" style=\"width:100%;height:100%;object-fit:contain;\" src=\"data:{};base64,{encoded}\"></div>",
                mime(format)
            ))
        }
        CanvasElementKind::Textbox => {
            let label = resolve_placeholders(el.text.as_deref().unwrap_or("Label"), ctx);
            let val = resolve_placeholders(el.subtext.as_deref().unwrap_or(""), ctx);
            let font_size = el.font_size_pt.unwrap_or(9.5);
            let color = safe_hex(el.color_hex.as_deref(), "#1C1C1C");
            let stroke = safe_hex(el.color_hex.as_deref(), "#475569");
            let bg = el
                .fill_hex
                .as_deref()
                .and_then(parse_hex_color)
                .map(|(r, g, b)| format!("background:#{r:02X}{g:02X}{b:02X};"))
                .unwrap_or_else(|| "background:#FFFFFF;".to_owned());
            Ok(format!(
                "<div class=\"canvas-el canvas-textbox\" style=\"{base_style}font-size:{font_size}pt;color:{color};display:flex;flex-direction:column;gap:1mm;\"><div style=\"font-weight:600;font-size:{lbl_pt:.1}pt;\">{}</div><div style=\"flex:1;border:0.35mm solid {stroke};border-radius:1mm;padding:1.2mm 2mm;{bg}white-space:pre-wrap;\">{}</div></div>",
                escape_html(&label),
                escape_html(&val),
                lbl_pt = (font_size * 0.88).max(7.0),
            ))
        }
        CanvasElementKind::Checkbox => {
            let label = resolve_placeholders(el.text.as_deref().unwrap_or("Opsi"), ctx);
            let font_size = el.font_size_pt.unwrap_or(10.0);
            let color = safe_hex(el.color_hex.as_deref(), "#1C1C1C");
            let weight = if el.bold { "700" } else { "400" };
            let mark = if el.checked { "&#10003;" } else { "" };
            Ok(format!(
                "<div class=\"canvas-el canvas-checkbox\" style=\"{base_style}font-size:{font_size}pt;font-weight:{weight};color:{color};display:flex;align-items:center;gap:2mm;\"><span style=\"display:inline-flex;align-items:center;justify-content:center;width:4mm;height:4mm;border:0.4mm solid {color};font-size:9pt;line-height:1;\">{mark}</span><span>{}</span></div>",
                escape_html(&label),
            ))
        }
        CanvasElementKind::SignatureBox => {
            let role_title =
                resolve_placeholders(el.text.as_deref().unwrap_or("Penandatangan"), ctx);
            let signer_name = resolve_placeholders(
                el.subtext
                    .as_deref()
                    .unwrap_or("( ........................ )"),
                ctx,
            );
            let font_size = el.font_size_pt.unwrap_or(9.5);
            let color = safe_hex(el.color_hex.as_deref(), "#1C1C1C");
            let weight = if el.bold { "700" } else { "600" };
            Ok(format!(
                "<div class=\"canvas-el canvas-sigbox\" style=\"{base_style}font-size:{font_size}pt;color:{color};display:flex;flex-direction:column;justify-content:space-between;text-align:center;padding:1mm;\"><div style=\"font-weight:{weight};\">{role}</div><div style=\"margin:auto 3mm 1.5mm;border-top:0.35mm solid {color};\"></div><div>{name}</div></div>",
                role = escape_html(&role_title),
                name = escape_html(&signer_name),
            ))
        }
    }
}

/// Renders the document as a self-contained HTML print preview with default document context.
pub fn render_html_preview(
    doc: &PrintDocument,
    layout: &PrintLayoutSpec,
) -> Result<String, PrintError> {
    let ctx = TemplateContext::from_document(doc);
    render_html_preview_with_context(doc, layout, &ctx)
}

/// Renders the document as a self-contained HTML print preview with dynamic `{{placeholders}}`
/// and Word-like `behind_text` / `in_front` canvas layers.
pub fn render_html_preview_with_context(
    doc: &PrintDocument,
    layout: &PrintLayoutSpec,
    ctx: &TemplateContext,
) -> Result<String, PrintError> {
    layout.validate()?;
    let accent = parse_hex_color(&layout.accent_hex).ok_or_else(|| {
        PrintError::InvalidLayout(format!("warna aksen '{}' tidak valid", layout.accent_hex))
    })?;
    let accent_hex = format!("#{:02X}{:02X}{:02X}", accent.0, accent.1, accent.2);
    let (width_mm, height_mm) = oriented_mm(layout);
    let margins = &layout.margins_mm;

    let resolved_title = layout
        .custom_title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|tpl| resolve_placeholders(tpl, ctx))
        .unwrap_or_else(|| doc.meta.title.clone());

    let mut html = String::new();
    html.push_str("<!DOCTYPE html><html lang=\"id\"><head><meta charset=\"utf-8\">");
    html.push_str("<title>");
    html.push_str(&escape_html(&resolved_title));
    html.push_str("</title><style>");
    html.push_str(&format!(
        "@page {{ size: {width_mm}mm {height_mm}mm; margin: 0; }}"
    ));
    html.push_str(
        "*{box-sizing:border-box;}body{margin:0;padding:0;background:#f3f4f6;color:#1c1c1c;}",
    );
    html.push_str(&format!(
        ".page{{position:relative;width:{width_mm}mm;min-height:{height_mm}mm;margin:0 auto;background:#fff;overflow:visible;font-family:'{}',Arial,sans-serif;font-size:{}pt;}}",
        escape_html(&layout.font_name),
        layout.font_size_pt
    ));
    html.push_str(&format!(
        ".content{{position:relative;z-index:1;padding:{}mm {}mm {}mm {}mm;}}",
        margins.top, margins.right, margins.bottom, margins.left
    ));
    html.push_str(&format!(
        ".accent{{color:{accent_hex};}} th{{background:{accent_hex};color:#fff;}}"
    ));
    html.push_str(".accent-rule{height:1.5px;background:");
    html.push_str(&accent_hex);
    html.push_str(";margin:6px 0;}");
    html.push_str("table{width:100%;border-collapse:collapse;margin-top:8px;}");
    html.push_str("th,td{padding:4px 6px;border-bottom:1px solid #d9d9d9;vertical-align:top;}");
    html.push_str(".right{text-align:right}.center{text-align:center}.left{text-align:left}");
    html.push_str(
        ".muted{color:#666}.header{white-space:pre-line;line-height:1.4}.logos{width:100%;margin-bottom:6px}",
    );
    html.push_str(".meta td{border:0;padding:2px 0;}");
    html.push_str(".totals{margin-left:auto;width:45%;margin-top:10px}");
    html.push_str(".totals td{border:0;padding:2px 4px}.totals .grand{font-weight:700;border-top:1px solid #333}");
    html.push_str(
        ".signatures{display:flex;gap:24px;margin-top:36px;justify-content:space-between}",
    );
    html.push_str(".signature{flex:1;text-align:center}.signature .line{border-top:1px solid #333;margin:28px 8px 4px}");
    html.push_str("footer{margin-top:18px;font-size:8pt;color:#666;border-top:1px solid #eee;padding-top:6px;}");
    html.push_str("@media print{body{background:#fff;}.page{margin:0;}}");
    html.push_str("</style></head><body>");
    html.push_str(&format!(
        "<div class=\"page\" data-countimo-page-w=\"{width_mm}\" data-countimo-page-h=\"{height_mm}\">"
    ));

    // Layer 0: Behind Text (background letterheads, watermarks)
    for el in layout
        .canvas_elements
        .iter()
        .filter(|e| e.layer == ElementLayer::BehindText)
    {
        html.push_str(&render_canvas_element(el, ctx, &accent_hex)?);
    }

    // Layer 1: Document flow / CorelDRAW-positioned core blocks
    let use_abs_root = !layout.block_layouts.is_empty();
    let default_box = |k: &str| -> (f32, f32, f32, f32) {
        let cw = (width_mm - 24.0).max(40.0);
        match k {
            "header" => (12.0, 12.0, cw, 22.0),
            "title" => (12.0, 38.0, cw, 10.0),
            "meta" => (12.0, 52.0, cw, 20.0),
            "items_table" => (12.0, 76.0, cw, 60.0),
            "totals" => (
                (width_mm - 12.0 - cw.min(82.0)).max(12.0),
                140.0,
                cw.min(82.0),
                28.0,
            ),
            "signatures" => (12.0, 176.0, cw, 30.0),
            _ => (12.0, (height_mm - 18.0).max(0.0), cw, 10.0),
        }
    };
    let get_box = |k: &str| -> Option<(f32, f32, f32, Option<f32>)> {
        if let Some(b) = layout.block_layouts.get(k) {
            Some((b.x_mm, b.y_mm, b.width_mm, b.height_mm))
        } else if use_abs_root {
            let (x, y, w, h) = default_box(k);
            Some((x, y, w, Some(h)))
        } else {
            None
        }
    };
    let has_pos = |k: &str| get_box(k).is_some();
    let block_open = |k: &str| -> String {
        if let Some((x, y, w, h_opt)) = get_box(k) {
            let h = h_opt.map(|v| format!("height:{v}mm;")).unwrap_or_default();
            format!(
                "<div class=\"core-block\" data-block=\"{k}\" style=\"position:absolute;left:{x}mm;top:{y}mm;width:{w}mm;{h}z-index:1;box-sizing:border-box;\">"
            )
        } else {
            format!("<div class=\"core-block\" data-block=\"{k}\">")
        }
    };
    if use_abs_root {
        html.push_str(
            "<div class=\"content\" style=\"position:relative;padding:0;min-height:inherit;\">",
        );
    } else {
        html.push_str("<div class=\"content\">");
    }

    if layout.show_header_section {
        html.push_str(&block_open("header"));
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
                    .map(|line| escape_html(&resolve_placeholders(line, ctx)))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
        html.push_str("<div class=\"accent-rule\"></div></div>");
    }

    html.push_str(&block_open("title"));
    let title_style = if let Some((_x, _y, _w, Some(h))) = get_box("title") {
        let scaled_pt = (h * 1.15).clamp(8.0, 42.0);
        format!(
            "margin:0;width:100%;height:100%;display:flex;align-items:center;justify-content:center;font-size:{scaled_pt:.1}pt;line-height:1.1;"
        )
    } else if has_pos("title") {
        "margin:0;".to_owned()
    } else {
        "margin:8px 0;".to_owned()
    };
    html.push_str(&format!(
        "<h2 class=\"accent center\" style=\"{title_style}\">{}</h2>",
        escape_html(&resolved_title)
    ));
    html.push_str("</div>");

    if layout.show_meta_section {
        html.push_str(&block_open("meta"));
        html.push_str("<table class=\"meta\" style=\"margin-top:0;\"><tr><td>No. ");
        html.push_str(&escape_html(&doc.meta.document_no));
        html.push_str("</td><td class=\"right\">");
        if let Some(date) = doc.meta.date {
            html.push_str(&format!("Tanggal: {}", date.format("%d-%m-%Y")));
        }
        html.push_str("</td></tr><tr><td colspan=\"2\">");
        html.push_str(&escape_html(&doc.meta.party_label));
        html.push_str(": ");
        html.push_str(&escape_html(&doc.meta.party_name));
        html.push_str("</td></tr></table></div>");
    }

    html.push_str(&block_open("items_table"));
    let tbl_style = if has_pos("items_table") {
        "margin-top:0;width:100%;height:100%;table-layout:fixed;"
    } else {
        "margin-top:8px;"
    };
    html.push_str(&format!("<table style=\"{tbl_style}\"><thead><tr>"));
    for column in layout.columns.iter().filter(|column| column.visible) {
        html.push_str(&format!(
            "<th class=\"{}\" style=\"width:{}%\">{}</th>",
            align_class(column.align),
            column.width_pct,
            escape_html(&resolve_placeholders(&column.label, ctx))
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
    html.push_str("</tbody></table></div>");

    if layout.show_totals_section {
        html.push_str(&block_open("totals"));
        let totals_style = if has_pos("totals") {
            "width:100%;margin:0;"
        } else {
            ""
        };
        html.push_str(&format!(
            "<table class=\"totals\" style=\"{totals_style}\">"
        ));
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
            "<tr class=\"grand\"><td>Total</td><td class=\"right\">{}</td></tr></table></div>",
            format_rupiah(doc.total)
        ));
    }

    if !use_abs_root {
        for note in &doc.meta.notes {
            html.push_str(&format!(
                "<p class=\"muted\">{}</p>",
                escape_html(&resolve_placeholders(note, ctx))
            ));
        }
    }

    if layout.show_signatures_section && !layout.signatures.is_empty() {
        html.push_str(&block_open("signatures"));
        let sig_wrap_style = if has_pos("signatures") {
            "margin-top:0;height:100%;align-items:stretch;"
        } else {
            "margin-top:36px;"
        };
        html.push_str(&format!(
            "<div class=\"signatures\" style=\"{sig_wrap_style}\">"
        ));
        for signature in &layout.signatures {
            let sig_item_style = if has_pos("signatures") {
                "display:flex;flex-direction:column;justify-content:space-between;height:100%;"
            } else {
                ""
            };
            let line_style = if has_pos("signatures") {
                "margin:auto 8px 4px;"
            } else {
                ""
            };
            html.push_str(&format!(
                "<div class=\"signature\" style=\"{sig_item_style}\"><div>{}</div><div class=\"line\" style=\"{line_style}\"></div><div>{}</div></div>",
                escape_html(&resolve_placeholders(&signature.title, ctx)),
                escape_html(&resolve_placeholders(&signature.name, ctx))
            ));
        }
        html.push_str("</div></div>");
    }

    if !layout.letter_head.footer_lines.is_empty() || layout.show_page_numbers {
        html.push_str(&block_open("footer"));
        html.push_str(&format!(
            "<footer style=\"margin-top:{};\">",
            if has_pos("footer") { "0" } else { "18px" }
        ));
        html.push_str(
            &layout
                .letter_head
                .footer_lines
                .iter()
                .map(|line| escape_html(&resolve_placeholders(line, ctx)))
                .collect::<Vec<_>>()
                .join(" • "),
        );
        if layout.show_page_numbers {
            html.push_str("<span style=\"float:right\">Halaman 1 dari 1</span>");
        }
        html.push_str("</footer></div>");
    }

    html.push_str("</div>"); // .content

    // Layer 2: In Front of Text (stamps, transparent signatures, free overlays)
    for el in layout
        .canvas_elements
        .iter()
        .filter(|e| e.layer == ElementLayer::InFront)
    {
        html.push_str(&render_canvas_element(el, ctx, &accent_hex)?);
    }

    html.push_str("</div></body></html>");
    Ok(html)
}
