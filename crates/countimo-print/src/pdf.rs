//! PDF renderer using `pdf-writer` with millimeter-aware page geometry.

use std::io::Write;

use pdf_writer::{Content, Filter, Name, Pdf, Rect, Ref, Str as PdfStr};

use crate::error::PrintError;
use crate::format::{ascii_safe, format_quantity, format_rupiah, parse_hex_color, truncate_chars};
use crate::image::{LogoFormat, PixelData, decode_image, detect_logo_format};
use crate::layout::{PageGeometry, mm_to_pt};
use crate::types::{Align, LineItem, PrintDocument, PrintLayoutSpec};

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
    logo: Option<&EmbeddedLogo>,
    y: &mut f32,
) {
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
        draw_text(content, true, font * 1.1, text_x, line_y, line);
        line_y -= font * 1.4;
    }
    *y -= logo_h.max(font * 1.4 * layout.letter_head.header_lines.len() as f32) + 8.0;
}

#[allow(clippy::too_many_arguments)]
fn draw_page(
    content: &mut Content,
    geo: &PageGeometry,
    layout: &PrintLayoutSpec,
    doc: &PrintDocument,
    items: &[&LineItem],
    page_index: usize,
    total_pages: usize,
    logo: Option<&EmbeddedLogo>,
    accent: (u8, u8, u8),
) {
    let font = layout.font_size_pt;
    let mut y = geo.top_pt();
    draw_letterhead(content, geo, layout, logo, &mut y);

    let accent_f = (
        f32::from(accent.0) / 255.0,
        f32::from(accent.1) / 255.0,
        f32::from(accent.2) / 255.0,
    );
    content.set_fill_rgb(accent_f.0, accent_f.1, accent_f.2);
    content.rect(geo.left_pt(), y - 1.5, geo.content_width_pt(), 1.5);
    content.fill_nonzero();

    let title = &doc.meta.title;
    draw_text(
        content,
        true,
        font * 1.6,
        aligned_x(
            geo.left_pt(),
            geo.content_width_pt(),
            font * 1.6,
            title,
            Align::Center,
        ),
        y - font * 1.8,
        title,
    );
    y -= font * 2.2;
    let mut meta_lines = vec![format!("No. {}", doc.meta.document_no)];
    if let Some(date) = doc.meta.date {
        meta_lines.push(format!("Tanggal: {}", date.format("%d-%m-%Y")));
    }
    if !doc.meta.party_name.is_empty() {
        meta_lines.push(format!("{}: {}", doc.meta.party_label, doc.meta.party_name));
    }
    for line in meta_lines {
        draw_text(content, false, font, geo.left_pt(), y, &line);
        y -= font * 1.35;
    }
    y -= font * 0.8;

    let visible: Vec<_> = layout
        .columns
        .iter()
        .filter(|column| column.visible)
        .collect();
    let total_pct: f32 = visible.iter().map(|column| column.width_pct).sum();
    let total_pct = if total_pct <= 0.0 { 100.0 } else { total_pct };
    let widths: Vec<f32> = visible
        .iter()
        .map(|column| geo.content_width_pt() * column.width_pct / total_pct)
        .collect();

    let row_height = font * 1.5 + 2.0;
    content.set_fill_rgb(accent_f.0, accent_f.1, accent_f.2);
    content.rect(
        geo.left_pt(),
        y - row_height,
        geo.content_width_pt(),
        row_height,
    );
    content.fill_nonzero();
    let mut x = geo.left_pt();
    for (column, width) in visible.iter().zip(&widths) {
        let label = truncate_chars(&column.label, ((*width / (font * 0.5)) as usize).max(1));
        draw_text(
            content,
            true,
            font,
            aligned_x(x, *width, font, &label, column.align),
            y - font * 1.1,
            &label,
        );
        x += width;
    }
    y -= row_height;

    for (index, item) in items.iter().enumerate() {
        if index % 2 == 1 {
            content.set_fill_rgb(0.96, 0.96, 0.96);
            content.rect(
                geo.left_pt(),
                y - row_height,
                geo.content_width_pt(),
                row_height,
            );
            content.fill_nonzero();
        }
        let mut x = geo.left_pt();
        for (column, width) in visible.iter().zip(&widths) {
            let raw = cell_text(item, &column.label_id);
            let text = truncate_chars(&raw, ((*width / (font * 0.5)) as usize).max(1));
            draw_text(
                content,
                false,
                font,
                aligned_x(x, *width, font, &text, column.align),
                y - font * 1.1,
                &text,
            );
            x += width;
        }
        content.set_stroke_rgb(0.85, 0.85, 0.85);
        content.set_line_width(0.4);
        content.move_to(geo.left_pt(), y - row_height);
        content.line_to(geo.right_pt(), y - row_height);
        content.stroke();
        y -= row_height;
    }

    // Totals block.
    let label_x = geo.right_pt() - 220.0;
    let value_x = geo.right_pt();
    y -= font * 0.8;
    let mut total_rows = vec![
        ("Subtotal", doc.subtotal),
        ("Diskon", doc.discount),
        ("Pajak", doc.tax),
    ];
    total_rows.push(("Total", doc.total));
    for (label, value) in total_rows {
        let bold = label == "Total";
        draw_text(content, bold, font, label_x, y, label);
        let text = format_rupiah(value);
        draw_text(
            content,
            bold,
            font,
            value_x - measure(&text, font),
            y,
            &text,
        );
        y -= font * 1.35;
    }

    // Notes + signatures + footer.
    let mut footer_y = geo.bottom_pt() + 10.0;
    let mut notes_y = y - font;
    for note in &doc.meta.notes {
        draw_text(content, false, font * 0.9, geo.left_pt(), notes_y, note);
        notes_y -= font * 1.2;
    }
    if !layout.signatures.is_empty() {
        let slot = geo.content_width_pt() / layout.signatures.len() as f32;
        for (index, signature) in layout.signatures.iter().enumerate() {
            let x = geo.left_pt() + index as f32 * slot + slot / 2.0 - 60.0;
            draw_text(content, false, font, x, footer_y + 34.0, &signature.title);
            content.set_stroke_rgb(0.4, 0.4, 0.4);
            content.set_line_width(0.5);
            content.move_to(x, footer_y + 30.0);
            content.line_to(x + 120.0, footer_y + 30.0);
            content.stroke();
            draw_text(content, false, font, x, footer_y + 16.0, &signature.name);
        }
        footer_y += 46.0;
    }
    for (index, line) in layout.letter_head.footer_lines.iter().enumerate() {
        draw_text(
            content,
            false,
            font * 0.85,
            geo.left_pt(),
            footer_y + index as f32 * font,
            line,
        );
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

/// Renders `doc` into a PDF byte stream.
pub fn render_pdf(doc: &PrintDocument, layout: &PrintLayoutSpec) -> Result<Vec<u8>, PrintError> {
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
            if let Some(logo) = &logo {
                resources.x_objects().pair(Name(b"Logo"), logo.main);
            }
        }
        let mut content = Content::new();
        draw_page(
            &mut content,
            &geo,
            layout,
            doc,
            items,
            index,
            total_pages,
            logo.as_ref(),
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
