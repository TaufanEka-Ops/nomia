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

fn letter_layout(signatures: &[(&str, &str)]) -> PrintLayoutSpec {
    PrintLayoutSpec {
        signatures: signatures
            .iter()
            .map(|(title, name)| SignatureBlock {
                title: (*title).to_owned(),
                name: (*name).to_owned(),
            })
            .collect(),
        ..base(PaperSize::A4)
    }
}

/// Bukti Pembayaran / Payment Voucher (A4).
pub fn payment_voucher() -> PrintLayoutSpec {
    letter_layout(&[("Dibuat oleh", "Kasir"), ("Disetujui oleh", "Keuangan")])
}

/// Voucher Jurnal Umum (A4).
pub fn journal_voucher() -> PrintLayoutSpec {
    letter_layout(&[
        ("Dibuat oleh", "Akuntan"),
        ("Diperiksa oleh", "Kepala Akuntansi"),
    ])
}

/// Nota Kredit / Credit Note (A4).
pub fn credit_note() -> PrintLayoutSpec {
    letter_layout(&[
        ("Dibuat oleh", "Admin Penjualan"),
        ("Diterima oleh", "Pelanggan"),
    ])
}

/// Faktur Pembelian (A4).
pub fn purchase_invoice() -> PrintLayoutSpec {
    letter_layout(&[
        ("Disetujui oleh", "Manajer Pembelian"),
        ("Diterima oleh", "Pemasok"),
    ])
}

/// Pesanan Penjualan (A4).
pub fn sales_order() -> PrintLayoutSpec {
    letter_layout(&[
        ("Dibuat oleh", "Admin Penjualan"),
        ("Disetujui oleh", "Pelanggan"),
    ])
}

/// Penawaran Harga / Quotation (A4).
pub fn quotation() -> PrintLayoutSpec {
    letter_layout(&[
        ("Dibuat oleh", "Admin Penjualan"),
        ("Diterima oleh", "Pelanggan"),
    ])
}

/// Permintaan Penawaran / Request for Quotation (A4).
pub fn request_for_quotation() -> PrintLayoutSpec {
    letter_layout(&[("Dibuat oleh", "Manajer Pembelian")])
}

/// Daftar Ambil Barang / Pick List (A5).
pub fn pick_list() -> PrintLayoutSpec {
    PrintLayoutSpec {
        paper_size: PaperSize::A5,
        margins_mm: MarginsMm::uniform(10.0),
        columns: compact_columns(),
        signatures: vec![SignatureBlock {
            title: "Pengambil Barang".to_owned(),
            name: "Gudang".to_owned(),
        }],
        ..PrintLayoutSpec::default()
    }
}

/// Surat Tagihan / Dunning Letter (A4).
pub fn dunning_letter() -> PrintLayoutSpec {
    letter_layout(&[("Bagian Keuangan", "Admin Piutang")])
}

/// Konfirmasi Saldo Pelanggan/Pemasok (A4).
pub fn balance_confirmation() -> PrintLayoutSpec {
    letter_layout(&[
        ("Dibuat oleh", "Keuangan"),
        ("Dikonfirmasi oleh", "Pihak Terkait"),
    ])
}

/// Pernyataan Akun / Statement of Account (A4 tabular).
pub fn statement_of_account() -> PrintLayoutSpec {
    PrintLayoutSpec {
        columns: default_item_columns(),
        signatures: vec![SignatureBlock {
            title: "Bagian Keuangan".to_owned(),
            name: "Admin Piutang".to_owned(),
        }],
        show_page_numbers: true,
        ..base(PaperSize::A4)
    }
}

/// Pesanan Maklon / Subcontracting Order (A4).
pub fn subcontracting_order() -> PrintLayoutSpec {
    letter_layout(&[
        ("Disetujui oleh", "Manajer Produksi"),
        ("Diterima oleh", "Pemasok Maklon"),
    ])
}

/// Kartu Aset Tetap / Asset Card (A4).
pub fn asset_card() -> PrintLayoutSpec {
    letter_layout(&[
        ("Petugas Aset", "Bagian Umum"),
        ("Disetujui oleh", "Manajer Keuangan"),
    ])
}

/// Lembar Jam Kerja / Timesheet (A4 lanskap).
pub fn timesheet() -> PrintLayoutSpec {
    PrintLayoutSpec {
        orientation: Orientation::Landscape,
        columns: default_item_columns(),
        signatures: vec![
            SignatureBlock {
                title: "Karyawan".to_owned(),
                name: "Pemohon".to_owned(),
            },
            SignatureBlock {
                title: "Disetujui oleh".to_owned(),
                name: "Atasan Proyek".to_owned(),
            },
        ],
        ..base(PaperSize::A4)
    }
}

/// Kunjungan Pemeliharaan / Maintenance Visit (A5).
pub fn maintenance_visit() -> PrintLayoutSpec {
    PrintLayoutSpec {
        paper_size: PaperSize::A5,
        margins_mm: MarginsMm::uniform(10.0),
        columns: compact_columns(),
        signatures: vec![
            SignatureBlock {
                title: "Teknisi".to_owned(),
                name: "Layanan Pelanggan".to_owned(),
            },
            SignatureBlock {
                title: "Pelanggan".to_owned(),
                name: "Penerima".to_owned(),
            },
        ],
        ..PrintLayoutSpec::default()
    }
}

/// Kontrak / Contract (A4).
pub fn contract() -> PrintLayoutSpec {
    letter_layout(&[("Pihak Pertama", "Perusahaan"), ("Pihak Kedua", "Mitra")])
}

/// Resolves a Phase 3 operational document slug to its printable preset.
pub fn phase3_layout(slug: &str) -> Option<PrintLayoutSpec> {
    Some(match slug {
        "payment_entry" => payment_voucher(),
        "journal_entry" => journal_voucher(),
        "credit_note" => credit_note(),
        "purchase_invoice" => purchase_invoice(),
        "sales_order" => sales_order(),
        "quotation" => quotation(),
        "request_for_quotation" => request_for_quotation(),
        "pick_list" => pick_list(),
        "dunning" => dunning_letter(),
        "balance_confirmation" => balance_confirmation(),
        "statement_of_account" => statement_of_account(),
        "subcontracting_order" => subcontracting_order(),
        "asset" => asset_card(),
        "timesheet" => timesheet(),
        "maintenance_visit" | "maintenance_schedule" => maintenance_visit(),
        "contract" => contract(),
        _ => return None,
    })
}

/// Indonesian document title for a Phase 3 print slug.
pub fn phase3_title(slug: &str) -> Option<&'static str> {
    Some(match slug {
        "payment_entry" => "Bukti Pembayaran",
        "journal_entry" => "Voucher Jurnal Umum",
        "credit_note" => "Nota Kredit",
        "purchase_invoice" => "Faktur Pembelian",
        "sales_order" => "Pesanan Penjualan",
        "quotation" => "Penawaran Harga",
        "request_for_quotation" => "Permintaan Penawaran",
        "pick_list" => "Daftar Ambil Barang",
        "dunning" => "Surat Tagihan",
        "balance_confirmation" => "Konfirmasi Saldo",
        "statement_of_account" => "Pernyataan Akun",
        "subcontracting_order" => "Pesanan Maklon",
        "asset" => "Kartu Aset Tetap",
        "timesheet" => "Lembar Jam Kerja",
        "maintenance_visit" | "maintenance_schedule" => "Kunjungan Pemeliharaan",
        "contract" => "Kontrak",
        _ => return None,
    })
}
