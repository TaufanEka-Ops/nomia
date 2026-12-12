//! Unit + property tests for multi-level BOM, Job Cards, and automatic HPP.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveTime};
use countimo_ledger::{AccountRootType, LedgerAccountKind, LedgerAccountMeta, LedgerContext};
use countimo_stock::{
    PurchaseReceiptVoucher, SecondaryItemType, StockContext, StockEngine, StockGlConfig,
    StockMovementLine, StockVoucherInput, empty_state,
};
use countimo_types::{Money, Quantity};
use proptest::prelude::*;
use proptest::test_runner::Config as ProptestConfig;
use rust_decimal::Decimal;

use crate::types::{
    Bom, BomLine, BomOperation, JobCard, ManufactureCost, ManufacturingContext, WorkOrder,
    Workstation,
};
use crate::{ManufacturingEngine, ManufacturingError};

const COMPANY: &str = "C01";

fn date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()
}

fn wk(name: &str, rate: i64) -> Workstation {
    Workstation {
        name: name.to_owned(),
        hourly_rate: Money::new(Decimal::from(rate)),
        overhead_rate: Money::new(Decimal::ZERO),
    }
}

fn stock_ctx(method: countimo_types::ValuationMethod) -> StockContext {
    let accounts = [
        LedgerAccountMeta::leaf(
            "Persediaan Barang",
            COMPANY,
            AccountRootType::Asset,
            LedgerAccountKind::Stock,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            "Barang Dalam Proses",
            COMPANY,
            AccountRootType::Asset,
            LedgerAccountKind::Stock,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            "HPP",
            COMPANY,
            AccountRootType::Expense,
            LedgerAccountKind::CostOfGoodsSold,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            "SRNB",
            COMPANY,
            AccountRootType::Liability,
            LedgerAccountKind::StockReceivedButNotBilled,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            "Penyesuaian Persediaan",
            COMPANY,
            AccountRootType::Expense,
            LedgerAccountKind::StockAdjustment,
            "IDR",
        ),
        LedgerAccountMeta::leaf(
            "Biaya Operasi",
            COMPANY,
            AccountRootType::Expense,
            LedgerAccountKind::Expense,
            "IDR",
        ),
    ];
    let mut ledger = LedgerContext::new(COMPANY, "IDR", accounts);
    ledger.base_precision = 9;
    StockContext {
        company: COMPANY.to_owned(),
        posting_time: NaiveTime::from_hms_opt(8, 0, 0).unwrap(),
        creation_seed: 0,
        valuation_method: method,
        perpetual_inventory: true,
        ledger,
        gl: StockGlConfig {
            inventory_account: "Persediaan Barang".to_owned(),
            wip_account: "Barang Dalam Proses".to_owned(),
            cogs_account: "HPP".to_owned(),
            srnb_account: "SRNB".to_owned(),
            inventory_adjustment_account: "Penyesuaian Persediaan".to_owned(),
        },
    }
}

fn sample_boms() -> BTreeMap<String, Bom> {
    let sub = Bom {
        name: "BOM-SUB".to_owned(),
        item_code: "SUB".to_owned(),
        qty: Quantity::new(Decimal::from(5)),
        lines: vec![BomLine::material(
            Some("1".to_owned()),
            "RAW-B",
            Decimal::from(10),
            Decimal::from(50),
        )],
        operations: Vec::new(),
        process_loss_percentage: Decimal::ZERO,
        is_active: true,
    };
    let mut root = Bom {
        name: "BOM-FG".to_owned(),
        item_code: "FG".to_owned(),
        qty: Quantity::new(Decimal::from(10)),
        lines: vec![
            BomLine::material(
                Some("1".to_owned()),
                "RAW-A",
                Decimal::from(10),
                Decimal::from(100),
            ),
            BomLine::material(
                Some("2".to_owned()),
                "SUB",
                Decimal::from(5),
                Decimal::from(100),
            ),
        ],
        operations: vec![BomOperation {
            detail_no: Some("OP1".to_owned()),
            operation: "Assembly".to_owned(),
            workstation: "WS1".to_owned(),
            time_in_mins: Decimal::from(60),
            hour_rate: None,
        }],
        process_loss_percentage: Decimal::ZERO,
        is_active: true,
    };
    let scrap = BomLine {
        detail_no: Some("3".to_owned()),
        item_code: "SCRAP".to_owned(),
        qty: Quantity::new(Decimal::from(1)),
        rate: Money::new(Decimal::from(100)),
        is_scrap_item: true,
        secondary_item_type: Some(SecondaryItemType::Scrap),
        source_warehouse: None,
        include_item_in_manufacturing: true,
    };
    root.lines.push(scrap);

    BTreeMap::from([("BOM-SUB".to_owned(), sub), ("BOM-FG".to_owned(), root)])
}

fn workstations() -> BTreeMap<String, Workstation> {
    BTreeMap::from([("WS1".to_owned(), wk("WS1", 600))])
}

fn seeded_ctx() -> ManufacturingContext {
    let stock = stock_ctx(countimo_types::ValuationMethod::Fifo);
    let mut lines = Vec::new();
    for (item, qty, rate) in [("RAW-A", 10, 100), ("RAW-B", 10, 50)] {
        let mut line = StockMovementLine::new(item, Decimal::from(qty));
        line.target_warehouse = Some("GUDANG-BAHAN".to_owned());
        line.incoming_rate = Money::new(Decimal::from(rate));
        lines.push(line);
    }
    let seed = StockEngine
        .plan_submit(
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: "PR-SEED".to_owned(),
                posting_date: date(),
                lines,
            }),
            &stock,
            &empty_state(),
        )
        .unwrap();
    ManufacturingContext {
        company: COMPANY.to_owned(),
        posting_date: date(),
        source_warehouse: "GUDANG-BAHAN".to_owned(),
        wip_warehouse: "GUDANG-WIP".to_owned(),
        target_warehouse: "GUDANG-JADI".to_owned(),
        stock,
        stock_state: seed.resulting_state,
        operation_expense_account: "Biaya Operasi".to_owned(),
        workstations: workstations(),
        job_cards: Vec::new(),
    }
}

fn work_order(qty: i64) -> WorkOrder {
    WorkOrder {
        name: "WO-001".to_owned(),
        item_code: "FG".to_owned(),
        bom_no: "BOM-FG".to_owned(),
        qty: Quantity::new(Decimal::from(qty)),
        produced_qty: Quantity::default(),
    }
}

#[test]
fn multi_level_bom_explodes_into_leaf_materials() {
    let engine = ManufacturingEngine;
    let explosion = engine
        .validate_and_explode_bom("BOM-FG", &sample_boms(), Decimal::from(10))
        .unwrap();
    assert_eq!(explosion.max_level, 1);
    assert_eq!(explosion.lines.len(), 3);
    let raw_a = explosion
        .lines
        .iter()
        .find(|line| line.item_code == "RAW-A")
        .unwrap();
    let raw_b = explosion
        .lines
        .iter()
        .find(|line| line.item_code == "RAW-B")
        .unwrap();
    assert_eq!(raw_a.qty, Quantity::new(Decimal::from(10)));
    assert_eq!(raw_a.level, 0);
    assert_eq!(raw_b.qty, Quantity::new(Decimal::from(10)));
    assert_eq!(raw_b.level, 1);
}

#[test]
fn excluded_bom_item_is_not_costed_or_transferred() {
    let mut boms = sample_boms();
    // RAW-A is the first root line; exclude it from manufacturing.
    boms.get_mut("BOM-FG").unwrap().lines[0].include_item_in_manufacturing = false;

    let engine = ManufacturingEngine;
    let explosion = engine
        .validate_and_explode_bom("BOM-FG", &boms, Decimal::from(10))
        .unwrap();
    let raw_a = explosion
        .lines
        .iter()
        .find(|line| line.item_code == "RAW-A")
        .unwrap();
    let raw_b = explosion
        .lines
        .iter()
        .find(|line| line.item_code == "RAW-B")
        .unwrap();
    assert!(!raw_a.include_item_in_manufacturing);
    assert!(raw_b.include_item_in_manufacturing);

    // HPP only counts the included component: RAW-B 10 x 50 = 500.
    let cost = engine
        .compute_manufacture_costing(
            &explosion,
            &boms["BOM-FG"].operations,
            &workstations(),
            Decimal::ZERO,
            None,
        )
        .unwrap();
    assert_eq!(cost.raw_material_cost, Money::new(Decimal::from(500)));

    // The material transfer never moves the excluded item into WIP.
    let ctx = seeded_ctx();
    let plan = engine
        .plan_work_order(&work_order(10), &boms, &ctx)
        .unwrap();
    let transfer = &plan.stock_plans[0];
    assert!(
        transfer
            .stock_ledger_entries
            .iter()
            .all(|entry| entry.item_code != "RAW-A"),
        "RAW-A yang dikecualikan tidak boleh ditransfer"
    );
    assert!(
        transfer
            .stock_ledger_entries
            .iter()
            .any(|entry| entry.item_code == "RAW-B")
    );
}

#[test]
fn bom_cycle_is_rejected() {
    let mut a = Bom {
        name: "BOM-A".to_owned(),
        item_code: "A".to_owned(),
        qty: Quantity::new(Decimal::ONE),
        lines: vec![BomLine::material(
            None,
            "B",
            Decimal::ONE,
            Decimal::from(10),
        )],
        operations: Vec::new(),
        process_loss_percentage: Decimal::ZERO,
        is_active: true,
    };
    let b = Bom {
        name: "BOM-B".to_owned(),
        item_code: "B".to_owned(),
        qty: Quantity::new(Decimal::ONE),
        lines: vec![BomLine::material(
            None,
            "A",
            Decimal::ONE,
            Decimal::from(10),
        )],
        operations: Vec::new(),
        process_loss_percentage: Decimal::ZERO,
        is_active: true,
    };
    a.lines[0].source_warehouse = None;
    let boms = BTreeMap::from([("BOM-A".to_owned(), a), ("BOM-B".to_owned(), b)]);
    let err = ManufacturingEngine
        .validate_and_explode_bom("BOM-A", &boms, Decimal::ONE)
        .unwrap_err();
    assert!(matches!(err, ManufacturingError::BomCycleDetected { .. }));
}

#[test]
fn hpp_matches_formula_and_finished_good_is_valued_at_hpp() {
    // Bahan 1500 + operasi 600 - scrap 100 = 2000 / 10 = 200 per unit.
    let engine = ManufacturingEngine;
    let boms = sample_boms();
    let ctx = seeded_ctx();
    let plan = engine
        .plan_work_order(&work_order(10), &boms, &ctx)
        .unwrap();

    let expected = ManufactureCost {
        raw_material_cost: Money::new(Decimal::from(1500)),
        operation_cost: Money::new(Decimal::from(600)),
        additional_cost: Money::new(Decimal::ZERO),
        scrap_value: Money::new(Decimal::from(100)),
        total_cost: Money::new(Decimal::from(2000)),
        finished_qty: Quantity::new(Decimal::from(10)),
        hpp_per_unit: Money::new(Decimal::from(200)),
    };
    assert_eq!(plan.costing, expected);
    assert_eq!(plan.stock_plans.len(), 2);
    assert_eq!(plan.ledger_plans.len(), 3);
    for gl in &plan.ledger_plans {
        assert_eq!(gl.total_debit_base, gl.total_credit_base);
    }
    let mut wip_net = Decimal::ZERO;
    for gl in &plan.ledger_plans {
        for entry in &gl.gl_entries {
            if entry.account == "Barang Dalam Proses" {
                wip_net += entry.debit - entry.credit;
            }
        }
    }
    assert_eq!(wip_net, Decimal::ZERO, "WIP harus nol setelah absorpsi");

    let fg = &plan.final_stock_state[&("FG".to_owned(), "GUDANG-JADI".to_owned())];
    assert_eq!(fg.qty, Quantity::new(Decimal::from(10)));
    assert_eq!(fg.stock_value, Money::new(Decimal::from(2000)));
    assert_eq!(fg.valuation_rate, Money::new(Decimal::from(200)));
    let wip = plan
        .final_stock_state
        .get(&("RAW-A".to_owned(), "GUDANG-WIP".to_owned()));
    assert!(wip.is_none_or(|bin| bin.qty.as_decimal().is_zero()));
    let scrap = &plan.final_stock_state[&("SCRAP".to_owned(), "GUDANG-JADI".to_owned())];
    assert_eq!(scrap.qty, Quantity::new(Decimal::ONE));
    assert_eq!(scrap.stock_value, Money::new(Decimal::from(100)));
}

#[test]
fn job_card_actual_time_overrides_bom_standard_cost() {
    let mut ctx = seeded_ctx();
    ctx.job_cards = vec![JobCard {
        name: "JC-1".to_owned(),
        work_order: "WO-001".to_owned(),
        operation: "Assembly".to_owned(),
        workstation: "WS1".to_owned(),
        operator: Some("Operator A".to_owned()),
        start_time: Some(date()),
        end_time: Some(date()),
        qty_passed: Quantity::new(Decimal::from(10)),
        qty_rejected: Quantity::default(),
        time_in_mins: Decimal::from(30),
        hour_rate: None,
    }];
    let plan = ManufacturingEngine
        .plan_work_order(&work_order(10), &sample_boms(), &ctx)
        .unwrap();
    assert_eq!(plan.costing.operation_cost, Money::new(Decimal::from(300)));
    assert_eq!(plan.costing.hpp_per_unit, Money::new(Decimal::from(170)));

    let progress = ManufacturingEngine.work_order_progress(
        &[work_order(10)],
        &ctx.job_cards,
        &ctx.workstations,
    );
    assert_eq!(progress[0].passed_qty, Quantity::new(Decimal::from(10)));
    assert_eq!(progress[0].operation_cost, Money::new(Decimal::from(300)));
}

#[test]
fn bom_update_returns_only_changed_rates() {
    let updates = BTreeMap::from([("RAW-A".to_owned(), Decimal::from(125))]);
    let log = ManufacturingEngine.plan_bom_update(&sample_boms(), &updates);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].new_rate, Money::new(Decimal::from(125)));
}

#[test]
fn process_loss_increases_material_consumption() {
    // 10 unit FG + 10% process loss -> 11 unit bahan per 10 unit output.
    let bom = Bom {
        name: "BOM-LOSS".to_owned(),
        item_code: "FG-LOSS".to_owned(),
        qty: Quantity::new(Decimal::from(10)),
        lines: vec![BomLine::material(
            None,
            "RAW-LOSS",
            Decimal::from(10),
            Decimal::from(100),
        )],
        operations: Vec::new(),
        process_loss_percentage: Decimal::from(10),
        is_active: true,
    };
    let engine = ManufacturingEngine;
    let boms = BTreeMap::from([("BOM-LOSS".to_owned(), bom)]);
    let explosion = engine
        .validate_and_explode_bom("BOM-LOSS", &boms, Decimal::from(10))
        .unwrap();
    assert_eq!(explosion.lines.len(), 1);
    assert_eq!(explosion.lines[0].qty, Quantity::new(Decimal::from(11)));
    let cost = engine
        .compute_manufacture_costing(&explosion, &[], &BTreeMap::new(), Decimal::ZERO, None)
        .unwrap();
    assert_eq!(cost.raw_material_cost, Money::new(Decimal::from(1100)));
    assert_eq!(cost.hpp_per_unit, Money::new(Decimal::from(110)));
}

#[test]
fn inactive_sub_bom_is_kept_as_leaf_component() {
    let mut boms = sample_boms();
    boms.get_mut("BOM-SUB").unwrap().is_active = false;
    let explosion = ManufacturingEngine
        .validate_and_explode_bom("BOM-FG", &boms, Decimal::from(10))
        .unwrap();
    assert_eq!(explosion.max_level, 0);
    assert!(explosion.lines.iter().any(|line| line.item_code == "SUB"));
    assert!(!explosion.lines.iter().any(|line| line.item_code == "RAW-B"));
}

#[test]
fn additional_cost_is_capitalized_into_hpp() {
    let explosion = ManufacturingEngine
        .validate_and_explode_bom("BOM-FG", &sample_boms(), Decimal::from(10))
        .unwrap();
    let cost = ManufacturingEngine
        .compute_manufacture_costing(
            &explosion,
            &sample_boms()["BOM-FG"].operations,
            &workstations(),
            Decimal::from(300),
            None,
        )
        .unwrap();
    assert_eq!(cost.total_cost, Money::new(Decimal::from(2300)));
    assert_eq!(cost.hpp_per_unit, Money::new(Decimal::from(230)));
}

#[test]
fn job_card_cannot_exceed_work_order_quantity() {
    let job_card = JobCard {
        name: "JC-OVER".to_owned(),
        work_order: "WO-001".to_owned(),
        operation: "Assembly".to_owned(),
        workstation: "WS1".to_owned(),
        operator: None,
        start_time: None,
        end_time: None,
        qty_passed: Quantity::new(Decimal::from(11)),
        qty_rejected: Quantity::default(),
        time_in_mins: Decimal::from(60),
        hour_rate: None,
    };
    let err = ManufacturingEngine
        .plan_job_card(&job_card, &work_order(10), &workstations())
        .unwrap_err();
    assert!(matches!(err, ManufacturingError::InvalidJobCardInput(_)));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    /// TC-MFG-01: HPP selalu konsisten dengan komponen biaya dan qty barang jadi.
    #[test]
    fn prop_hpp_formula_is_exact(
        raw_qty in 1i64..100,
        raw_rate in 1i64..500,
        finished_qty in 1i64..50,
        operation_mins in 0i64..240,
        hourly_rate in 0i64..600,
        scrap_qty in 0i64..20,
        scrap_rate in 0i64..100,
    ) {
        let raw_value = raw_qty * raw_rate;
        let op_value = Decimal::from(operation_mins) / Decimal::from(60) * Decimal::from(hourly_rate);
        let scrap_value = scrap_qty * scrap_rate;
        let total = Decimal::from(raw_value) + op_value - Decimal::from(scrap_value);
        let expected_hpp = total / Decimal::from(finished_qty);

        let bom = Bom {
            name: "BOM-P".to_owned(),
            item_code: "FG-P".to_owned(),
            qty: Quantity::new(Decimal::from(finished_qty)),
            lines: vec![
                BomLine::material(
                    Some("1".to_owned()),
                    "RAW",
                    Decimal::from(raw_qty),
                    Decimal::from(raw_rate),
                ),
                BomLine {
                    detail_no: Some("2".to_owned()),
                    item_code: "SCRAP".to_owned(),
                    qty: Quantity::new(Decimal::from(scrap_qty)),
                    rate: Money::new(Decimal::from(scrap_rate)),
                    is_scrap_item: true,
                    secondary_item_type: Some(SecondaryItemType::Scrap),
                    source_warehouse: None,
                    include_item_in_manufacturing: true,
                },
            ],
            operations: vec![BomOperation {
                detail_no: Some("OP".to_owned()),
                operation: "OP".to_owned(),
                workstation: "WS-P".to_owned(),
                time_in_mins: Decimal::from(operation_mins),
                hour_rate: None,
            }],
            process_loss_percentage: Decimal::ZERO,
            is_active: true,
        };
        let boms = BTreeMap::from([("BOM-P".to_owned(), bom)]);
        let workstations = BTreeMap::from([("WS-P".to_owned(), wk("WS-P", hourly_rate))]);
        let explosion = ManufacturingEngine
            .validate_and_explode_bom("BOM-P", &boms, Decimal::from(finished_qty))
            .map_err(|err| TestCaseError::fail(err.to_string()))?;
        let cost = ManufacturingEngine
            .compute_manufacture_costing(&explosion, &boms["BOM-P"].operations, &workstations, Decimal::ZERO, None)
            .map_err(|err| TestCaseError::fail(err.to_string()))?;

        prop_assert!((cost.hpp_per_unit.as_decimal() - expected_hpp).abs() <= Decimal::new(1, 9));
        prop_assert!((cost.total_cost.as_decimal() - total).abs() <= Decimal::new(1, 9));
        prop_assert_eq!(cost.finished_qty, Quantity::new(Decimal::from(finished_qty)));
    }
}
