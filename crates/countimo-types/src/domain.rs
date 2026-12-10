use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::CountimoError;

/// Inventory cost valuation method matching `doc_company.valuation_method` and `doc_item.valuation_method`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ValuationMethod {
    #[default]
    #[serde(rename = "FIFO")]
    Fifo,
    #[serde(rename = "Moving Average")]
    MovingAverage,
    #[serde(rename = "LIFO")]
    Lifo,
}

impl ValuationMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fifo => "FIFO",
            Self::MovingAverage => "Moving Average",
            Self::Lifo => "LIFO",
        }
    }
}

impl fmt::Display for ValuationMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ValuationMethod {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "FIFO" | "Fifo" | "fifo" => Ok(Self::Fifo),
            "Moving Average" | "MovingAverage" | "moving_average" => Ok(Self::MovingAverage),
            "LIFO" | "Lifo" | "lifo" => Ok(Self::Lifo),
            other => Err(CountimoError::ValidationFailed(format!(
                "metode valuasi tidak dikenal: {other}"
            ))),
        }
    }
}

/// Exact 13 `Stock Entry` purposes matching the `doc_stock_entry.purpose` PostgreSQL CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StockEntryPurpose {
    #[serde(rename = "Material Issue")]
    MaterialIssue,
    #[serde(rename = "Material Receipt")]
    MaterialReceipt,
    #[serde(rename = "Material Transfer")]
    MaterialTransfer,
    #[serde(rename = "Material Transfer for Manufacture")]
    MaterialTransferForManufacture,
    #[serde(rename = "Material Consumption for Manufacture")]
    MaterialConsumptionForManufacture,
    #[serde(rename = "Manufacture")]
    Manufacture,
    #[serde(rename = "Repack")]
    Repack,
    #[serde(rename = "Send to Subcontractor")]
    SendToSubcontractor,
    #[serde(rename = "Disassemble")]
    Disassemble,
    #[serde(rename = "Receive from Customer")]
    ReceiveFromCustomer,
    #[serde(rename = "Return Raw Material to Customer")]
    ReturnRawMaterialToCustomer,
    #[serde(rename = "Subcontracting Delivery")]
    SubcontractingDelivery,
    #[serde(rename = "Subcontracting Return")]
    SubcontractingReturn,
}

impl StockEntryPurpose {
    pub const ALL: [Self; 13] = [
        Self::MaterialIssue,
        Self::MaterialReceipt,
        Self::MaterialTransfer,
        Self::MaterialTransferForManufacture,
        Self::MaterialConsumptionForManufacture,
        Self::Manufacture,
        Self::Repack,
        Self::SendToSubcontractor,
        Self::Disassemble,
        Self::ReceiveFromCustomer,
        Self::ReturnRawMaterialToCustomer,
        Self::SubcontractingDelivery,
        Self::SubcontractingReturn,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MaterialIssue => "Material Issue",
            Self::MaterialReceipt => "Material Receipt",
            Self::MaterialTransfer => "Material Transfer",
            Self::MaterialTransferForManufacture => "Material Transfer for Manufacture",
            Self::MaterialConsumptionForManufacture => "Material Consumption for Manufacture",
            Self::Manufacture => "Manufacture",
            Self::Repack => "Repack",
            Self::SendToSubcontractor => "Send to Subcontractor",
            Self::Disassemble => "Disassemble",
            Self::ReceiveFromCustomer => "Receive from Customer",
            Self::ReturnRawMaterialToCustomer => "Return Raw Material to Customer",
            Self::SubcontractingDelivery => "Subcontracting Delivery",
            Self::SubcontractingReturn => "Subcontracting Return",
        }
    }
}

impl fmt::Display for StockEntryPurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for StockEntryPurpose {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        Self::ALL
            .into_iter()
            .find(|v| v.as_str() == trimmed)
            .ok_or_else(|| {
                CountimoError::ValidationFailed(format!(
                    "tujuan Stock Entry tidak dikenal: {trimmed}"
                ))
            })
    }
}

/// Indonesian DJP CoreTax VAT transaction codes (`01`..`09`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TaxTransactionCode {
    #[serde(rename = "01")]
    Code01,
    #[serde(rename = "02")]
    Code02,
    #[serde(rename = "03")]
    Code03,
    #[serde(rename = "04")]
    Code04,
    #[serde(rename = "05")]
    Code05,
    #[serde(rename = "06")]
    Code06,
    #[serde(rename = "07")]
    Code07,
    #[serde(rename = "08")]
    Code08,
    #[serde(rename = "09")]
    Code09,
}

impl TaxTransactionCode {
    pub const ALL: [Self; 9] = [
        Self::Code01,
        Self::Code02,
        Self::Code03,
        Self::Code04,
        Self::Code05,
        Self::Code06,
        Self::Code07,
        Self::Code08,
        Self::Code09,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Code01 => "01",
            Self::Code02 => "02",
            Self::Code03 => "03",
            Self::Code04 => "04",
            Self::Code05 => "05",
            Self::Code06 => "06",
            Self::Code07 => "07",
            Self::Code08 => "08",
            Self::Code09 => "09",
        }
    }

    /// Returns `true` when code `04` (DPP Nilai Lain `11/12` under PMK 131/2024) applies.
    pub const fn uses_dpp_nilai_lain(self) -> bool {
        matches!(self, Self::Code04)
    }

    /// Returns `true` when `AddInfo` and `FacilityStamp` are mandatory (`07` or `08`).
    pub const fn requires_facility_info(self) -> bool {
        matches!(self, Self::Code07 | Self::Code08)
    }
}

impl fmt::Display for TaxTransactionCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaxTransactionCode {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        Self::ALL
            .into_iter()
            .find(|c| c.as_str() == trimmed)
            .ok_or_else(|| {
                CountimoError::ValidationFailed(format!(
                    "kode transaksi CoreTax tidak valid (harus 01..09): {trimmed}"
                ))
            })
    }
}

/// Physical page dimensions in millimeters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DimensionsMm {
    pub width_mm: f32,
    pub height_mm: f32,
}

impl DimensionsMm {
    pub const fn new(width_mm: f32, height_mm: f32) -> Self {
        Self {
            width_mm,
            height_mm,
        }
    }

    pub fn is_valid(self) -> bool {
        self.width_mm.is_finite()
            && self.height_mm.is_finite()
            && self.width_mm > 0.0
            && self.height_mm > 0.0
    }
}

/// Supported print paper presets and custom millimeter dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum PaperSize {
    #[default]
    A4,
    A5,
    F4,
    Letter,
    Thermal58,
    Thermal80,
    Custom(DimensionsMm),
}

impl PaperSize {
    pub const fn dimensions_mm(self) -> DimensionsMm {
        match self {
            Self::A4 => DimensionsMm::new(210.0, 297.0),
            Self::A5 => DimensionsMm::new(148.0, 210.0),
            Self::F4 => DimensionsMm::new(215.0, 330.0),
            Self::Letter => DimensionsMm::new(215.9, 279.4),
            Self::Thermal58 => DimensionsMm::new(58.0, 210.0),
            Self::Thermal80 => DimensionsMm::new(80.0, 297.0),
            Self::Custom(dims) => dims,
        }
    }

    /// Maps to the PostgreSQL `doc_print_format.paper_size` string value.
    pub const fn db_value(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A5 => "A5",
            Self::F4 => "F4",
            Self::Letter => "Letter",
            Self::Thermal58 => "Receipt 58 mm",
            Self::Thermal80 => "Receipt 80 mm",
            Self::Custom(_) => "Custom",
        }
    }

    pub const fn is_thermal(self) -> bool {
        matches!(self, Self::Thermal58 | Self::Thermal80)
    }

    pub fn from_db_str(
        raw: &str,
        custom_dims: Option<DimensionsMm>,
    ) -> Result<Self, CountimoError> {
        match raw.trim() {
            "A4" => Ok(Self::A4),
            "A5" => Ok(Self::A5),
            "F4" => Ok(Self::F4),
            "Letter" => Ok(Self::Letter),
            "Receipt 58 mm" | "Thermal58" => Ok(Self::Thermal58),
            "Receipt 80 mm" | "Thermal80" => Ok(Self::Thermal80),
            "Custom" => {
                let dims = custom_dims.ok_or_else(|| {
                    CountimoError::ValidationFailed(
                        "ukuran kertas Custom memerlukan dimensi width_mm dan height_mm".to_owned(),
                    )
                })?;
                if !dims.is_valid() {
                    return Err(CountimoError::ValidationFailed(
                        "dimensi kertas Custom harus > 0 mm".to_owned(),
                    ));
                }
                Ok(Self::Custom(dims))
            }
            other => Err(CountimoError::ValidationFailed(format!(
                "ukuran kertas tidak dikenal: {other}"
            ))),
        }
    }
}

impl fmt::Display for PaperSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Custom(dims) => write!(f, "Custom({}x{})", dims.width_mm, dims.height_mm),
            other => f.write_str(other.db_value()),
        }
    }
}

impl FromStr for PaperSize {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if let Some(inner) = trimmed
            .strip_prefix("Custom(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let (w_str, h_str) = inner.split_once('x').ok_or_else(|| {
                CountimoError::ValidationFailed(format!(
                    "format Custom harus Custom(<lebar>x<tinggi>): {trimmed}"
                ))
            })?;
            let width_mm: f32 = w_str.trim().parse().map_err(|_| {
                CountimoError::ValidationFailed(format!("lebar Custom tidak valid: {w_str}"))
            })?;
            let height_mm: f32 = h_str.trim().parse().map_err(|_| {
                CountimoError::ValidationFailed(format!("tinggi Custom tidak valid: {h_str}"))
            })?;
            let dims = DimensionsMm::new(width_mm, height_mm);
            if !dims.is_valid() {
                return Err(CountimoError::ValidationFailed(
                    "dimensi kertas Custom harus > 0 mm".to_owned(),
                ));
            }
            return Ok(Self::Custom(dims));
        }
        Self::from_db_str(trimmed, None)
    }
}

/// Risk tier for registered Phase 2 `DomainProvider` actions enforced at `/prepare` & `/execute`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainActionRisk {
    DraftMapper,
    FinalAction,
}

impl DomainActionRisk {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DraftMapper => "draft_mapper",
            Self::FinalAction => "final_action",
        }
    }

    pub const fn allows_draft_only_mode(self) -> bool {
        matches!(self, Self::DraftMapper)
    }

    pub const fn requires_full_confirmation(self) -> bool {
        matches!(self, Self::FinalAction)
    }
}

impl fmt::Display for DomainActionRisk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DomainActionRisk {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "draft_mapper" | "DraftMapper" => Ok(Self::DraftMapper),
            "final_action" | "FinalAction" => Ok(Self::FinalAction),
            other => Err(CountimoError::ValidationFailed(format!(
                "klasifikasi risiko aksi domain tidak dikenal: {other}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valuation_method_round_trip_and_display() {
        for (variant, expected) in [
            (ValuationMethod::Fifo, "FIFO"),
            (ValuationMethod::MovingAverage, "Moving Average"),
            (ValuationMethod::Lifo, "LIFO"),
        ] {
            assert_eq!(variant.as_str(), expected);
            assert_eq!(variant.to_string(), expected);
            assert_eq!(ValuationMethod::from_str(expected).unwrap(), variant);
            let json = serde_json::to_string(&variant).unwrap();
            assert_eq!(json, format!("\"{expected}\""));
            let back: ValuationMethod = serde_json::from_str(&json).unwrap();
            assert_eq!(back, variant);
        }
        assert!(ValuationMethod::from_str("Weighted").is_err());
    }

    #[test]
    fn stock_entry_purpose_has_exact_13_variants_matching_schema() {
        let expected = [
            "Material Issue",
            "Material Receipt",
            "Material Transfer",
            "Material Transfer for Manufacture",
            "Material Consumption for Manufacture",
            "Manufacture",
            "Repack",
            "Send to Subcontractor",
            "Disassemble",
            "Receive from Customer",
            "Return Raw Material to Customer",
            "Subcontracting Delivery",
            "Subcontracting Return",
        ];
        assert_eq!(StockEntryPurpose::ALL.len(), 13);
        for (variant, db_str) in StockEntryPurpose::ALL.iter().zip(expected.iter()) {
            assert_eq!(variant.as_str(), *db_str);
            assert_eq!(variant.to_string(), *db_str);
            assert_eq!(StockEntryPurpose::from_str(db_str).unwrap(), *variant);
            let json = serde_json::to_string(variant).unwrap();
            assert_eq!(json, format!("\"{db_str}\""));
            let back: StockEntryPurpose = serde_json::from_str(&json).unwrap();
            assert_eq!(back, *variant);
        }
        assert!(StockEntryPurpose::from_str("Unknown Purpose").is_err());
    }

    #[test]
    fn tax_transaction_code_01_to_09_round_trip_and_flags() {
        assert_eq!(TaxTransactionCode::ALL.len(), 9);
        for (idx, code) in TaxTransactionCode::ALL.iter().enumerate() {
            let expected = format!("{:02}", idx + 1);
            assert_eq!(code.as_str(), expected);
            assert_eq!(code.to_string(), expected);
            assert_eq!(TaxTransactionCode::from_str(&expected).unwrap(), *code);
            let json = serde_json::to_string(code).unwrap();
            assert_eq!(json, format!("\"{expected}\""));
            let back: TaxTransactionCode = serde_json::from_str(&json).unwrap();
            assert_eq!(back, *code);
        }
        assert!(TaxTransactionCode::Code04.uses_dpp_nilai_lain());
        assert!(!TaxTransactionCode::Code01.uses_dpp_nilai_lain());
        assert!(TaxTransactionCode::Code07.requires_facility_info());
        assert!(TaxTransactionCode::Code08.requires_facility_info());
        assert!(!TaxTransactionCode::Code04.requires_facility_info());
        assert!(TaxTransactionCode::from_str("10").is_err());
    }

    #[test]
    fn paper_size_dimensions_db_mapping_and_serde() {
        assert_eq!(
            PaperSize::A4.dimensions_mm(),
            DimensionsMm::new(210.0, 297.0)
        );
        assert_eq!(
            PaperSize::A5.dimensions_mm(),
            DimensionsMm::new(148.0, 210.0)
        );
        assert_eq!(
            PaperSize::F4.dimensions_mm(),
            DimensionsMm::new(215.0, 330.0)
        );
        assert_eq!(
            PaperSize::Letter.dimensions_mm(),
            DimensionsMm::new(215.9, 279.4)
        );
        assert_eq!(
            PaperSize::Thermal58.dimensions_mm(),
            DimensionsMm::new(58.0, 210.0)
        );
        assert_eq!(
            PaperSize::Thermal80.dimensions_mm(),
            DimensionsMm::new(80.0, 297.0)
        );
        assert!(PaperSize::Thermal58.is_thermal());
        assert!(PaperSize::Thermal80.is_thermal());
        assert!(!PaperSize::F4.is_thermal());

        let custom = PaperSize::Custom(DimensionsMm::new(105.0, 148.5));
        assert_eq!(custom.dimensions_mm(), DimensionsMm::new(105.0, 148.5));
        assert_eq!(custom.db_value(), "Custom");
        assert_eq!(custom.to_string(), "Custom(105x148.5)");
        assert_eq!(PaperSize::from_str("Custom(105x148.5)").unwrap(), custom);
        assert_eq!(
            PaperSize::from_db_str("Custom", Some(DimensionsMm::new(105.0, 148.5))).unwrap(),
            custom
        );

        for size in [
            PaperSize::A4,
            PaperSize::A5,
            PaperSize::F4,
            PaperSize::Letter,
            PaperSize::Thermal58,
            PaperSize::Thermal80,
            custom,
        ] {
            assert!(size.dimensions_mm().is_valid());
            let json = serde_json::to_string(&size).unwrap();
            let back: PaperSize = serde_json::from_str(&json).unwrap();
            assert_eq!(back, size);
        }

        assert!(PaperSize::from_str("Custom(0x100)").is_err());
        assert!(PaperSize::from_db_str("Custom", None).is_err());
        assert!(PaperSize::from_db_str("F4", None).unwrap() == PaperSize::F4);
    }

    #[test]
    fn domain_action_risk_round_trip_and_policies() {
        for (risk, wire) in [
            (DomainActionRisk::DraftMapper, "draft_mapper"),
            (DomainActionRisk::FinalAction, "final_action"),
        ] {
            assert_eq!(risk.as_str(), wire);
            assert_eq!(risk.to_string(), wire);
            assert_eq!(DomainActionRisk::from_str(wire).unwrap(), risk);
            let json = serde_json::to_string(&risk).unwrap();
            assert_eq!(json, format!("\"{wire}\""));
            let back: DomainActionRisk = serde_json::from_str(&json).unwrap();
            assert_eq!(back, risk);
        }
        assert!(DomainActionRisk::DraftMapper.allows_draft_only_mode());
        assert!(!DomainActionRisk::DraftMapper.requires_full_confirmation());
        assert!(!DomainActionRisk::FinalAction.allows_draft_only_mode());
        assert!(DomainActionRisk::FinalAction.requires_full_confirmation());
        assert!(DomainActionRisk::from_str("unknown").is_err());
    }
}
