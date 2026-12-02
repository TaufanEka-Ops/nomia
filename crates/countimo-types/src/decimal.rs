use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::CountimoError;

fn parse_decimal_strict(raw: &str) -> Result<Decimal, CountimoError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CountimoError::InvalidDecimal("string kosong".to_owned()));
    }
    Decimal::from_str(trimmed)
        .map_err(|err| CountimoError::InvalidDecimal(format!("{trimmed:?}: {err}")))
}

fn format_thousands_dots(digits: &str) -> String {
    let bytes = digits.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + len / 3);
    for (idx, &ch) in bytes.iter().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch as char);
    }
    out
}

/// Monetary value backed by `rust_decimal::Decimal` and always serialized as a JSON string.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Money(#[serde(with = "rust_decimal::serde::str")] Decimal);

/// Physical/inventory quantity backed by `rust_decimal::Decimal` and serialized as a JSON string.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Quantity(#[serde(with = "rust_decimal::serde::str")] Decimal);

/// Percentage value (e.g. `11.0000` for 11%) backed by `rust_decimal::Decimal` and serialized as a JSON string.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Percent(#[serde(with = "rust_decimal::serde::str")] Decimal);

impl Money {
    pub const fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub fn parse(raw: &str) -> Result<Self, CountimoError> {
        parse_decimal_strict(raw).map(Self)
    }

    pub const fn as_decimal(self) -> Decimal {
        self.0
    }

    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, CountimoError> {
        self.0
            .checked_add(rhs.0)
            .map(Self)
            .ok_or_else(|| CountimoError::InvalidDecimal("overflow penjumlahan".to_owned()))
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, CountimoError> {
        self.0
            .checked_sub(rhs.0)
            .map(Self)
            .ok_or_else(|| CountimoError::InvalidDecimal("overflow pengurangan".to_owned()))
    }

    /// Formats money using Indonesian Rupiah conventions (`Rp 1.250.000,50`).
    pub fn format_idr(self) -> String {
        let sign = if self.0.is_sign_negative() && !self.0.is_zero() {
            "-"
        } else {
            ""
        };
        let abs_str = self.0.abs().normalize().to_string();
        let (int_part, frac_part) = match abs_str.split_once('.') {
            Some((i, f)) => (i, f),
            None => (abs_str.as_str(), ""),
        };
        let grouped = format_thousands_dots(int_part);
        let frac = match frac_part.len() {
            0 => "00".to_owned(),
            1 => format!("{frac_part}0"),
            _ => frac_part.to_owned(),
        };
        format!("{sign}Rp {grouped},{frac}")
    }
}

impl FromStr for Money {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Quantity {
    pub const fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub fn parse(raw: &str) -> Result<Self, CountimoError> {
        parse_decimal_strict(raw).map(Self)
    }

    pub const fn as_decimal(self) -> Decimal {
        self.0
    }
}

impl FromStr for Quantity {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Percent {
    pub const fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub fn parse(raw: &str) -> Result<Self, CountimoError> {
        parse_decimal_strict(raw).map(Self)
    }

    pub const fn as_decimal(self) -> Decimal {
        self.0
    }
}

impl FromStr for Percent {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}
