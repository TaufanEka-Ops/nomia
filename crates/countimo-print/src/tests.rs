//! Unit tests for PDF/ESC-POS/XLSX/CSV/HTML rendering.

use std::io::Cursor;

use base64::Engine;
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use chrono::NaiveDate;
use countimo_types::{DimensionsMm, Money, PaperSize, Quantity};
use lopdf::Object;
use rust_decimal::Decimal;

use crate::PrintEngine;
use crate::image::{decode_image, rasterize_monochrome};
use crate::layout::mm_to_pt;
use crate::presets;
use crate::template::{TemplateContext, resolve_placeholders, standard_field_catalog};
use crate::types::{
    Align, CanvasElement, CanvasElementKind, DocumentMeta, ElementLayer, LetterHeadSpec, LineItem,
    MarginsMm, PrintDocument, PrintLayoutSpec, SheetCell, SheetData, SignatureBlock, TableColumn,
};

const ONE_PX_JPEG_BASE64: &str = "/9j/4AAQSkZJRgABAQEAYABgAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACf/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AKp//2Q==";

fn one_px_jpeg() -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(ONE_PX_JPEG_BASE64)
        .unwrap()
}

fn rgba_png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let mut pixels = Vec::new();
        for index in 0..width * height {
            pixels.extend_from_slice(&[30, 80, 60, if index % 2 == 0 { 255 } else { 0 }]);
        }
        writer.write_image_data(&pixels).unwrap();
    }
    out
}

fn sample_doc(items: usize) -> PrintDocument {
    let line = LineItem {
        description: "Kopi Arabika Premium 1 kg".to_owned(),
        qty: Quantity::new(Decimal::from(2)),
        uom: "kg".to_owned(),
        unit_price: Money::new(Decimal::from(125_000)),
        amount: Money::new(Decimal::from(250_000)),
    };
    PrintDocument {
        meta: DocumentMeta {
            title: "Faktur Penjualan".to_owned(),
            document_no: "SINV-2026-0001".to_owned(),
            date: NaiveDate::from_ymd_opt(2026, 12, 10),
            party_label: "Pelanggan".to_owned(),
            party_name: "Toko Sejahtera".to_owned(),
            notes: vec!["Pembayaran 14 hari".to_owned()],
        },
        items: vec![line; items],
        subtotal: Money::new(Decimal::from(250_000)),
        discount: Money::new(Decimal::ZERO),
        tax: Money::new(Decimal::from(27_500)),
        total: Money::new(Decimal::from(277_500)),
    }
}

fn sample_layout() -> PrintLayoutSpec {
    PrintLayoutSpec {
        letter_head: LetterHeadSpec {
            logo: Some(rgba_png(2, 2)),
            logo_width_mm: 20.0,
            logo_position: Align::Left,
            header_lines: vec!["PT Contoh Sejahtera".to_owned()],
            footer_lines: vec!["NPWP 01.234.567.8-901.000".to_owned()],
        },
        signatures: vec![SignatureBlock {
            title: "Dibuat oleh".to_owned(),
            name: "Admin".to_owned(),
        }],
        ..PrintLayoutSpec::default()
    }
}

fn sample_sheet() -> SheetData {
    SheetData {
        title: "Saldo Stok".to_owned(),
        headers: vec!["Item".to_owned(), "Qty".to_owned(), "Nilai".to_owned()],
        rows: vec![
            vec![
                SheetCell::Text("Kopi, Arabika".to_owned()),
                SheetCell::Number(Decimal::from(2)),
                SheetCell::Number(Decimal::from(250_000)),
            ],
            vec![
                SheetCell::Text("Gula \"Premium\"".to_owned()),
                SheetCell::Number(Decimal::from(10)),
                SheetCell::Number(Decimal::from(125_000)),
            ],
        ],
        totals: Some(vec![
            SheetCell::Text("TOTAL".to_owned()),
            SheetCell::Number(Decimal::from(12)),
            SheetCell::Number(Decimal::from(375_000)),
        ]),
    }
}

fn media_box(pdf: &[u8]) -> Vec<(f32, f32)> {
    let doc = lopdf::Document::load_mem(pdf).unwrap();
    let mut sizes = Vec::new();
    for page_id in doc.get_pages().values() {
        let page = doc.get_object(*page_id).unwrap().as_dict().unwrap();
        let media = page.get(b"MediaBox").unwrap().as_array().unwrap();
        let value = |index: usize| match &media[index] {
            Object::Real(number) => *number,
            Object::Integer(number) => *number as f32,
            other => panic!("unexpected MediaBox value {other:?}"),
        };
        sizes.push((value(2), value(3)));
    }
    sizes
}

#[test]
fn rupiah_and_quantity_use_decimal_formatting() {
    assert_eq!(
        crate::format::format_rupiah(Money::new(Decimal::from(1_234_567))),
        "Rp 1.234.567,00"
    );
    assert_eq!(
        crate::format::format_rupiah(Money::new(Decimal::new(-123_456_789, 2))),
        "-Rp 1.234.567,89"
    );
    assert_eq!(
        crate::format::format_quantity(Quantity::new(Decimal::new(2500, 3))),
        "2.5"
    );
}

#[test]
fn layout_validation_rejects_bad_inputs() {
    let layout = PrintLayoutSpec {
        accent_hex: "hijau".to_owned(),
        ..PrintLayoutSpec::default()
    };
    assert!(layout.validate().is_err());

    let mut columns = vec![TableColumn::new("A", "description", 100.0, Align::Left)];
    columns[0].visible = false;
    let layout = PrintLayoutSpec {
        columns,
        ..PrintLayoutSpec::default()
    };
    assert!(layout.validate().is_err());

    let layout = PrintLayoutSpec {
        letter_head: LetterHeadSpec {
            logo: Some(vec![0u8; 2 * 1024 * 1024 + 1]),
            ..LetterHeadSpec::default()
        },
        ..PrintLayoutSpec::default()
    };
    assert!(layout.validate().is_err());

    let layout = PrintLayoutSpec {
        letter_head: LetterHeadSpec {
            logo: Some(b"not an image".to_vec()),
            ..LetterHeadSpec::default()
        },
        ..PrintLayoutSpec::default()
    };
    assert!(layout.validate().is_err());
}

#[test]
fn pdf_uses_paper_size_and_paginates() {
    let engine = PrintEngine;
    let layout = PrintLayoutSpec::default();
    let pdf = engine.render_pdf(&sample_doc(80), &layout).unwrap();
    let sizes = media_box(&pdf);
    assert!(
        sizes.len() > 1,
        "80 baris harus terbagi ke beberapa halaman"
    );
    for (width, height) in sizes {
        assert!((width - mm_to_pt(210.0)).abs() < 0.5);
        assert!((height - mm_to_pt(297.0)).abs() < 0.5);
    }
}

#[test]
fn pdf_honors_f4_custom_and_landscape() {
    let engine = PrintEngine;
    let layout = PrintLayoutSpec {
        paper_size: PaperSize::F4,
        ..PrintLayoutSpec::default()
    };
    let pdf = engine.render_pdf(&sample_doc(1), &layout).unwrap();
    let (width, height) = media_box(&pdf)[0];
    assert!((width - mm_to_pt(215.0)).abs() < 0.5);
    assert!((height - mm_to_pt(330.0)).abs() < 0.5);

    let layout = PrintLayoutSpec {
        paper_size: PaperSize::Custom(DimensionsMm::new(105.0, 148.0)),
        ..PrintLayoutSpec::default()
    };
    let pdf = engine.render_pdf(&sample_doc(1), &layout).unwrap();
    let (width, height) = media_box(&pdf)[0];
    assert!((width - mm_to_pt(105.0)).abs() < 0.5);
    assert!((height - mm_to_pt(148.0)).abs() < 0.5);

    let layout = PrintLayoutSpec {
        orientation: crate::types::Orientation::Landscape,
        ..PrintLayoutSpec::default()
    };
    let pdf = engine.render_pdf(&sample_doc(1), &layout).unwrap();
    let (width, height) = media_box(&pdf)[0];
    assert!((width - mm_to_pt(297.0)).abs() < 0.5);
    assert!((height - mm_to_pt(210.0)).abs() < 0.5);
}

fn image_objects(pdf: &[u8]) -> Vec<lopdf::Dictionary> {
    let doc = lopdf::Document::load_mem(pdf).unwrap();
    doc.objects
        .values()
        .filter_map(|object| match object {
            Object::Stream(stream)
                if stream.dict.get(b"Subtype").ok() == Some(&Object::Name(b"Image".to_vec())) =>
            {
                Some(stream.dict.clone())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn pdf_embeds_png_logo_with_soft_mask() {
    let engine = PrintEngine;
    let pdf = engine.render_pdf(&sample_doc(1), &sample_layout()).unwrap();
    let images = image_objects(&pdf);
    assert!(!images.is_empty(), "PNG logo harus menjadi XObject");
    assert!(
        images.iter().any(|dict| dict.get(b"SMask").is_ok()),
        "PNG RGBA harus menghasilkan SMask alpha"
    );
}

#[test]
fn pdf_embeds_jpeg_logo_with_dct_decode() {
    let engine = PrintEngine;
    let layout = PrintLayoutSpec {
        letter_head: LetterHeadSpec {
            logo: Some(one_px_jpeg()),
            ..LetterHeadSpec::default()
        },
        ..PrintLayoutSpec::default()
    };
    let pdf = engine.render_pdf(&sample_doc(1), &layout).unwrap();
    let images = image_objects(&pdf);
    assert_eq!(images.len(), 1);
    assert_eq!(
        images[0].get(b"Filter").unwrap(),
        &Object::Name(b"DCTDecode".to_vec())
    );
}

fn escpos_text(bytes: &[u8]) -> String {
    let mut text = String::from_utf8_lossy(bytes).to_string();
    for command in [
        "\x1b@",
        "\x1ba\x00",
        "\x1ba\x01",
        "\x1bE\x01",
        "\x1bE\x00",
        "\x1bd\x03",
        "\x1dV\x42\x00",
    ] {
        text = text.replace(command, "");
    }
    text
}

#[test]
fn escpos_uses_columns_cut_and_raster_logo() {
    let engine = PrintEngine;
    let layout = presets::pos_receipt_58();
    let bytes = engine.render_escpos(&sample_doc(2), &layout).unwrap();
    assert!(bytes.starts_with(b"\x1b@"));
    assert!(bytes.windows(5).any(|window| window == b"TOTAL"));
    assert!(bytes.windows(2).any(|window| window == b"\x1dV"));
    for line in escpos_text(&bytes).lines() {
        assert!(line.chars().count() <= 32, "baris > 32 kolom: {line}");
    }

    let mut layout = presets::pos_receipt_80();
    layout.letter_head.logo = Some(rgba_png(8, 8));
    let bytes = engine.render_escpos(&sample_doc(1), &layout).unwrap();
    assert!(bytes.windows(4).any(|window| window == b"\x1dv0\x00"));

    let bytes = engine
        .render_escpos(&sample_doc(1), &presets::pos_receipt_80())
        .unwrap();
    for line in escpos_text(&bytes).lines() {
        assert!(line.chars().count() <= 48, "baris > 48 kolom: {line}");
    }
}

#[test]
fn escpos_rejects_non_thermal_paper() {
    let engine = PrintEngine;
    let err = engine
        .render_escpos(&sample_doc(1), &PrintLayoutSpec::default())
        .unwrap_err();
    assert!(matches!(err, crate::PrintError::UnsupportedPaper(_)));
}

#[test]
fn rasterizer_thresholds_and_scales() {
    let image = decode_image(&rgba_png(4, 4)).unwrap();
    let raster = rasterize_monochrome(&image, 2).unwrap();
    assert_eq!(raster.width, 2);
    assert_eq!(raster.height, 2);
    assert_eq!(raster.data.len(), raster.bytes_per_row() * 2);
    assert!(raster.data.iter().any(|byte| *byte != 0));
}

#[test]
fn xlsx_roundtrips_through_calamine() {
    let engine = PrintEngine;
    let bytes = engine.render_xlsx(&sample_sheet(), "#2F5D50").unwrap();
    let mut workbook: Xlsx<Cursor<Vec<u8>>> = open_workbook_from_rs(Cursor::new(bytes)).unwrap();
    let range = workbook.worksheet_range_at(0).unwrap().unwrap();
    assert_eq!(range.get((0, 0)), Some(&Data::String("Item".to_owned())));
    assert_eq!(range.get((1, 2)), Some(&Data::Float(250_000.0)));
    assert_eq!(range.get((3, 0)), Some(&Data::String("TOTAL".to_owned())));
    assert_eq!(range.get((3, 2)), Some(&Data::Float(375_000.0)));
}

#[test]
fn csv_quotes_and_escapes() {
    let csv = PrintEngine.render_csv(&sample_sheet());
    assert!(csv.starts_with("Item,Qty,Nilai\n"));
    assert!(csv.contains("\"Kopi, Arabika\""));
    assert!(csv.contains("\"Gula \"\"Premium\"\"\""));
    assert!(csv.contains("TOTAL,12,375000"));
}

#[test]
fn html_preview_uses_page_size_and_escapes_xss() {
    let mut doc = sample_doc(1);
    doc.meta.party_name = "<script>alert('x')</script>".to_owned();
    let html = PrintEngine
        .render_html_preview(&doc, &sample_layout())
        .unwrap();
    assert!(html.contains("@page { size: 210mm 297mm; margin: 0; }"));
    assert!(html.contains("padding:12mm 12mm 12mm 12mm;"));
    assert!(html.contains("&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;"));
    assert!(!html.contains("<script>alert"));
    assert!(html.contains("data:image/png;base64,"));
}

#[test]
fn presets_cover_required_documents() {
    let layouts = [
        presets::sales_invoice(),
        presets::delivery_note(),
        presets::purchase_order(),
        presets::work_order_slip(),
        presets::tax_invoice(),
        presets::pos_receipt_58(),
        presets::pos_receipt_80(),
        presets::tabular_report(),
    ];
    for layout in layouts {
        layout.validate().unwrap();
    }
    let _ = MarginsMm::uniform(10.0);
}

#[test]
fn phase3_operational_presets_validate_and_render() {
    let slugs = [
        "payment_entry",
        "journal_entry",
        "credit_note",
        "purchase_invoice",
        "sales_order",
        "quotation",
        "request_for_quotation",
        "pick_list",
        "dunning",
        "balance_confirmation",
        "statement_of_account",
        "subcontracting_order",
        "asset",
        "timesheet",
        "maintenance_visit",
        "maintenance_schedule",
        "contract",
    ];
    let engine = PrintEngine;
    let doc = sample_doc(2);
    for slug in slugs {
        let layout = presets::phase3_layout(slug)
            .unwrap_or_else(|| panic!("preset Fase 3 '{slug}' harus tersedia"));
        assert!(
            presets::phase3_title(slug).is_some(),
            "judul cetak '{slug}' harus tersedia"
        );
        layout.validate().unwrap();
        let pdf = engine.render_pdf(&doc, &layout).unwrap();
        assert!(pdf.starts_with(b"%PDF"), "PDF '{slug}' harus valid");
        let html = engine.render_html_preview(&doc, &layout).unwrap();
        assert!(html.contains("<html"), "HTML '{slug}' harus valid");
        assert!(
            html.contains("Kopi Arabika Premium"),
            "HTML '{slug}' harus memuat item"
        );
    }
    assert!(presets::phase3_layout("slug_tidak_dikenal").is_none());
}

#[test]
fn template_placeholders_resolve_safely_without_recursion() {
    let doc = sample_doc(1);
    let mut ctx = TemplateContext::from_document(&doc);
    ctx.set("company.name", "PT <b>Aman</b> {{doc.no}}");
    ctx.set("user.name", "Budi Santoso");
    let out = resolve_placeholders(
        "Perusahaan: {{company.name}} | Oleh: {{user.name}} | Typo: {{unknown.field}}",
        &ctx,
    );
    assert_eq!(
        out,
        "Perusahaan: PT <b>Aman</b> {{doc.no}} | Oleh: Budi Santoso | Typo: {{unknown.field}}"
    );
    assert!(!standard_field_catalog().is_empty());
}

#[test]
fn html_and_pdf_render_canvas_layers_and_placeholders() {
    let doc = sample_doc(2);
    let mut ctx = TemplateContext::from_document(&doc);
    ctx.set("company.name", "PT Maju Bersama");
    ctx.set("user.name", "Rina Wijaya");
    let mut layout = sample_layout();
    layout.custom_title = Some("FAKTUR B2B — {{company.name}}".to_owned());
    layout.letter_head.header_lines = vec!["Dicetak oleh {{user.name}}".to_owned()];
    layout.canvas_elements = vec![
        CanvasElement {
            id: "wm-1".to_owned(),
            kind: CanvasElementKind::Text,
            layer: ElementLayer::BehindText,
            x_mm: 20.0,
            y_mm: 100.0,
            width_mm: 170.0,
            height_mm: 40.0,
            opacity: 0.2,
            rotation_deg: -30.0,
            text: Some("DRAFT {{doc.no}}".to_owned()),
            subtext: None,
            checked: false,
            font_size_pt: Some(42.0),
            bold: true,
            align: Align::Center,
            color_hex: Some("#CC0000".to_owned()),
            fill_hex: None,
            border_width_mm: None,
            image_base64: None,
            repeat_on_all_pages: true,
        },
        CanvasElement {
            id: "stamp-1".to_owned(),
            kind: CanvasElementKind::Image,
            layer: ElementLayer::InFront,
            x_mm: 140.0,
            y_mm: 220.0,
            width_mm: 30.0,
            height_mm: 30.0,
            opacity: 0.85,
            rotation_deg: 5.0,
            text: None,
            subtext: None,
            checked: false,
            font_size_pt: None,
            bold: false,
            align: Align::Center,
            color_hex: None,
            fill_hex: None,
            border_width_mm: None,
            image_base64: Some(base64::engine::general_purpose::STANDARD.encode(rgba_png(4, 4))),
            repeat_on_all_pages: false,
        },
    ];
    layout.validate().unwrap();

    let html = PrintEngine
        .render_html_preview_with_context(&doc, &layout, &ctx)
        .unwrap();
    assert!(html.contains("FAKTUR B2B — PT Maju Bersama"));
    assert!(html.contains("Dicetak oleh Rina Wijaya"));
    assert!(html.contains("z-index:0;"));
    assert!(html.contains("z-index:2;"));
    assert!(html.contains("rotate(-30deg)"));
    assert!(html.contains("opacity:0.2"));
    assert!(html.contains(&format!("DRAFT {}", doc.meta.document_no)));

    let pdf = PrintEngine
        .render_pdf_with_context(&doc, &layout, &ctx)
        .unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    let pdf_text = String::from_utf8_lossy(&pdf);
    assert!(pdf_text.contains("/ExtGState"));
    assert!(pdf_text.contains("/GS0"));

    // Invalid opacity rejected
    let mut bad = layout;
    bad.canvas_elements[0].opacity = 1.5;
    assert!(bad.validate().is_err());
}

#[test]
fn html_and_pdf_honor_core_block_layouts() {
    let doc = sample_doc(1);
    let mut layout = sample_layout();
    layout.block_layouts.insert(
        "title".to_owned(),
        crate::BlockBoxMm {
            x_mm: 25.0,
            y_mm: 48.0,
            width_mm: 120.0,
            height_mm: Some(14.0),
        },
    );
    layout.validate().unwrap();
    let html = PrintEngine.render_html_preview(&doc, &layout).unwrap();
    assert!(html.contains("data-block=\"title\""));
    assert!(html.contains("left:25mm;top:48mm;width:120mm;height:14mm;"));
    // Untouched blocks must also receive explicit non-overlapping absolute positions.
    assert!(html.contains("data-block=\"items_table\" style=\"position:absolute;"));
    let pdf = PrintEngine.render_pdf(&doc, &layout).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn html_preview_uses_plan_core_defaults_and_does_not_clip_abs_blocks() {
    let doc = sample_doc(1);
    let mut layout = sample_layout();
    layout.block_layouts.insert(
        "title".to_owned(),
        crate::BlockBoxMm {
            x_mm: 25.0,
            y_mm: 48.0,
            width_mm: 120.0,
            height_mm: Some(14.0),
        },
    );
    let html = PrintEngine.render_html_preview(&doc, &layout).unwrap();
    assert!(html.contains(".page{position:relative;width:210mm;min-height:297mm;margin:0 auto;background:#fff;overflow:visible;"));
    assert!(html.contains(
        "data-block=\"header\" style=\"position:absolute;left:12mm;top:12mm;width:186mm;height:22mm;"
    ));
    assert!(html.contains(
        "data-block=\"meta\" style=\"position:absolute;left:12mm;top:52mm;width:186mm;height:20mm;"
    ));
    assert!(html.contains(
        "data-block=\"items_table\" style=\"position:absolute;left:12mm;top:76mm;width:186mm;height:60mm;"
    ));
    assert!(html.contains(
        "data-block=\"totals\" style=\"position:absolute;left:116mm;top:140mm;width:82mm;height:28mm;"
    ));
    assert!(html.contains(
        "data-block=\"signatures\" style=\"position:absolute;left:12mm;top:176mm;width:186mm;height:30mm;"
    ));
    assert!(html.contains(
        "data-block=\"footer\" style=\"position:absolute;left:12mm;top:279mm;width:186mm;height:10mm;"
    ));
}

#[test]
fn html_and_pdf_render_textbox_checkbox_and_signature_box() {
    let doc = sample_doc(1);
    let mut layout = sample_layout();
    layout.canvas_elements = vec![
        CanvasElement {
            id: "tb-1".to_owned(),
            kind: CanvasElementKind::Textbox,
            layer: ElementLayer::InFront,
            x_mm: 14.0,
            y_mm: 150.0,
            width_mm: 70.0,
            height_mm: 18.0,
            opacity: 1.0,
            rotation_deg: 0.0,
            text: Some("No. Polisi".to_owned()),
            subtext: Some("B 1234 XYZ".to_owned()),
            checked: false,
            font_size_pt: Some(9.5),
            bold: false,
            align: Align::Left,
            color_hex: Some("#1C1C1C".to_owned()),
            fill_hex: None,
            border_width_mm: None,
            image_base64: None,
            repeat_on_all_pages: false,
        },
        CanvasElement {
            id: "chk-1".to_owned(),
            kind: CanvasElementKind::Checkbox,
            layer: ElementLayer::InFront,
            x_mm: 14.0,
            y_mm: 174.0,
            width_mm: 45.0,
            height_mm: 8.0,
            opacity: 1.0,
            rotation_deg: 0.0,
            text: Some("QC Lolos".to_owned()),
            subtext: None,
            checked: true,
            font_size_pt: Some(9.5),
            bold: true,
            align: Align::Left,
            color_hex: Some("#1C1C1C".to_owned()),
            fill_hex: None,
            border_width_mm: None,
            image_base64: None,
            repeat_on_all_pages: false,
        },
        CanvasElement {
            id: "sig-1".to_owned(),
            kind: CanvasElementKind::SignatureBox,
            layer: ElementLayer::InFront,
            x_mm: 14.0,
            y_mm: 210.0,
            width_mm: 42.0,
            height_mm: 28.0,
            opacity: 1.0,
            rotation_deg: 0.0,
            text: Some("Admin Accounting".to_owned()),
            subtext: Some("Siti Rahma".to_owned()),
            checked: false,
            font_size_pt: Some(9.0),
            bold: true,
            align: Align::Center,
            color_hex: Some("#1C1C1C".to_owned()),
            fill_hex: None,
            border_width_mm: None,
            image_base64: None,
            repeat_on_all_pages: false,
        },
    ];
    layout.validate().unwrap();
    let html = PrintEngine.render_html_preview(&doc, &layout).unwrap();
    assert!(html.contains("No. Polisi"));
    assert!(html.contains("B 1234 XYZ"));
    assert!(html.contains("QC Lolos"));
    assert!(html.contains("Admin Accounting"));
    assert!(html.contains("Siti Rahma"));
    let pdf = PrintEngine.render_pdf(&doc, &layout).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}
