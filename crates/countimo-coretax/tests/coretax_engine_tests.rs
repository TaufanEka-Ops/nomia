use std::str::FromStr;

use chrono::NaiveDate;
use countimo_coretax::{
    BatchValidationReport, BuyerDocumentType, CoreTaxBatch, CoreTaxBatchInvoice, CoreTaxBatchLine,
    CoreTaxEngine, CoreTaxError, CoreTaxInvoiceLineInput, CoreTaxInvoiceTaxInput, CoreTaxRounding,
    CoreTaxSchemaVersion, CoreTaxStatus, CoreTaxTaxConfig, GoodsServiceOpt,
    NonDppNilaiLainOtherBasePolicy, NsfpAllocationCandidate, NsfpAllocationPolicy,
    NsfpCustomerFilter, NsfpPoolEntry, NsfpSkipReason, TaxInvoiceNumberStatus, TaxInvoiceOpt,
    ValidationIssueCode, VatOutputStatus, compose_nitku_22, normalize_npwp_16,
};
use countimo_types::{CountimoError, DocStatus, TaxTransactionCode};
use proptest::prelude::*;
use rust_decimal::Decimal;

fn dec(s: &str) -> Decimal {
    s.parse::<Decimal>().expect("valid decimal literal")
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sample_line_input(
    qty: Decimal,
    unit_price: Decimal,
    discount: Decimal,
) -> CoreTaxInvoiceLineInput {
    CoreTaxInvoiceLineInput {
        line_no: 1,
        item_code: "ITEM-001".to_owned(),
        item_name: "Layanan Konsultasi".to_owned(),
        opt: GoodsServiceOpt::Services,
        goods_service_code: "000000".to_owned(),
        unit_code: "UM.0033".to_owned(),
        qty,
        unit_price,
        discount,
        vat_rate: None,
        stlg_rate: Decimal::ZERO,
        price_includes_vat: false,
    }
}

fn sample_valid_batch_invoice() -> CoreTaxBatchInvoice {
    let line = CoreTaxBatchLine {
        opt: GoodsServiceOpt::Goods,
        code: "000000".to_owned(),
        name: "Produk Contoh".to_owned(),
        unit_code: "UM.0018".to_owned(),
        price: dec("1000000"),
        qty: dec("1"),
        total_discount: dec("0"),
        tax_base: dec("1000000"),
        other_tax_base: dec("916666.67"),
        vat_rate: dec("12"),
        vat: dec("110000.00"),
        stlg_rate: dec("0"),
        stlg: dec("0"),
    };
    CoreTaxBatchInvoice {
        invoice_id: "ACC-SINV-2026-00001".to_owned(),
        tax_invoice_number: Some("0400260000000001".to_owned()),
        tax_invoice_date: d(2026, 12, 8),
        tax_invoice_opt: TaxInvoiceOpt::Normal,
        is_replacement: false,
        transaction_code: TaxTransactionCode::Code04,
        add_info: None,
        custom_doc: None,
        custom_doc_month_year: None,
        ref_desc: Some("ACC-SINV-2026-00001".to_owned()),
        facility_stamp: None,
        seller_idtku: "0123456789012345000000".to_owned(),
        buyer_tin: "9876543210987654".to_owned(),
        buyer_document: BuyerDocumentType::Tin,
        buyer_country: "IDN".to_owned(),
        buyer_document_number: None,
        buyer_name: "PT Pelanggan Nusantara".to_owned(),
        buyer_address: "Jl. Jenderal Sudirman Kav. 1".to_owned(),
        buyer_email: Some("pajak@pelanggan.co.id".to_owned()),
        buyer_idtku: Some("9876543210987654000000".to_owned()),
        coretax_status: None,
        active_exporter_batch: None,
        lines: vec![line],
        total_tax_base: dec("1000000"),
        total_other_tax_base: dec("916666.67"),
        total_vat_amount: dec("110000.00"),
        total_stlg_amount: dec("0"),
    }
}

fn sample_valid_batch() -> CoreTaxBatch {
    CoreTaxBatch {
        batch_id: "TAX-EXP-2026-00001".to_owned(),
        company: "PT Countimo Indonesia".to_owned(),
        seller_tin: "0123456789012345".to_owned(),
        invoices: vec![sample_valid_batch_invoice()],
    }
}

#[test]
fn calculate_tax_all_transaction_codes_01_to_09() {
    let engine = CoreTaxEngine;
    let config = CoreTaxTaxConfig::default();

    for code in TaxTransactionCode::ALL {
        let mut line = sample_line_input(dec("2"), dec("500000"), dec("0"));
        if !code.uses_dpp_nilai_lain() {
            line.vat_rate = Some(dec("11"));
        }
        let input = CoreTaxInvoiceTaxInput {
            transaction_code: code,
            add_info: code.requires_facility_info().then(|| "TD.00501".to_owned()),
            facility_stamp: code.requires_facility_info().then(|| "CF.001".to_owned()),
            lines: vec![line],
        };

        let calc = engine
            .calculate_invoice_tax(&input, &config)
            .expect("tax calculation should succeed");

        assert_eq!(calc.transaction_code, code);
        assert_eq!(calc.total_tax_base, dec("1000000"));
        assert_eq!(calc.uses_dpp_nilai_lain, code == TaxTransactionCode::Code04);
        assert_eq!(
            calc.requires_facility_info,
            matches!(
                code,
                TaxTransactionCode::Code07 | TaxTransactionCode::Code08
            )
        );
        assert!(calc.has_complete_facility_info);

        if code == TaxTransactionCode::Code04 {
            assert_eq!(calc.total_other_tax_base, dec("916666.67"));
            assert_eq!(calc.total_vat_amount, dec("110000.00"));
            assert_eq!(calc.lines[0].vat_rate, dec("12"));
        } else {
            assert_eq!(calc.total_other_tax_base, dec("0"));
            assert_eq!(calc.total_vat_amount, dec("110000.00"));
        }
    }
}

#[test]
fn calculate_tax_code_04_pmk_131_2024_fixture_and_rounding_modes() {
    let engine = CoreTaxEngine;

    // Matches countimo-server postgres_spike_e2e.rs fixture: 1250000.50 * 11/12 = 1145833.79
    let input = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code04,
        add_info: None,
        facility_stamp: None,
        lines: vec![sample_line_input(dec("1"), dec("1250000.50"), dec("0"))],
    };

    let half_up = engine
        .calculate_invoice_tax(&input, &CoreTaxTaxConfig::default())
        .expect("HalfUpDp2 calculation");
    assert_eq!(half_up.total_tax_base, dec("1250000.50"));
    assert_eq!(half_up.total_other_tax_base, dec("1145833.79"));
    assert_eq!(half_up.total_vat_amount, dec("137500.05"));

    let floor_cfg = CoreTaxTaxConfig {
        rounding: CoreTaxRounding::FloorRupiah,
        ..CoreTaxTaxConfig::default()
    };
    let floored = engine
        .calculate_invoice_tax(&input, &floor_cfg)
        .expect("FloorRupiah calculation");
    assert_eq!(floored.total_tax_base, dec("1250000"));
    // 1250000 * 11 / 12 = 1145833.333... -> floor = 1145833
    assert_eq!(floored.total_other_tax_base, dec("1145833"));
    // 1145833 * 12 / 100 = 137499.96 -> floor = 137499
    assert_eq!(floored.total_vat_amount, dec("137499"));
}

#[test]
fn calculate_tax_code_04_inclusive_and_stlg_and_facility_flags() {
    let engine = CoreTaxEngine;
    let mut line = sample_line_input(dec("1"), dec("1110000"), dec("0"));
    line.price_includes_vat = true;
    line.stlg_rate = dec("10");

    // Effective divisor = 1 + 0.11 + 0.10 = 1.21 -> tax_base = 1110000 / 1.21 = 917355.37
    let input = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code04,
        add_info: None,
        facility_stamp: None,
        lines: vec![line],
    };
    let calc = engine
        .calculate_invoice_tax(&input, &CoreTaxTaxConfig::default())
        .expect("inclusive code 04 + stlg");
    assert_eq!(calc.total_tax_base, dec("917355.37"));
    assert_eq!(calc.total_other_tax_base, dec("840909.09"));
    assert_eq!(calc.total_vat_amount, dec("100909.09"));
    assert_eq!(calc.total_stlg_amount, dec("91735.54"));

    // Code 07 missing AddInfo/FacilityStamp flags incomplete facility info
    let input_07 = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code07,
        add_info: Some("TD.00501".to_owned()),
        facility_stamp: None,
        lines: vec![sample_line_input(dec("1"), dec("100000"), dec("0"))],
    };
    let cfg_same = CoreTaxTaxConfig {
        non_dpp_nilai_lain_other_base: NonDppNilaiLainOtherBasePolicy::SameAsTaxBase,
        ..CoreTaxTaxConfig::default()
    };
    let calc_07 = engine
        .calculate_invoice_tax(&input_07, &cfg_same)
        .expect("code 07 calculation");
    assert!(calc_07.requires_facility_info);
    assert!(!calc_07.has_complete_facility_info);
    assert_eq!(calc_07.total_other_tax_base, dec("100000"));
}

#[test]
fn calculate_tax_rejects_invalid_inputs() {
    let engine = CoreTaxEngine;
    let config = CoreTaxTaxConfig::default();

    let empty = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code01,
        add_info: None,
        facility_stamp: None,
        lines: vec![],
    };
    assert!(matches!(
        engine.calculate_invoice_tax(&empty, &config),
        Err(CoreTaxError::InvalidTaxInput(_))
    ));

    let mut wrong_04_rate = sample_line_input(dec("1"), dec("1000"), dec("0"));
    wrong_04_rate.vat_rate = Some(dec("11"));
    let input_04 = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code04,
        add_info: None,
        facility_stamp: None,
        lines: vec![wrong_04_rate],
    };
    assert!(matches!(
        engine.calculate_invoice_tax(&input_04, &config),
        Err(CoreTaxError::InvalidTaxInput(_))
    ));

    let neg_disc = sample_line_input(dec("1"), dec("1000"), dec("-1"));
    let input_neg = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code01,
        add_info: None,
        facility_stamp: None,
        lines: vec![neg_disc],
    };
    assert!(matches!(
        engine.calculate_invoice_tax(&input_neg, &config),
        Err(CoreTaxError::InvalidTaxInput(_))
    ));

    let over_disc = sample_line_input(dec("1"), dec("1000"), dec("1001"));
    let input_over = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code01,
        add_info: None,
        facility_stamp: None,
        lines: vec![over_disc],
    };
    assert!(matches!(
        engine.calculate_invoice_tax(&input_over, &config),
        Err(CoreTaxError::InvalidTaxInput(_))
    ));
}

#[test]
fn validate_batch_collects_all_errors_across_invoices_and_fields() {
    let engine = CoreTaxEngine;

    let mut inv1 = sample_valid_batch_invoice();
    inv1.invoice_id = "INV-BAD-1".to_owned();
    inv1.seller_idtku = "12345".to_owned(); // invalid NITKU-22
    inv1.buyer_tin = "1234".to_owned(); // invalid NPWP-16
    inv1.buyer_idtku = Some("999".to_owned()); // invalid NITKU-22
    inv1.transaction_code = TaxTransactionCode::Code07; // missing add_info & facility_stamp
    inv1.coretax_status = Some(CoreTaxStatus::Approved); // blocked without replacement
    inv1.active_exporter_batch = Some("OTHER-BATCH".to_owned()); // blocked without replacement
    inv1.total_tax_base = dec("999999"); // header mismatch

    let mut inv2 = sample_valid_batch_invoice();
    inv2.invoice_id = "INV-BAD-2".to_owned();
    inv2.transaction_code = TaxTransactionCode::Code08; // missing add_info & facility_stamp
    inv2.buyer_document = BuyerDocumentType::NationalId;
    inv2.buyer_tin = "1111222233334444".to_owned(); // must be 0000000000000000 for NationalId
    inv2.buyer_document_number = Some("12345".to_owned()); // invalid 16-digit NIK

    let mut inv3 = sample_valid_batch_invoice();
    inv3.invoice_id = "INV-BAD-3".to_owned();
    inv3.transaction_code = TaxTransactionCode::Code04;
    inv3.lines[0].vat_rate = dec("11"); // Code04 requires 12%
    inv3.lines[0].other_tax_base = dec("1000000"); // wrong 11/12 math
    inv3.total_other_tax_base = dec("1000000");

    let batch = CoreTaxBatch {
        batch_id: "TAX-EXP-2026-BAD".to_owned(),
        company: "PT Countimo Indonesia".to_owned(),
        seller_tin: "0123456789".to_owned(), // invalid 16-digit seller NPWP
        invoices: vec![inv1, inv2, inv3],
    };

    let err = engine
        .validate_batch(&batch)
        .expect_err("batch with multiple invalid fields must fail");

    let report: BatchValidationReport = match err {
        CoreTaxError::BatchValidationFailed(ref r) => {
            // Also verify CountimoError conversion & JSON serialization
            let json = r.to_json_value().expect("report json");
            assert_eq!(json["batch_id"], "TAX-EXP-2026-BAD");
            let countimo_err: CountimoError = err.clone().into();
            assert!(matches!(countimo_err, CountimoError::ValidationFailed(_)));
            r.clone()
        }
        other => panic!("unexpected error: {other:?}"),
    };

    assert!(!report.is_valid());
    // Seller TIN (1) + inv1 (7 issues) + inv2 (4 issues) + inv3 (3 issues)
    assert!(
        report.issue_count() >= 12,
        "expected >= 12 collected issues, got {}",
        report.issue_count()
    );

    let inv1_codes: Vec<ValidationIssueCode> = report
        .issues_for_invoice("INV-BAD-1")
        .into_iter()
        .map(|i| i.code)
        .collect();
    assert!(inv1_codes.contains(&ValidationIssueCode::InvalidSellerIdtku));
    assert!(inv1_codes.contains(&ValidationIssueCode::InvalidBuyerTin));
    assert!(inv1_codes.contains(&ValidationIssueCode::InvalidBuyerIdtku));
    assert!(inv1_codes.contains(&ValidationIssueCode::MissingFacilityInfo));
    assert!(inv1_codes.contains(&ValidationIssueCode::AlreadyApprovedWithoutReplacement));
    assert!(inv1_codes.contains(&ValidationIssueCode::AssignedToOtherActiveBatch));
    assert!(inv1_codes.contains(&ValidationIssueCode::HeaderLineTotalMismatch));

    let inv2_codes: Vec<ValidationIssueCode> = report
        .issues_for_invoice("INV-BAD-2")
        .into_iter()
        .map(|i| i.code)
        .collect();
    assert!(inv2_codes.contains(&ValidationIssueCode::MissingFacilityInfo));
    assert!(inv2_codes.contains(&ValidationIssueCode::InvalidBuyerTin));
    assert!(inv2_codes.contains(&ValidationIssueCode::InvalidBuyerDocumentNumber));

    let inv3_codes: Vec<ValidationIssueCode> = report
        .issues_for_invoice("INV-BAD-3")
        .into_iter()
        .map(|i| i.code)
        .collect();
    assert!(inv3_codes.contains(&ValidationIssueCode::InvalidVatRateForCode04));
    assert!(inv3_codes.contains(&ValidationIssueCode::InvalidOtherTaxBaseMath));
}

#[test]
fn validate_batch_allows_nik_buyers_and_explicit_replacements_and_helper_normalizers() {
    assert_eq!(
        normalize_npwp_16("01.234.567.8-901.2345").unwrap(),
        "0123456789012345"
    );
    assert_eq!(
        compose_nitku_22("01.234.567.8-901.2345", "000001").unwrap(),
        "0123456789012345000001"
    );
    assert!(normalize_npwp_16("0000000000000000").is_err());

    let engine = CoreTaxEngine;

    // 1. National ID NIK buyer + Approved replacement
    let mut inv_nik = sample_valid_batch_invoice();
    inv_nik.invoice_id = "INV-NIK-REPL".to_owned();
    inv_nik.tax_invoice_number = Some("0410260000000002".to_owned());
    inv_nik.tax_invoice_opt = TaxInvoiceOpt::Replacement;
    inv_nik.is_replacement = true;
    inv_nik.coretax_status = Some(CoreTaxStatus::Approved);
    inv_nik.active_exporter_batch = Some("TAX-EXP-2026-OLD".to_owned());
    inv_nik.buyer_tin = "0000000000000000".to_owned();
    inv_nik.buyer_document = BuyerDocumentType::NationalId;
    inv_nik.buyer_document_number = Some("3171010101900001".to_owned());
    inv_nik.buyer_idtku = Some("0000000000000000000000".to_owned());

    // 2. NIK-in-TIN mode: BuyerTin = 0000000000000000 + BuyerDocument = TIN + 16-digit NIK
    let mut inv_tin_nik = sample_valid_batch_invoice();
    inv_tin_nik.invoice_id = "INV-TIN-NIK".to_owned();
    inv_tin_nik.tax_invoice_number = Some("0700260000000003".to_owned());
    inv_tin_nik.transaction_code = TaxTransactionCode::Code07;
    inv_tin_nik.add_info = Some("TD.00501".to_owned());
    inv_tin_nik.facility_stamp = Some("CF.001".to_owned());
    inv_tin_nik.lines[0].other_tax_base = dec("0");
    inv_tin_nik.lines[0].vat = dec("120000.00");
    inv_tin_nik.total_other_tax_base = dec("0");
    inv_tin_nik.total_vat_amount = dec("120000.00");
    inv_tin_nik.buyer_tin = "0000000000000000".to_owned();
    inv_tin_nik.buyer_document = BuyerDocumentType::Tin;
    inv_tin_nik.buyer_document_number = Some("3273010203950002".to_owned());
    inv_tin_nik.buyer_idtku = None;

    let batch = CoreTaxBatch {
        batch_id: "TAX-EXP-2026-VALID".to_owned(),
        company: "PT Countimo Indonesia".to_owned(),
        seller_tin: "0123456789012345".to_owned(),
        invoices: vec![inv_nik, inv_tin_nik],
    };

    let summary = engine
        .validate_batch(&batch)
        .expect("NIK + explicit replacement batch must pass");
    assert_eq!(summary.invoice_count, 2);
    assert_eq!(summary.replacement_count, 1);
    assert_eq!(summary.total_tax_base, dec("2000000"));
}

#[test]
fn export_xml_v1_escapes_special_chars_uses_buyer_adress_and_round_trips() {
    let engine = CoreTaxEngine;
    let mut batch = sample_valid_batch();
    batch.invoices[0].buyer_name = r#"PT Kopi & Teh "Nusantara" <Cabang '1'>"#.to_owned();
    batch.invoices[0].buyer_address = "Jl. Merdeka & Raya No. 1\r\nBlok <A>".to_owned();
    batch.invoices[0].ref_desc = Some("INV/2026 & <REF>".to_owned());
    batch.invoices[0].lines[0].name = "Paket A & B \"Spesial\" <Promo>".to_owned();

    let output = engine
        .export_xml(&batch, CoreTaxSchemaVersion::V1)
        .expect("export_xml should succeed with built-in round-trip check");

    assert!(
        output
            .xml
            .contains("<?xml version=\"1.0\" encoding=\"utf-8\"?>")
    );
    assert!(
        output
            .xml
            .contains("xsi:noNamespaceSchemaLocation=\"TaxInvoice.xsd\"")
    );
    assert!(output.xml.contains("<BuyerAdress>"));
    assert!(!output.xml.contains("<BuyerAddress>"));
    assert!(output.xml.contains("&amp;"));
    assert!(output.xml.contains("&lt;"));
    assert!(output.xml.contains("&gt;"));

    let parsed = engine
        .parse_xml(&output.xml, CoreTaxSchemaVersion::V1)
        .expect("parse_xml should recover exact data");
    assert_eq!(parsed.seller_tin, batch.seller_tin);
    assert_eq!(parsed.invoices.len(), 1);
    assert_eq!(parsed.invoices[0].buyer_name, batch.invoices[0].buyer_name);
    assert_eq!(
        parsed.invoices[0].buyer_address,
        batch.invoices[0].buyer_address
    );
    assert_eq!(parsed.invoices[0].ref_desc, batch.invoices[0].ref_desc);
    assert_eq!(
        parsed.invoices[0].lines[0].name,
        batch.invoices[0].lines[0].name
    );

    let meta = output.metadata_json().expect("metadata json");
    assert_eq!(meta["invoice_count"], 1);
    let round_batch = parsed.to_batch("REPARSE", "PT Countimo Indonesia");
    assert_eq!(round_batch.invoices[0].total_tax_base, dec("1000000"));
}

#[test]
fn parse_xml_rejects_malformed_and_wrong_xsd_order() {
    let engine = CoreTaxEngine;
    let valid_xml = engine
        .export_xml(&sample_valid_batch(), CoreTaxSchemaVersion::V1)
        .unwrap()
        .xml;

    // 1. Wrong tag spelling (<BuyerAddress> instead of <BuyerAdress>)
    let bad_spelling = valid_xml
        .replace("<BuyerAdress>", "<BuyerAddress>")
        .replace("</BuyerAdress>", "</BuyerAddress>");
    assert!(matches!(
        engine.parse_xml(&bad_spelling, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    // 2. Out-of-order XSD elements
    let reordered = valid_xml.replace(
        "<TaxInvoiceDate>2026-12-08</TaxInvoiceDate>\n      <TaxInvoiceOpt>Normal</TaxInvoiceOpt>",
        "<TaxInvoiceOpt>Normal</TaxInvoiceOpt>\n      <TaxInvoiceDate>2026-12-08</TaxInvoiceDate>",
    );
    assert!(matches!(
        engine.parse_xml(&reordered, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    // 3. Nested tag inside scalar element
    let nested_tag = valid_xml.replace(
        "<BuyerName>PT Pelanggan Nusantara</BuyerName>",
        "<BuyerName><Injected/>PT</BuyerName>",
    );
    assert!(matches!(
        engine.parse_xml(&nested_tag, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    // 4. Unknown entity reference
    let unknown_entity = valid_xml.replace(
        "<BuyerName>PT Pelanggan Nusantara</BuyerName>",
        "<BuyerName>PT &bogus;</BuyerName>",
    );
    assert!(matches!(
        engine.parse_xml(&unknown_entity, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    // 5. Missing schema location attribute
    let missing_attr = valid_xml.replace(r#" xsi:noNamespaceSchemaLocation="TaxInvoice.xsd""#, "");
    assert!(matches!(
        engine.parse_xml(&missing_attr, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));
}

#[test]
fn plan_nsfp_allocation_deterministic_filtering_and_exhaustion() {
    let engine = CoreTaxEngine;

    let pool = vec![
        NsfpPoolEntry {
            pool_id: "NSFP-002".to_owned(),
            tax_invoice_number: "0000000000002".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000002".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
        NsfpPoolEntry {
            pool_id: "NSFP-001".to_owned(),
            tax_invoice_number: "0000000000001".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000001".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
        // Used slot must be ignored
        NsfpPoolEntry {
            pool_id: "NSFP-000".to_owned(),
            tax_invoice_number: "0000000000000".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000000".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Used,
            is_invoice_cancelled: false,
            linked_si: Some("SINV-OLD".to_owned()),
        },
        // Other company must be ignored
        NsfpPoolEntry {
            pool_id: "NSFP-OTHER".to_owned(),
            tax_invoice_number: "0000000000009".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000009".to_owned(),
            company: "PT B".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
    ];

    let candidates = vec![
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-003".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 3),
            customer: "CUST-3".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-001".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 1),
            customer: "CUST-1".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-002".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 2),
            customer: "CUST-2".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-DRAFT".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 1),
            customer: "CUST-1".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Draft,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-RET".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 1),
            customer: "CUST-1".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: true,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-NONPKP".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 1),
            customer: "CUST-4".to_owned(),
            customer_pkp: false,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
    ];

    let mut policy = NsfpAllocationPolicy::new("PT A");
    policy.customer_filter = NsfpCustomerFilter::PkpOnly;

    let plan = engine
        .plan_nsfp_allocation(&pool, &candidates, &policy)
        .expect("plan should succeed with unassigned report");

    assert_eq!(plan.assignments.len(), 2);
    assert_eq!(plan.assignments[0].sales_invoice_id, "SINV-001");
    assert_eq!(plan.assignments[0].pool_id, "NSFP-001");
    assert_eq!(plan.assignments[1].sales_invoice_id, "SINV-002");
    assert_eq!(plan.assignments[1].pool_id, "NSFP-002");

    assert_eq!(plan.unassigned_invoices.len(), 1);
    assert_eq!(plan.unassigned_invoices[0].sales_invoice_id, "SINV-003");
    assert_eq!(plan.remaining_pool_count, 0);

    assert_eq!(plan.skipped_invoices.len(), 3);
    assert!(
        plan.skipped_invoices
            .iter()
            .any(|s| s.sales_invoice_id == "SINV-DRAFT" && s.reason == NsfpSkipReason::NotSubmitted)
    );
    assert!(
        plan.skipped_invoices
            .iter()
            .any(|s| s.sales_invoice_id == "SINV-RET"
                && s.reason == NsfpSkipReason::ReturnInvoiceExcluded)
    );
    assert!(
        plan.skipped_invoices
            .iter()
            .any(|s| s.sales_invoice_id == "SINV-NONPKP"
                && s.reason == NsfpSkipReason::CustomerFilterMismatch)
    );

    // fail_on_shortage = true returns Err(NsfpAllocation)
    policy.fail_on_shortage = true;
    assert!(matches!(
        engine.plan_nsfp_allocation(&pool, &candidates, &policy),
        Err(CoreTaxError::NsfpAllocation(_))
    ));

    // assign_one_per_customer = true shares a single NSFP slot across invoices of the same customer
    let mut same_cust_policy = NsfpAllocationPolicy::new("PT A");
    same_cust_policy.assign_one_per_customer = true;
    let same_cust_candidates = vec![
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-A1".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 1),
            customer: "CUST-SAME".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "SINV-A2".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 2),
            customer: "CUST-SAME".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
    ];
    let shared_plan = engine
        .plan_nsfp_allocation(&pool, &same_cust_candidates, &same_cust_policy)
        .expect("assign_one_per_customer plan");
    assert_eq!(shared_plan.assignments.len(), 2);
    assert_eq!(
        shared_plan.assignments[0].tax_invoice_number_formatted,
        shared_plan.assignments[1].tax_invoice_number_formatted
    );
    assert_eq!(shared_plan.remaining_pool_count, 1);

    // Duplicate candidate invoice ID must fail
    let dup_candidates = vec![
        same_cust_candidates[0].clone(),
        same_cust_candidates[0].clone(),
    ];
    assert!(matches!(
        engine.plan_nsfp_allocation(&pool, &dup_candidates, &same_cust_policy),
        Err(CoreTaxError::NsfpAllocation(_))
    ));
}

#[test]
fn validate_batch_passport_and_other_id_rules() {
    let engine = CoreTaxEngine;
    let mut inv_passport = sample_valid_batch_invoice();
    inv_passport.invoice_id = "INV-PASS".to_owned();
    inv_passport.buyer_tin = "0000000000000000".to_owned();
    inv_passport.buyer_document = BuyerDocumentType::Passport;
    inv_passport.buyer_document_number = Some("A12345678".to_owned());
    inv_passport.buyer_idtku = Some("0000000000000000000000".to_owned());

    let mut inv_other = sample_valid_batch_invoice();
    inv_other.invoice_id = "INV-OTHER".to_owned();
    inv_other.tax_invoice_number = Some("0400260000000002".to_owned());
    inv_other.buyer_tin = "0000000000000000".to_owned();
    inv_other.buyer_document = BuyerDocumentType::OtherId;
    inv_other.buyer_document_number = Some("KITAS-998877".to_owned());
    inv_other.buyer_idtku = None;

    let batch = CoreTaxBatch {
        batch_id: "TAX-EXP-FOREIGN".to_owned(),
        company: "PT Countimo Indonesia".to_owned(),
        seller_tin: "0123456789012345".to_owned(),
        invoices: vec![inv_passport, inv_other],
    };
    assert!(engine.validate_batch(&batch).is_ok());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn prop_calculate_tax_invariants_across_all_codes_and_roundings(
        code_idx in 0usize..9,
        qty_cents in 1i64..10_000,
        price_cents in 0i64..10_000_000,
        disc_pct in 0i64..50,
        stlg_pct in 0i64..25,
        use_floor in any::<bool>(),
    ) {
        let code = TaxTransactionCode::ALL[code_idx];
        let qty = Decimal::new(qty_cents, 2);
        let unit_price = Decimal::new(price_cents, 2);
        let gross = qty * unit_price;
        let discount = (gross * Decimal::from(disc_pct) / Decimal::from(100)).round_dp(2);

        let mut line = sample_line_input(qty, unit_price, discount);
        line.stlg_rate = Decimal::from(stlg_pct);

        let input = CoreTaxInvoiceTaxInput {
            transaction_code: code,
            add_info: Some("TD.00501".to_owned()),
            facility_stamp: Some("CF.001".to_owned()),
            lines: vec![line],
        };
        let cfg = CoreTaxTaxConfig {
            rounding: if use_floor {
                CoreTaxRounding::FloorRupiah
            } else {
                CoreTaxRounding::HalfUpDp2
            },
            ..CoreTaxTaxConfig::default()
        };

        let calc = CoreTaxEngine.calculate_invoice_tax(&input, &cfg).unwrap();
        let line_out = &calc.lines[0];
        prop_assert!(line_out.tax_base >= Decimal::ZERO);
        prop_assert!(line_out.other_tax_base >= Decimal::ZERO);
        prop_assert!(line_out.vat_amount >= Decimal::ZERO);
        prop_assert!(line_out.stlg_amount >= Decimal::ZERO);
        prop_assert_eq!(calc.total_tax_base, line_out.tax_base);
        prop_assert_eq!(calc.total_other_tax_base, line_out.other_tax_base);
        prop_assert_eq!(calc.total_vat_amount, line_out.vat_amount);
        prop_assert_eq!(calc.total_stlg_amount, line_out.stlg_amount);

        if code == TaxTransactionCode::Code04 {
            prop_assert_eq!(line_out.vat_rate, Decimal::from(12));
            prop_assert!(line_out.other_tax_base <= line_out.tax_base);
        }
    }

    #[test]
    fn prop_xml_v1_round_trip_preserves_special_chars_and_code_04_amounts(
        amount_cents in 100i64..50_000_000,
        special_suffix in "[A-Za-z0-9 &<>\"']{1,24}",
    ) {
        let engine = CoreTaxEngine;
        let tax_input = CoreTaxInvoiceTaxInput {
            transaction_code: TaxTransactionCode::Code04,
            add_info: None,
            facility_stamp: None,
            lines: vec![CoreTaxInvoiceLineInput {
                line_no: 1,
                item_code: "ITM-1".to_owned(),
                item_name: format!("Produk {special_suffix}"),
                opt: GoodsServiceOpt::Goods,
                goods_service_code: "000000".to_owned(),
                unit_code: "UM.0018".to_owned(),
                qty: Decimal::ONE,
                unit_price: Decimal::new(amount_cents, 2),
                discount: Decimal::ZERO,
                vat_rate: None,
                stlg_rate: Decimal::ZERO,
                price_includes_vat: false,
            }],
        };
        let calc = engine
            .calculate_invoice_tax(&tax_input, &CoreTaxTaxConfig::default())
            .unwrap();
        let line_calc = &calc.lines[0];

        let mut batch = sample_valid_batch();
        batch.invoices[0].buyer_name = format!("PT {special_suffix}");
        batch.invoices[0].buyer_address = format!("Jl. {special_suffix}");
        batch.invoices[0].lines[0] = CoreTaxBatchLine {
            opt: line_calc.opt,
            code: line_calc.goods_service_code.clone(),
            name: line_calc.item_name.clone(),
            unit_code: line_calc.unit_code.clone(),
            price: line_calc.unit_price,
            qty: line_calc.qty,
            total_discount: line_calc.discount,
            tax_base: line_calc.tax_base,
            other_tax_base: line_calc.other_tax_base,
            vat_rate: line_calc.vat_rate,
            vat: line_calc.vat_amount,
            stlg_rate: line_calc.stlg_rate,
            stlg: line_calc.stlg_amount,
        };
        batch.invoices[0].total_tax_base = calc.total_tax_base;
        batch.invoices[0].total_other_tax_base = calc.total_other_tax_base;
        batch.invoices[0].total_vat_amount = calc.total_vat_amount;
        batch.invoices[0].total_stlg_amount = calc.total_stlg_amount;

        let exported = engine
            .export_xml(&batch, CoreTaxSchemaVersion::V1)
            .expect("XML export + internal round-trip must succeed");
        let reparsed = engine
            .parse_xml(&exported.xml, CoreTaxSchemaVersion::V1)
            .unwrap();
        prop_assert_eq!(reparsed.invoices[0].buyer_name.as_str(), batch.invoices[0].buyer_name.as_str());
        prop_assert_eq!(reparsed.invoices[0].lines[0].tax_base, calc.total_tax_base);
        prop_assert_eq!(reparsed.invoices[0].lines[0].vat, calc.total_vat_amount);
    }

    #[test]
    fn prop_nsfp_allocation_is_permutation_invariant(
        reverse_pool in any::<bool>(),
        reverse_candidates in any::<bool>(),
        pool_count in 1usize..6,
        cand_count in 1usize..6,
    ) {
        let pool: Vec<NsfpPoolEntry> = (1..=pool_count)
            .map(|i| NsfpPoolEntry {
                pool_id: format!("NSFP-{i:03}"),
                tax_invoice_number: format!("{i:013}"),
                tax_invoice_number_formatted: format!("040.026-00.{i:08}"),
                company: "PT A".to_owned(),
                status: TaxInvoiceNumberStatus::Available,
                is_invoice_cancelled: false,
                linked_si: None,
            })
            .collect();
        let candidates: Vec<NsfpAllocationCandidate> = (1..=cand_count)
            .map(|i| NsfpAllocationCandidate {
                sales_invoice_id: format!("SINV-{i:04}"),
                company: "PT A".to_owned(),
                posting_date: d(2026, 12, (i as u32).min(28)),
                customer: format!("CUST-{i}"),
                customer_pkp: true,
                docstatus: DocStatus::Submitted,
                is_return: false,
                is_opening_entry: false,
                existing_tax_invoice_number: None,
            })
            .collect();

        let mut perm_pool = pool.clone();
        if reverse_pool {
            perm_pool.reverse();
        }
        let mut perm_cands = candidates.clone();
        if reverse_candidates {
            perm_cands.reverse();
        }

        let policy = NsfpAllocationPolicy::new("PT A");
        let plan_a = CoreTaxEngine
            .plan_nsfp_allocation(&pool, &candidates, &policy)
            .unwrap();
        let plan_b = CoreTaxEngine
            .plan_nsfp_allocation(&perm_pool, &perm_cands, &policy)
            .unwrap();
        prop_assert_eq!(plan_a, plan_b);
    }
}

#[test]
fn extreme_decimal_overflow_returns_errors_without_panicking() {
    let engine = CoreTaxEngine;
    let half_plus_one = (Decimal::MAX / Decimal::from(2)) + Decimal::ONE;

    // 1. calculate_invoice_tax multi-line sum overflow (Code01, vat_rate = 0)
    let mut line1 = sample_line_input(Decimal::ONE, half_plus_one, Decimal::ZERO);
    line1.vat_rate = Some(Decimal::ZERO);
    let mut line2 = sample_line_input(Decimal::ONE, half_plus_one, Decimal::ZERO);
    line2.line_no = 2;
    line2.vat_rate = Some(Decimal::ZERO);
    let tax_input = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code01,
        add_info: None,
        facility_stamp: None,
        lines: vec![line1, line2],
    };
    assert!(matches!(
        engine.calculate_invoice_tax(&tax_input, &CoreTaxTaxConfig::default()),
        Err(CoreTaxError::InvalidTaxInput(_))
    ));

    // 2. calculate_invoice_tax Code04 single-line overflow on Decimal::MAX
    let line_max = sample_line_input(Decimal::ONE, Decimal::MAX, Decimal::ZERO);
    let tax_input_04 = CoreTaxInvoiceTaxInput {
        transaction_code: TaxTransactionCode::Code04,
        add_info: None,
        facility_stamp: None,
        lines: vec![line_max],
    };
    assert!(matches!(
        engine.calculate_invoice_tax(&tax_input_04, &CoreTaxTaxConfig::default()),
        Err(CoreTaxError::InvalidTaxInput(_))
    ));

    // 3. validate_batch Code04 extreme tax_base & other_tax_base overflow collects issues (no panic)
    let mut inv_code04_overflow = sample_valid_batch_invoice();
    inv_code04_overflow.invoice_id = "INV-OF-04".to_owned();
    inv_code04_overflow.lines[0].tax_base = dec("8000000000000000000000000000");
    inv_code04_overflow.lines[0].other_tax_base = dec("8000000000000000000000000000");
    inv_code04_overflow.total_tax_base = dec("8000000000000000000000000000");
    inv_code04_overflow.total_other_tax_base = dec("8000000000000000000000000000");

    // 4. validate_batch multi-line sum overflow
    let mut inv_line_sum_overflow = sample_valid_batch_invoice();
    inv_line_sum_overflow.invoice_id = "INV-OF-LINES".to_owned();
    inv_line_sum_overflow.transaction_code = TaxTransactionCode::Code01;
    let mut big_line = inv_line_sum_overflow.lines[0].clone();
    big_line.tax_base = half_plus_one;
    big_line.other_tax_base = Decimal::ZERO;
    big_line.vat = Decimal::ZERO;
    inv_line_sum_overflow.lines = vec![big_line.clone(), big_line];

    let mut batch_of = sample_valid_batch();
    batch_of.invoices = vec![inv_code04_overflow, inv_line_sum_overflow];
    let err = engine
        .validate_batch(&batch_of)
        .expect_err("overflow batch must return validation error");
    match err {
        CoreTaxError::BatchValidationFailed(report) => {
            assert!(
                report
                    .issues_for_invoice("INV-OF-04")
                    .iter()
                    .any(|i| i.code == ValidationIssueCode::InvalidOtherTaxBaseMath)
            );
            assert!(
                report
                    .issues_for_invoice("INV-OF-LINES")
                    .iter()
                    .any(|i| i.code == ValidationIssueCode::HeaderLineTotalMismatch)
            );
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // 5. validate_batch multi-invoice batch sum overflow + export_xml never panics
    let mut inv_a = sample_valid_batch_invoice();
    inv_a.invoice_id = "INV-BATCH-OF-1".to_owned();
    inv_a.tax_invoice_number = Some("0400260000000011".to_owned());
    inv_a.transaction_code = TaxTransactionCode::Code01;
    inv_a.lines[0].tax_base = half_plus_one;
    inv_a.lines[0].other_tax_base = Decimal::ZERO;
    inv_a.lines[0].vat = Decimal::ZERO;
    inv_a.total_tax_base = half_plus_one;
    inv_a.total_other_tax_base = Decimal::ZERO;
    inv_a.total_vat_amount = Decimal::ZERO;

    let mut inv_b = inv_a.clone();
    inv_b.invoice_id = "INV-BATCH-OF-2".to_owned();
    inv_b.tax_invoice_number = Some("0400260000000012".to_owned());

    let mut multi_inv_of = sample_valid_batch();
    multi_inv_of.invoices = vec![inv_a, inv_b];
    assert!(matches!(
        engine.export_xml(&multi_inv_of, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::BatchValidationFailed(_))
    ));

    // 6. ParsedTaxInvoiceBulk::to_batch does not panic on extreme line totals
    let mut valid_xml_batch = sample_valid_batch();
    valid_xml_batch.invoices[0].transaction_code = TaxTransactionCode::Code01;
    valid_xml_batch.invoices[0].lines[0].other_tax_base = Decimal::ZERO;
    valid_xml_batch.invoices[0].total_other_tax_base = Decimal::ZERO;
    let xml = engine
        .export_xml(&valid_xml_batch, CoreTaxSchemaVersion::V1)
        .unwrap()
        .xml;
    let mut parsed = engine.parse_xml(&xml, CoreTaxSchemaVersion::V1).unwrap();
    let max_line = parsed.invoices[0].lines[0].clone();
    parsed.invoices[0].lines.push(max_line);
    parsed.invoices[0].lines[0].tax_base = Decimal::MAX;
    parsed.invoices[0].lines[1].tax_base = Decimal::MAX;
    let re_batch = parsed.to_batch("RE", "PT Countimo Indonesia");
    assert_eq!(re_batch.invoices[0].total_tax_base, Decimal::MAX);
}

#[test]
fn xml_1_0_control_characters_rejected_in_export_and_parse() {
    let engine = CoreTaxEngine;

    // 1. export_xml and validate_batch reject illegal XML 1.0 chars (\0, \x01, \x0B, \x0C, \x1F, \u{FFFF})
    for bad_str in [
        "PT Evil\0Nul",
        "PT Evil\x01Ctrl",
        "PT Evil\x0BVertTab",
        "PT Evil\x0CFormFeed",
        "PT Evil\x1FUnitSep",
        "PT Evil\u{FFFE}NonChar",
        "PT Evil\u{FFFF}NonChar",
    ] {
        let mut batch = sample_valid_batch();
        batch.invoices[0].buyer_name = bad_str.to_owned();
        let err = engine
            .validate_batch(&batch)
            .expect_err("illegal XML 1.0 char must fail validation");
        match err {
            CoreTaxError::BatchValidationFailed(report) => {
                assert!(
                    report
                        .issues
                        .iter()
                        .any(|i| i.code == ValidationIssueCode::InvalidXmlCharacter),
                    "expected InvalidXmlCharacter for {bad_str:?}"
                );
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(matches!(
            engine.export_xml(&batch, CoreTaxSchemaVersion::V1),
            Err(CoreTaxError::BatchValidationFailed(_))
        ));
    }

    // 2. parse_xml rejects illegal control chars in raw text, comments, and numeric char refs
    let valid_xml = engine
        .export_xml(&sample_valid_batch(), CoreTaxSchemaVersion::V1)
        .unwrap()
        .xml;

    for bad_xml_snippet in [
        "PT \x01RawCtrl",
        "PT &#1;",
        "PT &#x01;",
        "PT &#x08;",
        "PT &#x0B;",
        "PT &#x0C;",
        "PT &#x1F;",
        "PT &#xFFFE;",
        "PT &#xFFFF;",
    ] {
        let bad_xml = valid_xml.replace(
            "<BuyerName>PT Pelanggan Nusantara</BuyerName>",
            &format!("<BuyerName>{bad_xml_snippet}</BuyerName>"),
        );
        assert!(
            matches!(
                engine.parse_xml(&bad_xml, CoreTaxSchemaVersion::V1),
                Err(CoreTaxError::XmlParse(_))
            ),
            "parse_xml must reject {bad_xml_snippet:?}"
        );
    }

    let bad_comment = valid_xml.replace("<TIN>", "<!-- bad \x01 comment -->\n  <TIN>");
    assert!(matches!(
        engine.parse_xml(&bad_comment, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    // Legal XML 1.0 whitespace & emoji char refs remain accepted
    let good_refs = valid_xml.replace(
        "<BuyerName>PT Pelanggan Nusantara</BuyerName>",
        "<BuyerName>PT&#9;OK&#10;Line&#13;&#x1F600;</BuyerName>",
    );
    let parsed = engine
        .parse_xml(&good_refs, CoreTaxSchemaVersion::V1)
        .expect("legal XML 1.0 char refs must parse");
    assert_eq!(parsed.invoices[0].buyer_name, "PT\tOK\nLine\r😀");
}

#[test]
fn parse_xml_rejects_non_strict_scalars_dates_enums_attributes_and_misplaced_decl() {
    let engine = CoreTaxEngine;
    let valid_xml = engine
        .export_xml(&sample_valid_batch(), CoreTaxSchemaVersion::V1)
        .unwrap()
        .xml;

    // 1. Non-XSD decimal formats (scientific notation, underscores, +, -, whitespace padding, .5, 5.)
    for bad_dec in [
        "1e6",
        "1E6",
        "1.5e2",
        "1e-2",
        "1_000_000",
        "+1000000",
        "-1000000",
        " 1000000",
        "1000000 ",
        ".50",
        "100.",
    ] {
        let mutated = valid_xml.replace(
            "<Price>1000000</Price>",
            &format!("<Price>{bad_dec}</Price>"),
        );
        assert!(
            matches!(
                engine.parse_xml(&mutated, CoreTaxSchemaVersion::V1),
                Err(CoreTaxError::XmlParse(_))
            ),
            "parse_xml must reject non-strict decimal '{bad_dec}'"
        );
    }

    // 2. Non-strict dates
    for bad_date in ["2026-1-8", " 2026-12-08", "2026-12-08 ", "2026/12/08"] {
        let mutated = valid_xml.replace(
            "<TaxInvoiceDate>2026-12-08</TaxInvoiceDate>",
            &format!("<TaxInvoiceDate>{bad_date}</TaxInvoiceDate>"),
        );
        assert!(
            matches!(
                engine.parse_xml(&mutated, CoreTaxSchemaVersion::V1),
                Err(CoreTaxError::XmlParse(_))
            ),
            "parse_xml must reject date '{bad_date}'"
        );
    }

    // 3. Padded enum/code scalars
    for (from, to) in [
        (
            "<TaxInvoiceOpt>Normal</TaxInvoiceOpt>",
            "<TaxInvoiceOpt> Normal </TaxInvoiceOpt>",
        ),
        ("<TrxCode>04</TrxCode>", "<TrxCode> 04</TrxCode>"),
        (
            "<BuyerDocument>TIN</BuyerDocument>",
            "<BuyerDocument>TIN </BuyerDocument>",
        ),
        ("<Opt>A</Opt>", "<Opt> A </Opt>"),
    ] {
        let mutated = valid_xml.replace(from, to);
        assert!(
            matches!(
                engine.parse_xml(&mutated, CoreTaxSchemaVersion::V1),
                Err(CoreTaxError::XmlParse(_))
            ),
            "parse_xml must reject padded scalar {to}"
        );
    }

    // 4. Root xmlns:xsi and unexpected attribute checks
    let missing_xmlns = valid_xml.replace(
        r#" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#,
        "",
    );
    assert!(matches!(
        engine.parse_xml(&missing_xmlns, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    let wrong_xmlns = valid_xml.replace(
        "http://www.w3.org/2001/XMLSchema-instance",
        "http://evil.example.com",
    );
    assert!(matches!(
        engine.parse_xml(&wrong_xmlns, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    let extra_root_attr = valid_xml.replace(
        r#"xsi:noNamespaceSchemaLocation="TaxInvoice.xsd">"#,
        r#"xsi:noNamespaceSchemaLocation="TaxInvoice.xsd" extra="1">"#,
    );
    assert!(matches!(
        engine.parse_xml(&extra_root_attr, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    // 5. Unexpected attributes on inner container & scalar elements
    for (from, to) in [
        ("<ListOfTaxInvoice>", r#"<ListOfTaxInvoice x="1">"#),
        ("<TaxInvoice>", r#"<TaxInvoice evil="1">"#),
        ("<ListOfGoodService>", r#"<ListOfGoodService x="1">"#),
        ("<GoodService>", r#"<GoodService evil="1">"#),
        ("<BuyerName>", r#"<BuyerName evil="1">"#),
        ("<AddInfo/>", r#"<AddInfo evil="1"/>"#),
    ] {
        let mutated = valid_xml.replace(from, to);
        assert!(
            matches!(
                engine.parse_xml(&mutated, CoreTaxSchemaVersion::V1),
                Err(CoreTaxError::XmlParse(_))
            ),
            "parse_xml must reject unexpected attribute in {to}"
        );
    }

    // 6. Misplaced <?xml ...?> declarations
    let decl_inside = valid_xml.replace(
        "<TaxInvoice>",
        "<TaxInvoice>\n      <?xml version=\"1.0\" encoding=\"utf-8\"?>",
    );
    assert!(matches!(
        engine.parse_xml(&decl_inside, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    let decl_after = format!("{valid_xml}\n<?xml version=\"1.0\" encoding=\"utf-8\"?>");
    assert!(matches!(
        engine.parse_xml(&decl_after, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));

    let dup_prolog_decl = valid_xml.replace(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<?xml version=\"1.0\" encoding=\"utf-8\"?>",
    );
    assert!(matches!(
        engine.parse_xml(&dup_prolog_decl, CoreTaxSchemaVersion::V1),
        Err(CoreTaxError::XmlParse(_))
    ));
}

#[test]
fn validate_batch_enforces_replacement_opt_and_seller_nitku_prefix_and_status_helpers() {
    let engine = CoreTaxEngine;

    // 1. APPROVED + is_replacement = true + TaxInvoiceOpt::Normal must fail
    let mut batch = sample_valid_batch();
    batch.invoices[0].coretax_status = Some(CoreTaxStatus::Approved);
    batch.invoices[0].is_replacement = true;
    batch.invoices[0].tax_invoice_opt = TaxInvoiceOpt::Normal;
    let err = engine
        .validate_batch(&batch)
        .expect_err("is_replacement=true with TaxInvoiceOpt::Normal must fail");
    match err {
        CoreTaxError::BatchValidationFailed(report) => {
            assert!(
                report
                    .issues
                    .iter()
                    .any(|i| i.code == ValidationIssueCode::ReplacementOptMismatch)
            );
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(engine.export_xml(&batch, CoreTaxSchemaVersion::V1).is_err());

    // 2. is_replacement = false + TaxInvoiceOpt::Replacement must fail
    batch.invoices[0].coretax_status = None;
    batch.invoices[0].is_replacement = false;
    batch.invoices[0].tax_invoice_opt = TaxInvoiceOpt::Replacement;
    assert!(engine.validate_batch(&batch).is_err());

    // 3. compose_nitku_22 and seller_idtku reject mismatched 16-digit TIN prefix
    assert!(compose_nitku_22("1111111111111111", "9999999999999999000000").is_err());
    assert_eq!(
        compose_nitku_22("1111111111111111", "1111111111111111000002").unwrap(),
        "1111111111111111000002"
    );

    let mut mismatch_seller = sample_valid_batch();
    mismatch_seller.invoices[0].seller_idtku = "9999999999999999000000".to_owned();
    let err = engine
        .validate_batch(&mismatch_seller)
        .expect_err("seller_idtku prefix mismatch must fail");
    match err {
        CoreTaxError::BatchValidationFailed(report) => {
            assert!(
                report
                    .issues
                    .iter()
                    .any(|i| i.code == ValidationIssueCode::InvalidSellerIdtku)
            );
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // 4. M2.6 status/filter enum as_str / Display / FromStr round-trips
    for (v, s) in [
        (CoreTaxStatus::Approved, "APPROVED"),
        (CoreTaxStatus::Amended, "AMENDED"),
        (CoreTaxStatus::Rejected, "REJECTED"),
    ] {
        assert_eq!(v.as_str(), s);
        assert_eq!(v.to_string(), s);
        assert_eq!(CoreTaxStatus::from_str(s).unwrap(), v);
    }
    assert!(CoreTaxStatus::from_str("UNKNOWN").is_err());

    for (v, s) in [
        (VatOutputStatus::ToBeReviewed, "To Be Reviewed"),
        (VatOutputStatus::Draft, "Draft"),
        (VatOutputStatus::Approved, "Approved"),
        (VatOutputStatus::ReceivedPdf, "Received PDF"),
    ] {
        assert_eq!(v.as_str(), s);
        assert_eq!(v.to_string(), s);
        assert_eq!(VatOutputStatus::from_str(s).unwrap(), v);
    }
    assert!(VatOutputStatus::from_str("Invalid").is_err());

    for (v, s) in [
        (TaxInvoiceNumberStatus::Available, "Available"),
        (TaxInvoiceNumberStatus::Used, "Used"),
    ] {
        assert_eq!(v.as_str(), s);
        assert_eq!(v.to_string(), s);
        assert_eq!(TaxInvoiceNumberStatus::from_str(s).unwrap(), v);
    }
    assert!(TaxInvoiceNumberStatus::from_str("Cancelled").is_err());

    for (v, s) in [
        (NsfpCustomerFilter::All, "All"),
        (NsfpCustomerFilter::PkpOnly, "PKP"),
        (NsfpCustomerFilter::NonPkpOnly, "Non PKP"),
    ] {
        assert_eq!(v.as_str(), s);
        assert_eq!(v.to_string(), s);
        assert_eq!(NsfpCustomerFilter::from_str(s).unwrap(), v);
    }
    assert!(NsfpCustomerFilter::from_str("VIP").is_err());
}

#[test]
fn plan_nsfp_allocation_hardens_blank_raw_whitespace_dedup_and_blank_customers() {
    let engine = CoreTaxEngine;

    let pool = vec![
        // Blank raw tax_invoice_number must be excluded
        NsfpPoolEntry {
            pool_id: "P-EMPTY-RAW".to_owned(),
            tax_invoice_number: "   ".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000001".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
        // Valid slot with whitespace padding
        NsfpPoolEntry {
            pool_id: "P-002-A".to_owned(),
            tax_invoice_number: " 0000000000002 ".to_owned(),
            tax_invoice_number_formatted: " 040.026-00.00000002 ".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
        // Duplicate formatted number differing only by whitespace must be deduplicated
        NsfpPoolEntry {
            pool_id: "P-002-B".to_owned(),
            tax_invoice_number: "0000000000099".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000002".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
        // Duplicate raw number must also be deduplicated
        NsfpPoolEntry {
            pool_id: "P-002-C".to_owned(),
            tax_invoice_number: "0000000000002".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000003".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
        NsfpPoolEntry {
            pool_id: "P-004".to_owned(),
            tax_invoice_number: "0000000000004".to_owned(),
            tax_invoice_number_formatted: "040.026-00.00000004".to_owned(),
            company: "PT A".to_owned(),
            status: TaxInvoiceNumberStatus::Available,
            is_invoice_cancelled: false,
            linked_si: None,
        },
    ];

    let candidates = vec![
        NsfpAllocationCandidate {
            sales_invoice_id: "S-BLANK-1".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 1),
            customer: "".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "S-BLANK-2".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 2),
            customer: "   ".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
        NsfpAllocationCandidate {
            sales_invoice_id: "S-CUST-1".to_owned(),
            company: "PT A".to_owned(),
            posting_date: d(2026, 12, 3),
            customer: "CUST-X".to_owned(),
            customer_pkp: true,
            docstatus: DocStatus::Submitted,
            is_return: false,
            is_opening_entry: false,
            existing_tax_invoice_number: None,
        },
    ];

    let mut policy = NsfpAllocationPolicy::new("PT A");
    policy.assign_one_per_customer = true;

    let plan = engine
        .plan_nsfp_allocation(&pool, &candidates, &policy)
        .expect("hardened NSFP allocation");

    // Only 2 distinct valid pool slots remain after filtering P-EMPTY-RAW and deduping P-002-B/P-002-C:
    // 040.026-00.00000002 (P-002-A) and 040.026-00.00000004 (P-004).
    // Blank customers S-BLANK-1 and S-BLANK-2 must NOT coalesce onto the same slot!
    assert_eq!(plan.assignments.len(), 2);
    assert_eq!(plan.assignments[0].sales_invoice_id, "S-BLANK-1");
    assert_eq!(plan.assignments[0].tax_invoice_number, "0000000000002");
    assert_eq!(
        plan.assignments[0].tax_invoice_number_formatted,
        "040.026-00.00000002"
    );
    assert_eq!(plan.assignments[1].sales_invoice_id, "S-BLANK-2");
    assert_eq!(plan.assignments[1].tax_invoice_number, "0000000000004");
    assert_eq!(
        plan.assignments[1].tax_invoice_number_formatted,
        "040.026-00.00000004"
    );
    assert_ne!(
        plan.assignments[0].tax_invoice_number_formatted,
        plan.assignments[1].tax_invoice_number_formatted
    );
    assert_eq!(plan.unassigned_invoices.len(), 1);
    assert_eq!(plan.unassigned_invoices[0].sales_invoice_id, "S-CUST-1");
    assert_eq!(plan.remaining_pool_count, 0);
}
