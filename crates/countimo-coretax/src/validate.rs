use std::collections::HashSet;

use rust_decimal::Decimal;

use crate::error::{
    BatchValidationReport, BatchValidationSummary, CoreTaxError, InvoiceValidationIssue,
    ValidationIssueCode,
};
use crate::tax::round_coretax_amount;
use crate::types::{
    BuyerDocumentType, CoreTaxBatch, CoreTaxRounding, CoreTaxStatus, TaxInvoiceOpt,
};
use crate::xml::find_invalid_xml_1_0_char;

pub(crate) const ZEROS_16: &str = "0000000000000000";

/// Returns `true` when `value` consists solely of `expected_len` ASCII digits.
pub fn is_exact_ascii_digits(value: &str, expected_len: usize) -> bool {
    value.len() == expected_len && value.bytes().all(|b| b.is_ascii_digit())
}

/// Returns `true` when `value` is non-empty and every byte is `'0'`.
pub fn is_all_zeros(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b == b'0')
}

/// Strips standard NPWP/NITKU punctuation (`.`, `-`, whitespace) and validates a 16-digit non-zero NPWP.
pub fn normalize_npwp_16(raw: &str) -> Result<String, CoreTaxError> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !matches!(c, '.' | '-') && !c.is_ascii_whitespace())
        .collect();
    if !is_exact_ascii_digits(&cleaned, 16) || is_all_zeros(&cleaned) {
        return Err(CoreTaxError::InvalidIdentifier(format!(
            "NPWP harus terdiri dari tepat 16 digit angka non-nol (diterima: '{raw}')"
        )));
    }
    Ok(cleaned)
}

/// Composes a 22-digit NITKU (`SellerIDTKU`/`BuyerIDTKU`) from a 16-digit NPWP and either
/// a 6-digit NITKU suffix (e.g. `"000000"`) or an already-complete 22-digit NITKU.
pub fn compose_nitku_22(tin_16: &str, nitku_or_suffix: &str) -> Result<String, CoreTaxError> {
    let normalized_tin = normalize_npwp_16(tin_16)?;
    let cleaned_nitku: String = nitku_or_suffix
        .chars()
        .filter(|c| !matches!(c, '.' | '-') && !c.is_ascii_whitespace())
        .collect();

    if is_exact_ascii_digits(&cleaned_nitku, 6) {
        return Ok(format!("{normalized_tin}{cleaned_nitku}"));
    }
    if is_exact_ascii_digits(&cleaned_nitku, 22) && !is_all_zeros(&cleaned_nitku) {
        if !cleaned_nitku.starts_with(&normalized_tin) {
            return Err(CoreTaxError::InvalidIdentifier(format!(
                "16 digit awal NITKU ('{}') harus sama dengan NPWP penjual ('{normalized_tin}')",
                &cleaned_nitku[..16]
            )));
        }
        return Ok(cleaned_nitku);
    }

    Err(CoreTaxError::InvalidIdentifier(format!(
        "NITKU harus berupa akhiran 6 digit atau lengkap 22 digit angka (diterima: '{nitku_or_suffix}')"
    )))
}

fn push_issue(
    issues: &mut Vec<InvoiceValidationIssue>,
    invoice_id: Option<&str>,
    field: impl Into<String>,
    code: ValidationIssueCode,
    message: impl Into<String>,
) {
    issues.push(InvoiceValidationIssue {
        invoice_id: invoice_id.map(str::to_owned),
        field: field.into(),
        code,
        message: message.into(),
    });
}

fn is_blank_opt(value: Option<&str>) -> bool {
    value.is_none_or(|s| s.trim().is_empty())
}

fn check_xml_chars(
    issues: &mut Vec<InvoiceValidationIssue>,
    invoice_id: Option<&str>,
    field: impl Into<String>,
    value: &str,
) {
    if let Some(bad) = find_invalid_xml_1_0_char(value) {
        push_issue(
            issues,
            invoice_id,
            field,
            ValidationIssueCode::InvalidXmlCharacter,
            format!(
                "mengandung karakter kontrol ilegal untuk XML 1.0 (U+{:04X})",
                bad as u32
            ),
        );
    }
}

fn check_opt_xml_chars(
    issues: &mut Vec<InvoiceValidationIssue>,
    invoice_id: Option<&str>,
    field: impl Into<String>,
    value: Option<&str>,
) {
    if let Some(v) = value {
        check_xml_chars(issues, invoice_id, field, v);
    }
}

pub(crate) fn validate_batch_impl(
    batch: &CoreTaxBatch,
) -> Result<BatchValidationSummary, CoreTaxError> {
    let mut issues = Vec::new();

    if batch.batch_id.trim().is_empty() {
        push_issue(
            &mut issues,
            None,
            "batch_id",
            ValidationIssueCode::EmptyBatchId,
            "ID batch CoreTax tidak boleh kosong",
        );
    }

    let seller_tin_valid =
        is_exact_ascii_digits(&batch.seller_tin, 16) && !is_all_zeros(&batch.seller_tin);
    if !seller_tin_valid {
        push_issue(
            &mut issues,
            None,
            "seller_tin",
            ValidationIssueCode::InvalidSellerTin,
            format!(
                "NPWP penjual harus tepat 16 digit angka non-nol (diterima: '{}')",
                batch.seller_tin
            ),
        );
    }

    if batch.invoices.is_empty() {
        push_issue(
            &mut issues,
            None,
            "invoices",
            ValidationIssueCode::EmptyBatch,
            "batch CoreTax harus berisi minimal satu faktur pajak",
        );
    }

    let mut seen_invoice_ids: HashSet<&str> = HashSet::new();
    let mut seen_nsfps: HashSet<&str> = HashSet::new();

    let mut batch_tax_base = Some(Decimal::ZERO);
    let mut batch_other_tax_base = Some(Decimal::ZERO);
    let mut batch_vat = Some(Decimal::ZERO);
    let mut batch_stlg = Some(Decimal::ZERO);
    let mut replacement_count = 0usize;

    let twelve = Decimal::from(12);
    let eleven = Decimal::from(11);
    let hundred = Decimal::from(100);
    let tolerance_dp2 = Decimal::new(1, 2);

    for inv in &batch.invoices {
        let inv_label = if inv.invoice_id.trim().is_empty() {
            "<tanpa-id>"
        } else {
            inv.invoice_id.as_str()
        };

        if inv.invoice_id.trim().is_empty() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "invoice_id",
                ValidationIssueCode::MissingInvoiceId,
                "ID faktur penjualan tidak boleh kosong",
            );
        } else if !seen_invoice_ids.insert(inv.invoice_id.as_str()) {
            push_issue(
                &mut issues,
                Some(inv_label),
                "invoice_id",
                ValidationIssueCode::DuplicateInvoiceId,
                format!("duplikat invoice_id '{}' dalam satu batch", inv.invoice_id),
            );
        }

        if let Some(ref nsfp) = inv.tax_invoice_number {
            let trimmed = nsfp.trim();
            if !trimmed.is_empty() && !seen_nsfps.insert(trimmed) {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "tax_invoice_number",
                    ValidationIssueCode::DuplicateTaxInvoiceNumber,
                    format!("nomor faktur pajak (NSFP) '{trimmed}' duplikat dalam satu batch"),
                );
            }
        }

        if !is_exact_ascii_digits(&inv.seller_idtku, 22) || is_all_zeros(&inv.seller_idtku) {
            push_issue(
                &mut issues,
                Some(inv_label),
                "seller_idtku",
                ValidationIssueCode::InvalidSellerIdtku,
                format!(
                    "SellerIDTKU harus tepat 22 digit angka non-nol (diterima: '{}')",
                    inv.seller_idtku
                ),
            );
        } else if seller_tin_valid && !inv.seller_idtku.starts_with(&batch.seller_tin) {
            push_issue(
                &mut issues,
                Some(inv_label),
                "seller_idtku",
                ValidationIssueCode::InvalidSellerIdtku,
                format!(
                    "16 digit awal SellerIDTKU ('{}') harus sama dengan seller_tin ('{}')",
                    &inv.seller_idtku[..16],
                    batch.seller_tin
                ),
            );
        }

        if inv.is_replacement != (inv.tax_invoice_opt == TaxInvoiceOpt::Replacement) {
            push_issue(
                &mut issues,
                Some(inv_label),
                "tax_invoice_opt",
                ValidationIssueCode::ReplacementOptMismatch,
                format!(
                    "ketidakkonsistenan status faktur pengganti: is_replacement={} tetapi tax_invoice_opt={}",
                    inv.is_replacement,
                    inv.tax_invoice_opt.as_str()
                ),
            );
        }

        if inv.is_replacement {
            replacement_count += 1;
        }

        if inv.coretax_status == Some(CoreTaxStatus::Approved) && !inv.is_replacement {
            push_issue(
                &mut issues,
                Some(inv_label),
                "coretax_status",
                ValidationIssueCode::AlreadyApprovedWithoutReplacement,
                "faktur berstatus APPROVED tidak dapat diekspor ulang kecuali ditandai sebagai faktur pengganti (is_replacement = true)",
            );
        }

        if let Some(ref active_batch) = inv.active_exporter_batch {
            let trimmed_active = active_batch.trim();
            if !trimmed_active.is_empty()
                && trimmed_active != batch.batch_id.trim()
                && !inv.is_replacement
            {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "active_exporter_batch",
                    ValidationIssueCode::AssignedToOtherActiveBatch,
                    format!(
                        "faktur sudah terikat ke batch ekspor aktif lain ('{trimmed_active}') tanpa tanda faktur pengganti"
                    ),
                );
            }
        }

        if inv.transaction_code.requires_facility_info() {
            if is_blank_opt(inv.add_info.as_deref()) {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "add_info",
                    ValidationIssueCode::MissingFacilityInfo,
                    format!(
                        "kode transaksi {} wajib mengisi informasi tambahan (AddInfo)",
                        inv.transaction_code.as_str()
                    ),
                );
            }
            if is_blank_opt(inv.facility_stamp.as_deref()) {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "facility_stamp",
                    ValidationIssueCode::MissingFacilityInfo,
                    format!(
                        "kode transaksi {} wajib mengisi cap fasilitas (FacilityStamp)",
                        inv.transaction_code.as_str()
                    ),
                );
            }
        }

        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "add_info",
            inv.add_info.as_deref(),
        );
        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "custom_doc",
            inv.custom_doc.as_deref(),
        );
        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "custom_doc_month_year",
            inv.custom_doc_month_year.as_deref(),
        );
        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "ref_desc",
            inv.ref_desc.as_deref(),
        );
        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "facility_stamp",
            inv.facility_stamp.as_deref(),
        );
        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "buyer_document_number",
            inv.buyer_document_number.as_deref(),
        );
        check_xml_chars(
            &mut issues,
            Some(inv_label),
            "buyer_country",
            &inv.buyer_country,
        );
        check_xml_chars(&mut issues, Some(inv_label), "buyer_name", &inv.buyer_name);
        check_xml_chars(
            &mut issues,
            Some(inv_label),
            "buyer_address",
            &inv.buyer_address,
        );
        check_opt_xml_chars(
            &mut issues,
            Some(inv_label),
            "buyer_email",
            inv.buyer_email.as_deref(),
        );

        if inv.buyer_name.trim().is_empty() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "buyer_name",
                ValidationIssueCode::MissingBuyerName,
                "nama pembeli tidak boleh kosong",
            );
        }
        if inv.buyer_address.trim().is_empty() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "buyer_address",
                ValidationIssueCode::MissingBuyerAddress,
                "alamat pembeli tidak boleh kosong",
            );
        }
        if inv.buyer_country.trim().is_empty() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "buyer_country",
                ValidationIssueCode::MissingBuyerCountry,
                "kode negara pembeli tidak boleh kosong",
            );
        }

        match inv.buyer_document {
            BuyerDocumentType::Tin => {
                if inv.buyer_tin == ZEROS_16 {
                    // NIK-in-TIN mode: BuyerTin = 16 zeros + valid 16-digit non-zero NIK in buyer_document_number
                    let nik_ok = inv
                        .buyer_document_number
                        .as_deref()
                        .is_some_and(|n| is_exact_ascii_digits(n, 16) && !is_all_zeros(n));
                    if !nik_ok {
                        push_issue(
                            &mut issues,
                            Some(inv_label),
                            "buyer_document_number",
                            ValidationIssueCode::InvalidBuyerDocumentNumber,
                            "pembeli dengan BuyerTin 0000000000000000 wajib menyertakan NIK 16 digit non-nol pada buyer_document_number",
                        );
                    }
                    if let Some(ref idtku) = inv.buyer_idtku
                        && !is_exact_ascii_digits(idtku, 22)
                    {
                        push_issue(
                            &mut issues,
                            Some(inv_label),
                            "buyer_idtku",
                            ValidationIssueCode::InvalidBuyerIdtku,
                            format!(
                                "BuyerIDTKU bila diisi harus 22 digit angka (diterima: '{idtku}')"
                            ),
                        );
                    }
                } else {
                    if !is_exact_ascii_digits(&inv.buyer_tin, 16) || is_all_zeros(&inv.buyer_tin) {
                        push_issue(
                            &mut issues,
                            Some(inv_label),
                            "buyer_tin",
                            ValidationIssueCode::InvalidBuyerTin,
                            format!(
                                "NPWP pembeli untuk tipe TIN harus 16 digit angka non-nol atau 0000000000000000 untuk NIK (diterima: '{}')",
                                inv.buyer_tin
                            ),
                        );
                    }
                    if let Some(ref idtku) = inv.buyer_idtku
                        && (!is_exact_ascii_digits(idtku, 22) || is_all_zeros(idtku))
                    {
                        push_issue(
                            &mut issues,
                            Some(inv_label),
                            "buyer_idtku",
                            ValidationIssueCode::InvalidBuyerIdtku,
                            format!(
                                "BuyerIDTKU pembeli NPWP harus 22 digit angka non-nol (diterima: '{idtku}')"
                            ),
                        );
                    }
                }
            }
            BuyerDocumentType::NationalId => {
                if inv.buyer_tin != ZEROS_16 {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        "buyer_tin",
                        ValidationIssueCode::InvalidBuyerTin,
                        format!(
                            "pembeli tipe National ID (NIK) wajib memiliki BuyerTin '0000000000000000' (diterima: '{}')",
                            inv.buyer_tin
                        ),
                    );
                }
                let nik_ok = inv
                    .buyer_document_number
                    .as_deref()
                    .is_some_and(|n| is_exact_ascii_digits(n, 16) && !is_all_zeros(n));
                if !nik_ok {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        "buyer_document_number",
                        ValidationIssueCode::InvalidBuyerDocumentNumber,
                        "pembeli tipe National ID wajib menyertakan NIK tepat 16 digit angka non-nol",
                    );
                }
                if let Some(ref idtku) = inv.buyer_idtku
                    && !is_exact_ascii_digits(idtku, 22)
                {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        "buyer_idtku",
                        ValidationIssueCode::InvalidBuyerIdtku,
                        format!("BuyerIDTKU bila diisi harus 22 digit angka (diterima: '{idtku}')"),
                    );
                }
            }
            BuyerDocumentType::Passport | BuyerDocumentType::OtherId => {
                if inv.buyer_tin != ZEROS_16 {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        "buyer_tin",
                        ValidationIssueCode::InvalidBuyerTin,
                        format!(
                            "pembeli tipe {} wajib memiliki BuyerTin '0000000000000000' (diterima: '{}')",
                            inv.buyer_document.as_str(),
                            inv.buyer_tin
                        ),
                    );
                }
                if is_blank_opt(inv.buyer_document_number.as_deref()) {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        "buyer_document_number",
                        ValidationIssueCode::InvalidBuyerDocumentNumber,
                        format!(
                            "pembeli tipe {} wajib menyertakan nomor dokumen",
                            inv.buyer_document.as_str()
                        ),
                    );
                }
                if let Some(ref idtku) = inv.buyer_idtku
                    && !is_exact_ascii_digits(idtku, 22)
                {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        "buyer_idtku",
                        ValidationIssueCode::InvalidBuyerIdtku,
                        format!("BuyerIDTKU bila diisi harus 22 digit angka (diterima: '{idtku}')"),
                    );
                }
            }
        }

        if inv.lines.is_empty() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "lines",
                ValidationIssueCode::EmptyLines,
                "faktur pajak harus memiliki minimal satu baris barang/jasa",
            );
        }

        let mut sum_tax_base = Some(Decimal::ZERO);
        let mut sum_other_tax_base = Some(Decimal::ZERO);
        let mut sum_vat = Some(Decimal::ZERO);
        let mut sum_stlg = Some(Decimal::ZERO);

        for (idx, line) in inv.lines.iter().enumerate() {
            let line_prefix = format!("lines[{idx}]");
            check_xml_chars(
                &mut issues,
                Some(inv_label),
                format!("{line_prefix}.code"),
                &line.code,
            );
            check_xml_chars(
                &mut issues,
                Some(inv_label),
                format!("{line_prefix}.name"),
                &line.name,
            );
            check_xml_chars(
                &mut issues,
                Some(inv_label),
                format!("{line_prefix}.unit_code"),
                &line.unit_code,
            );
            if line.code.trim().is_empty() {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.code"),
                    ValidationIssueCode::InvalidLineItem,
                    "kode barang/jasa CoreTax tidak boleh kosong",
                );
            }
            if line.name.trim().is_empty() {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.name"),
                    ValidationIssueCode::InvalidLineItem,
                    "nama barang/jasa tidak boleh kosong",
                );
            }
            if line.unit_code.trim().is_empty() {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.unit_code"),
                    ValidationIssueCode::InvalidLineItem,
                    "kode satuan (Unit) CoreTax tidak boleh kosong",
                );
            }
            if line.qty <= Decimal::ZERO {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.qty"),
                    ValidationIssueCode::InvalidLineItem,
                    "kuantitas baris harus > 0",
                );
            }
            if line.price < Decimal::ZERO {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.price"),
                    ValidationIssueCode::InvalidLineItem,
                    "harga satuan tidak boleh negatif",
                );
            }
            if line.total_discount < Decimal::ZERO {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.total_discount"),
                    ValidationIssueCode::InvalidLineItem,
                    "diskon baris tidak boleh negatif",
                );
            } else if let Some(gross) = line.price.checked_mul(line.qty)
                && line.total_discount > gross
            {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    format!("{line_prefix}.total_discount"),
                    ValidationIssueCode::InvalidLineItem,
                    format!(
                        "diskon baris ({}) melebihi bruto ({gross})",
                        line.total_discount
                    ),
                );
            }

            if line.tax_base < Decimal::ZERO
                || line.other_tax_base < Decimal::ZERO
                || line.vat_rate < Decimal::ZERO
                || line.vat < Decimal::ZERO
                || line.stlg_rate < Decimal::ZERO
                || line.stlg < Decimal::ZERO
            {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    line_prefix.clone(),
                    ValidationIssueCode::InvalidLineItem,
                    "nilai DPP, DPP Nilai Lain, tarif, PPN, dan PPnBM tidak boleh negatif",
                );
            }

            if inv.transaction_code.uses_dpp_nilai_lain() {
                if line.vat_rate != twelve {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        format!("{line_prefix}.vat_rate"),
                        ValidationIssueCode::InvalidVatRateForCode04,
                        format!(
                            "kode transaksi 04 (PMK 131/2024) wajib memiliki VATRate 12%, bukan {}%",
                            line.vat_rate
                        ),
                    );
                }

                if let Some(other_numerator) = line.tax_base.checked_mul(eleven) {
                    let expected_other_half_up =
                        round_coretax_amount(other_numerator / twelve, CoreTaxRounding::HalfUpDp2);
                    let expected_other_floor = round_coretax_amount(
                        other_numerator / twelve,
                        CoreTaxRounding::FloorRupiah,
                    );
                    let other_ok = line
                        .other_tax_base
                        .checked_sub(expected_other_half_up)
                        .is_some_and(|diff| diff.abs() <= tolerance_dp2)
                        || line.other_tax_base == expected_other_floor;
                    if !other_ok {
                        push_issue(
                            &mut issues,
                            Some(inv_label),
                            format!("{line_prefix}.other_tax_base"),
                            ValidationIssueCode::InvalidOtherTaxBaseMath,
                            format!(
                                "OtherTaxBase ({}) tidak sesuai aturan 11/12 dari TaxBase ({}) (diharapkan {} atau {})",
                                line.other_tax_base,
                                line.tax_base,
                                expected_other_half_up,
                                expected_other_floor
                            ),
                        );
                    }
                } else {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        format!("{line_prefix}.other_tax_base"),
                        ValidationIssueCode::InvalidOtherTaxBaseMath,
                        format!(
                            "TaxBase ({}) mengalami overflow saat menghitung DPP Nilai Lain (11/12)",
                            line.tax_base
                        ),
                    );
                }

                if let Some(vat_numerator) = line.other_tax_base.checked_mul(line.vat_rate) {
                    let expected_vat_half_up =
                        round_coretax_amount(vat_numerator / hundred, CoreTaxRounding::HalfUpDp2);
                    let expected_vat_floor =
                        round_coretax_amount(vat_numerator / hundred, CoreTaxRounding::FloorRupiah);
                    let vat_ok = line
                        .vat
                        .checked_sub(expected_vat_half_up)
                        .is_some_and(|diff| diff.abs() <= tolerance_dp2)
                        || line.vat == expected_vat_floor;
                    if !vat_ok {
                        push_issue(
                            &mut issues,
                            Some(inv_label),
                            format!("{line_prefix}.vat"),
                            ValidationIssueCode::InvalidOtherTaxBaseMath,
                            format!(
                                "VAT ({}) tidak konsisten dengan OtherTaxBase ({}) * {}% (diharapkan {} atau {})",
                                line.vat,
                                line.other_tax_base,
                                line.vat_rate,
                                expected_vat_half_up,
                                expected_vat_floor
                            ),
                        );
                    }
                } else {
                    push_issue(
                        &mut issues,
                        Some(inv_label),
                        format!("{line_prefix}.vat"),
                        ValidationIssueCode::InvalidOtherTaxBaseMath,
                        format!(
                            "OtherTaxBase ({}) * VATRate ({}%) mengalami overflow",
                            line.other_tax_base, line.vat_rate
                        ),
                    );
                }
            }

            sum_tax_base = sum_tax_base.and_then(|acc| acc.checked_add(line.tax_base));
            sum_other_tax_base =
                sum_other_tax_base.and_then(|acc| acc.checked_add(line.other_tax_base));
            sum_vat = sum_vat.and_then(|acc| acc.checked_add(line.vat));
            sum_stlg = sum_stlg.and_then(|acc| acc.checked_add(line.stlg));
        }

        match sum_tax_base {
            Some(sum) if sum == inv.total_tax_base => {}
            Some(sum) => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_tax_base",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    format!(
                        "total DPP header ({}) tidak sama dengan jumlah baris ({sum})",
                        inv.total_tax_base
                    ),
                );
            }
            None => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_tax_base",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    "penjumlahan DPP baris melebihi batas maksimum Decimal",
                );
            }
        }
        match sum_other_tax_base {
            Some(sum) if sum == inv.total_other_tax_base => {}
            Some(sum) => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_other_tax_base",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    format!(
                        "total DPP Nilai Lain header ({}) tidak sama dengan jumlah baris ({sum})",
                        inv.total_other_tax_base
                    ),
                );
            }
            None => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_other_tax_base",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    "penjumlahan DPP Nilai Lain baris melebihi batas maksimum Decimal",
                );
            }
        }
        match sum_vat {
            Some(sum) if sum == inv.total_vat_amount => {}
            Some(sum) => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_vat_amount",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    format!(
                        "total PPN header ({}) tidak sama dengan jumlah baris ({sum})",
                        inv.total_vat_amount
                    ),
                );
            }
            None => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_vat_amount",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    "penjumlahan PPN baris melebihi batas maksimum Decimal",
                );
            }
        }
        match sum_stlg {
            Some(sum) if sum == inv.total_stlg_amount => {}
            Some(sum) => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_stlg_amount",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    format!(
                        "total PPnBM header ({}) tidak sama dengan jumlah baris ({sum})",
                        inv.total_stlg_amount
                    ),
                );
            }
            None => {
                push_issue(
                    &mut issues,
                    Some(inv_label),
                    "total_stlg_amount",
                    ValidationIssueCode::HeaderLineTotalMismatch,
                    "penjumlahan PPnBM baris melebihi batas maksimum Decimal",
                );
            }
        }

        let prev_batch_tax_base = batch_tax_base;
        batch_tax_base = batch_tax_base.and_then(|acc| acc.checked_add(inv.total_tax_base));
        if prev_batch_tax_base.is_some() && batch_tax_base.is_none() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "total_tax_base",
                ValidationIssueCode::HeaderLineTotalMismatch,
                "akumulasi total DPP batch melebihi batas maksimum Decimal",
            );
        }

        let prev_batch_other_tax_base = batch_other_tax_base;
        batch_other_tax_base =
            batch_other_tax_base.and_then(|acc| acc.checked_add(inv.total_other_tax_base));
        if prev_batch_other_tax_base.is_some() && batch_other_tax_base.is_none() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "total_other_tax_base",
                ValidationIssueCode::HeaderLineTotalMismatch,
                "akumulasi total DPP Nilai Lain batch melebihi batas maksimum Decimal",
            );
        }

        let prev_batch_vat = batch_vat;
        batch_vat = batch_vat.and_then(|acc| acc.checked_add(inv.total_vat_amount));
        if prev_batch_vat.is_some() && batch_vat.is_none() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "total_vat_amount",
                ValidationIssueCode::HeaderLineTotalMismatch,
                "akumulasi total PPN batch melebihi batas maksimum Decimal",
            );
        }

        let prev_batch_stlg = batch_stlg;
        batch_stlg = batch_stlg.and_then(|acc| acc.checked_add(inv.total_stlg_amount));
        if prev_batch_stlg.is_some() && batch_stlg.is_none() {
            push_issue(
                &mut issues,
                Some(inv_label),
                "total_stlg_amount",
                ValidationIssueCode::HeaderLineTotalMismatch,
                "akumulasi total PPnBM batch melebihi batas maksimum Decimal",
            );
        }
    }

    if issues.is_empty() {
        Ok(BatchValidationSummary {
            batch_id: batch.batch_id.clone(),
            invoice_count: batch.invoices.len(),
            total_tax_base: batch_tax_base.unwrap_or(Decimal::ZERO),
            total_other_tax_base: batch_other_tax_base.unwrap_or(Decimal::ZERO),
            total_vat_amount: batch_vat.unwrap_or(Decimal::ZERO),
            total_stlg_amount: batch_stlg.unwrap_or(Decimal::ZERO),
            replacement_count,
        })
    } else {
        Err(CoreTaxError::BatchValidationFailed(BatchValidationReport {
            batch_id: batch.batch_id.clone(),
            invoice_count: batch.invoices.len(),
            issues,
        }))
    }
}
