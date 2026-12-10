use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::LedgerError;
use crate::posting::{checked_add, checked_sub, normalize_zero};
use crate::types::{
    AccountReportType, AccountRootType, LedgerAccountMeta, PartyLedgerAccountType, PlannedGlEntry,
    PlannedPaymentLedgerEntry,
};

// ============================================================================
// 1. General Ledger (Buku Besar)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneralLedgerFilter {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub account: Option<String>,
    pub party_type: Option<String>,
    pub party: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub voucher_no: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneralLedgerRow {
    pub posting_date: NaiveDate,
    pub account: String,
    pub voucher_type: String,
    pub voucher_no: String,
    pub party_type: Option<String>,
    pub party: Option<String>,
    pub against: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Running signed balance (`opening_balance + cumulative(debit - credit)`).
    pub running_balance: Decimal,
    pub remarks: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneralLedgerReport {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub opening_debit: Decimal,
    pub opening_credit: Decimal,
    pub opening_balance: Decimal,
    pub rows: Vec<GeneralLedgerRow>,
    pub period_debit: Decimal,
    pub period_credit: Decimal,
    pub closing_debit: Decimal,
    pub closing_credit: Decimal,
    pub closing_balance: Decimal,
}

pub fn general_ledger(
    entries: &[PlannedGlEntry],
    filter: &GeneralLedgerFilter,
) -> Result<GeneralLedgerReport, LedgerError> {
    validate_date_range(&filter.company, filter.from_date, filter.to_date)?;

    let mut opening_debit = Decimal::ZERO;
    let mut opening_credit = Decimal::ZERO;
    let mut period_candidates: Vec<(usize, &PlannedGlEntry)> = Vec::new();

    for (idx, e) in entries.iter().enumerate() {
        if e.is_cancelled || e.company != filter.company || e.posting_date > filter.to_date {
            continue;
        }
        if !matches_opt(&filter.account, Some(&e.account))
            || !matches_opt(&filter.party_type, e.party_type.as_deref())
            || !matches_opt(&filter.party, e.party.as_deref())
            || !matches_opt(&filter.cost_center, e.cost_center.as_deref())
            || !matches_opt(&filter.project, e.project.as_deref())
            || !matches_opt(&filter.finance_book, e.finance_book.as_deref())
            || !matches_opt(&filter.voucher_no, Some(&e.voucher_no))
        {
            continue;
        }

        let is_opening_entry = e.posting_date < filter.from_date
            || (e.posting_date == filter.from_date && e.is_opening.is_yes());
        if is_opening_entry {
            opening_debit = checked_add(opening_debit, e.debit, "gl opening_debit")?;
            opening_credit = checked_add(opening_credit, e.credit, "gl opening_credit")?;
        } else {
            period_candidates.push((idx, e));
        }
    }

    period_candidates.sort_by(|(idx_a, a), (idx_b, b)| {
        a.posting_date
            .cmp(&b.posting_date)
            .then_with(|| a.voucher_type.cmp(&b.voucher_type))
            .then_with(|| a.voucher_no.cmp(&b.voucher_no))
            .then_with(|| a.account.cmp(&b.account))
            .then_with(|| idx_a.cmp(idx_b))
    });

    let opening_balance = checked_sub(opening_debit, opening_credit, "gl opening_balance")?;
    let mut running_balance = opening_balance;
    let mut period_debit = Decimal::ZERO;
    let mut period_credit = Decimal::ZERO;
    let mut rows = Vec::with_capacity(period_candidates.len());

    for (_, e) in period_candidates {
        period_debit = checked_add(period_debit, e.debit, "gl period_debit")?;
        period_credit = checked_add(period_credit, e.credit, "gl period_credit")?;
        let delta = checked_sub(e.debit, e.credit, "gl row delta")?;
        running_balance = checked_add(running_balance, delta, "gl running_balance")?;
        rows.push(GeneralLedgerRow {
            posting_date: e.posting_date,
            account: e.account.clone(),
            voucher_type: e.voucher_type.clone(),
            voucher_no: e.voucher_no.clone(),
            party_type: e.party_type.clone(),
            party: e.party.clone(),
            against: e.against.clone(),
            cost_center: e.cost_center.clone(),
            project: e.project.clone(),
            debit: e.debit,
            credit: e.credit,
            running_balance,
            remarks: e.remarks.clone(),
        });
    }

    let closing_debit = checked_add(opening_debit, period_debit, "gl closing_debit")?;
    let closing_credit = checked_add(opening_credit, period_credit, "gl closing_credit")?;

    Ok(GeneralLedgerReport {
        company: filter.company.clone(),
        from_date: filter.from_date,
        to_date: filter.to_date,
        opening_debit,
        opening_credit,
        opening_balance,
        rows,
        period_debit,
        period_credit,
        closing_debit,
        closing_credit,
        closing_balance: running_balance,
    })
}

// ============================================================================
// 2. Trial Balance (Neraca Saldo — Nested-Set lft..rgt Roll-Up)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceFilter {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub include_zero_accounts: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceRow {
    pub account: String,
    pub account_name: Option<String>,
    pub account_number: Option<String>,
    pub parent_account: Option<String>,
    pub root_type: AccountRootType,
    pub is_group: bool,
    pub lft: i32,
    pub rgt: i32,
    pub depth: usize,
    pub opening_debit: Decimal,
    pub opening_credit: Decimal,
    pub period_debit: Decimal,
    pub period_credit: Decimal,
    pub closing_debit: Decimal,
    pub closing_credit: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceReport {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub rows: Vec<TrialBalanceRow>,
    pub total_opening_debit: Decimal,
    pub total_opening_credit: Decimal,
    pub total_period_debit: Decimal,
    pub total_period_credit: Decimal,
    pub total_closing_debit: Decimal,
    pub total_closing_credit: Decimal,
}

#[derive(Default, Clone, Copy)]
struct DirectMovement {
    opening_net: Decimal, // debit - credit
    period_debit: Decimal,
    period_credit: Decimal,
}

pub fn trial_balance(
    accounts: &[LedgerAccountMeta],
    entries: &[PlannedGlEntry],
    filter: &TrialBalanceFilter,
) -> Result<TrialBalanceReport, LedgerError> {
    validate_date_range(&filter.company, filter.from_date, filter.to_date)?;

    let company_accounts = sorted_company_accounts(accounts, &filter.company);
    let mut direct: BTreeMap<String, DirectMovement> = BTreeMap::new();

    for e in entries {
        if e.is_cancelled || e.company != filter.company || e.posting_date > filter.to_date {
            continue;
        }
        if !matches_opt(&filter.cost_center, e.cost_center.as_deref())
            || !matches_opt(&filter.project, e.project.as_deref())
            || !matches_opt(&filter.finance_book, e.finance_book.as_deref())
        {
            continue;
        }
        let slot = direct.entry(e.account.clone()).or_default();
        let is_opening_entry = e.posting_date < filter.from_date
            || (e.posting_date == filter.from_date && e.is_opening.is_yes());
        if is_opening_entry {
            let delta = checked_sub(e.debit, e.credit, "tb opening delta")?;
            slot.opening_net = checked_add(slot.opening_net, delta, "tb opening_net")?;
        } else {
            slot.period_debit = checked_add(slot.period_debit, e.debit, "tb period_debit")?;
            slot.period_credit = checked_add(slot.period_credit, e.credit, "tb period_credit")?;
        }
    }

    let mut total_opening_debit = Decimal::ZERO;
    let mut total_opening_credit = Decimal::ZERO;
    let mut total_period_debit = Decimal::ZERO;
    let mut total_period_credit = Decimal::ZERO;
    let mut total_closing_debit = Decimal::ZERO;
    let mut total_closing_credit = Decimal::ZERO;

    for mov in direct.values() {
        let (od, oc) = split_net_dr_cr(mov.opening_net);
        total_opening_debit = checked_add(total_opening_debit, od, "tb tot open dr")?;
        total_opening_credit = checked_add(total_opening_credit, oc, "tb tot open cr")?;
        total_period_debit = checked_add(total_period_debit, mov.period_debit, "tb tot per dr")?;
        total_period_credit = checked_add(total_period_credit, mov.period_credit, "tb tot per cr")?;
        let closing_net = checked_add(
            mov.opening_net,
            checked_sub(mov.period_debit, mov.period_credit, "tb per diff")?,
            "tb closing_net",
        )?;
        let (cd, cc) = split_net_dr_cr(closing_net);
        total_closing_debit = checked_add(total_closing_debit, cd, "tb tot close dr")?;
        total_closing_credit = checked_add(total_closing_credit, cc, "tb tot close cr")?;
    }

    let mut rows = Vec::with_capacity(company_accounts.len());
    for node in &company_accounts {
        let descendants = collect_subtree_names(node, &company_accounts);
        let mut open_net = Decimal::ZERO;
        let mut per_dr = Decimal::ZERO;
        let mut per_cr = Decimal::ZERO;

        for name in &descendants {
            if let Some(mov) = direct.get(name) {
                open_net = checked_add(open_net, mov.opening_net, "tb rollup open")?;
                per_dr = checked_add(per_dr, mov.period_debit, "tb rollup dr")?;
                per_cr = checked_add(per_cr, mov.period_credit, "tb rollup cr")?;
            }
        }

        let close_net = checked_add(
            open_net,
            checked_sub(per_dr, per_cr, "tb node per diff")?,
            "tb node close",
        )?;
        let (opening_debit, opening_credit) = split_net_dr_cr(open_net);
        let (closing_debit, closing_credit) = split_net_dr_cr(close_net);

        let all_zero = opening_debit.is_zero()
            && opening_credit.is_zero()
            && per_dr.is_zero()
            && per_cr.is_zero()
            && closing_debit.is_zero()
            && closing_credit.is_zero();
        if all_zero && !filter.include_zero_accounts {
            continue;
        }

        rows.push(TrialBalanceRow {
            account: node.name.clone(),
            account_name: node.account_name.clone(),
            account_number: node.account_number.clone(),
            parent_account: node.parent_account.clone(),
            root_type: node.root_type,
            is_group: node.is_group,
            lft: node.lft,
            rgt: node.rgt,
            depth: compute_account_depth(node, &company_accounts),
            opening_debit,
            opening_credit,
            period_debit: per_dr,
            period_credit: per_cr,
            closing_debit,
            closing_credit,
        });
    }

    Ok(TrialBalanceReport {
        company: filter.company.clone(),
        from_date: filter.from_date,
        to_date: filter.to_date,
        rows,
        total_opening_debit,
        total_opening_credit,
        total_period_debit,
        total_period_credit,
        total_closing_debit,
        total_closing_credit,
    })
}

// ============================================================================
// 3. Profit and Loss (Laporan Laba Rugi)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfitAndLossFilter {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    /// When `true` (recommended default), excludes `Period Closing Voucher` entries so historical P&L remains visible after fiscal closing.
    pub exclude_period_closing: bool,
    pub include_zero_accounts: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialStatementRow {
    pub account: String,
    pub account_name: Option<String>,
    pub account_number: Option<String>,
    pub parent_account: Option<String>,
    pub root_type: AccountRootType,
    pub is_group: bool,
    pub lft: i32,
    pub rgt: i32,
    pub depth: usize,
    /// Positive in the account's natural presentation sign (`Cr - Dr` for Income/Liability/Equity; `Dr - Cr` for Asset/Expense).
    pub amount: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfitAndLossReport {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub income_rows: Vec<FinancialStatementRow>,
    pub expense_rows: Vec<FinancialStatementRow>,
    pub total_income: Decimal,
    pub total_expense: Decimal,
    pub net_profit: Decimal,
}

pub fn profit_and_loss(
    accounts: &[LedgerAccountMeta],
    entries: &[PlannedGlEntry],
    filter: &ProfitAndLossFilter,
) -> Result<ProfitAndLossReport, LedgerError> {
    validate_date_range(&filter.company, filter.from_date, filter.to_date)?;

    let company_accounts = sorted_company_accounts(accounts, &filter.company);
    let account_map: BTreeMap<&str, &LedgerAccountMeta> = company_accounts
        .iter()
        .map(|a| (a.name.as_str(), *a))
        .collect();

    // Store raw `debit - credit` per account for `[from_date, to_date]`
    let mut direct_dr_minus_cr: BTreeMap<String, Decimal> = BTreeMap::new();
    for e in entries {
        if e.is_cancelled
            || e.company != filter.company
            || e.posting_date < filter.from_date
            || e.posting_date > filter.to_date
            || e.is_opening.is_yes()
        {
            continue;
        }
        if filter.exclude_period_closing && e.voucher_type == "Period Closing Voucher" {
            continue;
        }
        if !matches_opt(&filter.cost_center, e.cost_center.as_deref())
            || !matches_opt(&filter.project, e.project.as_deref())
            || !matches_opt(&filter.finance_book, e.finance_book.as_deref())
        {
            continue;
        }
        if let Some(meta) = account_map.get(e.account.as_str())
            && meta.report_type == AccountReportType::ProfitAndLoss
        {
            let delta = checked_sub(e.debit, e.credit, "pnl delta")?;
            let slot = direct_dr_minus_cr
                .entry(e.account.clone())
                .or_insert(Decimal::ZERO);
            *slot = checked_add(*slot, delta, "pnl direct")?;
        }
    }

    let mut total_income = Decimal::ZERO;
    let mut total_expense = Decimal::ZERO;
    for (acc_name, &dr_minus_cr) in &direct_dr_minus_cr {
        if let Some(meta) = account_map.get(acc_name.as_str()) {
            match meta.root_type {
                AccountRootType::Income => {
                    total_income =
                        checked_add(total_income, normalize_zero(-dr_minus_cr), "total_income")?;
                }
                AccountRootType::Expense => {
                    total_expense = checked_add(total_expense, dr_minus_cr, "total_expense")?;
                }
                _ => {}
            }
        }
    }

    let mut income_rows = Vec::new();
    let mut expense_rows = Vec::new();

    for node in &company_accounts {
        if node.report_type != AccountReportType::ProfitAndLoss {
            continue;
        }
        let descendants = collect_subtree_names(node, &company_accounts);
        let mut sum_dr_minus_cr = Decimal::ZERO;
        for name in &descendants {
            if let Some(&val) = direct_dr_minus_cr.get(name) {
                sum_dr_minus_cr = checked_add(sum_dr_minus_cr, val, "pnl rollup")?;
            }
        }
        let presented = match node.root_type {
            AccountRootType::Income => normalize_zero(-sum_dr_minus_cr),
            AccountRootType::Expense => sum_dr_minus_cr,
            _ => continue,
        };
        if presented.is_zero() && !filter.include_zero_accounts {
            continue;
        }
        let row = FinancialStatementRow {
            account: node.name.clone(),
            account_name: node.account_name.clone(),
            account_number: node.account_number.clone(),
            parent_account: node.parent_account.clone(),
            root_type: node.root_type,
            is_group: node.is_group,
            lft: node.lft,
            rgt: node.rgt,
            depth: compute_account_depth(node, &company_accounts),
            amount: presented,
        };
        match node.root_type {
            AccountRootType::Income => income_rows.push(row),
            AccountRootType::Expense => expense_rows.push(row),
            _ => {}
        }
    }

    let net_profit = checked_sub(total_income, total_expense, "net_profit")?;

    Ok(ProfitAndLossReport {
        company: filter.company.clone(),
        from_date: filter.from_date,
        to_date: filter.to_date,
        income_rows,
        expense_rows,
        total_income,
        total_expense,
        net_profit,
    })
}

// ============================================================================
// 4. Balance Sheet (Neraca)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceSheetFilter {
    pub company: String,
    pub as_of_date: NaiveDate,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub include_zero_accounts: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceSheetReport {
    pub company: String,
    pub as_of_date: NaiveDate,
    pub asset_rows: Vec<FinancialStatementRow>,
    pub liability_rows: Vec<FinancialStatementRow>,
    pub equity_rows: Vec<FinancialStatementRow>,
    pub total_assets: Decimal,
    pub total_liabilities: Decimal,
    pub total_equity: Decimal,
    /// Unclosed cumulative P&L (`Income - Expense`) up to `as_of_date` (`0` once closed by `Period Closing Voucher`).
    pub provisional_profit_or_loss: Decimal,
    pub total_liabilities_and_equity: Decimal,
}

pub fn balance_sheet(
    accounts: &[LedgerAccountMeta],
    entries: &[PlannedGlEntry],
    filter: &BalanceSheetFilter,
) -> Result<BalanceSheetReport, LedgerError> {
    if filter.company.trim().is_empty() {
        return Err(LedgerError::InvalidReportInput(
            "company pada filter laporan tidak boleh kosong".to_owned(),
        ));
    }

    let company_accounts = sorted_company_accounts(accounts, &filter.company);
    let account_map: BTreeMap<&str, &LedgerAccountMeta> = company_accounts
        .iter()
        .map(|a| (a.name.as_str(), *a))
        .collect();

    let mut direct_dr_minus_cr: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut provisional_profit_or_loss = Decimal::ZERO;

    for e in entries {
        if e.is_cancelled || e.company != filter.company || e.posting_date > filter.as_of_date {
            continue;
        }
        if !matches_opt(&filter.cost_center, e.cost_center.as_deref())
            || !matches_opt(&filter.project, e.project.as_deref())
            || !matches_opt(&filter.finance_book, e.finance_book.as_deref())
        {
            continue;
        }
        if let Some(meta) = account_map.get(e.account.as_str()) {
            let dr_minus_cr = checked_sub(e.debit, e.credit, "bs delta")?;
            if meta.report_type == AccountReportType::ProfitAndLoss {
                // Credit - Debit on P&L accounts = provisional net profit
                provisional_profit_or_loss = checked_sub(
                    provisional_profit_or_loss,
                    dr_minus_cr,
                    "provisional_profit_or_loss",
                )?;
            } else {
                let slot = direct_dr_minus_cr
                    .entry(e.account.clone())
                    .or_insert(Decimal::ZERO);
                *slot = checked_add(*slot, dr_minus_cr, "bs direct")?;
            }
        }
    }

    let mut total_assets = Decimal::ZERO;
    let mut total_liabilities = Decimal::ZERO;
    let mut total_equity = Decimal::ZERO;

    for (acc_name, &dr_minus_cr) in &direct_dr_minus_cr {
        if let Some(meta) = account_map.get(acc_name.as_str()) {
            match meta.root_type {
                AccountRootType::Asset => {
                    total_assets = checked_add(total_assets, dr_minus_cr, "total_assets")?;
                }
                AccountRootType::Liability => {
                    total_liabilities = checked_add(
                        total_liabilities,
                        normalize_zero(-dr_minus_cr),
                        "total_liabilities",
                    )?;
                }
                AccountRootType::Equity => {
                    total_equity =
                        checked_add(total_equity, normalize_zero(-dr_minus_cr), "total_equity")?;
                }
                _ => {}
            }
        }
    }

    let mut asset_rows = Vec::new();
    let mut liability_rows = Vec::new();
    let mut equity_rows = Vec::new();

    for node in &company_accounts {
        if node.report_type != AccountReportType::BalanceSheet {
            continue;
        }
        let descendants = collect_subtree_names(node, &company_accounts);
        let mut sum_dr_minus_cr = Decimal::ZERO;
        for name in &descendants {
            if let Some(&val) = direct_dr_minus_cr.get(name) {
                sum_dr_minus_cr = checked_add(sum_dr_minus_cr, val, "bs rollup")?;
            }
        }
        let presented = match node.root_type {
            AccountRootType::Asset => sum_dr_minus_cr,
            AccountRootType::Liability | AccountRootType::Equity => {
                normalize_zero(-sum_dr_minus_cr)
            }
            _ => continue,
        };
        if presented.is_zero() && !filter.include_zero_accounts {
            continue;
        }
        let row = FinancialStatementRow {
            account: node.name.clone(),
            account_name: node.account_name.clone(),
            account_number: node.account_number.clone(),
            parent_account: node.parent_account.clone(),
            root_type: node.root_type,
            is_group: node.is_group,
            lft: node.lft,
            rgt: node.rgt,
            depth: compute_account_depth(node, &company_accounts),
            amount: presented,
        };
        match node.root_type {
            AccountRootType::Asset => asset_rows.push(row),
            AccountRootType::Liability => liability_rows.push(row),
            AccountRootType::Equity => equity_rows.push(row),
            _ => {}
        }
    }

    let total_liabilities_and_equity = checked_add(
        checked_add(total_liabilities, total_equity, "liab + eq")?,
        provisional_profit_or_loss,
        "liab + eq + prov_pnl",
    )?;

    Ok(BalanceSheetReport {
        company: filter.company.clone(),
        as_of_date: filter.as_of_date,
        asset_rows,
        liability_rows,
        equity_rows,
        total_assets,
        total_liabilities,
        total_equity,
        provisional_profit_or_loss,
        total_liabilities_and_equity,
    })
}

// ============================================================================
// 5. Cash Flow (Laporan Arus Kas)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CashFlowSection {
    Operating,
    Investing,
    Financing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CashFlowFilter {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CashFlowAccountLine {
    pub section: CashFlowSection,
    pub counterpart_account: String,
    /// Positive (`> 0`) for cash inflow; negative (`< 0`) for cash outflow.
    pub net_cash_impact: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CashFlowReport {
    pub company: String,
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub opening_cash_balance: Decimal,
    pub operating_lines: Vec<CashFlowAccountLine>,
    pub investing_lines: Vec<CashFlowAccountLine>,
    pub financing_lines: Vec<CashFlowAccountLine>,
    pub net_operating_cash_flow: Decimal,
    pub net_investing_cash_flow: Decimal,
    pub net_financing_cash_flow: Decimal,
    pub net_cash_change: Decimal,
    pub closing_cash_balance: Decimal,
}

pub fn cash_flow(
    accounts: &[LedgerAccountMeta],
    entries: &[PlannedGlEntry],
    filter: &CashFlowFilter,
) -> Result<CashFlowReport, LedgerError> {
    validate_date_range(&filter.company, filter.from_date, filter.to_date)?;

    let account_map: BTreeMap<&str, &LedgerAccountMeta> = accounts
        .iter()
        .filter(|a| a.company == filter.company)
        .map(|a| (a.name.as_str(), a))
        .collect();

    let is_cash_acc = |acc_name: &str| -> bool {
        account_map
            .get(acc_name)
            .is_some_and(|m| m.kind.is_cash_or_bank())
    };

    let mut opening_cash_balance = Decimal::ZERO;
    let mut period_vouchers: BTreeMap<(NaiveDate, String, String), Vec<&PlannedGlEntry>> =
        BTreeMap::new();

    for e in entries {
        if e.is_cancelled || e.company != filter.company || e.posting_date > filter.to_date {
            continue;
        }
        if !matches_opt(&filter.cost_center, e.cost_center.as_deref())
            || !matches_opt(&filter.project, e.project.as_deref())
            || !matches_opt(&filter.finance_book, e.finance_book.as_deref())
        {
            continue;
        }

        let is_opening_entry = e.posting_date < filter.from_date
            || (e.posting_date == filter.from_date && e.is_opening.is_yes());
        if is_opening_entry {
            if is_cash_acc(&e.account) {
                let delta = checked_sub(e.debit, e.credit, "cf open delta")?;
                opening_cash_balance =
                    checked_add(opening_cash_balance, delta, "opening_cash_balance")?;
            }
        } else {
            period_vouchers
                .entry((e.posting_date, e.voucher_type.clone(), e.voucher_no.clone()))
                .or_default()
                .push(e);
        }
    }

    let mut section_buckets: BTreeMap<(CashFlowSection, String), Decimal> = BTreeMap::new();
    let mut net_cash_change = Decimal::ZERO;

    for rows in period_vouchers.values() {
        let mut voucher_cash_delta = Decimal::ZERO;
        for r in rows {
            if is_cash_acc(&r.account) {
                let d = checked_sub(r.debit, r.credit, "cf voucher cash")?;
                voucher_cash_delta = checked_add(voucher_cash_delta, d, "voucher_cash_delta")?;
            }
        }
        if voucher_cash_delta.is_zero() {
            continue;
        }
        net_cash_change = checked_add(net_cash_change, voucher_cash_delta, "net_cash_change")?;

        // Counterpart lines satisfy `SUM_{non_cash} (credit - debit) == voucher_cash_delta` when unfiltered;
        // if dimension filters select only part of a voucher, fall back any residual to Operating.
        let mut classified_sum = Decimal::ZERO;
        for r in rows {
            if is_cash_acc(&r.account) {
                continue;
            }
            let impact = checked_sub(r.credit, r.debit, "cf counterpart impact")?;
            if impact.is_zero() {
                continue;
            }
            let section = match account_map.get(r.account.as_str()) {
                Some(meta) if meta.kind.is_investing_asset() => CashFlowSection::Investing,
                Some(meta) if meta.root_type == AccountRootType::Equity => {
                    CashFlowSection::Financing
                }
                _ => CashFlowSection::Operating,
            };
            classified_sum = checked_add(classified_sum, impact, "cf classified_sum")?;
            let slot = section_buckets
                .entry((section, r.account.clone()))
                .or_insert(Decimal::ZERO);
            *slot = checked_add(*slot, impact, "cf bucket")?;
        }

        let unfiltered_residual = checked_sub(voucher_cash_delta, classified_sum, "cf residual")?;
        if !unfiltered_residual.is_zero() {
            let slot = section_buckets
                .entry((
                    CashFlowSection::Operating,
                    "Penyesuaian Dimensi Kas".to_owned(),
                ))
                .or_insert(Decimal::ZERO);
            *slot = checked_add(*slot, unfiltered_residual, "cf residual slot")?;
        }
    }

    let mut operating_lines = Vec::new();
    let mut investing_lines = Vec::new();
    let mut financing_lines = Vec::new();
    let mut net_operating_cash_flow = Decimal::ZERO;
    let mut net_investing_cash_flow = Decimal::ZERO;
    let mut net_financing_cash_flow = Decimal::ZERO;

    for ((section, account), impact) in section_buckets {
        if impact.is_zero() {
            continue;
        }
        let line = CashFlowAccountLine {
            section,
            counterpart_account: account,
            net_cash_impact: impact,
        };
        match section {
            CashFlowSection::Operating => {
                net_operating_cash_flow =
                    checked_add(net_operating_cash_flow, impact, "net_operating")?;
                operating_lines.push(line);
            }
            CashFlowSection::Investing => {
                net_investing_cash_flow =
                    checked_add(net_investing_cash_flow, impact, "net_investing")?;
                investing_lines.push(line);
            }
            CashFlowSection::Financing => {
                net_financing_cash_flow =
                    checked_add(net_financing_cash_flow, impact, "net_financing")?;
                financing_lines.push(line);
            }
        }
    }

    let closing_cash_balance = checked_add(
        opening_cash_balance,
        net_cash_change,
        "closing_cash_balance",
    )?;

    Ok(CashFlowReport {
        company: filter.company.clone(),
        from_date: filter.from_date,
        to_date: filter.to_date,
        opening_cash_balance,
        operating_lines,
        investing_lines,
        financing_lines,
        net_operating_cash_flow,
        net_investing_cash_flow,
        net_financing_cash_flow,
        net_cash_change,
        closing_cash_balance,
    })
}

// ============================================================================
// 6. Accounts Receivable / Payable Aging (Umur Piutang & Utang)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AgingDateBasis {
    #[default]
    DueDate,
    PostingDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountsAgingFilter {
    pub company: String,
    pub as_of_date: NaiveDate,
    pub account_type: PartyLedgerAccountType,
    pub party: Option<String>,
    pub age_by: AgingDateBasis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AgingBuckets {
    /// `<= 30` days (including current / not-yet-due invoices).
    pub bucket_0_30: Decimal,
    /// `31..=60` days.
    pub bucket_31_60: Decimal,
    /// `61..=90` days.
    pub bucket_61_90: Decimal,
    /// `91..=120` days.
    pub bucket_91_120: Decimal,
    /// `> 120` days.
    pub bucket_over_120: Decimal,
}

impl AgingBuckets {
    pub fn add_assign(&mut self, other: &Self) -> Result<(), LedgerError> {
        self.bucket_0_30 = checked_add(self.bucket_0_30, other.bucket_0_30, "bucket_0_30")?;
        self.bucket_31_60 = checked_add(self.bucket_31_60, other.bucket_31_60, "bucket_31_60")?;
        self.bucket_61_90 = checked_add(self.bucket_61_90, other.bucket_61_90, "bucket_61_90")?;
        self.bucket_91_120 = checked_add(self.bucket_91_120, other.bucket_91_120, "bucket_91_120")?;
        self.bucket_over_120 = checked_add(
            self.bucket_over_120,
            other.bucket_over_120,
            "bucket_over_120",
        )?;
        Ok(())
    }

    pub fn total(&self) -> Result<Decimal, LedgerError> {
        let s1 = checked_add(self.bucket_0_30, self.bucket_31_60, "b1+b2")?;
        let s2 = checked_add(self.bucket_61_90, self.bucket_91_120, "b3+b4")?;
        let s3 = checked_add(s1, s2, "b1..b4")?;
        checked_add(s3, self.bucket_over_120, "b1..b5")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgingVoucherRow {
    pub party_type: String,
    pub party: String,
    pub voucher_type: String,
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub age_days: i64,
    pub invoiced_amount: Decimal,
    pub settled_amount: Decimal,
    pub outstanding_amount: Decimal,
    pub buckets: AgingBuckets,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgingPartySummaryRow {
    pub party_type: String,
    pub party: String,
    pub buckets: AgingBuckets,
    pub total_open_invoices: Decimal,
    pub unallocated_advance: Decimal,
    pub net_outstanding: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountsAgingReport {
    pub company: String,
    pub as_of_date: NaiveDate,
    pub account_type: PartyLedgerAccountType,
    pub voucher_rows: Vec<AgingVoucherRow>,
    pub party_rows: Vec<AgingPartySummaryRow>,
    pub total_buckets: AgingBuckets,
    pub total_open_invoices: Decimal,
    pub total_unallocated_advance: Decimal,
    pub net_outstanding: Decimal,
}

struct VoucherAcc {
    posting_date: NaiveDate,
    due_date: Option<NaiveDate>,
    has_positive_origin_date: bool,
    invoiced: Decimal,
    settled: Decimal,
    outstanding: Decimal,
}

pub fn accounts_aging(
    ple_entries: &[PlannedPaymentLedgerEntry],
    filter: &AccountsAgingFilter,
) -> Result<AccountsAgingReport, LedgerError> {
    if filter.company.trim().is_empty() {
        return Err(LedgerError::InvalidReportInput(
            "company pada filter aging tidak boleh kosong".to_owned(),
        ));
    }

    let mut grouped: BTreeMap<(String, String, String, String), VoucherAcc> = BTreeMap::new();

    for ple in ple_entries {
        if ple.delinked
            || ple.company != filter.company
            || ple.account_type != filter.account_type
            || ple.posting_date > filter.as_of_date
        {
            continue;
        }
        if !matches_opt(&filter.party, Some(&ple.party)) {
            continue;
        }

        let key = (
            ple.party_type.clone(),
            ple.party.clone(),
            ple.against_voucher_type.clone(),
            ple.against_voucher_no.clone(),
        );
        let acc = grouped.entry(key).or_insert_with(|| VoucherAcc {
            posting_date: ple.posting_date,
            due_date: ple.due_date,
            has_positive_origin_date: false,
            invoiced: Decimal::ZERO,
            settled: Decimal::ZERO,
            outstanding: Decimal::ZERO,
        });

        if ple.amount > Decimal::ZERO {
            acc.invoiced = checked_add(acc.invoiced, ple.amount, "aging invoiced")?;
            if !acc.has_positive_origin_date || ple.posting_date < acc.posting_date {
                acc.posting_date = ple.posting_date;
                acc.has_positive_origin_date = true;
            }
            if ple.due_date.is_some() && (acc.due_date.is_none() || ple.due_date < acc.due_date) {
                acc.due_date = ple.due_date;
            }
        } else if ple.amount < Decimal::ZERO {
            acc.settled = checked_add(acc.settled, ple.amount.abs(), "aging settled")?;
        }
        acc.outstanding = checked_add(acc.outstanding, ple.amount, "aging outstanding")?;
    }

    let mut voucher_rows = Vec::new();
    let mut party_map: BTreeMap<(String, String), AgingPartySummaryRow> = BTreeMap::new();
    let mut total_buckets = AgingBuckets::default();
    let mut total_open_invoices = Decimal::ZERO;
    let mut total_unallocated_advance = Decimal::ZERO;

    for ((party_type, party, vtype, vno), acc) in grouped {
        if acc.outstanding.is_zero() {
            continue;
        }
        let party_summary = party_map
            .entry((party_type.clone(), party.clone()))
            .or_insert_with(|| AgingPartySummaryRow {
                party_type: party_type.clone(),
                party: party.clone(),
                buckets: AgingBuckets::default(),
                total_open_invoices: Decimal::ZERO,
                unallocated_advance: Decimal::ZERO,
                net_outstanding: Decimal::ZERO,
            });

        if acc.outstanding < Decimal::ZERO {
            let adv = acc.outstanding.abs();
            party_summary.unallocated_advance = checked_add(
                party_summary.unallocated_advance,
                adv,
                "party unallocated_advance",
            )?;
            party_summary.net_outstanding = checked_sub(
                party_summary.net_outstanding,
                adv,
                "party net_outstanding adv",
            )?;
            total_unallocated_advance =
                checked_add(total_unallocated_advance, adv, "total_unallocated_advance")?;
            continue;
        }

        let basis_date = match filter.age_by {
            AgingDateBasis::DueDate => acc.due_date.unwrap_or(acc.posting_date),
            AgingDateBasis::PostingDate => acc.posting_date,
        };
        let age_days = (filter.as_of_date - basis_date).num_days();
        let mut buckets = AgingBuckets::default();
        if age_days <= 30 {
            buckets.bucket_0_30 = acc.outstanding;
        } else if age_days <= 60 {
            buckets.bucket_31_60 = acc.outstanding;
        } else if age_days <= 90 {
            buckets.bucket_61_90 = acc.outstanding;
        } else if age_days <= 120 {
            buckets.bucket_91_120 = acc.outstanding;
        } else {
            buckets.bucket_over_120 = acc.outstanding;
        }

        party_summary.buckets.add_assign(&buckets)?;
        party_summary.total_open_invoices = checked_add(
            party_summary.total_open_invoices,
            acc.outstanding,
            "party total_open_invoices",
        )?;
        party_summary.net_outstanding = checked_add(
            party_summary.net_outstanding,
            acc.outstanding,
            "party net_outstanding",
        )?;

        total_buckets.add_assign(&buckets)?;
        total_open_invoices =
            checked_add(total_open_invoices, acc.outstanding, "total_open_invoices")?;

        voucher_rows.push(AgingVoucherRow {
            party_type,
            party,
            voucher_type: vtype,
            voucher_no: vno,
            posting_date: acc.posting_date,
            due_date: acc.due_date,
            age_days,
            invoiced_amount: acc.invoiced,
            settled_amount: acc.settled,
            outstanding_amount: acc.outstanding,
            buckets,
        });
    }

    let party_rows: Vec<AgingPartySummaryRow> = party_map.into_values().collect();
    let net_outstanding = checked_sub(
        total_open_invoices,
        total_unallocated_advance,
        "net_outstanding",
    )?;

    Ok(AccountsAgingReport {
        company: filter.company.clone(),
        as_of_date: filter.as_of_date,
        account_type: filter.account_type,
        voucher_rows,
        party_rows,
        total_buckets,
        total_open_invoices,
        total_unallocated_advance,
        net_outstanding,
    })
}

// ============================================================================
// Internal Report Helpers
// ============================================================================

fn validate_date_range(
    company: &str,
    from_date: NaiveDate,
    to_date: NaiveDate,
) -> Result<(), LedgerError> {
    if company.trim().is_empty() {
        return Err(LedgerError::InvalidReportInput(
            "company pada filter laporan tidak boleh kosong".to_owned(),
        ));
    }
    if from_date > to_date {
        return Err(LedgerError::InvalidReportInput(format!(
            "from_date ({from_date}) tidak boleh lebih besar dari to_date ({to_date})"
        )));
    }
    Ok(())
}

fn matches_opt(filter_val: &Option<String>, candidate: Option<&str>) -> bool {
    match filter_val
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => true,
        Some(expected) => candidate.map(str::trim) == Some(expected),
    }
}

fn split_net_dr_cr(net_dr_minus_cr: Decimal) -> (Decimal, Decimal) {
    if net_dr_minus_cr > Decimal::ZERO {
        (net_dr_minus_cr, Decimal::ZERO)
    } else if net_dr_minus_cr < Decimal::ZERO {
        (Decimal::ZERO, net_dr_minus_cr.abs())
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    }
}

fn sorted_company_accounts<'a>(
    accounts: &'a [LedgerAccountMeta],
    company: &str,
) -> Vec<&'a LedgerAccountMeta> {
    let mut list: Vec<&LedgerAccountMeta> =
        accounts.iter().filter(|a| a.company == company).collect();
    list.sort_by(|a, b| {
        let a_has_nested = a.lft > 0 && a.rgt > a.lft;
        let b_has_nested = b.lft > 0 && b.rgt > b.lft;
        match (a_has_nested, b_has_nested) {
            (true, true) => a.lft.cmp(&b.lft).then_with(|| a.name.cmp(&b.name)),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => a.name.cmp(&b.name),
        }
    });
    list
}

fn collect_subtree_names(
    node: &LedgerAccountMeta,
    company_accounts: &[&LedgerAccountMeta],
) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    set.insert(node.name.clone());

    if !node.is_group {
        return set;
    }

    if node.lft > 0 && node.rgt > node.lft {
        for cand in company_accounts {
            if cand.lft >= node.lft && cand.rgt <= node.rgt {
                set.insert(cand.name.clone());
            }
        }
        return set;
    }

    // Fallback parent_account traversal when Nested-Set coordinates are unset (lft == 0 && rgt == 0).
    let mut changed = true;
    while changed {
        changed = false;
        for cand in company_accounts {
            if let Some(parent) = cand.parent_account.as_deref()
                && set.contains(parent)
                && set.insert(cand.name.clone())
            {
                changed = true;
            }
        }
    }
    set
}

fn compute_account_depth(
    node: &LedgerAccountMeta,
    company_accounts: &[&LedgerAccountMeta],
) -> usize {
    if node.lft > 0 && node.rgt > node.lft {
        return company_accounts
            .iter()
            .filter(|cand| cand.is_group && cand.lft < node.lft && cand.rgt > node.rgt)
            .count();
    }

    let by_name: BTreeMap<&str, &LedgerAccountMeta> = company_accounts
        .iter()
        .map(|a| (a.name.as_str(), *a))
        .collect();
    let mut depth = 0usize;
    let mut cur = node.parent_account.as_deref();
    let mut visited = BTreeSet::new();
    while let Some(p) = cur {
        if !visited.insert(p) {
            break;
        }
        if let Some(parent_meta) = by_name.get(p) {
            depth += 1;
            cur = parent_meta.parent_account.as_deref();
        } else {
            break;
        }
    }
    depth
}
