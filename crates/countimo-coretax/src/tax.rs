use rust_decimal::{Decimal, RoundingStrategy};

use crate::error::CoreTaxError;
use crate::types::{
    CoreTaxInvoiceTaxInput, CoreTaxLineTaxCalculation, CoreTaxRounding, CoreTaxTaxCalculation,
    CoreTaxTaxConfig, NonDppNilaiLainOtherBasePolicy,
};

/// Rounds a `Decimal` value according to the selected [`CoreTaxRounding`] policy
/// and normalizes negative zero (`-0`) to `Decimal::ZERO`.
pub fn round_coretax_amount(value: Decimal, rounding: CoreTaxRounding) -> Decimal {
    let rounded = match rounding {
        CoreTaxRounding::HalfUpDp2 => {
            value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
        }
        CoreTaxRounding::FloorRupiah => {
            value.round_dp_with_strategy(0, RoundingStrategy::ToNegativeInfinity)
        }
    };
    if rounded.is_zero() {
        Decimal::ZERO
    } else {
        rounded
    }
}

/// Returns `true` when optional text has non-whitespace content.
pub(crate) fn has_non_empty_text(value: Option<&str>) -> bool {
    value.is_some_and(|s| !s.trim().is_empty())
}

pub(crate) fn calculate_invoice_tax_impl(
    input: &CoreTaxInvoiceTaxInput,
    config: &CoreTaxTaxConfig,
) -> Result<CoreTaxTaxCalculation, CoreTaxError> {
    if input.lines.is_empty() {
        return Err(CoreTaxError::InvalidTaxInput(
            "faktur pajak harus memiliki minimal satu baris barang/jasa".to_owned(),
        ));
    }
    if config.default_vat_rate < Decimal::ZERO {
        return Err(CoreTaxError::InvalidTaxInput(
            "tarif PPN bawaan tidak boleh negatif".to_owned(),
        ));
    }

    let uses_dpp_nilai_lain = input.transaction_code.uses_dpp_nilai_lain();
    let requires_facility_info = input.transaction_code.requires_facility_info();
    let has_complete_facility_info = !requires_facility_info
        || (has_non_empty_text(input.add_info.as_deref())
            && has_non_empty_text(input.facility_stamp.as_deref()));

    let eleven = Decimal::from(11);
    let twelve = Decimal::from(12);
    let hundred = Decimal::from(100);
    let twelve_hundred = Decimal::from(1200);

    let mut calculated_lines = Vec::with_capacity(input.lines.len());
    let mut total_tax_base = Decimal::ZERO;
    let mut total_other_tax_base = Decimal::ZERO;
    let mut total_vat_amount = Decimal::ZERO;
    let mut total_stlg_amount = Decimal::ZERO;

    for line in &input.lines {
        if line.qty <= Decimal::ZERO {
            return Err(CoreTaxError::InvalidTaxInput(format!(
                "baris {}: kuantitas harus lebih besar dari 0",
                line.line_no
            )));
        }
        if line.unit_price < Decimal::ZERO {
            return Err(CoreTaxError::InvalidTaxInput(format!(
                "baris {}: harga satuan tidak boleh negatif",
                line.line_no
            )));
        }
        if line.discount < Decimal::ZERO {
            return Err(CoreTaxError::InvalidTaxInput(format!(
                "baris {}: diskon tidak boleh negatif",
                line.line_no
            )));
        }
        if line.stlg_rate < Decimal::ZERO {
            return Err(CoreTaxError::InvalidTaxInput(format!(
                "baris {}: tarif PPnBM (STLG) tidak boleh negatif",
                line.line_no
            )));
        }

        let vat_rate = if uses_dpp_nilai_lain {
            let expected = twelve;
            if let Some(explicit) = line.vat_rate
                && explicit != expected
            {
                return Err(CoreTaxError::InvalidTaxInput(format!(
                    "baris {}: kode transaksi 04 (PMK 131/2024) wajib menggunakan tarif PPN 12%, bukan {explicit}%",
                    line.line_no
                )));
            }
            expected
        } else {
            let rate = line.vat_rate.unwrap_or(config.default_vat_rate);
            if rate < Decimal::ZERO {
                return Err(CoreTaxError::InvalidTaxInput(format!(
                    "baris {}: tarif PPN tidak boleh negatif",
                    line.line_no
                )));
            }
            rate
        };

        let gross_raw = line.qty.checked_mul(line.unit_price).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow perkalian kuantitas dan harga satuan",
                line.line_no
            ))
        })?;
        if line.discount > gross_raw {
            return Err(CoreTaxError::InvalidTaxInput(format!(
                "baris {}: diskon ({}) melebihi nilai bruto ({gross_raw})",
                line.line_no, line.discount
            )));
        }
        let net_raw = gross_raw.checked_sub(line.discount).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow pengurangan diskon",
                line.line_no
            ))
        })?;

        let tax_base_raw = if line.price_includes_vat {
            let effective_vat_ratio = if uses_dpp_nilai_lain {
                let vat_num = eleven.checked_mul(vat_rate).ok_or_else(|| {
                    CoreTaxError::InvalidTaxInput(format!(
                        "baris {}: overflow tarif efektif PPN",
                        line.line_no
                    ))
                })?;
                vat_num / twelve_hundred
            } else {
                vat_rate / hundred
            };
            let stlg_ratio = line.stlg_rate / hundred;
            let divisor = Decimal::ONE
                .checked_add(effective_vat_ratio)
                .and_then(|v| v.checked_add(stlg_ratio))
                .ok_or_else(|| {
                    CoreTaxError::InvalidTaxInput(format!(
                        "baris {}: overflow pembagi harga inklusif pajak",
                        line.line_no
                    ))
                })?;
            if divisor <= Decimal::ZERO {
                return Err(CoreTaxError::InvalidTaxInput(format!(
                    "baris {}: pembagi harga inklusif pajak tidak valid",
                    line.line_no
                )));
            }
            net_raw.checked_div(divisor).ok_or_else(|| {
                CoreTaxError::InvalidTaxInput(format!(
                    "baris {}: overflow pembagian harga inklusif pajak",
                    line.line_no
                ))
            })?
        } else {
            net_raw
        };

        let tax_base = round_coretax_amount(tax_base_raw, config.rounding);

        let other_tax_base = if uses_dpp_nilai_lain {
            let numerator = tax_base.checked_mul(eleven).ok_or_else(|| {
                CoreTaxError::InvalidTaxInput(format!(
                    "baris {}: overflow perhitungan DPP Nilai Lain",
                    line.line_no
                ))
            })?;
            round_coretax_amount(numerator / twelve, config.rounding)
        } else {
            match config.non_dpp_nilai_lain_other_base {
                NonDppNilaiLainOtherBasePolicy::Zero => Decimal::ZERO,
                NonDppNilaiLainOtherBasePolicy::SameAsTaxBase => tax_base,
            }
        };

        let vat_basis = if uses_dpp_nilai_lain {
            other_tax_base
        } else {
            tax_base
        };
        let vat_numerator = vat_basis.checked_mul(vat_rate).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow perhitungan PPN",
                line.line_no
            ))
        })?;
        let vat_amount = round_coretax_amount(vat_numerator / hundred, config.rounding);

        let stlg_numerator = tax_base.checked_mul(line.stlg_rate).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow perhitungan PPnBM (STLG)",
                line.line_no
            ))
        })?;
        let stlg_amount = round_coretax_amount(stlg_numerator / hundred, config.rounding);

        total_tax_base = total_tax_base.checked_add(tax_base).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow penjumlahan total DPP (TaxBase)",
                line.line_no
            ))
        })?;
        total_other_tax_base = total_other_tax_base
            .checked_add(other_tax_base)
            .ok_or_else(|| {
                CoreTaxError::InvalidTaxInput(format!(
                    "baris {}: overflow penjumlahan total DPP Nilai Lain (OtherTaxBase)",
                    line.line_no
                ))
            })?;
        total_vat_amount = total_vat_amount.checked_add(vat_amount).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow penjumlahan total PPN (VAT)",
                line.line_no
            ))
        })?;
        total_stlg_amount = total_stlg_amount.checked_add(stlg_amount).ok_or_else(|| {
            CoreTaxError::InvalidTaxInput(format!(
                "baris {}: overflow penjumlahan total PPnBM (STLG)",
                line.line_no
            ))
        })?;

        calculated_lines.push(CoreTaxLineTaxCalculation {
            line_no: line.line_no,
            item_code: line.item_code.clone(),
            item_name: line.item_name.clone(),
            opt: line.opt,
            goods_service_code: line.goods_service_code.clone(),
            unit_code: line.unit_code.clone(),
            qty: line.qty,
            unit_price: line.unit_price,
            gross_amount: gross_raw,
            discount: line.discount,
            tax_base,
            other_tax_base,
            vat_rate,
            vat_amount,
            stlg_rate: line.stlg_rate,
            stlg_amount,
        });
    }

    Ok(CoreTaxTaxCalculation {
        transaction_code: input.transaction_code,
        rounding: config.rounding,
        requires_facility_info,
        uses_dpp_nilai_lain,
        has_complete_facility_info,
        lines: calculated_lines,
        total_tax_base,
        total_other_tax_base,
        total_vat_amount,
        total_stlg_amount,
    })
}
