//! Ready-to-clone Indonesian document presets.

use countimo_types::PaperSize;

use crate::types::{
    Align, LetterHeadSpec, MarginsMm, Orientation, PrintLayoutSpec, SignatureBlock, TableColumn,
    default_item_columns,
};

fn base(paper: PaperSize) -> PrintLayoutSpec {
    PrintLayoutSpec {
        paper_size: paper,
        margins_mm: MarginsMm::new(14.0, 12.0, 14.0, 12.0),
        ..PrintLayoutSpec::default()
    }
}

fn compact_columns() -> Vec<TableColumn> {
    vec![
        TableColumn::new("Item", "description", 58.0, Align::Left),
        TableColumn::new("Qty", "qty", 14.0, Align::Right),
        TableColumn::new("Jumlah", "amount", 28.0, Align::Right),
    ]
}

/// Faktur Penjualan (A4).
pub fn sales_invoice() -> PrintLayoutSpec {
    PrintLayoutSpec {
        signatures: vec![
            SignatureBlock {
                title: "Dibuat oleh".to_owned(),
                name: "Admin Penjualan".to_owned(),
            },
            SignatureBlock {
                title: "Diterima oleh".to_owned(),
                name: "Pelanggan".to_owned(),
            },
        ],
        ..base(PaperSize::A4)
    }
}

/// Surat Jalan (A4).
pub fn delivery_note() -> PrintLayoutSpec {
    PrintLayoutSpec {
        columns: default_item_columns(),
        signatures: vec![SignatureBlock {
            title: "Pengirim".to_owned(),
            name: "Gudang".to_owned(),
        }],
        ..base(PaperSize::A4)
    }
}

/// Pesanan Pembelian (A4).
pub fn purchase_order() -> PrintLayoutSpec {
    PrintLayoutSpec {
        signatures: vec![SignatureBlock {
            title: "Disetujui oleh".to_owned(),
            name: "Manajer Pembelian".to_owned(),
        }],
        ..base(PaperSize::A4)
    }
}

/// Slip Work Order (A5).
pub fn work_order_slip() -> PrintLayoutSpec {
    PrintLayoutSpec {
        paper_size: PaperSize::A5,
        margins_mm: MarginsMm::uniform(10.0),
        columns: compact_columns(),
        signatures: vec![SignatureBlock {
            title: "Operator".to_owned(),
            name: "Produksi".to_owned(),
        }],
        ..PrintLayoutSpec::default()
    }
}

/// Faktur Pajak (A4, lanskap).
pub fn tax_invoice() -> PrintLayoutSpec {
    PrintLayoutSpec {
        orientation: Orientation::Landscape,
        signatures: vec![SignatureBlock {
            title: "Penandatangan".to_owned(),
            name: "PKP".to_owned(),
        }],
        ..base(PaperSize::A4)
    }
}

fn receipt(paper: PaperSize) -> PrintLayoutSpec {
    PrintLayoutSpec {
        paper_size: paper,
        margins_mm: MarginsMm::new(3.0, 3.0, 4.0, 3.0),
        letter_head: LetterHeadSpec {
            logo: None,
            logo_width_mm: 16.0,
            logo_position: Align::Center,
            header_lines: Vec::new(),
            footer_lines: vec!["Terima kasih atas kunjungan Anda".to_owned()],
        },
        columns: compact_columns(),
        font_size_pt: 8.0,
        show_page_numbers: false,
        signatures: Vec::new(),
        ..PrintLayoutSpec::default()
    }
}

/// Struk kasir POS 58 mm (32 kolom).
pub fn pos_receipt_58() -> PrintLayoutSpec {
    receipt(PaperSize::Thermal58)
}

/// Struk kasir POS 80 mm (48 kolom).
pub fn pos_receipt_80() -> PrintLayoutSpec {
    receipt(PaperSize::Thermal80)
}

/// Laporan tabular (A4).
pub fn tabular_report() -> PrintLayoutSpec {
    PrintLayoutSpec {
        columns: default_item_columns(),
        show_page_numbers: true,
        ..base(PaperSize::A4)
    }
}
