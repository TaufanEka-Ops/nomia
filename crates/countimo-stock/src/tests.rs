//! Unit and property-based invariants for FIFO / Moving Average valuation and GL posting.

use chrono::{NaiveDate, NaiveTime};
use countimo_ledger::{
    AccountRootType, ExistingGlEntry, LedgerAccountKind, LedgerAccountMeta, LedgerContext,
};
use countimo_types::{Money, Quantity, StockEntryPurpose, ValuationMethod};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestCaseError};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use crate::types::{
    DeliveryNoteVoucher, LandedCostLine, LandedCostVoucher, PurchaseReceiptVoucher, StockContext,
    StockEntryVoucher, StockEvent, StockGlConfig, StockMovementLine, StockReconciliationLine,
    StockReconciliationVoucher, StockState, StockVoucherInput,
};
use crate::{StockEngine, empty_state};

const COMPANY: &str = "C01";
const INVENTORY: &str = "Persediaan Barang";
const WIP: &str = "Barang Dalam Proses";
const COGS: &str = "Harga Pokok Penjualan";
const SRNB: &str = "Barang Diterima Belum Ditagih";
const ADJUSTMENT: &str = "Penyesuaian Persediaan";
const ROUND_OFF: &str = "Pembulatan";

fn posting_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()
}

fn test_ctx(method: ValuationMethod) -> StockContext {
    let accounts = [
        LedgerAccountMeta::leaf(
            INVENTORY,
            COMPANY,
            AccountRootType::Asset,
            LedgerAccountKind::Stock,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            WIP,
            COMPANY,
            AccountRootType::Asset,
            LedgerAccountKind::Stock,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            COGS,
            COMPANY,
            AccountRootType::Expense,
            LedgerAccountKind::CostOfGoodsSold,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            SRNB,
            COMPANY,
            AccountRootType::Liability,
            LedgerAccountKind::StockReceivedButNotBilled,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            ADJUSTMENT,
            COMPANY,
            AccountRootType::Expense,
            LedgerAccountKind::StockAdjustment,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            ROUND_OFF,
            COMPANY,
            AccountRootType::Expense,
            LedgerAccountKind::RoundOff,
            "IDR",
        ),
    ];
    let mut ledger = LedgerContext::new(COMPANY, "IDR", accounts);
    ledger.base_precision = 9;
    ledger.round_off_account = Some(ROUND_OFF.to_owned());
    StockContext {
        company: COMPANY.to_owned(),
        posting_time: NaiveTime::from_hms_opt(8, 0, 0).unwrap(),
        creation_seed: 0,
        valuation_method: method,
        perpetual_inventory: true,
        ledger,
        gl: StockGlConfig {
            inventory_account: INVENTORY.to_owned(),
            wip_account: WIP.to_owned(),
            cogs_account: COGS.to_owned(),
            srnb_account: SRNB.to_owned(),
            inventory_adjustment_account: ADJUSTMENT.to_owned(),
        },
    }
}

fn receipt(no: &str, qty: i64, rate: i64) -> StockVoucherInput {
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(qty));
    line.target_warehouse = Some("GUDANG-UTAMA".to_owned());
    line.incoming_rate = Money::new(Decimal::from(rate));
    StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: no.to_owned(),
        posting_date: posting_date(),
        lines: vec![line],
    })
}

fn issue(no: &str, qty: i64) -> StockVoucherInput {
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(qty));
    line.source_warehouse = Some("GUDANG-UTAMA".to_owned());
    StockVoucherInput::DeliveryNote(DeliveryNoteVoucher {
        voucher_no: no.to_owned(),
        posting_date: posting_date(),
        lines: vec![line],
    })
}

fn assert_balanced(_ctx: &StockContext, plan: &crate::StockPostingPlan) {
    let gl = plan
        .ledger_posting_plan
        .as_ref()
        .expect("perpetual inventory GL plan");
    assert_eq!(gl.total_debit_base, gl.total_credit_base);
    let debit: Decimal = gl.gl_entries.iter().map(|e| e.debit).sum();
    let credit: Decimal = gl.gl_entries.iter().map(|e| e.credit).sum();
    assert_eq!(debit, credit);
    assert_eq!(debit, gl.total_debit_base);
}

fn bin<'a>(state: &'a StockState, item: &str, warehouse: &str) -> &'a crate::StockBin {
    &state[&(item.to_owned(), warehouse.to_owned())]
}

fn close(a: Decimal, b: Decimal) -> bool {
    (a - b).abs() <= Decimal::new(1, 9)
}

#[test]
fn fifo_consumes_oldest_layers_first() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let engine = StockEngine;
    let first = engine
        .plan_submit(&receipt("PR-1", 10, 100), &ctx, &empty_state())
        .unwrap();
    let second = engine
        .plan_submit(&receipt("PR-2", 10, 120), &ctx, &first.resulting_state)
        .unwrap();
    let out = engine
        .plan_submit(&issue("DN-1", 15), &ctx, &second.resulting_state)
        .unwrap();

    let bin = bin(&out.resulting_state, "BARANG-A", "GUDANG-UTAMA");
    assert_eq!(bin.qty, Quantity::new(Decimal::from(5)));
    assert_eq!(bin.stock_value, Money::new(Decimal::from(600)));
    assert_eq!(bin.queue.len(), 1);
    assert_eq!(bin.queue[0].rate, Money::new(Decimal::from(120)));

    let outgoing = &out.stock_ledger_entries[0];
    assert_eq!(
        outgoing.outgoing_rate,
        Money::new(Decimal::from(1600) / Decimal::from(15))
    );
    assert_eq!(
        outgoing.stock_value_difference,
        Money::new(Decimal::from(-1600))
    );
    assert_balanced(&ctx, &out);
}

#[test]
fn moving_average_recomputes_valuation_rate() {
    let ctx = test_ctx(ValuationMethod::MovingAverage);
    let engine = StockEngine;
    let first = engine
        .plan_submit(&receipt("PR-1", 10, 100), &ctx, &empty_state())
        .unwrap();
    let second = engine
        .plan_submit(&receipt("PR-2", 10, 200), &ctx, &first.resulting_state)
        .unwrap();
    let bin_mid = bin(&second.resulting_state, "BARANG-A", "GUDANG-UTAMA");
    assert_eq!(bin_mid.qty, Quantity::new(Decimal::from(20)));
    assert_eq!(bin_mid.valuation_rate, Money::new(Decimal::from(150)));

    let out = engine
        .plan_submit(&issue("DN-1", 5), &ctx, &second.resulting_state)
        .unwrap();
    let bin_after = bin(&out.resulting_state, "BARANG-A", "GUDANG-UTAMA");
    assert_eq!(bin_after.qty, Quantity::new(Decimal::from(15)));
    assert_eq!(bin_after.stock_value, Money::new(Decimal::from(2250)));
    assert_eq!(bin_after.valuation_rate, Money::new(Decimal::from(150)));
    assert_balanced(&ctx, &out);
}

#[test]
fn insufficient_stock_is_rejected() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let engine = StockEngine;
    let first = engine
        .plan_submit(&receipt("PR-1", 3, 100), &ctx, &empty_state())
        .unwrap();
    let err = engine.plan_submit(&issue("DN-1", 4), &ctx, &first.resulting_state);
    assert!(matches!(
        err,
        Err(crate::StockError::InsufficientStock { .. })
    ));
    assert_eq!(
        bin(&first.resulting_state, "BARANG-A", "GUDANG-UTAMA").qty,
        Quantity::new(Decimal::from(3))
    );
}

#[test]
fn landed_cost_capitalizes_into_existing_stock() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let engine = StockEngine;
    let first = engine
        .plan_submit(&receipt("PR-1", 10, 100), &ctx, &empty_state())
        .unwrap();
    let lcv = StockVoucherInput::LandedCostVoucher(LandedCostVoucher {
        voucher_no: "LCV-1".to_owned(),
        posting_date: posting_date(),
        lines: vec![LandedCostLine {
            detail_no: Some("1".to_owned()),
            item_code: "BARANG-A".to_owned(),
            warehouse: "GUDANG-UTAMA".to_owned(),
            amount: Money::new(Decimal::from(500)),
        }],
    });
    let plan = engine
        .plan_submit(&lcv, &ctx, &first.resulting_state)
        .unwrap();
    assert_eq!(plan.stock_ledger_entries[0].actual_qty, Quantity::default());
    let bin = bin(&plan.resulting_state, "BARANG-A", "GUDANG-UTAMA");
    assert_eq!(bin.stock_value, Money::new(Decimal::from(1500)));
    assert_eq!(bin.valuation_rate, Money::new(Decimal::from(150)));
    assert_balanced(&ctx, &plan);
}

#[test]
fn reconciliation_adjusts_quantity_and_value() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let engine = StockEngine;
    let first = engine
        .plan_submit(&receipt("PR-1", 10, 100), &ctx, &empty_state())
        .unwrap();
    let reconciliation = StockVoucherInput::StockReconciliation(StockReconciliationVoucher {
        voucher_no: "REC-1".to_owned(),
        posting_date: posting_date(),
        lines: vec![StockReconciliationLine {
            detail_no: None,
            item_code: "BARANG-A".to_owned(),
            warehouse: "GUDANG-UTAMA".to_owned(),
            target_qty: Quantity::new(Decimal::from(8)),
            valuation_rate: Money::new(Decimal::from(100)),
        }],
    });
    let plan = engine
        .plan_submit(&reconciliation, &ctx, &first.resulting_state)
        .unwrap();
    assert_eq!(
        plan.stock_ledger_entries[0].actual_qty,
        Quantity::new(Decimal::from(-2))
    );
    let bin = bin(&plan.resulting_state, "BARANG-A", "GUDANG-UTAMA");
    assert_eq!(bin.qty, Quantity::new(Decimal::from(8)));
    assert_eq!(bin.stock_value, Money::new(Decimal::from(800)));
    assert_balanced(&ctx, &plan);
}

#[test]
fn manufacture_transfer_preserves_value_across_warehouses() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let engine = StockEngine;
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(4));
    line.source_warehouse = Some("GUDANG-BAHAN".to_owned());
    line.target_warehouse = Some("GUDANG-WIP".to_owned());
    // Seed the source warehouse first.
    let mut seed_line = StockMovementLine::new("BARANG-A", Decimal::from(4));
    seed_line.target_warehouse = Some("GUDANG-BAHAN".to_owned());
    seed_line.incoming_rate = Money::new(Decimal::from(100));
    let seed = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: "SE-SEED".to_owned(),
        posting_date: posting_date(),
        purpose: StockEntryPurpose::MaterialReceipt,
        lines: vec![seed_line],
    });
    let seeded = engine.plan_submit(&seed, &ctx, &empty_state()).unwrap();
    let transfer = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: "SE-TRF".to_owned(),
        posting_date: posting_date(),
        purpose: StockEntryPurpose::MaterialTransferForManufacture,
        lines: vec![line],
    });
    let plan = engine
        .plan_submit(&transfer, &ctx, &seeded.resulting_state)
        .unwrap();
    assert_eq!(plan.stock_ledger_entries.len(), 2);
    let wip = bin(&plan.resulting_state, "BARANG-A", "GUDANG-WIP");
    assert_eq!(wip.stock_value, Money::new(Decimal::from(400)));
    assert_balanced(&ctx, &plan);

    let keys = engine.lock_keys_for(&[transfer], COMPANY);
    assert_eq!(keys.len(), 2);
    let sorted: Vec<_> = keys.iter().collect();
    assert!(sorted[0] < sorted[1]);
}

#[test]
fn replay_is_independent_of_input_order() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let event = |creation: u64, qty: i64, date_day: u32| StockEvent {
        posting_date: NaiveDate::from_ymd_opt(2026, 3, date_day).unwrap(),
        posting_time: NaiveTime::from_hms_opt(8, 0, 0).unwrap(),
        creation,
        item_code: "BARANG-A".to_owned(),
        warehouse: "GUDANG-UTAMA".to_owned(),
        actual_qty: Quantity::new(Decimal::from(qty)),
        incoming_rate: Money::new(Decimal::from(100 + creation as i64)),
        voucher_type: "Purchase Receipt".to_owned(),
        voucher_no: format!("PR-{creation}"),
        voucher_detail_no: None,
    };
    let events = vec![event(1, 10, 3), event(2, 5, 2), event(3, -4, 4)];
    let forward = StockEngine
        .recompute_valuation_chain(&events, &empty_state(), &ctx)
        .unwrap();
    let mut reversed = events.clone();
    reversed.reverse();
    let backward = StockEngine
        .recompute_valuation_chain(&reversed, &empty_state(), &ctx)
        .unwrap();
    assert_eq!(forward.final_state, backward.final_state);
    assert_eq!(
        forward.entries.iter().map(|e| &e.name).collect::<Vec<_>>(),
        backward.entries.iter().map(|e| &e.name).collect::<Vec<_>>()
    );
}

#[test]
fn cancel_marks_sle_and_reverses_gl() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let engine = StockEngine;
    let plan = engine
        .plan_submit(&receipt("PR-CANCEL", 5, 100), &ctx, &empty_state())
        .unwrap();
    let gl = plan.ledger_posting_plan.as_ref().unwrap();
    let existing: Vec<ExistingGlEntry> = gl
        .gl_entries
        .iter()
        .enumerate()
        .map(|(idx, entry)| ExistingGlEntry {
            id: format!("GL-{idx}"),
            entry: entry.clone(),
        })
        .collect();
    let cancel = engine
        .plan_cancel(&plan.stock_ledger_entries, &existing, &ctx)
        .unwrap();
    assert_eq!(
        cancel.cancelled_sle_names,
        plan.stock_ledger_entries
            .iter()
            .map(|e| e.name.clone())
            .collect::<Vec<_>>()
    );
    let reverse = cancel.ledger_cancel_plan.unwrap();
    let debit: Decimal = reverse.reverse_gl_entries.iter().map(|e| e.debit).sum();
    let credit: Decimal = reverse.reverse_gl_entries.iter().map(|e| e.credit).sum();
    assert_eq!(debit, credit);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    /// TC-ACC-01 / TC-STK-01: 10.000 skenario acak tetap seimbang dan invarian nilai stok terjaga.
    #[test]
    fn prop_gl_balanced_and_stock_value_invariants(
        use_fifo in any::<bool>(),
        receipts in prop::collection::vec((1i64..500, 1i64..100), 1..6),
        outbound in prop::collection::vec(0i64..120, 1..6),
    ) {
        let ctx = test_ctx(if use_fifo { ValuationMethod::Fifo } else { ValuationMethod::MovingAverage });
        let engine = StockEngine;
        let mut state = empty_state();
        let mut total_difference = Decimal::ZERO;
        let submit = |input: &StockVoucherInput, state: &StockState| {
            engine
                .plan_submit(input, &ctx, state)
                .map_err(|err| TestCaseError::fail(err.to_string()))
        };

        for (idx, (qty, rate)) in receipts.iter().enumerate() {
            let plan = submit(&receipt(&format!("PR-{idx}"), *qty, *rate), &state)?;
            assert_balanced(&ctx, &plan);
            total_difference += plan.stock_ledger_entries.iter().map(|e| e.stock_value_difference.as_decimal()).sum::<Decimal>();
            state = plan.resulting_state;
        }

        for (idx, qty) in outbound.iter().enumerate() {
            let available = state.get(&("BARANG-A".to_owned(), "GUDANG-UTAMA".to_owned())).map(|b| b.qty.as_decimal()).unwrap_or(Decimal::ZERO);
            let qty = (*qty).min(available.floor().to_i64().unwrap_or(0));
            if qty <= 0 { continue; }
            let plan = submit(&issue(&format!("DN-{idx}"), qty), &state)?;
            assert_balanced(&ctx, &plan);
            total_difference += plan.stock_ledger_entries.iter().map(|e| e.stock_value_difference.as_decimal()).sum::<Decimal>();
            state = plan.resulting_state;
        }

        for bin in state.values() {
            prop_assert!(!bin.qty.as_decimal().is_sign_negative());
            prop_assert!(!bin.stock_value.as_decimal().is_sign_negative());
            let layer_value: Decimal = bin.queue.iter().map(|layer| layer.value()).sum();
            prop_assert!(close(bin.stock_value.as_decimal(), layer_value), "nilai lapisan tidak cocok");
            prop_assert!(bin.qty.as_decimal().is_zero() || close(bin.stock_value.as_decimal(), bin.qty.as_decimal() * bin.valuation_rate.as_decimal()));
        }
        let final_value = state.values().map(|b| b.stock_value.as_decimal()).sum::<Decimal>();
        prop_assert!(close(total_difference, final_value), "akumulasi selisih nilai != nilai akhir");

        let keys = engine.lock_keys_for(&[receipt("PR-LOCK", 1, 1)], COMPANY);
        prop_assert_eq!(keys.len(), 1);
    }
}

#[test]
fn serial_receipt_splits_into_one_sle_per_serial() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(2));
    line.target_warehouse = Some("GUDANG-UTAMA".to_owned());
    line.incoming_rate = Money::new(Decimal::from(100));
    line.serial_no = Some("SN-1\nSN-2".to_owned());
    let voucher = StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: "PR-SERIAL".to_owned(),
        posting_date: posting_date(),
        lines: vec![line],
    });
    let plan = StockEngine
        .plan_submit(&voucher, &ctx, &empty_state())
        .unwrap();
    assert_eq!(plan.stock_ledger_entries.len(), 2);
    let serials: Vec<_> = plan
        .stock_ledger_entries
        .iter()
        .map(|entry| entry.serial_no.as_deref().unwrap())
        .collect();
    assert_eq!(serials, vec!["SN-1", "SN-2"]);
    for entry in &plan.stock_ledger_entries {
        assert_eq!(entry.actual_qty, Quantity::new(Decimal::ONE));
        assert_eq!(entry.incoming_rate, Money::new(Decimal::from(100)));
    }
    assert_eq!(
        bin(&plan.resulting_state, "BARANG-A", "GUDANG-UTAMA").qty,
        Quantity::new(Decimal::from(2))
    );
    assert_balanced(&ctx, &plan);
}

#[test]
fn serial_duplicates_are_rejected() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(2));
    line.target_warehouse = Some("GUDANG-UTAMA".to_owned());
    line.incoming_rate = Money::new(Decimal::from(100));
    line.serial_no = Some("SN-1, SN-1".to_owned());
    let voucher = StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: "PR-DUP".to_owned(),
        posting_date: posting_date(),
        lines: vec![line],
    });
    let err = StockEngine
        .plan_submit(&voucher, &ctx, &empty_state())
        .unwrap_err();
    assert!(matches!(err, crate::StockError::InvalidVoucherInput(_)));
    assert!(err.to_string().contains("duplikat"), "{err}");
}

#[test]
fn serial_count_must_match_quantity() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(3));
    line.target_warehouse = Some("GUDANG-UTAMA".to_owned());
    line.incoming_rate = Money::new(Decimal::from(100));
    line.serial_no = Some("SN-1,SN-2".to_owned());
    let voucher = StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: "PR-MISMATCH".to_owned(),
        posting_date: posting_date(),
        lines: vec![line],
    });
    let err = StockEngine
        .plan_submit(&voucher, &ctx, &empty_state())
        .unwrap_err();
    assert!(matches!(err, crate::StockError::InvalidVoucherInput(_)));
}

#[test]
fn serial_additional_cost_preserves_total_with_remainder() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let mut line = StockMovementLine::new("BARANG-A", Decimal::from(3));
    line.target_warehouse = Some("GUDANG-UTAMA".to_owned());
    line.additional_cost = Money::new(Decimal::from(10));
    line.serial_no = Some("SN-A,SN-B,SN-C".to_owned());
    let voucher = StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: "PR-REMAINDER".to_owned(),
        posting_date: posting_date(),
        lines: vec![line],
    });
    let plan = StockEngine
        .plan_submit(&voucher, &ctx, &empty_state())
        .unwrap();
    assert_eq!(plan.stock_ledger_entries.len(), 3);
    let allocated: Decimal = plan
        .stock_ledger_entries
        .iter()
        .map(|entry| entry.stock_value_difference.as_decimal())
        .sum();
    assert_eq!(allocated, Decimal::from(10));
    assert_eq!(
        bin(&plan.resulting_state, "BARANG-A", "GUDANG-UTAMA")
            .stock_value
            .as_decimal(),
        Decimal::from(10)
    );
    assert_balanced(&ctx, &plan);
}

#[test]
fn batch_no_is_stamped_on_sle_and_carried_by_transfer() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let mut seed_line = StockMovementLine::new("BARANG-A", Decimal::from(5));
    seed_line.target_warehouse = Some("GUDANG-UTAMA".to_owned());
    seed_line.incoming_rate = Money::new(Decimal::from(100));
    seed_line.batch_no = Some("BATCH-01".to_owned());
    let seed = StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: "PR-BATCH".to_owned(),
        posting_date: posting_date(),
        lines: vec![seed_line],
    });
    let seeded = StockEngine
        .plan_submit(&seed, &ctx, &empty_state())
        .unwrap();
    assert_eq!(
        seeded.stock_ledger_entries[0].batch_no.as_deref(),
        Some("BATCH-01")
    );

    let mut transfer_line = StockMovementLine::new("BARANG-A", Decimal::from(5));
    transfer_line.source_warehouse = Some("GUDANG-UTAMA".to_owned());
    transfer_line.target_warehouse = Some("GUDANG-CABANG".to_owned());
    transfer_line.batch_no = Some("BATCH-01".to_owned());
    let transfer = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: "SE-BATCH".to_owned(),
        posting_date: posting_date(),
        purpose: StockEntryPurpose::MaterialTransfer,
        lines: vec![transfer_line],
    });
    let plan = StockEngine
        .plan_submit(&transfer, &ctx, &seeded.resulting_state)
        .unwrap();
    assert_eq!(plan.stock_ledger_entries.len(), 2);
    for entry in &plan.stock_ledger_entries {
        assert_eq!(entry.batch_no.as_deref(), Some("BATCH-01"));
    }
}

#[test]
fn long_sle_names_are_bounded_to_140_chars_and_stay_unique() {
    let ctx = test_ctx(ValuationMethod::Fifo);
    let long_item_a = "KERTAS-ROLL-IVORY-230GSM-LEBAR-2875CM-FLEXO-1766652291123456789-A";
    let long_item_b = "KERTAS-ROLL-IVORY-230GSM-LEBAR-2875CM-FLEXO-1766652291123456789-B";
    let long_wh = "Gudang Bahan Baku Utama - PT Kemasan Prima Nusantara Demo -1766652291123456789";

    let mut line_a = StockMovementLine::new(long_item_a, Decimal::from(10));
    line_a.target_warehouse = Some(long_wh.to_owned());
    line_a.incoming_rate = Money::new(Decimal::from(13_500));
    line_a.detail_no = Some("MAT-PRE-2026-00001-row-2".to_owned());

    let mut line_b = line_a.clone();
    line_b.item_code = long_item_b.to_owned();

    let voucher = StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: "MAT-PRE-2026-00001".to_owned(),
        posting_date: posting_date(),
        lines: vec![line_a, line_b],
    });
    let plan = StockEngine
        .plan_submit(&voucher, &ctx, &empty_state())
        .unwrap();
    let name_a = &plan.stock_ledger_entries[0].name;
    let name_b = &plan.stock_ledger_entries[1].name;
    assert_eq!(name_a.chars().count(), 140);
    assert_eq!(name_b.chars().count(), 140);
    assert_ne!(name_a, name_b);
}
