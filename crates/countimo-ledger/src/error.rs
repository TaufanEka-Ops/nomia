use chrono::NaiveDate;
use countimo_types::CountimoError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Domain errors returned by [`crate::LedgerEngine`] and [`crate::reports`].
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LedgerError {
    #[error("akun '{account}' tidak ditemukan pada bagan akun perusahaan")]
    AccountNotFound { account: String },

    #[error(
        "akun '{account}' adalah akun induk (is_group = true) dan tidak boleh diposting langsung"
    )]
    GroupAccountPosting { account: String },

    #[error("akun '{account}' berstatus nonaktif (disabled = true) dan tidak boleh diposting")]
    DisabledAccountPosting { account: String },

    #[error(
        "akun '{account}' dibekukan (freeze_account = Yes) dan pengguna tidak memiliki izin pengubah akun beku"
    )]
    FrozenAccountPosting { account: String },

    #[error(
        "tanggal posting {posting_date} berada pada/sebelum batas pembekuan periode akuntansi ({frozen_till_date})"
    )]
    FrozenPeriodViolation {
        posting_date: NaiveDate,
        frozen_till_date: NaiveDate,
    },

    #[error(
        "ketidakcocokan perusahaan pada {context}: diharapkan '{expected}', ditemukan '{found}'"
    )]
    CompanyMismatch {
        expected: String,
        found: String,
        context: String,
    },

    #[error("akun '{account}' bertipe {account_type} wajib menyertakan party_type dan party")]
    MissingPartyForReceivablePayable {
        account: String,
        account_type: String,
    },

    #[error(
        "selisih pembulatan {residual_base} berada dalam toleransi {tolerance}, tetapi round_off_account belum diatur"
    )]
    MissingRoundOffAccount {
        residual_base: Decimal,
        tolerance: Decimal,
    },

    #[error(
        "voucher {voucher_type} '{voucher_no}' tidak seimbang pada mata uang dasar: debit={total_debit_base}, kredit={total_credit_base}, selisih={difference_base} (toleransi={tolerance})"
    )]
    UnbalancedVoucher {
        voucher_type: String,
        voucher_no: String,
        total_debit_base: Decimal,
        total_credit_base: Decimal,
        difference_base: Decimal,
        tolerance: Decimal,
    },

    #[error(
        "voucher {voucher_type} '{voucher_no}' tidak seimbang pada mata uang transaksi {currency}: debit={total_debit_trx}, kredit={total_credit_trx}, selisih={difference_trx}"
    )]
    UnbalancedTransactionCurrency {
        voucher_type: String,
        voucher_no: String,
        currency: String,
        total_debit_trx: Decimal,
        total_credit_trx: Decimal,
        difference_trx: Decimal,
    },

    #[error("input voucher akuntansi tidak valid: {0}")]
    InvalidVoucherInput(String),

    #[error("pembatalan jurnal tidak valid: {0}")]
    InvalidCancelInput(String),

    #[error("perhitungan delta jurnal penyesuaian tidak valid: {0}")]
    InvalidDeltaInput(String),

    #[error("parameter laporan keuangan tidak valid: {0}")]
    InvalidReportInput(String),

    #[error("overflow aritmetika Decimal pada perhitungan jurnal: {0}")]
    DecimalOverflow(String),
}

impl From<LedgerError> for CountimoError {
    fn from(err: LedgerError) -> Self {
        match err {
            LedgerError::AccountNotFound { .. } => Self::NotFound(err.to_string()),
            LedgerError::FrozenAccountPosting { .. }
            | LedgerError::FrozenPeriodViolation { .. } => Self::Forbidden(err.to_string()),
            LedgerError::InvalidCancelInput(_) => Self::Conflict(err.to_string()),
            LedgerError::DecimalOverflow(_) => Self::InvalidDecimal(err.to_string()),
            LedgerError::GroupAccountPosting { .. }
            | LedgerError::DisabledAccountPosting { .. }
            | LedgerError::CompanyMismatch { .. }
            | LedgerError::MissingPartyForReceivablePayable { .. }
            | LedgerError::MissingRoundOffAccount { .. }
            | LedgerError::UnbalancedVoucher { .. }
            | LedgerError::UnbalancedTransactionCurrency { .. }
            | LedgerError::InvalidVoucherInput(_)
            | LedgerError::InvalidDeltaInput(_)
            | LedgerError::InvalidReportInput(_) => Self::ValidationFailed(err.to_string()),
        }
    }
}
