//! PDF renderer using `pdf-writer` with millimeter-aware page geometry.

use std::io::Write;

use pdf_writer::{Content, Filter, Name, Pdf, Rect, Ref, Str as PdfStr};

use crate::error::PrintError;
use crate::format::{ascii_safe, format_quantity, format_rupiah, parse_hex_color, truncate_chars};
use crate::image::{LogoFormat, PixelData, decode_image, detect_logo_format};
use crate::layout::{PageGeometry, mm_to_pt};
use crate::template::{TemplateContext, resolve_placeholders};
use crate::types::{
    Align, CanvasElement, CanvasElementKind, ElementLayer, LineItem, PrintDocument, PrintLayoutSpec,
};

struct RefAlloc(i32);

impl RefAlloc {
    fn next(&mut self) -> Ref {
        let id = Ref::new(self.0);
        self.0 += 1;
        id
    }
}

struct EmbeddedLogo {
    main: Ref,
    width: u32,
    height: u32,
}

fn deflate(data: &[u8]) -> Result<Vec<u8>, PrintError> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder
        .write_all(data)
        .map_err(|err| PrintError::InvalidLogo(err.to_string()))?;
    encoder
        .finish()
        .map_err(|err| PrintError::InvalidLogo(err.to_string()))
}

fn embed_logo(
    pdf: &mut Pdf,
    alloc: &mut RefAlloc,
    bytes: &[u8],
) -> Result<EmbeddedLogo, PrintError> {
    let image = decode_image(bytes)?;
    let width = image.width as i32;
    let height = image.height as i32;
    if detect_logo_format(bytes)? == LogoFormat::Jpeg {
        let main = alloc.next();
        let mut writer = pdf.image_xobject(main, bytes);
        writer
            .width(width)
            .height(height)
            .bits_per_component(8)
            .filter(Filter::DctDecode);
        match &image.pixels {
            PixelData::Gray(_) => {
                writer.color_space().device_gray();
            }
            _ => {
                writer.color_space().device_rgb();
            }
        }
        return Ok(EmbeddedLogo {
            main,
            width: image.width,
            height: image.height,
        });
    }

    let (color_bytes, alpha, gray) = match &image.pixels {
        PixelData::Gray(samples) => (samples.clone(), None, true),
        PixelData::Rgb(samples) => (samples.clone(), None, false),
        PixelData::Rgba(samples) => {
            let mut rgb = Vec::with_capacity(samples.len() / 4 * 3);
            let mut mask = Vec::with_capacity(samples.len() / 4);
            for pixel in samples.as_chunks::<4>().0 {
                rgb.extend_from_slice(&pixel[..3]);
                mask.push(pixel[3]);
            }
            (rgb, Some(mask), false)
        }
    };
    let mask_ref = if let Some(alpha) = alpha {
        let mask_ref = alloc.next();
        let compressed_mask = deflate(&alpha)?;
        let mut mask_writer = pdf.image_xobject(mask_ref, &compressed_mask);
        mask_writer
            .width(width)
            .height(height)
            .bits_per_component(8)
            .filter(Filter::FlateDecode);
        mask_writer.color_space().device_gray();
        drop(mask_writer);
        Some(mask_ref)
    } else {
        None
    };
    let main = alloc.next();
    let compressed = deflate(&color_bytes)?;
    let mut writer = pdf.image_xobject(main, &compressed);
    writer
        .width(width)
        .height(height)
        .bits_per_component(8)
        .filter(Filter::FlateDecode);
    if gray {
        writer.color_space().device_gray();
    } else {
        writer.color_space().device_rgb();
    }
    if let Some(mask_ref) = mask_ref {
        writer.s_mask(mask_ref);
    }
    drop(writer);

    Ok(EmbeddedLogo {
        main,
        width: image.width,
        height: image.height,
    })
}

fn draw_text(content: &mut Content, bold: bool, size: f32, x: f32, y: f32, text: &str) {
    let safe = ascii_safe(text);
    content.begin_text();
    content.set_font(if bold { Name(b"F2") } else { Name(b"F1") }, size);
    content.next_line(x, y);
    content.show(PdfStr(safe.as_bytes()));
    content.end_text();
}

fn measure(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * 0.5
}

fn aligned_x(x: f32, width: f32, size: f32, text: &str, align: Align) -> f32 {
    match align {
        Align::Left => x + 3.0,
        Align::Center => x + (width - measure(text, size)) / 2.0,
        Align::Right => x + width - measure(text, size) - 3.0,
    }
}

fn cell_text(item: &LineItem, label_id: &str) -> String {
    match label_id {
        "description" => item.description.clone(),
        "qty" => format_quantity(item.qty),
        "uom" => item.uom.clone(),
        "unit_price" => format_rupiah(item.unit_price),
        "amount" => format_rupiah(item.amount),
        _ => String::new(),
    }
}

fn logo_height_pt(layout: &PrintLayoutSpec, logo: Option<&EmbeddedLogo>) -> f32 {
    logo.map(|logo| {
        let width = mm_to_pt(layout.letter_head.logo_width_mm);
        (width * logo.height as f32 / logo.width as f32).min(mm_to_pt(40.0))
    })
    .unwrap_or(0.0)
}

fn paginate<'a>(
    items: &'a [LineItem],
    layout: &PrintLayoutSpec,
    geo: &PageGeometry,
    logo: Option<&EmbeddedLogo>,
) -> Vec<Vec<&'a LineItem>> {
    let font = layout.font_size_pt;
    let row = font * 1.5 + 2.0;
    let header = layout.letter_head.header_lines.len() as f32 * font * 1.4;
    let letterhead = header.max(logo_height_pt(layout, logo) + 6.0);
    let meta = font * 1.8 + font * 1.35 * 3.0 + 10.0;
    let totals = font * 1.35 * 4.0 + 12.0;
    let signatures = if layout.signatures.is_empty() {
        0.0
    } else {
        42.0
    };
    let footer = totals + signatures + layout.letter_head.footer_lines.len() as f32 * font * 1.2;
    let first_capacity = ((geo.content_height_pt() - letterhead - meta - footer) / row).floor();
    let next_capacity = ((geo.content_height_pt() - letterhead * 0.4 - footer) / row).floor();
    let mut capacity = first_capacity.max(1.0) as usize;
    let next_capacity = next_capacity.max(1.0) as usize;

    let mut pages: Vec<Vec<&LineItem>> = Vec::new();
    let mut index = 0;
    loop {
        let take = capacity.min(items.len() - index);
        pages.push(items[index..index + take].iter().collect());
        index += take;
        if index >= items.len() {
            break;
        }
        capacity = next_capacity;
    }
    if pages.is_empty() {
        pages.push(Vec::new());
    }
    pages
}

fn draw_letterhead(
    content: &mut Content,
    geo: &PageGeometry,
    layout: &PrintLayoutSpec,
    ctx: &TemplateContext,
    logo: Option<&EmbeddedLogo>,
    y: &mut f32,
) {
    if !layout.show_header_section {
        return;
    }
    let font = layout.font_size_pt;
    let logo_h = logo_height_pt(layout, logo);
    if logo.is_some() {
        let width = mm_to_pt(layout.letter_head.logo_width_mm);
        let height = logo_h;
        let x = match layout.letter_head.logo_position {
            Align::Left => geo.left_pt(),
            Align::Center => geo.width_pt / 2.0 - width / 2.0,
            Align::Right => geo.right_pt() - width,
        };
        content.save_state();
        content.transform([width, 0.0, 0.0, height, x, *y - height]);
        content.x_object(Name(b"Logo"));
        content.restore_state();
    }
    let text_x = if logo.is_some() && layout.letter_head.logo_position == Align::Left {
        geo.left_pt() + mm_to_pt(layout.letter_head.logo_width_mm) + 8.0
    } else {
        geo.left_pt()
    };
    let mut line_y = *y;
    for line in &layout.letter_head.header_lines {
        let resolved = resolve_placeholders(line, ctx);
        draw_text(content, true, font * 1.1, text_x, line_y, &resolved);
        line_y -= font * 1.4;
    }
    *y -= logo_h.max(font * 1.4 * layout.letter_head.header_lines.len() as f32) + 8.0;
}

fn rgb_norm(hex: Option<&str>, fallback: (u8, u8, u8)) -> (f32, f32, f32) {
    let (r, g, b) = hex.and_then(parse_hex_color).unwrap_or(fallback);
    (
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_canvas_elements(
    content: &mut Content,
    geo: &PageGeometry,
    elements: &[&CanvasElement],
    canvas_images: &std::collections::HashMap<String, (String, EmbeddedLogo)>,
    gs_names: &std::collections::HashMap<String, String>,
    ctx: &TemplateContext,
    page_index: usize,
    accent: (u8, u8, u8),
) {
    for el in elements {
        if page_index > 0 && !el.repeat_on_all_pages {
            continue;
        }
        let w = mm_to_pt(el.width_mm);
        let h = mm_to_pt(el.height_mm);
        let x = mm_to_pt(el.x_mm);
        let y_bottom = geo.height_pt - mm_to_pt(el.y_mm) - h;
        let cx = x + w / 2.0;
        let cy = y_bottom + h / 2.0;

        content.save_state();
        if let Some(gs_name) = gs_names.get(&el.id) {
            content.set_parameters(Name(gs_name.as_bytes()));
        }
        if el.rotation_deg.abs() > 0.01 {
            // CSS positive rotation is clockwise; PDF rotation is counter-clockwise.
            let rad = -el.rotation_deg.to_radians();
            let cos = rad.cos();
            let sin = rad.sin();
            content.transform([
                cos,
                sin,
                -sin,
                cos,
                cx - cx * cos + cy * sin,
                cy - cx * sin - cy * cos,
            ]);
        }

        match el.kind {
            CanvasElementKind::Rect => {
                if el.fill_hex.as_deref().is_some_and(|s| !s.trim().is_empty()) {
                    let (r, g, b) = rgb_norm(el.fill_hex.as_deref(), (255, 255, 255));
                    content.set_fill_rgb(r, g, b);
                    content.rect(x, y_bottom, w, h);
                    content.fill_nonzero();
                }
                let bw = el.border_width_mm.unwrap_or(0.4);
                if bw > 0.0 {
                    let (r, g, b) = rgb_norm(el.color_hex.as_deref(), accent);
                    content.set_stroke_rgb(r, g, b);
                    content.set_line_width(mm_to_pt(bw));
                    content.rect(x, y_bottom, w, h);
                    content.stroke();
                }
            }
            CanvasElementKind::Text => {
                if el.fill_hex.as_deref().is_some_and(|s| !s.trim().is_empty()) {
                    let (r, g, b) = rgb_norm(el.fill_hex.as_deref(), (255, 255, 255));
                    content.set_fill_rgb(r, g, b);
                    content.rect(x, y_bottom, w, h);
                    content.fill_nonzero();
                }
                let (r, g, b) = rgb_norm(el.color_hex.as_deref(), (28, 28, 28));
                content.set_fill_rgb(r, g, b);
                let size = el.font_size_pt.unwrap_or(11.0);
                let raw = el.text.as_deref().unwrap_or("");
                let resolved = resolve_placeholders(raw, ctx);
                let lines: Vec<&str> = resolved.lines().collect();
                let total_h = lines.len() as f32 * size * 1.25;
                let mut line_y = y_bottom + h / 2.0 + total_h / 2.0 - size * 0.9;
                for line in lines {
                    let lx = aligned_x(x, w, size, line, el.align);
                    draw_text(content, el.bold, size, lx, line_y, line);
                    line_y -= size * 1.25;
                }
            }
            CanvasElementKind::Image => {
                if let Some((img_name, _)) = canvas_images.get(&el.id) {
                    content.save_state();
                    content.transform([w, 0.0, 0.0, h, x, y_bottom]);
                    content.x_object(Name(img_name.as_bytes()));
                    content.restore_state();
                }
            }
            CanvasElementKind::Textbox => {
                let size = el.font_size_pt.unwrap_or(9.5);
                let (r, g, b) = rgb_norm(el.color_hex.as_deref(), (28, 28, 28));
                let label = resolve_placeholders(el.text.as_deref().unwrap_or("Label"), ctx);
                let val = resolve_placeholders(el.subtext.as_deref().unwrap_or(""), ctx);
                content.set_fill_rgb(r, g, b);
                let label_y = y_bottom + h - size;
                draw_text(content, true, (size * 0.88).max(7.0), x, label_y, &label);
                let box_h = (h - size * 1.35).max(8.0);
                content.set_stroke_rgb(r, g, b);
                content.set_line_width(0.8);
                content.rect(x, y_bottom, w, box_h);
                content.stroke();
                if !val.trim().is_empty() {
                    draw_text(
                        content,
                        false,
                        size,
                        x + 4.0,
                        y_bottom + box_h - size - 2.0,
                        &val,
                    );
                }
            }
            CanvasElementKind::Checkbox => {
                let size = el.font_size_pt.unwrap_or(10.0);
                let (r, g, b) = rgb_norm(el.color_hex.as_deref(), (28, 28, 28));
                let box_s = mm_to_pt(4.0);
                let box_y = y_bottom + (h - box_s) / 2.0;
                content.set_stroke_rgb(r, g, b);
                content.set_line_width(0.9);
                content.rect(x, box_y, box_s, box_s);
                content.stroke();
                if el.checked {
                    content.move_to(x + 2.0, box_y + box_s * 0.45);
                    content.line_to(x + box_s * 0.42, box_y + 2.0);
                    content.line_to(x + box_s - 2.0, box_y + box_s - 2.0);
                    content.stroke();
                }
                let label = resolve_placeholders(el.text.as_deref().unwrap_or("Opsi"), ctx);
                content.set_fill_rgb(r, g, b);
                draw_text(content, el.bold, size, x + box_s + 5.0, box_y + 1.5, &label);
            }
            CanvasElementKind::SignatureBox => {
                let size = el.font_size_pt.unwrap_or(9.5);
                let (r, g, b) = rgb_norm(el.color_hex.as_deref(), (28, 28, 28));
                let role_title =
                    resolve_placeholders(el.text.as_deref().unwrap_or("Penandatangan"), ctx);
                let signer_name = resolve_placeholders(
                    el.subtext
                        .as_deref()
                        .unwrap_or("( ........................ )"),
                    ctx,
                );
                content.set_fill_rgb(r, g, b);
                draw_text(
                    content,
                    el.bold,
                    size,
                    aligned_x(x, w, size, &role_title, Align::Center),
                    y_bottom + h - size,
                    &role_title,
                );
                let line_y = y_bottom + size * 1.5;
                content.set_stroke_rgb(r, g, b);
                content.set_line_width(0.7);
                content.move_to(x + 6.0, line_y);
                content.line_to(x + w - 6.0, line_y);
                content.stroke();
                draw_text(
                    content,
                    false,
                    size,
                    aligned_x(x, w, size, &signer_name, Align::Center),
                    y_bottom + 2.0,
                    &signer_name,
                );
            }
        }
        content.restore_state();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_page(
    content: &mut Content,
    geo: &PageGeometry,
    layout: &PrintLayoutSpec,
    doc: &PrintDocument,
    ctx: &TemplateContext,
    items: &[&LineItem],
    page_index: usize,
    total_pages: usize,
    logo: Option<&EmbeddedLogo>,
    accent: (u8, u8, u8),
) {
    let font = layout.font_size_pt;
    let block_rect = |key: &str| -> Option<(f32, f32, f32)> {
        layout.block_layouts.get(key).map(|b| {
            (
                mm_to_pt(b.x_mm),
                geo.height_pt - mm_to_pt(b.y_mm),
                mm_to_pt(b.width_mm),
            )
        })
    };
    let mut y = geo.top_pt();
    let accent_f = (
        f32::from(accent.0) / 255.0,
        f32::from(accent.1) / 255.0,
        f32::from(accent.2) / 255.0,
    );

    if let Some((hx, hy, hw)) = block_rect("header") {
        if layout.show_header_section {
            let mut tmp_y = hy;
            let local_geo = PageGeometry {
                width_pt: geo.width_pt,
                height_pt: geo.height_pt,
                margin_top_pt: geo.height_pt - hy,
                margin_right_pt: (geo.width_pt - hx - hw).max(0.0),
                margin_bottom_pt: geo.margin_bottom_pt,
                margin_left_pt: hx,
            };
            draw_letterhead(content, &local_geo, layout, ctx, logo, &mut tmp_y);
            content.set_fill_rgb(accent_f.0, accent_f.1, accent_f.2);
            content.rect(hx, tmp_y - 1.5, hw, 1.5);
            content.fill_nonzero();
        }
    } else {
        draw_letterhead(content, geo, layout, ctx, logo, &mut y);
        if layout.show_header_section {
            content.set_fill_rgb(accent_f.0, accent_f.1, accent_f.2);
            content.rect(geo.left_pt(), y - 1.5, geo.content_width_pt(), 1.5);
            content.fill_nonzero();
        }
    }

    let resolved_title = layout
        .custom_title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|tpl| resolve_placeholders(tpl, ctx))
        .unwrap_or_else(|| doc.meta.title.clone());
    if let Some((tx, ty, tw)) = block_rect("title") {
        draw_text(
            content,
            true,
            font * 1.6,
            aligned_x(tx, tw, font * 1.6, &resolved_title, Align::Center),
            ty - font * 1.6,
            &resolved_title,
        );
    } else {
        draw_text(
            content,
            true,
            font * 1.6,
            aligned_x(
                geo.left_pt(),
                geo.content_width_pt(),
                font * 1.6,
                &resolved_title,
                Align::Center,
            ),
            y - font * 1.8,
            &resolved_title,
        );
        y -= font * 2.2;
    }

    if layout.show_meta_section {
        let mut meta_lines = vec![format!("No. {}", doc.meta.document_no)];
        if let Some(date) = doc.meta.date {
            meta_lines.push(format!("Tanggal: {}", date.format("%d-%m-%Y")));
        }
        if !doc.meta.party_name.is_empty() {
            meta_lines.push(format!("{}: {}", doc.meta.party_label, doc.meta.party_name));
        }
        if let Some((mx, mut my, _mw)) = block_rect("meta") {
            for line in meta_lines {
                draw_text(content, false, font, mx, my - font, &line);
                my -= font * 1.35;
            }
        } else {
            for line in meta_lines {
                draw_text(content, false, font, geo.left_pt(), y, &line);
                y -= font * 1.35;
            }
            y -= font * 0.8;
        }
    }

    let (tbl_x, tbl_y, tbl_w) =
        block_rect("items_table").unwrap_or((geo.left_pt(), y, geo.content_width_pt()));
    let mut ty = tbl_y;
    let visible: Vec<_> = layout
        .columns
        .iter()
        .filter(|column| column.visible)
        .collect();
    let total_pct: f32 = visible.iter().map(|column| column.width_pct).sum();
    let total_pct = if total_pct <= 0.0 { 100.0 } else { total_pct };
    let widths: Vec<f32> = visible
        .iter()
        .map(|column| tbl_w * column.width_pct / total_pct)
        .collect();

    let row_height = if let Some(b) = layout.block_layouts.get("items_table")
        && let Some(h_mm) = b.height_mm
    {
        let row_count = (items.len() + 1).max(2) as f32;
        (mm_to_pt(h_mm) / row_count).clamp(font * 1.15, font * 3.5)
    } else {
        font * 1.5 + 2.0
    };
    content.set_fill_rgb(accent_f.0, accent_f.1, accent_f.2);
    content.rect(tbl_x, ty - row_height, tbl_w, row_height);
    content.fill_nonzero();
    let mut x = tbl_x;
    content.set_fill_rgb(1.0, 1.0, 1.0);
    for (column, width) in visible.iter().zip(&widths) {
        let resolved_label = resolve_placeholders(&column.label, ctx);
        let label = truncate_chars(&resolved_label, ((*width / (font * 0.5)) as usize).max(1));
        draw_text(
            content,
            true,
            font,
            aligned_x(x, *width, font, &label, column.align),
            ty - font * 1.1,
            &label,
        );
        x += width;
    }
    content.set_fill_rgb(0.11, 0.11, 0.11);
    ty -= row_height;

    for (index, item) in items.iter().enumerate() {
        if index % 2 == 1 {
            content.set_fill_rgb(0.96, 0.96, 0.96);
            content.rect(tbl_x, ty - row_height, tbl_w, row_height);
            content.fill_nonzero();
            content.set_fill_rgb(0.11, 0.11, 0.11);
        }
        let mut x = tbl_x;
        for (column, width) in visible.iter().zip(&widths) {
            let raw = cell_text(item, &column.label_id);
            let text = truncate_chars(&raw, ((*width / (font * 0.5)) as usize).max(1));
            draw_text(
                content,
                false,
                font,
                aligned_x(x, *width, font, &text, column.align),
                ty - font * 1.1,
                &text,
            );
            x += width;
        }
        content.set_stroke_rgb(0.85, 0.85, 0.85);
        content.set_line_width(0.4);
        content.move_to(tbl_x, ty - row_height);
        content.line_to(tbl_x + tbl_w, ty - row_height);
        content.stroke();
        ty -= row_height;
    }
    if block_rect("items_table").is_none() {
        y = ty;
    }

    // Totals block.
    if layout.show_totals_section {
        let (label_x, value_x, mut tot_y) = if let Some((tx, py, tw)) = block_rect("totals") {
            (tx, tx + tw, py - font)
        } else {
            (geo.right_pt() - 220.0, geo.right_pt(), y - font * 0.8)
        };
        let total_rows = vec![
            ("Subtotal", doc.subtotal),
            ("Diskon", doc.discount),
            ("Pajak", doc.tax),
            ("Total", doc.total),
        ];
        for (label, value) in total_rows {
            let bold = label == "Total";
            draw_text(content, bold, font, label_x, tot_y, label);
            let text = format_rupiah(value);
            draw_text(
                content,
                bold,
                font,
                value_x - measure(&text, font),
                tot_y,
                &text,
            );
            tot_y -= font * 1.35;
        }
        if block_rect("totals").is_none() {
            y = tot_y;
        }
    }

    // Notes + signatures + footer.
    let mut footer_y = geo.bottom_pt() + 10.0;
    if layout.block_layouts.is_empty() {
        let mut notes_y = y - font;
        for note in &doc.meta.notes {
            let resolved = resolve_placeholders(note, ctx);
            draw_text(
                content,
                false,
                font * 0.9,
                geo.left_pt(),
                notes_y,
                &resolved,
            );
            notes_y -= font * 1.2;
        }
    }
    if layout.show_signatures_section && !layout.signatures.is_empty() {
        let (sx, sy_bottom, sw, sig_h) = if let Some((bx, by_top, bw)) = block_rect("signatures") {
            let h = layout
                .block_layouts
                .get("signatures")
                .and_then(|b| b.height_mm)
                .map(mm_to_pt)
                .unwrap_or(56.0)
                .max(36.0);
            (bx, by_top - h, bw, h)
        } else {
            let cur = (geo.left_pt(), footer_y, geo.content_width_pt(), 46.0);
            footer_y += 46.0;
            cur
        };
        let slot = sw / layout.signatures.len() as f32;
        let line_y = sy_bottom + font * 1.6;
        let title_y = sy_bottom + sig_h - font;
        for (index, signature) in layout.signatures.iter().enumerate() {
            let x = sx + index as f32 * slot + slot / 2.0 - (slot * 0.35).min(60.0);
            let line_w = (slot * 0.7).min(120.0);
            let sig_title = resolve_placeholders(&signature.title, ctx);
            let sig_name = resolve_placeholders(&signature.name, ctx);
            draw_text(content, false, font, x, title_y, &sig_title);
            content.set_stroke_rgb(0.4, 0.4, 0.4);
            content.set_line_width(0.5);
            content.move_to(x, line_y);
            content.line_to(x + line_w, line_y);
            content.stroke();
            draw_text(content, false, font, x, line_y - font * 1.2, &sig_name);
        }
    }
    if let Some((fx, fy, _fw)) = block_rect("footer") {
        for (index, line) in layout.letter_head.footer_lines.iter().enumerate() {
            let resolved = resolve_placeholders(line, ctx);
            draw_text(
                content,
                false,
                font * 0.85,
                fx,
                fy - font - index as f32 * font,
                &resolved,
            );
        }
    } else {
        for (index, line) in layout.letter_head.footer_lines.iter().enumerate() {
            let resolved = resolve_placeholders(line, ctx);
            draw_text(
                content,
                false,
                font * 0.85,
                geo.left_pt(),
                footer_y + index as f32 * font,
                &resolved,
            );
        }
    }
    if layout.show_page_numbers {
        let text = format!("Halaman {} dari {}", page_index + 1, total_pages);
        draw_text(
            content,
            false,
            font * 0.85,
            geo.right_pt() - measure(&text, font * 0.85),
            geo.bottom_pt() + 2.0,
            &text,
        );
    }
}

/// Renders `doc` into a PDF byte stream using default document context.
pub fn render_pdf(doc: &PrintDocument, layout: &PrintLayoutSpec) -> Result<Vec<u8>, PrintError> {
    let ctx = TemplateContext::from_document(doc);
    render_pdf_with_context(doc, layout, &ctx)
}

/// Renders `doc` into a PDF byte stream with `{{placeholder}}` context and Word-like layers.
pub fn render_pdf_with_context(
    doc: &PrintDocument,
    layout: &PrintLayoutSpec,
    ctx: &TemplateContext,
) -> Result<Vec<u8>, PrintError> {
    let geo = PageGeometry::from_layout(layout)?;
    let accent = parse_hex_color(&layout.accent_hex).ok_or_else(|| {
        PrintError::InvalidLayout(format!("warna aksen '{}' tidak valid", layout.accent_hex))
    })?;

    let mut pdf = Pdf::new();
    let mut alloc = RefAlloc(3);
    let font_regular = alloc.next();
    let font_bold = alloc.next();

    let logo = match &layout.letter_head.logo {
        Some(bytes) => Some(embed_logo(&mut pdf, &mut alloc, bytes)?),
        None => None,
    };
    let mut canvas_images = std::collections::HashMap::new();
    let mut gs_refs: Vec<(String, Ref)> = Vec::new();
    let mut gs_names = std::collections::HashMap::new();
    for (idx, el) in layout.canvas_elements.iter().enumerate() {
        if el.kind == CanvasElementKind::Image
            && let Some(bytes) = el.decode_image_bytes()?
        {
            let embedded = embed_logo(&mut pdf, &mut alloc, &bytes)?;
            canvas_images.insert(el.id.clone(), (format!("CImg{idx}"), embedded));
        }
        if el.opacity < 0.999 {
            let gs_ref = alloc.next();
            let gs_name = format!("GS{idx}");
            pdf.ext_graphics(gs_ref)
                .non_stroking_alpha(el.opacity.clamp(0.0, 1.0))
                .stroking_alpha(el.opacity.clamp(0.0, 1.0));
            gs_refs.push((gs_name.clone(), gs_ref));
            gs_names.insert(el.id.clone(), gs_name);
        }
    }

    let behind_els: Vec<&CanvasElement> = layout
        .canvas_elements
        .iter()
        .filter(|e| e.layer == ElementLayer::BehindText)
        .collect();
    let front_els: Vec<&CanvasElement> = layout
        .canvas_elements
        .iter()
        .filter(|e| e.layer == ElementLayer::InFront)
        .collect();

    let pages = paginate(&doc.items, layout, &geo, logo.as_ref());
    let total_pages = pages.len();

    let catalog = Ref::new(1);
    let page_tree = Ref::new(2);
    pdf.catalog(catalog).pages(page_tree);
    pdf.type1_font(font_regular)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(font_bold)
        .base_font(Name(b"Helvetica-Bold"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));

    let mut page_refs = Vec::with_capacity(total_pages);
    for (index, items) in pages.iter().enumerate() {
        let page_id = alloc.next();
        let content_id = alloc.next();
        {
            let mut page = pdf.page(page_id);
            page.parent(page_tree)
                .media_box(Rect::new(0.0, 0.0, geo.width_pt, geo.height_pt));
            let mut resources = page.resources();
            {
                let mut fonts = resources.fonts();
                fonts.pair(Name(b"F1"), font_regular);
                fonts.pair(Name(b"F2"), font_bold);
            }
            if logo.is_some() || !canvas_images.is_empty() {
                let mut xobjs = resources.x_objects();
                if let Some(logo) = &logo {
                    xobjs.pair(Name(b"Logo"), logo.main);
                }
                for (name, img) in canvas_images.values() {
                    xobjs.pair(Name(name.as_bytes()), img.main);
                }
            }
            if !gs_refs.is_empty() {
                let mut gs = resources.ext_g_states();
                for (name, r) in &gs_refs {
                    gs.pair(Name(name.as_bytes()), *r);
                }
            }
        }
        let mut content = Content::new();
        draw_canvas_elements(
            &mut content,
            &geo,
            &behind_els,
            &canvas_images,
            &gs_names,
            ctx,
            index,
            accent,
        );
        draw_page(
            &mut content,
            &geo,
            layout,
            doc,
            ctx,
            items,
            index,
            total_pages,
            logo.as_ref(),
            accent,
        );
        draw_canvas_elements(
            &mut content,
            &geo,
            &front_els,
            &canvas_images,
            &gs_names,
            ctx,
            index,
            accent,
        );
        pdf.stream(content_id, &content.finish());
        page_refs.push(page_id);
    }

    pdf.pages(page_tree)
        .kids(page_refs)
        .count(total_pages as i32);
    Ok(pdf.finish())
}
