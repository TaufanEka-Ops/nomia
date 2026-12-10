use chrono::NaiveDate;
use countimo_ledger::reports::{
    AccountsAgingFilter, AgingDateBasis, BalanceSheetFilter, CashFlowFilter, CashFlowSection,
    GeneralLedgerFilter, ProfitAndLossFilter, TrialBalanceFilter, accounts_aging, balance_sheet,
    cash_flow, general_ledger, profit_and_loss, trial_balance,
};
use countimo_ledger::{
    AccountReportType, AccountRootType, BankReconcileCounterpartLine,
    BankTransactionReconcileVoucher, EntrySide, ExistingGlEntry, ExistingPaymentLedgerEntry,
    InvoiceTaxChargeLine, JournalEntryLine, JournalEntryVoucher, LedgerAccountKind,
    LedgerAccountMeta, LedgerContext, LedgerEngine, LedgerError, LedgerPostingPlan,
    LedgerVoucherInput, PartyLedgerAccountType, PaymentAllocationLine, PaymentDeductionLine,
    PaymentEntryVoucher, PaymentReconciliationAllocation, PaymentReconciliationVoucher,
    PaymentType, PeriodAccountBalance, PeriodClosingVoucherInput, PosInvoiceVoucher,
    PosPaymentModeLine, PurchaseInvoiceLine, PurchaseInvoiceVoucher, RepostGlLine,
    RepostLedgerVoucher, RepostReference, SalesInvoiceLine, SalesInvoiceVoucher, StockCogsPosting,
    TaxAddDeduct, TaxChargeType, UnreconcileAllocationLine, UnreconcilePaymentVoucher,
};
use countimo_types::CountimoError;
use proptest::prelude::*;
use rust_decimal::Decimal;

const COMPANY: &str = "PT Countimo Manufaktur Nusantara";

fn dec(raw: &str) -> Decimal {
    raw.parse::<Decimal>().expect("valid decimal literal")
}

fn d(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("valid calendar date")
}

#[allow(clippy::too_many_arguments)]
fn node(
    name: &str,
    parent: Option<&str>,
    lft: i32,
    rgt: i32,
    is_group: bool,
    root_type: AccountRootType,
    kind: LedgerAccountKind,
    currency: &str,
) -> LedgerAccountMeta {
    LedgerAccountMeta {
        name: name.to_owned(),
        account_name: Some(name.to_owned()),
        account_number: None,
        company: COMPANY.to_owned(),
        parent_account: parent.map(str::to_owned),
        lft,
        rgt,
        is_group,
        disabled: false,
        freeze_account: false,
        root_type,
        report_type: root_type.default_report_type(),
        kind,
        account_currency: currency.to_owned(),
    }
}

/// Builds a Nested-Set PSAK Chart of Accounts (`lft..rgt`) covering IDR & USD leaf accounts,
/// plus group/disabled/frozen test fixtures.
fn sample_psak_coa() -> Vec<LedgerAccountMeta> {
    let mut disabled_leaf = node(
        "5999 - Beban Nonaktif",
        Some("5000 - Beban"),
        55,
        56,
        false,
        AccountRootType::Expense,
        LedgerAccountKind::Expense,
        "IDR",
    );
    disabled_leaf.disabled = true;

    let mut frozen_leaf = node(
        "1199 - Kas Dibekukan",
        Some("1100 - Aset Lancar"),
        19,
        20,
        false,
        AccountRootType::Asset,
        LedgerAccountKind::Cash,
        "IDR",
    );
    frozen_leaf.freeze_account = true;

    vec![
        // ASSETS (1..26)
        node(
            "1000 - Aset",
            None,
            1,
            26,
            true,
            AccountRootType::Asset,
            LedgerAccountKind::General,
            "IDR",
        ),
        node(
            "1100 - Aset Lancar",
            Some("1000 - Aset"),
            2,
            21,
            true,
            AccountRootType::Asset,
            LedgerAccountKind::General,
            "IDR",
        ),
        node(
            "1110 - Kas Kecil",
            Some("1100 - Aset Lancar"),
            3,
            4,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Cash,
            "IDR",
        ),
        node(
            "1120 - Bank BCA IDR",
            Some("1100 - Aset Lancar"),
            5,
            6,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Bank,
            "IDR",
        ),
        node(
            "1121 - Bank Mandiri USD",
            Some("1100 - Aset Lancar"),
            7,
            8,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Bank,
            "USD",
        ),
        node(
            "1130 - Piutang Usaha IDR",
            Some("1100 - Aset Lancar"),
            9,
            10,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Receivable,
            "IDR",
        ),
        node(
            "1131 - Piutang Usaha USD",
            Some("1100 - Aset Lancar"),
            11,
            12,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Receivable,
            "USD",
        ),
        node(
            "1140 - Persediaan Barang Jadi",
            Some("1100 - Aset Lancar"),
            13,
            14,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Stock,
            "IDR",
        ),
        node(
            "1150 - PPN Masukan",
            Some("1100 - Aset Lancar"),
            15,
            16,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Tax,
            "IDR",
        ),
        node(
            "1160 - Uang Muka Pajak PPh 23",
            Some("1100 - Aset Lancar"),
            17,
            18,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::Tax,
            "IDR",
        ),
        frozen_leaf,
        node(
            "1200 - Aset Tetap",
            Some("1000 - Aset"),
            22,
            25,
            true,
            AccountRootType::Asset,
            LedgerAccountKind::General,
            "IDR",
        ),
        node(
            "1210 - Mesin Produksi",
            Some("1200 - Aset Tetap"),
            23,
            24,
            false,
            AccountRootType::Asset,
            LedgerAccountKind::FixedAsset,
            "IDR",
        ),
        // LIABILITIES (27..38)
        node(
            "2000 - Liabilitas",
            None,
            27,
            38,
            true,
            AccountRootType::Liability,
            LedgerAccountKind::General,
            "IDR",
        ),
        node(
            "2110 - Utang Usaha IDR",
            Some("2000 - Liabilitas"),
            28,
            29,
            false,
            AccountRootType::Liability,
            LedgerAccountKind::Payable,
            "IDR",
        ),
        node(
            "2111 - Utang Usaha USD",
            Some("2000 - Liabilitas"),
            30,
            31,
            false,
            AccountRootType::Liability,
            LedgerAccountKind::Payable,
            "USD",
        ),
        node(
            "2120 - Hutang Belum Ditagih (SRNB)",
            Some("2000 - Liabilitas"),
            32,
            33,
            false,
            AccountRootType::Liability,
            LedgerAccountKind::StockReceivedButNotBilled,
            "IDR",
        ),
        node(
            "2130 - PPN Keluaran",
            Some("2000 - Liabilitas"),
            34,
            35,
            false,
            AccountRootType::Liability,
            LedgerAccountKind::Tax,
            "IDR",
        ),
        node(
            "2140 - Utang PPh 23",
            Some("2000 - Liabilitas"),
            36,
            37,
            false,
            AccountRootType::Liability,
            LedgerAccountKind::Tax,
            "IDR",
        ),
        // EQUITY (39..44)
        node(
            "3000 - Ekuitas",
            None,
            39,
            44,
            true,
            AccountRootType::Equity,
            LedgerAccountKind::Equity,
            "IDR",
        ),
        node(
            "3110 - Modal Disetor",
            Some("3000 - Ekuitas"),
            40,
            41,
            false,
            AccountRootType::Equity,
            LedgerAccountKind::Equity,
            "IDR",
        ),
        node(
            "3210 - Laba Ditahan",
            Some("3000 - Ekuitas"),
            42,
            43,
            false,
            AccountRootType::Equity,
            LedgerAccountKind::Equity,
            "IDR",
        ),
        // INCOME (45..50)
        node(
            "4000 - Pendapatan",
            None,
            45,
            50,
            true,
            AccountRootType::Income,
            LedgerAccountKind::Income,
            "IDR",
        ),
        node(
            "4110 - Penjualan Produk",
            Some("4000 - Pendapatan"),
            46,
            47,
            false,
            AccountRootType::Income,
            LedgerAccountKind::Income,
            "IDR",
        ),
        node(
            "4210 - Pendapatan Bunga Bank",
            Some("4000 - Pendapatan"),
            48,
            49,
            false,
            AccountRootType::Income,
            LedgerAccountKind::Income,
            "IDR",
        ),
        // EXPENSE (51..66)
        node(
            "5000 - Beban",
            None,
            51,
            66,
            true,
            AccountRootType::Expense,
            LedgerAccountKind::Expense,
            "IDR",
        ),
        node(
            "5110 - Harga Pokok Penjualan (HPP)",
            Some("5000 - Beban"),
            52,
            53,
            false,
            AccountRootType::Expense,
            LedgerAccountKind::CostOfGoodsSold,
            "IDR",
        ),
        disabled_leaf,
        node(
            "5210 - Beban Operasional Umum",
            Some("5000 - Beban"),
            57,
            58,
            false,
            AccountRootType::Expense,
            LedgerAccountKind::Expense,
            "IDR",
        ),
        node(
            "5220 - Potongan Penjualan / Diskon",
            Some("5000 - Beban"),
            59,
            60,
            false,
            AccountRootType::Expense,
            LedgerAccountKind::Expense,
            "IDR",
        ),
        node(
            "5230 - Beban Administrasi Bank & Write-Off",
            Some("5000 - Beban"),
            61,
            62,
            false,
            AccountRootType::Expense,
            LedgerAccountKind::Expense,
            "IDR",
        ),
        node(
            "5240 - Laba Rugi Selisih Kurs",
            Some("5000 - Beban"),
            63,
            64,
            false,
            AccountRootType::Expense,
            LedgerAccountKind::Expense,
            "IDR",
        ),
        node(
            "5250 - Pembulatan (Round Off)",
            Some("5000 - Beban"),
            65,
            65,
            false,
            AccountRootType::Expense,
            LedgerAccountKind::RoundOff,
            "IDR",
        ),
    ]
}

fn sample_ctx() -> LedgerContext {
    let mut ctx = LedgerContext::new(COMPANY, "IDR", sample_psak_coa());
    ctx.fiscal_year = Some("2026".to_owned());
    ctx.round_off_account = Some("5250 - Pembulatan (Round Off)".to_owned());
    ctx.round_off_cost_center = Some("CC-UTAMA".to_owned());
    ctx
}

fn assert_plan_invariants(plan: &LedgerPostingPlan) {
    let mut sum_dr = Decimal::ZERO;
    let mut sum_cr = Decimal::ZERO;
    for g in &plan.gl_entries {
        assert!(g.debit >= Decimal::ZERO, "negative debit on {:?}", g);
        assert!(g.credit >= Decimal::ZERO, "negative credit on {:?}", g);
        assert!(
            !(g.debit > Decimal::ZERO && g.credit > Decimal::ZERO),
            "row has both debit & credit: {:?}",
            g
        );
        assert!(!g.is_cancelled, "submit row must not be is_cancelled");
        sum_dr += g.debit;
        sum_cr += g.credit;
    }
    assert_eq!(sum_dr, sum_cr, "base debit != credit in plan {:?}", plan);
    assert_eq!(sum_dr - sum_cr, Decimal::ZERO);
    assert_eq!(plan.total_debit_base, sum_dr);
    assert_eq!(plan.total_credit_base, sum_cr);
}

#[test]
fn sales_invoice_exclusive_chained_taxes_discounts_and_perpetual_cogs() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();

    // Line 1: 10 * 100_000 - 50_000 = 950_000
    // Line 2:  5 * 210_000 -      0 = 1_050_000
    // Subtotal = 2_000_000; Global discount = 200_000 (posted separately to 5220) -> Net = 1_800_000
    // Tax 0 (OnNetTotal 11% Add): 198_000 -> Running = 1_998_000
    // Tax 1 (OnPreviousRowAmount[0] 10% Add): 19_800 -> Running = 2_017_800
    // Tax 2 (OnPreviousRowTotal[1] 1% Deduct PPh 23): 20_178 -> Grand Total = 1_997_622
    // COGS: 1_100_000
    let voucher = SalesInvoiceVoucher {
        voucher_no: "SINV-2026-0001".to_owned(),
        posting_date: d(2026, 3, 10),
        transaction_date: Some(d(2026, 3, 10)),
        due_date: Some(d(2026, 4, 9)),
        customer: "CUST-MAKMUR".to_owned(),
        debit_to_account: "1130 - Piutang Usaha IDR".to_owned(),
        currency: "IDR".to_owned(),
        conversion_rate: Decimal::ONE,
        is_return: false,
        return_against: None,
        is_pos: false,
        pos_payments: Vec::new(),
        pos_change_amount_trx: Decimal::ZERO,
        pos_change_account: None,
        update_stock: true,
        global_discount_trx: dec("200000"),
        discount_account: Some("5220 - Potongan Penjualan / Diskon".to_owned()),
        lines: vec![
            SalesInvoiceLine {
                detail_no: Some("ROW-1".to_owned()),
                qty: dec("10"),
                rate_trx: dec("100000"),
                line_discount_trx: dec("50000"),
                income_account: "4110 - Penjualan Produk".to_owned(),
                cost_center: Some("CC-PRODUKSI".to_owned()),
                project: None,
                stock_cogs: Some(StockCogsPosting {
                    inventory_account: "1140 - Persediaan Barang Jadi".to_owned(),
                    cogs_account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
                    cost_amount_base: dec("600000"),
                }),
            },
            SalesInvoiceLine {
                detail_no: Some("ROW-2".to_owned()),
                qty: dec("5"),
                rate_trx: dec("210000"),
                line_discount_trx: Decimal::ZERO,
                income_account: "4110 - Penjualan Produk".to_owned(),
                cost_center: Some("CC-PRODUKSI".to_owned()),
                project: None,
                stock_cogs: Some(StockCogsPosting {
                    inventory_account: "1140 - Persediaan Barang Jadi".to_owned(),
                    cogs_account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
                    cost_amount_base: dec("500000"),
                }),
            },
        ],
        taxes: vec![
            InvoiceTaxChargeLine {
                account_head: "2130 - PPN Keluaran".to_owned(),
                charge_type: TaxChargeType::OnNetTotal {
                    rate_percent: dec("11"),
                    included_in_print_rate: false,
                },
                add_deduct: TaxAddDeduct::Add,
                cost_center: None,
                project: None,
                description: Some("PPN 11%".to_owned()),
            },
            InvoiceTaxChargeLine {
                account_head: "2130 - PPN Keluaran".to_owned(),
                charge_type: TaxChargeType::OnPreviousRowAmount {
                    row_index: 0,
                    rate_percent: dec("10"),
                    included_in_print_rate: false,
                },
                add_deduct: TaxAddDeduct::Add,
                cost_center: None,
                project: None,
                description: Some("Surcharge 10% atas PPN".to_owned()),
            },
            InvoiceTaxChargeLine {
                account_head: "1160 - Uang Muka Pajak PPh 23".to_owned(),
                charge_type: TaxChargeType::OnPreviousRowTotal {
                    row_index: 1,
                    rate_percent: dec("1"),
                    included_in_print_rate: false,
                },
                add_deduct: TaxAddDeduct::Deduct,
                cost_center: None,
                project: None,
                description: Some("PPh dipotong pelanggan".to_owned()),
            },
        ],
        cost_center: Some("CC-UTAMA".to_owned()),
        project: None,
        finance_book: None,
        is_opening: false,
        remarks: Some("Penjualan grosir".to_owned()),
    };

    let plan = engine
        .plan_submit(&LedgerVoucherInput::SalesInvoice(voucher), &ctx)
        .expect("sales invoice plan");
    assert_plan_invariants(&plan);

    // Total Debit: Receivable 1_997_622 + Discount 200_000 + Deduct Tax 20_178 + COGS 1_100_000 = 3_317_800
    // Total Credit: Gross-of-global-disc Revenue 2_000_000 + Tax0 198_000 + Tax1 19_800 + Inventory 1_100_000 = 3_317_800
    assert_eq!(plan.total_debit_base, dec("3317800"));
    assert_eq!(plan.total_credit_base, dec("3317800"));
    assert_eq!(plan.round_off_applied_base, Decimal::ZERO);
    assert_eq!(plan.payment_ledger_entries.len(), 1);
    assert_eq!(plan.payment_ledger_entries[0].amount, dec("1997622"));
    assert_eq!(
        plan.payment_ledger_entries[0].against_voucher_no,
        "SINV-2026-0001"
    );
}

#[test]
fn sales_invoice_inclusive_chained_taxes_credit_note_and_pos_split_payment() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();

    // Inclusive chained taxes:
    // Print price = 1_210_000.
    // Row 0: 10% OnNetTotal inclusive (f0 = 0.10)
    // Row 1: 10% OnPreviousRowTotal(0) inclusive (f1 = 0.10 * 1.10 = 0.11)
    // Divisor = 1.21 -> exact Net = 1_000_000, Tax0 = 100_000, Tax1 = 110_000!
    let incl_inv = SalesInvoiceVoucher {
        voucher_no: "SINV-INCL-01".to_owned(),
        posting_date: d(2026, 3, 12),
        transaction_date: None,
        due_date: Some(d(2026, 4, 11)),
        customer: "CUST-RITEL".to_owned(),
        debit_to_account: "1130 - Piutang Usaha IDR".to_owned(),
        currency: "IDR".to_owned(),
        conversion_rate: Decimal::ONE,
        is_return: false,
        return_against: None,
        is_pos: false,
        pos_payments: Vec::new(),
        pos_change_amount_trx: Decimal::ZERO,
        pos_change_account: None,
        update_stock: false,
        global_discount_trx: Decimal::ZERO,
        discount_account: None,
        lines: vec![SalesInvoiceLine {
            detail_no: None,
            qty: Decimal::ONE,
            rate_trx: dec("1210000"),
            line_discount_trx: Decimal::ZERO,
            income_account: "4110 - Penjualan Produk".to_owned(),
            cost_center: None,
            project: None,
            stock_cogs: None,
        }],
        taxes: vec![
            InvoiceTaxChargeLine {
                account_head: "2130 - PPN Keluaran".to_owned(),
                charge_type: TaxChargeType::OnNetTotal {
                    rate_percent: dec("10"),
                    included_in_print_rate: true,
                },
                add_deduct: TaxAddDeduct::Add,
                cost_center: None,
                project: None,
                description: None,
            },
            InvoiceTaxChargeLine {
                account_head: "2130 - PPN Keluaran".to_owned(),
                charge_type: TaxChargeType::OnPreviousRowTotal {
                    row_index: 0,
                    rate_percent: dec("10"),
                    included_in_print_rate: true,
                },
                add_deduct: TaxAddDeduct::Add,
                cost_center: None,
                project: None,
                description: None,
            },
        ],
        cost_center: None,
        project: None,
        finance_book: None,
        is_opening: false,
        remarks: None,
    };

    let plan_incl = engine
        .plan_submit(&LedgerVoucherInput::SalesInvoice(incl_inv.clone()), &ctx)
        .expect("inclusive chained invoice");
    assert_plan_invariants(&plan_incl);
    assert_eq!(plan_incl.total_debit_base, dec("1210000"));
    let income_cr: Decimal = plan_incl
        .gl_entries
        .iter()
        .filter(|g| g.account == "4110 - Penjualan Produk")
        .map(|g| g.credit)
        .sum();
    assert_eq!(income_cr, dec("1000000"));

    // Credit Note (`is_return = true`) returning the entire invoice against `SINV-INCL-01`
    let mut credit_note = incl_inv;
    credit_note.voucher_no = "SINV-RET-01".to_owned();
    credit_note.is_return = true;
    credit_note.return_against = Some("SINV-INCL-01".to_owned());
    let plan_cn = engine
        .plan_submit(&LedgerVoucherInput::SalesInvoice(credit_note), &ctx)
        .expect("credit note");
    assert_plan_invariants(&plan_cn);
    assert_eq!(plan_cn.payment_ledger_entries[0].amount, dec("-1210000"));
    assert_eq!(
        plan_cn.payment_ledger_entries[0].against_voucher_no,
        "SINV-INCL-01"
    );

    // POS Invoice with Cash + QRIS split payment and cash change (`150_000` cash + `100_000` QRIS - `28_000` change = `222_000` grand total)
    let pos_inv = PosInvoiceVoucher {
        voucher_no: "POS-2026-001".to_owned(),
        posting_date: d(2026, 3, 15),
        transaction_date: None,
        due_date: None,
        customer: "PELANGGAN-UMUM".to_owned(),
        debit_to_account: "1130 - Piutang Usaha IDR".to_owned(),
        currency: "IDR".to_owned(),
        conversion_rate: Decimal::ONE,
        is_return: false,
        return_against: None,
        payments: vec![
            PosPaymentModeLine {
                mode_of_payment: "Tunai".to_owned(),
                account: "1110 - Kas Kecil".to_owned(),
                amount_trx: dec("150000"),
            },
            PosPaymentModeLine {
                mode_of_payment: "QRIS BCA".to_owned(),
                account: "1120 - Bank BCA IDR".to_owned(),
                amount_trx: dec("100000"),
            },
        ],
        change_amount_trx: dec("28000"),
        change_account: Some("1110 - Kas Kecil".to_owned()),
        update_stock: false,
        global_discount_trx: Decimal::ZERO,
        discount_account: None,
        lines: vec![SalesInvoiceLine {
            detail_no: None,
            qty: dec("2"),
            rate_trx: dec("100000"),
            line_discount_trx: Decimal::ZERO,
            income_account: "4110 - Penjualan Produk".to_owned(),
            cost_center: None,
            project: None,
            stock_cogs: None,
        }],
        taxes: vec![InvoiceTaxChargeLine {
            account_head: "2130 - PPN Keluaran".to_owned(),
            charge_type: TaxChargeType::OnNetTotal {
                rate_percent: dec("11"),
                included_in_print_rate: false,
            },
            add_deduct: TaxAddDeduct::Add,
            cost_center: None,
            project: None,
            description: None,
        }],
        cost_center: None,
        project: None,
        finance_book: None,
        remarks: None,
    };

    let plan_pos = engine
        .plan_submit(&LedgerVoucherInput::PosInvoice(pos_inv), &ctx)
        .expect("pos invoice");
    assert_plan_invariants(&plan_pos);
    let pos_net_ple: Decimal = plan_pos
        .payment_ledger_entries
        .iter()
        .map(|p| p.amount)
        .sum();
    assert_eq!(
        pos_net_ple,
        Decimal::ZERO,
        "POS paid in full must net to 0 AR"
    );
}

#[test]
fn purchase_invoice_srnb_ppn_masukan_pph23_and_debit_note() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();

    // Goods via PR (SRNB): 10_000_000 + Consulting service: 5_000_000 = 15_000_000
    // PPN Masukan 11% (Add): +1_650_000
    // PPh 23 Jasa 2% (Actual Deduct 100_000): -100_000
    // Net Payable to Supplier = 16_550_000
    let pi = PurchaseInvoiceVoucher {
        voucher_no: "PINV-2026-0001".to_owned(),
        posting_date: d(2026, 3, 18),
        transaction_date: None,
        due_date: Some(d(2026, 4, 17)),
        supplier: "SUPP-BAJA".to_owned(),
        credit_to_account: "2110 - Utang Usaha IDR".to_owned(),
        currency: "IDR".to_owned(),
        conversion_rate: Decimal::ONE,
        is_return: false,
        return_against: None,
        update_stock: false,
        global_discount_trx: Decimal::ZERO,
        discount_account: None,
        lines: vec![
            PurchaseInvoiceLine {
                detail_no: Some("PI-1".to_owned()),
                qty: dec("100"),
                rate_trx: dec("100000"),
                line_discount_trx: Decimal::ZERO,
                expense_account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
                received_via_purchase_receipt: true,
                srnb_account: Some("2120 - Hutang Belum Ditagih (SRNB)".to_owned()),
                cost_center: None,
                project: None,
            },
            PurchaseInvoiceLine {
                detail_no: Some("PI-2".to_owned()),
                qty: Decimal::ONE,
                rate_trx: dec("5000000"),
                line_discount_trx: Decimal::ZERO,
                expense_account: "5210 - Beban Operasional Umum".to_owned(),
                received_via_purchase_receipt: false,
                srnb_account: None,
                cost_center: None,
                project: None,
            },
        ],
        taxes: vec![
            InvoiceTaxChargeLine {
                account_head: "1150 - PPN Masukan".to_owned(),
                charge_type: TaxChargeType::OnNetTotal {
                    rate_percent: dec("11"),
                    included_in_print_rate: false,
                },
                add_deduct: TaxAddDeduct::Add,
                cost_center: None,
                project: None,
                description: Some("PPN Masukan 11%".to_owned()),
            },
            InvoiceTaxChargeLine {
                account_head: "2140 - Utang PPh 23".to_owned(),
                charge_type: TaxChargeType::Actual {
                    amount_trx: dec("100000"),
                },
                add_deduct: TaxAddDeduct::Deduct,
                cost_center: None,
                project: None,
                description: Some("Potongan PPh 23 2% atas jasa".to_owned()),
            },
        ],
        cost_center: None,
        project: None,
        finance_book: None,
        is_opening: false,
        remarks: None,
    };

    let plan = engine
        .plan_submit(&LedgerVoucherInput::PurchaseInvoice(pi.clone()), &ctx)
        .expect("purchase invoice");
    assert_plan_invariants(&plan);
    assert_eq!(plan.total_debit_base, dec("16650000"));
    assert_eq!(plan.total_credit_base, dec("16650000"));
    assert_eq!(plan.payment_ledger_entries[0].amount, dec("16550000"));
    assert_eq!(
        plan.payment_ledger_entries[0].account_type,
        PartyLedgerAccountType::Payable
    );
    assert!(
        plan.gl_entries.iter().any(
            |g| g.account == "2120 - Hutang Belum Ditagih (SRNB)" && g.debit == dec("10000000")
        )
    );

    // Debit Note (`is_return = true`) returning 10 units of SRNB line + proportional PPN
    let dn = PurchaseInvoiceVoucher {
        voucher_no: "PINV-RET-0001".to_owned(),
        is_return: true,
        return_against: Some("PINV-2026-0001".to_owned()),
        lines: vec![PurchaseInvoiceLine {
            detail_no: None,
            qty: dec("-10"),
            rate_trx: dec("100000"),
            line_discount_trx: Decimal::ZERO,
            expense_account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
            received_via_purchase_receipt: true,
            srnb_account: Some("2120 - Hutang Belum Ditagih (SRNB)".to_owned()),
            cost_center: None,
            project: None,
        }],
        taxes: vec![InvoiceTaxChargeLine {
            account_head: "1150 - PPN Masukan".to_owned(),
            charge_type: TaxChargeType::OnNetTotal {
                rate_percent: dec("11"),
                included_in_print_rate: false,
            },
            add_deduct: TaxAddDeduct::Add,
            cost_center: None,
            project: None,
            description: None,
        }],
        ..pi
    };

    let dn_plan = engine
        .plan_submit(&LedgerVoucherInput::PurchaseInvoice(dn), &ctx)
        .expect("debit note");
    assert_plan_invariants(&dn_plan);
    assert_eq!(dn_plan.payment_ledger_entries[0].amount, dec("-1110000"));
    assert_eq!(
        dn_plan.payment_ledger_entries[0].against_voucher_no,
        "PINV-2026-0001"
    );
}

#[test]
fn multi_currency_round_off_tolerance_and_unbalanced_rejection() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();

    // 3 lines of USD 10.33 = USD 30.99 at rate 15843.37:
    // Each line base = round_dp(10.33 * 15843.37, 2) = round_dp(163662.0121, 2) = 163662.01 -> 3 * 163662.01 = 490986.03
    // Receivable base = round_dp(30.99 * 15843.37, 2) = round_dp(490986.0363, 2) = 490986.04
    // Residual = +0.01 (Debit > Credit by Rp 0.01 <= Rp 1.00 tolerance) -> auto-posts Cr 0.01 to 5250 Round Off!
    let fx_inv = SalesInvoiceVoucher {
        voucher_no: "SINV-USD-001".to_owned(),
        posting_date: d(2026, 3, 20),
        transaction_date: None,
        due_date: None,
        customer: "CUST-EXPORT".to_owned(),
        debit_to_account: "1131 - Piutang Usaha USD".to_owned(),
        currency: "USD".to_owned(),
        conversion_rate: dec("15843.37"),
        is_return: false,
        return_against: None,
        is_pos: false,
        pos_payments: Vec::new(),
        pos_change_amount_trx: Decimal::ZERO,
        pos_change_account: None,
        update_stock: false,
        global_discount_trx: Decimal::ZERO,
        discount_account: None,
        lines: (0..3)
            .map(|_| SalesInvoiceLine {
                detail_no: None,
                qty: Decimal::ONE,
                rate_trx: dec("10.33"),
                line_discount_trx: Decimal::ZERO,
                income_account: "4110 - Penjualan Produk".to_owned(),
                cost_center: None,
                project: None,
                stock_cogs: None,
            })
            .collect(),
        taxes: Vec::new(),
        cost_center: None,
        project: None,
        finance_book: None,
        is_opening: false,
        remarks: None,
    };

    let plan = engine
        .plan_submit(&LedgerVoucherInput::SalesInvoice(fx_inv.clone()), &ctx)
        .expect("fx sales invoice with round-off");
    assert_plan_invariants(&plan);
    assert_eq!(plan.round_off_applied_base, dec("-0.01"));
    let sum_dr_trx: Decimal = plan
        .gl_entries
        .iter()
        .map(|g| g.debit_in_transaction_currency)
        .sum();
    let sum_cr_trx: Decimal = plan
        .gl_entries
        .iter()
        .map(|g| g.credit_in_transaction_currency)
        .sum();
    assert_eq!(sum_dr_trx, dec("30.99"));
    assert_eq!(sum_cr_trx, dec("30.99"));

    // Without round_off_account configured, residual triggers MissingRoundOffAccount
    let mut ctx_no_ro = ctx.clone();
    ctx_no_ro.round_off_account = None;
    let err = engine
        .plan_submit(&LedgerVoucherInput::SalesInvoice(fx_inv), &ctx_no_ro)
        .unwrap_err();
    assert!(matches!(err, LedgerError::MissingRoundOffAccount { .. }));

    // Journal Entry exceeding Rp 1.00 tolerance triggers UnbalancedVoucher
    let bad_je = JournalEntryVoucher {
        voucher_no: "JE-BAD-01".to_owned(),
        voucher_subtype: None,
        posting_date: d(2026, 3, 21),
        transaction_date: None,
        due_date: None,
        lines: vec![
            JournalEntryLine {
                detail_no: None,
                account: "5210 - Beban Operasional Umum".to_owned(),
                debit_in_account_currency: dec("100000"),
                credit_in_account_currency: Decimal::ZERO,
                exchange_rate: Decimal::ONE,
                party_type: None,
                party: None,
                against_voucher_type: None,
                against_voucher_no: None,
                cost_center: None,
                project: None,
                is_advance: false,
                remarks: None,
            },
            JournalEntryLine {
                detail_no: None,
                account: "1110 - Kas Kecil".to_owned(),
                debit_in_account_currency: Decimal::ZERO,
                credit_in_account_currency: dec("99995"),
                exchange_rate: Decimal::ONE,
                party_type: None,
                party: None,
                against_voucher_type: None,
                against_voucher_no: None,
                cost_center: None,
                project: None,
                is_advance: false,
                remarks: None,
            },
        ],
        finance_book: None,
        is_opening: false,
        remarks: None,
    };
    let err_unbal = engine
        .plan_submit(&LedgerVoucherInput::JournalEntry(bad_je), &ctx)
        .unwrap_err();
    assert!(matches!(err_unbal, LedgerError::UnbalancedVoucher { .. }));
}

#[test]
fn payment_entry_receive_pay_internal_transfer_fx_gain_loss_and_write_off() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();

    // Receive USD 1,200 at rate 16,000 (= Rp 19,200,000) into USD Bank ( less $10 bank fee = $1,190 into USD Bank = Rp 19,040,000 + Rp 160,000 fee):
    // - Allocates $600 to SINV-1 booked at 15,500 (AR base cleared = 9,300,000; pay base = 9,600,000 -> +300,000 FX Gain)
    // - Allocates $400 to SINV-2 booked at 16,200 (AR base cleared = 6,480,000; pay base = 6,400,000 -> -80,000 FX Loss)
    // - Remaining $200 unallocated advance at 16,000 (= 3,200,000)
    // Net FX Gain = +220,000 (Credited to 5240 Laba Rugi Selisih Kurs)!
    let pe_recv = PaymentEntryVoucher {
        voucher_no: "PE-RECV-USD-01".to_owned(),
        payment_type: PaymentType::Receive,
        posting_date: d(2026, 3, 25),
        transaction_date: None,
        party_type: Some("Customer".to_owned()),
        party: Some("CUST-EXPORT".to_owned()),
        paid_from_account: "1131 - Piutang Usaha USD".to_owned(),
        paid_from_amount: dec("1200"),
        source_exchange_rate: dec("16000"),
        paid_to_account: "1121 - Bank Mandiri USD".to_owned(),
        paid_to_amount: dec("1190"),
        target_exchange_rate: dec("16000"),
        allocations: vec![
            PaymentAllocationLine {
                detail_no: Some("A1".to_owned()),
                reference_doctype: "Sales Invoice".to_owned(),
                reference_name: "SINV-USD-1".to_owned(),
                allocated_amount_in_party_currency: dec("600"),
                invoice_exchange_rate: Some(dec("15500")),
                due_date: None,
            },
            PaymentAllocationLine {
                detail_no: Some("A2".to_owned()),
                reference_doctype: "Sales Invoice".to_owned(),
                reference_name: "SINV-USD-2".to_owned(),
                allocated_amount_in_party_currency: dec("400"),
                invoice_exchange_rate: Some(dec("16200")),
                due_date: None,
            },
        ],
        deductions: vec![PaymentDeductionLine {
            account: "5230 - Beban Administrasi Bank & Write-Off".to_owned(),
            amount_base: dec("160000"),
            cost_center: None,
            project: None,
            description: Some("Biaya koresponden bank USD 10".to_owned()),
        }],
        exchange_gain_loss_account: Some("5240 - Laba Rugi Selisih Kurs".to_owned()),
        cost_center: None,
        project: None,
        finance_book: None,
        remarks: None,
    };

    let plan_recv = engine
        .plan_submit(&LedgerVoucherInput::PaymentEntry(pe_recv), &ctx)
        .expect("fx payment receive");
    assert_plan_invariants(&plan_recv);
    assert_eq!(plan_recv.payment_ledger_entries.len(), 3);
    assert_eq!(plan_recv.payment_ledger_entries[0].amount, dec("-9300000"));
    assert_eq!(plan_recv.payment_ledger_entries[1].amount, dec("-6480000"));
    assert_eq!(plan_recv.payment_ledger_entries[2].amount, dec("-3200000"));
    assert_eq!(
        plan_recv.payment_ledger_entries[2].against_voucher_no,
        "PE-RECV-USD-01"
    );
    assert!(
        plan_recv
            .gl_entries
            .iter()
            .any(|g| g.account == "5240 - Laba Rugi Selisih Kurs" && g.credit == dec("220000"))
    );

    // Pay Supplier in IDR with early-settlement write-off discount (AP 5_000_000 settled by Bank 4_950_000 + Write-Off Cr 50_000)
    let pe_pay = PaymentEntryVoucher {
        voucher_no: "PE-PAY-01".to_owned(),
        payment_type: PaymentType::Pay,
        posting_date: d(2026, 3, 26),
        transaction_date: None,
        party_type: Some("Supplier".to_owned()),
        party: Some("SUPP-BAJA".to_owned()),
        paid_from_account: "1120 - Bank BCA IDR".to_owned(),
        paid_from_amount: dec("4950000"),
        source_exchange_rate: Decimal::ONE,
        paid_to_account: "2110 - Utang Usaha IDR".to_owned(),
        paid_to_amount: dec("5000000"),
        target_exchange_rate: Decimal::ONE,
        allocations: vec![PaymentAllocationLine {
            detail_no: None,
            reference_doctype: "Purchase Invoice".to_owned(),
            reference_name: "PINV-2026-0001".to_owned(),
            allocated_amount_in_party_currency: dec("5000000"),
            invoice_exchange_rate: None,
            due_date: None,
        }],
        deductions: vec![PaymentDeductionLine {
            account: "5230 - Beban Administrasi Bank & Write-Off".to_owned(),
            amount_base: dec("-50000"),
            cost_center: None,
            project: None,
            description: Some("Diskon pelunasan dipercepat".to_owned()),
        }],
        exchange_gain_loss_account: None,
        cost_center: None,
        project: None,
        finance_book: None,
        remarks: None,
    };

    let plan_pay = engine
        .plan_submit(&LedgerVoucherInput::PaymentEntry(pe_pay), &ctx)
        .expect("payment pay");
    assert_plan_invariants(&plan_pay);
    assert_eq!(plan_pay.payment_ledger_entries[0].amount, dec("-5000000"));

    // Cross-currency Internal Transfer: USD 100 @ 15,800 -> IDR Bank 1,575,000 (Rp 5,000 FX loss)
    let pe_transfer = PaymentEntryVoucher {
        voucher_no: "PE-TRF-01".to_owned(),
        payment_type: PaymentType::InternalTransfer,
        posting_date: d(2026, 3, 27),
        transaction_date: None,
        party_type: None,
        party: None,
        paid_from_account: "1121 - Bank Mandiri USD".to_owned(),
        paid_from_amount: dec("100"),
        source_exchange_rate: dec("15800"),
        paid_to_account: "1120 - Bank BCA IDR".to_owned(),
        paid_to_amount: dec("1575000"),
        target_exchange_rate: Decimal::ONE,
        allocations: Vec::new(),
        deductions: Vec::new(),
        exchange_gain_loss_account: Some("5240 - Laba Rugi Selisih Kurs".to_owned()),
        cost_center: None,
        project: None,
        finance_book: None,
        remarks: None,
    };
    let plan_trf = engine
        .plan_submit(&LedgerVoucherInput::PaymentEntry(pe_transfer), &ctx)
        .expect("internal transfer");
    assert_plan_invariants(&plan_trf);
    assert!(plan_trf.payment_ledger_entries.is_empty());
}

#[test]
fn bank_reconcile_payment_reconciliation_unreconcile_and_delta_gl() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();

    // 1. Bank Transaction Reconcile: Rp 120,000 interest income (Cr 4210) - Rp 25,000 admin fee (Dr 5230) => Net Bank Dr 95,000
    let bt = BankTransactionReconcileVoucher {
        voucher_no: "BT-2026-03".to_owned(),
        posting_date: d(2026, 3, 31),
        bank_account: "1120 - Bank BCA IDR".to_owned(),
        bank_exchange_rate: Decimal::ONE,
        counterpart_lines: vec![
            BankReconcileCounterpartLine {
                detail_no: None,
                account: "4210 - Pendapatan Bunga Bank".to_owned(),
                side: EntrySide::Credit,
                amount_in_bank_currency: dec("120000"),
                party_type: None,
                party: None,
                against_voucher_type: None,
                against_voucher_no: None,
                cost_center: None,
                project: None,
                remarks: None,
            },
            BankReconcileCounterpartLine {
                detail_no: None,
                account: "5230 - Beban Administrasi Bank & Write-Off".to_owned(),
                side: EntrySide::Debit,
                amount_in_bank_currency: dec("25000"),
                party_type: None,
                party: None,
                against_voucher_type: None,
                against_voucher_no: None,
                cost_center: None,
                project: None,
                remarks: None,
            },
        ],
        finance_book: None,
        remarks: None,
    };
    let bt_plan = engine
        .plan_submit(&LedgerVoucherInput::BankTransactionReconcile(bt), &ctx)
        .expect("bank reconcile");
    assert_plan_invariants(&bt_plan);
    assert!(
        bt_plan
            .gl_entries
            .iter()
            .any(|g| g.account == "1120 - Bank BCA IDR" && g.debit == dec("95000"))
    );

    // 2. Payment Reconciliation with cross-rate FX difference + Unreconcile round-trip
    let recon = PaymentReconciliationVoucher {
        voucher_no: "PRECON-01".to_owned(),
        posting_date: d(2026, 3, 28),
        party_account: "1131 - Piutang Usaha USD".to_owned(),
        party_type: "Customer".to_owned(),
        party: "CUST-EXPORT".to_owned(),
        allocations: vec![PaymentReconciliationAllocation {
            payment_voucher_type: "Payment Entry".to_owned(),
            payment_voucher_no: "PE-RECV-USD-01".to_owned(),
            invoice_voucher_type: "Sales Invoice".to_owned(),
            invoice_voucher_no: "SINV-USD-3".to_owned(),
            allocated_amount_in_account_currency: dec("200"),
            payment_amount_base: dec("3200000"), // @ 16,000
            invoice_amount_base: dec("3240000"), // @ 16,200
            due_date: Some(d(2026, 4, 15)),
            cost_center: None,
        }],
        exchange_gain_loss_account: Some("5240 - Laba Rugi Selisih Kurs".to_owned()),
        cost_center: None,
        finance_book: None,
        remarks: None,
    };
    let recon_plan = engine
        .plan_submit(&LedgerVoucherInput::PaymentReconciliation(recon), &ctx)
        .expect("payment reconciliation");
    assert_plan_invariants(&recon_plan);
    assert_eq!(recon_plan.payment_ledger_entries.len(), 2);
    assert_eq!(recon_plan.gl_entries.len(), 2);
    assert_eq!(recon_plan.total_debit_base, dec("40000"));

    let unrecon = UnreconcilePaymentVoucher {
        voucher_no: "UNRECON-01".to_owned(),
        posting_date: d(2026, 3, 29),
        party_account: "1131 - Piutang Usaha USD".to_owned(),
        party_type: "Customer".to_owned(),
        party: "CUST-EXPORT".to_owned(),
        lines: vec![UnreconcileAllocationLine {
            payment_voucher_type: "Payment Entry".to_owned(),
            payment_voucher_no: "PE-RECV-USD-01".to_owned(),
            invoice_voucher_type: "Sales Invoice".to_owned(),
            invoice_voucher_no: "SINV-USD-3".to_owned(),
            amount_in_account_currency: dec("200"),
            payment_amount_base: dec("3200000"),
            invoice_amount_base: dec("3240000"),
            due_date: Some(d(2026, 4, 15)),
            cost_center: None,
        }],
        exchange_gain_loss_account: Some("5240 - Laba Rugi Selisih Kurs".to_owned()),
        cost_center: None,
        finance_book: None,
        remarks: None,
    };
    let unrecon_plan = engine
        .plan_submit(&LedgerVoucherInput::UnreconcilePayment(unrecon), &ctx)
        .expect("unreconcile payment");
    assert_plan_invariants(&unrecon_plan);

    // Combined PLE impact of Reconciliation + Unreconcile per voucher is exact 0!
    let combined_ple_net: Decimal = recon_plan
        .payment_ledger_entries
        .iter()
        .chain(unrecon_plan.payment_ledger_entries.iter())
        .map(|p| p.amount)
        .sum();
    assert_eq!(combined_ple_net, Decimal::ZERO);

    // 3. Delta Adjustment GL (`plan_delta_gl`) & `RepostLedger`
    let old_plan = engine
        .plan_submit(
            &LedgerVoucherInput::RepostLedger(RepostLedgerVoucher {
                voucher_type: "Delivery Note".to_owned(),
                voucher_no: "DN-001".to_owned(),
                posting_date: d(2026, 3, 10),
                lines: vec![
                    RepostGlLine {
                        account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
                        debit_base: dec("500000"),
                        credit_base: Decimal::ZERO,
                        party_type: None,
                        party: None,
                        against: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        remarks: None,
                    },
                    RepostGlLine {
                        account: "1140 - Persediaan Barang Jadi".to_owned(),
                        debit_base: Decimal::ZERO,
                        credit_base: dec("500000"),
                        party_type: None,
                        party: None,
                        against: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        remarks: None,
                    },
                ],
                finance_book: None,
                remarks: None,
            }),
            &ctx,
        )
        .unwrap();
    let new_plan = engine
        .plan_submit(
            &LedgerVoucherInput::RepostLedger(RepostLedgerVoucher {
                voucher_type: "Delivery Note".to_owned(),
                voucher_no: "DN-001".to_owned(),
                posting_date: d(2026, 3, 10),
                lines: vec![
                    RepostGlLine {
                        account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
                        debit_base: dec("545000"),
                        credit_base: Decimal::ZERO,
                        party_type: None,
                        party: None,
                        against: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        remarks: None,
                    },
                    RepostGlLine {
                        account: "1140 - Persediaan Barang Jadi".to_owned(),
                        debit_base: Decimal::ZERO,
                        credit_base: dec("545000"),
                        party_type: None,
                        party: None,
                        against: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        remarks: None,
                    },
                ],
                finance_book: None,
                remarks: None,
            }),
            &ctx,
        )
        .unwrap();

    let delta_rows = engine
        .plan_delta_gl(
            &old_plan.gl_entries,
            &new_plan.gl_entries,
            &RepostReference {
                voucher_type: "Repost Item Valuation".to_owned(),
                voucher_no: "RIV-2026-0001".to_owned(),
                posting_date: d(2026, 3, 30),
                company: COMPANY.to_owned(),
                finance_book: None,
                remarks: None,
            },
            &ctx,
        )
        .expect("delta gl");
    assert_eq!(delta_rows.len(), 2);
    let delta_dr: Decimal = delta_rows.iter().map(|g| g.debit).sum();
    let delta_cr: Decimal = delta_rows.iter().map(|g| g.credit).sum();
    assert_eq!(delta_dr, dec("45000"));
    assert_eq!(delta_cr, dec("45000"));
}

#[test]
fn account_guards_frozen_dates_and_dual_mark_symmetric_cancel() {
    let engine = LedgerEngine;
    let mut ctx = sample_ctx();
    ctx.accounts_frozen_till_date = Some(d(2026, 2, 28));

    let make_je = |posting_date: NaiveDate, debit_acc: &str, party: Option<&str>| {
        LedgerVoucherInput::JournalEntry(JournalEntryVoucher {
            voucher_no: "JE-GUARD".to_owned(),
            voucher_subtype: None,
            posting_date,
            transaction_date: None,
            due_date: None,
            lines: vec![
                JournalEntryLine {
                    detail_no: None,
                    account: debit_acc.to_owned(),
                    debit_in_account_currency: dec("100000"),
                    credit_in_account_currency: Decimal::ZERO,
                    exchange_rate: Decimal::ONE,
                    party_type: party.map(|_| "Customer".to_owned()),
                    party: party.map(str::to_owned),
                    against_voucher_type: None,
                    against_voucher_no: None,
                    cost_center: None,
                    project: None,
                    is_advance: false,
                    remarks: None,
                },
                JournalEntryLine {
                    detail_no: None,
                    account: "1110 - Kas Kecil".to_owned(),
                    debit_in_account_currency: Decimal::ZERO,
                    credit_in_account_currency: dec("100000"),
                    exchange_rate: Decimal::ONE,
                    party_type: None,
                    party: None,
                    against_voucher_type: None,
                    against_voucher_no: None,
                    cost_center: None,
                    project: None,
                    is_advance: false,
                    remarks: None,
                },
            ],
            finance_book: None,
            is_opening: false,
            remarks: None,
        })
    };

    // 1. Frozen period violation (`<= 2026-02-28`) -> Forbidden CountimoError
    let err_frozen_date = engine
        .plan_submit(
            &make_je(d(2026, 2, 28), "5210 - Beban Operasional Umum", None),
            &ctx,
        )
        .unwrap_err();
    assert!(matches!(
        err_frozen_date,
        LedgerError::FrozenPeriodViolation { .. }
    ));
    assert!(matches!(
        CountimoError::from(err_frozen_date),
        CountimoError::Forbidden(_)
    ));

    // Allowed when `frozen_accounts_modifier_allowed = true`
    let mut ctx_override = ctx.clone();
    ctx_override.frozen_accounts_modifier_allowed = true;
    assert!(
        engine
            .plan_submit(
                &make_je(d(2026, 2, 28), "5210 - Beban Operasional Umum", None),
                &ctx_override
            )
            .is_ok()
    );

    // 2. Group account rejected
    assert!(matches!(
        engine.plan_submit(&make_je(d(2026, 3, 5), "1100 - Aset Lancar", None), &ctx),
        Err(LedgerError::GroupAccountPosting { .. })
    ));

    // 3. Disabled account rejected
    assert!(matches!(
        engine.plan_submit(&make_je(d(2026, 3, 5), "5999 - Beban Nonaktif", None), &ctx),
        Err(LedgerError::DisabledAccountPosting { .. })
    ));

    // 4. Individually frozen account rejected unless modifier allowed
    assert!(matches!(
        engine.plan_submit(&make_je(d(2026, 3, 5), "1199 - Kas Dibekukan", None), &ctx),
        Err(LedgerError::FrozenAccountPosting { .. })
    ));
    assert!(
        engine
            .plan_submit(
                &make_je(d(2026, 3, 5), "1199 - Kas Dibekukan", None),
                &ctx_override
            )
            .is_ok()
    );

    // 5. Receivable without party rejected
    assert!(matches!(
        engine.plan_submit(
            &make_je(d(2026, 3, 5), "1130 - Piutang Usaha IDR", None),
            &ctx
        ),
        Err(LedgerError::MissingPartyForReceivablePayable { .. })
    ));

    // 6. Dual-Mark + Symmetric Reverse cancellation
    let valid_plan = engine
        .plan_submit(
            &make_je(d(2026, 3, 5), "1130 - Piutang Usaha IDR", Some("CUST-A")),
            &ctx,
        )
        .expect("valid receivable je");
    let existing_gl: Vec<ExistingGlEntry> = valid_plan
        .gl_entries
        .iter()
        .enumerate()
        .map(|(i, e)| ExistingGlEntry {
            id: format!("GL-{i}"),
            entry: e.clone(),
        })
        .collect();
    let existing_ple: Vec<ExistingPaymentLedgerEntry> = valid_plan
        .payment_ledger_entries
        .iter()
        .enumerate()
        .map(|(i, p)| ExistingPaymentLedgerEntry {
            id: format!("PLE-{i}"),
            entry: p.clone(),
        })
        .collect();

    let cancel_plan = engine
        .plan_cancel(&existing_gl, &existing_ple, &ctx)
        .expect("cancel plan");
    assert_eq!(cancel_plan.mark_cancelled_gl_ids, vec!["GL-0", "GL-1"]);
    assert_eq!(cancel_plan.mark_delinked_ple_ids, vec!["PLE-0"]);
    assert!(
        cancel_plan
            .reverse_gl_entries
            .iter()
            .all(|g| g.is_cancelled)
    );
    assert!(cancel_plan.reverse_ple_entries.iter().all(|p| p.delinked));

    // Net raw voucher total (original + reverse) == 0 across every account
    for (orig, rev) in existing_gl
        .iter()
        .zip(cancel_plan.reverse_gl_entries.iter())
    {
        assert_eq!(
            (orig.entry.debit - orig.entry.credit) + (rev.debit - rev.credit),
            Decimal::ZERO
        );
    }
    assert_eq!(
        existing_ple[0].entry.amount + cancel_plan.reverse_ple_entries[0].amount,
        Decimal::ZERO
    );
}

#[test]
fn six_financial_reports_and_period_closing_voucher_end_to_end() {
    let engine = LedgerEngine;
    let ctx = sample_ctx();
    let coa = sample_psak_coa();
    let mut all_gl = Vec::new();
    let mut all_ple = Vec::new();

    // 1. Opening Capital Injection on 2026-01-01 (Financing: Dr Bank BCA 100,000,000 / Cr Modal Disetor 100,000,000)
    let p_cap = engine
        .plan_submit(
            &LedgerVoucherInput::JournalEntry(JournalEntryVoucher {
                voucher_no: "JE-MODAL-01".to_owned(),
                voucher_subtype: None,
                posting_date: d(2026, 1, 15),
                transaction_date: None,
                due_date: None,
                lines: vec![
                    JournalEntryLine {
                        detail_no: None,
                        account: "1120 - Bank BCA IDR".to_owned(),
                        debit_in_account_currency: dec("100000000"),
                        credit_in_account_currency: Decimal::ZERO,
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    },
                    JournalEntryLine {
                        detail_no: None,
                        account: "3110 - Modal Disetor".to_owned(),
                        debit_in_account_currency: Decimal::ZERO,
                        credit_in_account_currency: dec("100000000"),
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    },
                ],
                finance_book: None,
                is_opening: false,
                remarks: None,
            }),
            &ctx,
        )
        .unwrap();
    all_gl.extend(p_cap.gl_entries);

    // 2. Buy Production Machine for Cash (Investing: Dr Mesin Produksi 30,000,000 / Cr Bank BCA 30,000,000)
    let p_machine = engine
        .plan_submit(
            &LedgerVoucherInput::JournalEntry(JournalEntryVoucher {
                voucher_no: "JE-MESIN-01".to_owned(),
                voucher_subtype: None,
                posting_date: d(2026, 2, 1),
                transaction_date: None,
                due_date: None,
                lines: vec![
                    JournalEntryLine {
                        detail_no: None,
                        account: "1210 - Mesin Produksi".to_owned(),
                        debit_in_account_currency: dec("30000000"),
                        credit_in_account_currency: Decimal::ZERO,
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    },
                    JournalEntryLine {
                        detail_no: None,
                        account: "1120 - Bank BCA IDR".to_owned(),
                        debit_in_account_currency: Decimal::ZERO,
                        credit_in_account_currency: dec("30000000"),
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    },
                ],
                finance_book: None,
                is_opening: false,
                remarks: None,
            }),
            &ctx,
        )
        .unwrap();
    all_gl.extend(p_machine.gl_entries);

    // 3. Two Sales Invoices on different dates to test Aging buckets (`0-30` and `>120`)
    for (no, post_d, due_d, net_amt) in [
        ("SINV-OLD", d(2026, 1, 10), d(2026, 2, 10), dec("10000000")),
        ("SINV-NEW", d(2026, 6, 10), d(2026, 6, 25), dec("20000000")),
    ] {
        let p_sinv = engine
            .plan_submit(
                &LedgerVoucherInput::SalesInvoice(SalesInvoiceVoucher {
                    voucher_no: no.to_owned(),
                    posting_date: post_d,
                    transaction_date: None,
                    due_date: Some(due_d),
                    customer: "CUST-NUSANTARA".to_owned(),
                    debit_to_account: "1130 - Piutang Usaha IDR".to_owned(),
                    currency: "IDR".to_owned(),
                    conversion_rate: Decimal::ONE,
                    is_return: false,
                    return_against: None,
                    is_pos: false,
                    pos_payments: Vec::new(),
                    pos_change_amount_trx: Decimal::ZERO,
                    pos_change_account: None,
                    update_stock: false,
                    global_discount_trx: Decimal::ZERO,
                    discount_account: None,
                    lines: vec![SalesInvoiceLine {
                        detail_no: None,
                        qty: Decimal::ONE,
                        rate_trx: net_amt,
                        line_discount_trx: Decimal::ZERO,
                        income_account: "4110 - Penjualan Produk".to_owned(),
                        cost_center: None,
                        project: None,
                        stock_cogs: None,
                    }],
                    taxes: Vec::new(),
                    cost_center: None,
                    project: None,
                    finance_book: None,
                    is_opening: false,
                    remarks: None,
                }),
                &ctx,
            )
            .unwrap();
        all_gl.extend(p_sinv.gl_entries);
        all_ple.extend(p_sinv.payment_ledger_entries);
    }

    // 4. Receive Rp 12,000,000 from customer: Rp 6,000,000 settles part of SINV-OLD, Rp 6,000,000 unallocated advance
    let p_recv = engine
        .plan_submit(
            &LedgerVoucherInput::PaymentEntry(PaymentEntryVoucher {
                voucher_no: "PE-CUST-01".to_owned(),
                payment_type: PaymentType::Receive,
                posting_date: d(2026, 6, 20),
                transaction_date: None,
                party_type: Some("Customer".to_owned()),
                party: Some("CUST-NUSANTARA".to_owned()),
                paid_from_account: "1130 - Piutang Usaha IDR".to_owned(),
                paid_from_amount: dec("12000000"),
                source_exchange_rate: Decimal::ONE,
                paid_to_account: "1120 - Bank BCA IDR".to_owned(),
                paid_to_amount: dec("12000000"),
                target_exchange_rate: Decimal::ONE,
                allocations: vec![PaymentAllocationLine {
                    detail_no: None,
                    reference_doctype: "Sales Invoice".to_owned(),
                    reference_name: "SINV-OLD".to_owned(),
                    allocated_amount_in_party_currency: dec("6000000"),
                    invoice_exchange_rate: None,
                    due_date: Some(d(2026, 2, 10)),
                }],
                deductions: Vec::new(),
                exchange_gain_loss_account: None,
                cost_center: None,
                project: None,
                finance_book: None,
                remarks: None,
            }),
            &ctx,
        )
        .unwrap();
    all_gl.extend(p_recv.gl_entries);
    all_ple.extend(p_recv.payment_ledger_entries);

    // 5. Operating Expense paid in cash via Bank BCA: Rp 8,000,000
    let p_exp = engine
        .plan_submit(
            &LedgerVoucherInput::JournalEntry(JournalEntryVoucher {
                voucher_no: "JE-BEBAN-01".to_owned(),
                voucher_subtype: None,
                posting_date: d(2026, 5, 10),
                transaction_date: None,
                due_date: None,
                lines: vec![
                    JournalEntryLine {
                        detail_no: None,
                        account: "5210 - Beban Operasional Umum".to_owned(),
                        debit_in_account_currency: dec("8000000"),
                        credit_in_account_currency: Decimal::ZERO,
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    },
                    JournalEntryLine {
                        detail_no: None,
                        account: "1120 - Bank BCA IDR".to_owned(),
                        debit_in_account_currency: Decimal::ZERO,
                        credit_in_account_currency: dec("8000000"),
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    },
                ],
                finance_book: None,
                is_opening: false,
                remarks: None,
            }),
            &ctx,
        )
        .unwrap();
    all_gl.extend(p_exp.gl_entries);

    // --- Report 1: General Ledger (Bank BCA for Q2 2026, opening from Q1 = 100M - 30M = 70M) ---
    let gl_rep = general_ledger(
        &all_gl,
        &GeneralLedgerFilter {
            company: COMPANY.to_owned(),
            from_date: d(2026, 4, 1),
            to_date: d(2026, 6, 30),
            account: Some("1120 - Bank BCA IDR".to_owned()),
            party_type: None,
            party: None,
            cost_center: None,
            project: None,
            finance_book: None,
            voucher_no: None,
        },
    )
    .expect("general ledger");
    assert_eq!(gl_rep.opening_balance, dec("70000000"));
    assert_eq!(gl_rep.period_debit, dec("12000000"));
    assert_eq!(gl_rep.period_credit, dec("8000000"));
    assert_eq!(gl_rep.closing_balance, dec("74000000"));

    // --- Report 2: Trial Balance (with Nested-Set group roll-up) ---
    let tb_rep = trial_balance(
        &coa,
        &all_gl,
        &TrialBalanceFilter {
            company: COMPANY.to_owned(),
            from_date: d(2026, 1, 1),
            to_date: d(2026, 6, 30),
            cost_center: None,
            project: None,
            finance_book: None,
            include_zero_accounts: false,
        },
    )
    .expect("trial balance");
    assert_eq!(tb_rep.total_period_debit, tb_rep.total_period_credit);
    assert_eq!(tb_rep.total_closing_debit, tb_rep.total_closing_credit);
    let root_asset_row = tb_rep
        .rows
        .iter()
        .find(|r| r.account == "1000 - Aset")
        .expect("root asset rolled up");
    // Total Assets = Bank 74M + AR (30M - 12M = 18M) + Machine 30M = 122M
    assert_eq!(root_asset_row.closing_debit, dec("122000000"));
    assert_eq!(root_asset_row.depth, 0);

    // --- Report 3: Profit and Loss (Income 30M - Expense 8M = Net Profit 22M) ---
    let pnl_rep = profit_and_loss(
        &coa,
        &all_gl,
        &ProfitAndLossFilter {
            company: COMPANY.to_owned(),
            from_date: d(2026, 1, 1),
            to_date: d(2026, 12, 31),
            cost_center: None,
            project: None,
            finance_book: None,
            exclude_period_closing: true,
            include_zero_accounts: false,
        },
    )
    .expect("profit and loss");
    assert_eq!(pnl_rep.total_income, dec("30000000"));
    assert_eq!(pnl_rep.total_expense, dec("8000000"));
    assert_eq!(pnl_rep.net_profit, dec("22000000"));

    // --- Report 4a: Balance Sheet BEFORE Period Closing ---
    let bs_before = balance_sheet(
        &coa,
        &all_gl,
        &BalanceSheetFilter {
            company: COMPANY.to_owned(),
            as_of_date: d(2026, 12, 31),
            cost_center: None,
            project: None,
            finance_book: None,
            include_zero_accounts: false,
        },
    )
    .expect("balance sheet before close");
    assert_eq!(bs_before.total_assets, dec("122000000"));
    assert_eq!(bs_before.total_equity, dec("100000000"));
    assert_eq!(bs_before.provisional_profit_or_loss, dec("22000000"));
    assert_eq!(
        bs_before.total_assets,
        bs_before.total_liabilities_and_equity
    );

    // --- Period Closing Voucher on 2026-12-31 ---
    let pcv_plan = engine
        .plan_submit(
            &LedgerVoucherInput::PeriodClosingVoucher(PeriodClosingVoucherInput {
                voucher_no: "PCV-2026".to_owned(),
                posting_date: d(2026, 12, 31),
                fiscal_year: "2026".to_owned(),
                closing_account_head: "3210 - Laba Ditahan".to_owned(),
                cost_center: None,
                finance_book: None,
                pl_balances: vec![
                    PeriodAccountBalance {
                        account: "4110 - Penjualan Produk".to_owned(),
                        cost_center: None,
                        project: None,
                        finance_book: None,
                        net_debit_minus_credit_base: dec("-30000000"),
                        net_debit_minus_credit_account_currency: dec("-30000000"),
                    },
                    PeriodAccountBalance {
                        account: "5210 - Beban Operasional Umum".to_owned(),
                        cost_center: None,
                        project: None,
                        finance_book: None,
                        net_debit_minus_credit_base: dec("8000000"),
                        net_debit_minus_credit_account_currency: dec("8000000"),
                    },
                ],
                remarks: None,
            }),
            &ctx,
        )
        .expect("period closing voucher");
    assert_plan_invariants(&pcv_plan);
    all_gl.extend(pcv_plan.gl_entries);

    // --- Report 4b: Balance Sheet AFTER Period Closing (provisional P&L = 0, Equity = 122M) ---
    let bs_after = balance_sheet(
        &coa,
        &all_gl,
        &BalanceSheetFilter {
            company: COMPANY.to_owned(),
            as_of_date: d(2026, 12, 31),
            cost_center: None,
            project: None,
            finance_book: None,
            include_zero_accounts: false,
        },
    )
    .expect("balance sheet after close");
    assert_eq!(bs_after.provisional_profit_or_loss, Decimal::ZERO);
    assert_eq!(bs_after.total_equity, dec("122000000"));
    assert_eq!(bs_after.total_assets, bs_after.total_liabilities_and_equity);

    // P&L with `exclude_period_closing = true` STILL preserves 22M net profit!
    let pnl_after = profit_and_loss(
        &coa,
        &all_gl,
        &ProfitAndLossFilter {
            company: COMPANY.to_owned(),
            from_date: d(2026, 1, 1),
            to_date: d(2026, 12, 31),
            cost_center: None,
            project: None,
            finance_book: None,
            exclude_period_closing: true,
            include_zero_accounts: false,
        },
    )
    .unwrap();
    assert_eq!(pnl_after.net_profit, dec("22000000"));

    // --- Report 5: Cash Flow (Operating = +12M - 8M = +4M; Investing = -30M; Financing = +100M; Closing = 74M) ---
    let cf_rep = cash_flow(
        &coa,
        &all_gl,
        &CashFlowFilter {
            company: COMPANY.to_owned(),
            from_date: d(2026, 1, 1),
            to_date: d(2026, 12, 31),
            cost_center: None,
            project: None,
            finance_book: None,
        },
    )
    .expect("cash flow");
    assert_eq!(cf_rep.opening_cash_balance, Decimal::ZERO);
    assert_eq!(cf_rep.net_operating_cash_flow, dec("4000000"));
    assert_eq!(cf_rep.net_investing_cash_flow, dec("-30000000"));
    assert_eq!(cf_rep.net_financing_cash_flow, dec("100000000"));
    assert_eq!(cf_rep.closing_cash_balance, dec("74000000"));
    assert!(
        cf_rep
            .investing_lines
            .iter()
            .all(|l| l.section == CashFlowSection::Investing)
    );

    // --- Report 6: Accounts Aging as of 2026-06-30 ---
    // SINV-OLD due 2026-02-10 -> age 140 days (>120 bucket) remaining 4,000,000
    // SINV-NEW due 2026-06-25 -> age   5 days (0-30 bucket) remaining 20,000,000
    // Unallocated advance on PE-CUST-01 -> 6,000,000 => Net AR = 18,000,000!
    let aging = accounts_aging(
        &all_ple,
        &AccountsAgingFilter {
            company: COMPANY.to_owned(),
            as_of_date: d(2026, 6, 30),
            account_type: PartyLedgerAccountType::Receivable,
            party: None,
            age_by: AgingDateBasis::DueDate,
        },
    )
    .expect("accounts aging");
    assert_eq!(aging.total_buckets.bucket_0_30, dec("20000000"));
    assert_eq!(aging.total_buckets.bucket_over_120, dec("4000000"));
    assert_eq!(aging.total_buckets.total().unwrap(), dec("24000000"));
    assert_eq!(aging.total_open_invoices, dec("24000000"));
    assert_eq!(aging.total_unallocated_advance, dec("6000000"));
    assert_eq!(aging.net_outstanding, dec("18000000"));
    assert_eq!(AccountReportType::BalanceSheet.to_string(), "Balance Sheet");
}

// ============================================================================
// TC-ACC-01: 10,000 Property-Based Tests (`SUM(debit_base) == SUM(credit_base)`)
// ============================================================================

#[derive(Debug, Clone)]
enum GeneratedCase {
    Sales {
        is_usd: bool,
        rate_cents: i64,
        is_return: bool,
        use_disc_account: bool,
        global_disc_bps: u32,
        inclusive_vat: bool,
        vat_rate_pct: u32,
        chained_surcharge_pct: u32,
        lines: Vec<(u32, i64, u32, i64)>, // (qty, unit_price_cents, line_disc_bps, cogs_idr)
    },
    Purchase {
        is_usd: bool,
        rate_cents: i64,
        is_return: bool,
        inclusive_vat: bool,
        vat_rate_pct: u32,
        pph23_pct: u32,
        lines: Vec<(u32, i64, u32, bool)>, // (qty, unit_price_cents, line_disc_bps, via_pr)
    },
    Journal {
        base_amounts: Vec<i64>,
        residual_cents: i64, // -100..=100 cents (= -1.00..=1.00 IDR within RoundOffTolerance)
    },
    Payment {
        is_receive: bool,
        pay_rate_cents: i64,
        inv1_usd_cents: i64,
        inv1_rate_cents: i64,
        inv2_usd_cents: i64,
        inv2_rate_cents: i64,
        advance_usd_cents: i64,
        fee_idr: i64,
    },
}

fn arb_generated_case() -> impl Strategy<Value = GeneratedCase> {
    prop_oneof![
        (
            any::<bool>(),
            1_450_000_i64..1_700_000_i64,
            any::<bool>(),
            any::<bool>(),
            0_u32..2_500_u32,
            any::<bool>(),
            0_u32..15_u32,
            0_u32..10_u32,
            prop::collection::vec(
                (
                    1_u32..25_u32,
                    100_i64..5_000_000_i64,
                    0_u32..2_000_u32,
                    0_i64..500_000_i64
                ),
                1..=6
            ),
        )
            .prop_map(
                |(
                    is_usd,
                    rate_cents,
                    is_return,
                    use_disc_account,
                    global_disc_bps,
                    inclusive_vat,
                    vat_rate_pct,
                    chained_surcharge_pct,
                    lines,
                )| GeneratedCase::Sales {
                    is_usd,
                    rate_cents,
                    is_return,
                    use_disc_account,
                    global_disc_bps,
                    inclusive_vat,
                    vat_rate_pct,
                    chained_surcharge_pct,
                    lines,
                }
            ),
        (
            any::<bool>(),
            1_450_000_i64..1_700_000_i64,
            any::<bool>(),
            any::<bool>(),
            0_u32..15_u32,
            0_u32..5_u32,
            prop::collection::vec(
                (
                    1_u32..25_u32,
                    100_i64..5_000_000_i64,
                    0_u32..2_000_u32,
                    any::<bool>()
                ),
                1..=6
            ),
        )
            .prop_map(
                |(is_usd, rate_cents, is_return, inclusive_vat, vat_rate_pct, pph23_pct, lines)| {
                    GeneratedCase::Purchase {
                        is_usd,
                        rate_cents,
                        is_return,
                        inclusive_vat,
                        vat_rate_pct,
                        pph23_pct,
                        lines,
                    }
                }
            ),
        (
            prop::collection::vec(1_000_i64..1_000_000_000_i64, 1..=5),
            -100_i64..=100_i64,
        )
            .prop_map(|(base_amounts, residual_cents)| GeneratedCase::Journal {
                base_amounts,
                residual_cents,
            }),
        (
            any::<bool>(),
            1_480_000_i64..1_680_000_i64,
            1_000_i64..10_000_000_i64,
            1_480_000_i64..1_680_000_i64,
            1_000_i64..10_000_000_i64,
            1_480_000_i64..1_680_000_i64,
            0_i64..2_000_000_i64,
            0_i64..50_000_i64,
        )
            .prop_map(
                |(
                    is_receive,
                    pay_rate_cents,
                    inv1_usd_cents,
                    inv1_rate_cents,
                    inv2_usd_cents,
                    inv2_rate_cents,
                    advance_usd_cents,
                    fee_idr,
                )| GeneratedCase::Payment {
                    is_receive,
                    pay_rate_cents,
                    inv1_usd_cents,
                    inv1_rate_cents,
                    inv2_usd_cents,
                    inv2_rate_cents,
                    advance_usd_cents,
                    fee_idr,
                }
            ),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn tc_acc_01_double_entry_always_balances_to_exact_zero(case in arb_generated_case()) {
        let engine = LedgerEngine;
        let ctx = sample_ctx();
        let bps_div = Decimal::from(10_000);

        let voucher_input = match case {
            GeneratedCase::Sales {
                is_usd,
                rate_cents,
                is_return,
                use_disc_account,
                global_disc_bps,
                inclusive_vat,
                vat_rate_pct,
                chained_surcharge_pct,
                lines,
            } => {
                let (currency, debit_to, rate) = if is_usd {
                    ("USD", "1131 - Piutang Usaha USD", Decimal::new(rate_cents, 2))
                } else {
                    ("IDR", "1130 - Piutang Usaha IDR", Decimal::ONE)
                };

                let mut subtotal = Decimal::ZERO;
                let mut sinv_lines = Vec::with_capacity(lines.len());
                for (qty_u, price_cents, disc_bps, cogs_idr) in lines {
                    let qty = Decimal::from(qty_u);
                    let price = Decimal::new(price_cents, 2);
                    let gross = (qty * price).round_dp(2);
                    let line_disc = ((gross * Decimal::from(disc_bps)) / bps_div).round_dp(2);
                    subtotal += gross - line_disc;
                    sinv_lines.push(SalesInvoiceLine {
                        detail_no: None,
                        qty,
                        rate_trx: price,
                        line_discount_trx: line_disc,
                        income_account: "4110 - Penjualan Produk".to_owned(),
                        cost_center: None,
                        project: None,
                        stock_cogs: if cogs_idr > 0 {
                            Some(StockCogsPosting {
                                inventory_account: "1140 - Persediaan Barang Jadi".to_owned(),
                                cogs_account: "5110 - Harga Pokok Penjualan (HPP)".to_owned(),
                                cost_amount_base: Decimal::from(cogs_idr),
                            })
                        } else {
                            None
                        },
                    });
                }
                let global_disc = ((subtotal * Decimal::from(global_disc_bps)) / bps_div).round_dp(2);
                let mut taxes = Vec::new();
                if vat_rate_pct > 0 {
                    taxes.push(InvoiceTaxChargeLine {
                        account_head: "2130 - PPN Keluaran".to_owned(),
                        charge_type: TaxChargeType::OnNetTotal {
                            rate_percent: Decimal::from(vat_rate_pct),
                            included_in_print_rate: inclusive_vat,
                        },
                        add_deduct: TaxAddDeduct::Add,
                        cost_center: None,
                        project: None,
                        description: None,
                    });
                    if chained_surcharge_pct > 0 {
                        taxes.push(InvoiceTaxChargeLine {
                            account_head: "2130 - PPN Keluaran".to_owned(),
                            charge_type: TaxChargeType::OnPreviousRowTotal {
                                row_index: 0,
                                rate_percent: Decimal::from(chained_surcharge_pct),
                                included_in_print_rate: inclusive_vat,
                            },
                            add_deduct: TaxAddDeduct::Add,
                            cost_center: None,
                            project: None,
                            description: None,
                        });
                    }
                }

                LedgerVoucherInput::SalesInvoice(SalesInvoiceVoucher {
                    voucher_no: "SINV-PROP".to_owned(),
                    posting_date: d(2026, 4, 15),
                    transaction_date: None,
                    due_date: Some(d(2026, 5, 15)),
                    customer: "CUST-PROP".to_owned(),
                    debit_to_account: debit_to.to_owned(),
                    currency: currency.to_owned(),
                    conversion_rate: rate,
                    is_return,
                    return_against: is_return.then(|| "SINV-ORIG".to_owned()),
                    is_pos: false,
                    pos_payments: Vec::new(),
                    pos_change_amount_trx: Decimal::ZERO,
                    pos_change_account: None,
                    update_stock: true,
                    global_discount_trx: global_disc,
                    discount_account: use_disc_account
                        .then(|| "5220 - Potongan Penjualan / Diskon".to_owned()),
                    lines: sinv_lines,
                    taxes,
                    cost_center: None,
                    project: None,
                    finance_book: None,
                    is_opening: false,
                    remarks: None,
                })
            }

            GeneratedCase::Purchase {
                is_usd,
                rate_cents,
                is_return,
                inclusive_vat,
                vat_rate_pct,
                pph23_pct,
                lines,
            } => {
                let (currency, credit_to, rate) = if is_usd {
                    ("USD", "2111 - Utang Usaha USD", Decimal::new(rate_cents, 2))
                } else {
                    ("IDR", "2110 - Utang Usaha IDR", Decimal::ONE)
                };
                let mut pinv_lines = Vec::with_capacity(lines.len());
                for (qty_u, price_cents, disc_bps, via_pr) in lines {
                    let qty = Decimal::from(qty_u);
                    let price = Decimal::new(price_cents, 2);
                    let gross = (qty * price).round_dp(2);
                    let line_disc = ((gross * Decimal::from(disc_bps)) / bps_div).round_dp(2);
                    pinv_lines.push(PurchaseInvoiceLine {
                        detail_no: None,
                        qty,
                        rate_trx: price,
                        line_discount_trx: line_disc,
                        expense_account: "5210 - Beban Operasional Umum".to_owned(),
                        received_via_purchase_receipt: via_pr,
                        srnb_account: via_pr
                            .then(|| "2120 - Hutang Belum Ditagih (SRNB)".to_owned()),
                        cost_center: None,
                        project: None,
                    });
                }
                let mut taxes = Vec::new();
                if vat_rate_pct > 0 {
                    taxes.push(InvoiceTaxChargeLine {
                        account_head: "1150 - PPN Masukan".to_owned(),
                        charge_type: TaxChargeType::OnNetTotal {
                            rate_percent: Decimal::from(vat_rate_pct),
                            included_in_print_rate: inclusive_vat,
                        },
                        add_deduct: TaxAddDeduct::Add,
                        cost_center: None,
                        project: None,
                        description: None,
                    });
                }
                if pph23_pct > 0 {
                    taxes.push(InvoiceTaxChargeLine {
                        account_head: "2140 - Utang PPh 23".to_owned(),
                        charge_type: TaxChargeType::OnNetTotal {
                            rate_percent: Decimal::from(pph23_pct),
                            included_in_print_rate: false,
                        },
                        add_deduct: TaxAddDeduct::Deduct,
                        cost_center: None,
                        project: None,
                        description: None,
                    });
                }

                LedgerVoucherInput::PurchaseInvoice(PurchaseInvoiceVoucher {
                    voucher_no: "PINV-PROP".to_owned(),
                    posting_date: d(2026, 4, 15),
                    transaction_date: None,
                    due_date: Some(d(2026, 5, 15)),
                    supplier: "SUPP-PROP".to_owned(),
                    credit_to_account: credit_to.to_owned(),
                    currency: currency.to_owned(),
                    conversion_rate: rate,
                    is_return,
                    return_against: is_return.then(|| "PINV-ORIG".to_owned()),
                    update_stock: false,
                    global_discount_trx: Decimal::ZERO,
                    discount_account: None,
                    lines: pinv_lines,
                    taxes,
                    cost_center: None,
                    project: None,
                    finance_book: None,
                    is_opening: false,
                    remarks: None,
                })
            }

            GeneratedCase::Journal {
                base_amounts,
                residual_cents,
            } => {
                let mut je_lines = Vec::with_capacity(base_amounts.len() + 1);
                let mut sum_dr = Decimal::ZERO;
                for amt_cents in base_amounts {
                    let amt = Decimal::new(amt_cents, 2);
                    sum_dr += amt;
                    je_lines.push(JournalEntryLine {
                        detail_no: None,
                        account: "5210 - Beban Operasional Umum".to_owned(),
                        debit_in_account_currency: amt,
                        credit_in_account_currency: Decimal::ZERO,
                        exchange_rate: Decimal::ONE,
                        party_type: None,
                        party: None,
                        against_voucher_type: None,
                        against_voucher_no: None,
                        cost_center: None,
                        project: None,
                        is_advance: false,
                        remarks: None,
                    });
                }
                let residual = Decimal::new(residual_cents, 2);
                let credit_amt = (sum_dr + residual).max(Decimal::new(1, 2));
                je_lines.push(JournalEntryLine {
                    detail_no: None,
                    account: "1120 - Bank BCA IDR".to_owned(),
                    debit_in_account_currency: Decimal::ZERO,
                    credit_in_account_currency: credit_amt,
                    exchange_rate: Decimal::ONE,
                    party_type: None,
                    party: None,
                    against_voucher_type: None,
                    against_voucher_no: None,
                    cost_center: None,
                    project: None,
                    is_advance: false,
                    remarks: None,
                });

                LedgerVoucherInput::JournalEntry(JournalEntryVoucher {
                    voucher_no: "JE-PROP".to_owned(),
                    voucher_subtype: None,
                    posting_date: d(2026, 4, 15),
                    transaction_date: None,
                    due_date: None,
                    lines: je_lines,
                    finance_book: None,
                    is_opening: false,
                    remarks: None,
                })
            }

            GeneratedCase::Payment {
                is_receive,
                pay_rate_cents,
                inv1_usd_cents,
                inv1_rate_cents,
                inv2_usd_cents,
                inv2_rate_cents,
                advance_usd_cents,
                fee_idr,
            } => {
                let pay_rate = Decimal::new(pay_rate_cents, 2);
                let inv1_usd = Decimal::new(inv1_usd_cents, 2);
                let inv2_usd = Decimal::new(inv2_usd_cents, 2);
                let adv_usd = Decimal::new(advance_usd_cents, 2);
                let total_usd = inv1_usd + inv2_usd + adv_usd;
                let total_pay_base = (total_usd * pay_rate).round_dp(2);
                let fee_base = Decimal::from(fee_idr);

                let allocations = vec![
                    PaymentAllocationLine {
                        detail_no: None,
                        reference_doctype: if is_receive {
                            "Sales Invoice".to_owned()
                        } else {
                            "Purchase Invoice".to_owned()
                        },
                        reference_name: "INV-1".to_owned(),
                        allocated_amount_in_party_currency: inv1_usd,
                        invoice_exchange_rate: Some(Decimal::new(inv1_rate_cents, 2)),
                        due_date: None,
                    },
                    PaymentAllocationLine {
                        detail_no: None,
                        reference_doctype: if is_receive {
                            "Sales Invoice".to_owned()
                        } else {
                            "Purchase Invoice".to_owned()
                        },
                        reference_name: "INV-2".to_owned(),
                        allocated_amount_in_party_currency: inv2_usd,
                        invoice_exchange_rate: Some(Decimal::new(inv2_rate_cents, 2)),
                        due_date: None,
                    },
                ];

                if is_receive {
                    let bank_in_idr = (total_pay_base - fee_base).max(Decimal::ONE);
                    let actual_fee = total_pay_base - bank_in_idr;
                    LedgerVoucherInput::PaymentEntry(PaymentEntryVoucher {
                        voucher_no: "PE-PROP-RECV".to_owned(),
                        payment_type: PaymentType::Receive,
                        posting_date: d(2026, 4, 15),
                        transaction_date: None,
                        party_type: Some("Customer".to_owned()),
                        party: Some("CUST-PROP".to_owned()),
                        paid_from_account: "1131 - Piutang Usaha USD".to_owned(),
                        paid_from_amount: total_usd,
                        source_exchange_rate: pay_rate,
                        paid_to_account: "1120 - Bank BCA IDR".to_owned(),
                        paid_to_amount: bank_in_idr,
                        target_exchange_rate: Decimal::ONE,
                        allocations,
                        deductions: if !actual_fee.is_zero() {
                            vec![PaymentDeductionLine {
                                account: "5230 - Beban Administrasi Bank & Write-Off".to_owned(),
                                amount_base: actual_fee,
                                cost_center: None,
                                project: None,
                                description: None,
                            }]
                        } else {
                            Vec::new()
                        },
                        exchange_gain_loss_account: Some(
                            "5240 - Laba Rugi Selisih Kurs".to_owned(),
                        ),
                        cost_center: None,
                        project: None,
                        finance_book: None,
                        remarks: None,
                    })
                } else {
                    let bank_out_idr = total_pay_base + fee_base;
                    LedgerVoucherInput::PaymentEntry(PaymentEntryVoucher {
                        voucher_no: "PE-PROP-PAY".to_owned(),
                        payment_type: PaymentType::Pay,
                        posting_date: d(2026, 4, 15),
                        transaction_date: None,
                        party_type: Some("Supplier".to_owned()),
                        party: Some("SUPP-PROP".to_owned()),
                        paid_from_account: "1120 - Bank BCA IDR".to_owned(),
                        paid_from_amount: bank_out_idr,
                        source_exchange_rate: Decimal::ONE,
                        paid_to_account: "2111 - Utang Usaha USD".to_owned(),
                        paid_to_amount: total_usd,
                        target_exchange_rate: pay_rate,
                        allocations,
                        deductions: if !fee_base.is_zero() {
                            vec![PaymentDeductionLine {
                                account: "5230 - Beban Administrasi Bank & Write-Off".to_owned(),
                                amount_base: fee_base,
                                cost_center: None,
                                project: None,
                                description: None,
                            }]
                        } else {
                            Vec::new()
                        },
                        exchange_gain_loss_account: Some(
                            "5240 - Laba Rugi Selisih Kurs".to_owned(),
                        ),
                        cost_center: None,
                        project: None,
                        finance_book: None,
                        remarks: None,
                    })
                }
            }
        };

        let is_single_trx = matches!(
            voucher_input,
            LedgerVoucherInput::SalesInvoice(_) | LedgerVoucherInput::PurchaseInvoice(_)
        );

        let plan = engine
            .plan_submit(&voucher_input, &ctx)
            .expect("generated valid voucher must produce balanced plan");

        let mut sum_dr_base = Decimal::ZERO;
        let mut sum_cr_base = Decimal::ZERO;
        let mut sum_dr_trx = Decimal::ZERO;
        let mut sum_cr_trx = Decimal::ZERO;

        for row in &plan.gl_entries {
            prop_assert!(row.debit >= Decimal::ZERO);
            prop_assert!(row.credit >= Decimal::ZERO);
            prop_assert!(!(row.debit > Decimal::ZERO && row.credit > Decimal::ZERO));
            sum_dr_base += row.debit;
            sum_cr_base += row.credit;
            sum_dr_trx += row.debit_in_transaction_currency;
            sum_cr_trx += row.credit_in_transaction_currency;
        }

        // TC-ACC-01 core invariant: SUM(debit_base) == SUM(credit_base) with 0.000000000 tolerance
        prop_assert_eq!(sum_dr_base, sum_cr_base);
        prop_assert_eq!(sum_dr_base - sum_cr_base, Decimal::ZERO);
        prop_assert!(plan.round_off_applied_base.abs() <= Decimal::ONE);

        if is_single_trx {
            prop_assert_eq!(sum_dr_trx, sum_cr_trx);
            prop_assert_eq!(sum_dr_trx - sum_cr_trx, Decimal::ZERO);
        }

        // Verify symmetric cancel nets to exact zero
        let existing_gl: Vec<ExistingGlEntry> = plan
            .gl_entries
            .iter()
            .enumerate()
            .map(|(i, e)| ExistingGlEntry {
                id: format!("G{i}"),
                entry: e.clone(),
            })
            .collect();
        let existing_ple: Vec<ExistingPaymentLedgerEntry> = plan
            .payment_ledger_entries
            .iter()
            .enumerate()
            .map(|(i, p)| ExistingPaymentLedgerEntry {
                id: format!("P{i}"),
                entry: p.clone(),
            })
            .collect();
        let cancel = engine.plan_cancel(&existing_gl, &existing_ple, &ctx).unwrap();
        let raw_net_gl: Decimal = existing_gl
            .iter()
            .map(|e| e.entry.debit - e.entry.credit)
            .chain(cancel.reverse_gl_entries.iter().map(|r| r.debit - r.credit))
            .sum();
        let raw_net_ple: Decimal = existing_ple
            .iter()
            .map(|p| p.entry.amount)
            .chain(cancel.reverse_ple_entries.iter().map(|r| r.amount))
            .sum();
        prop_assert_eq!(raw_net_gl, Decimal::ZERO);
        prop_assert_eq!(raw_net_ple, Decimal::ZERO);
    }
}
