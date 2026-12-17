//! Production Plan → Work Order planning and routing cost roll-up (Task P2).

use std::collections::BTreeMap;

use countimo_manufacturing::{
    Bom, BomLine, BomOperation, JobCard, ManufacturingEngine, ManufacturingError,
    ProductionPlanItem, WorkOrder, Workstation,
};
use countimo_types::{Money, Quantity};
use rust_decimal::Decimal;

fn sub_bom() -> Bom {
    Bom {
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
    }
}

fn finished_bom() -> Bom {
    Bom {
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
    }
}

fn boms() -> BTreeMap<String, Bom> {
    BTreeMap::from([
        ("BOM-SUB".to_owned(), sub_bom()),
        ("BOM-FG".to_owned(), finished_bom()),
    ])
}

fn plan_item(item_code: &str, bom_no: &str, qty: i64) -> ProductionPlanItem {
    ProductionPlanItem {
        source_row: format!("PPI-{item_code}"),
        item_code: item_code.to_owned(),
        bom_no: bom_no.to_owned(),
        planned_qty: Quantity::new(Decimal::from(qty)),
    }
}

#[test]
fn plan_production_plan_derives_work_order_quantities_from_multi_level_bom() {
    let planned = ManufacturingEngine
        .plan_production_plan(
            "MFG-PP-2026-00001",
            &[plan_item("FG", "BOM-FG", 20)],
            &boms(),
        )
        .unwrap();

    assert_eq!(planned.len(), 1);
    let wo = &planned[0];
    assert_eq!(wo.item_code, "FG");
    assert_eq!(wo.bom_no, "BOM-FG");
    assert_eq!(wo.qty, Quantity::new(Decimal::from(20)));
    assert_eq!(wo.production_plan, "MFG-PP-2026-00001");
    assert_eq!(wo.production_plan_item, "PPI-FG");
    assert_eq!(wo.max_level, 1);

    let material = |code: &str| {
        wo.materials
            .iter()
            .find(|line| line.item_code == code)
            .unwrap_or_else(|| panic!("material {code} harus muncul"))
            .qty
    };
    assert_eq!(material("RAW-A"), Quantity::new(Decimal::from(20)));
    assert_eq!(material("RAW-B"), Quantity::new(Decimal::from(20)));
}

#[test]
fn plan_production_plan_rejects_zero_qty_and_mismatched_bom() {
    let err = ManufacturingEngine
        .plan_production_plan("PP", &[plan_item("FG", "BOM-FG", 0)], &boms())
        .unwrap_err();
    assert!(matches!(err, ManufacturingError::ZeroFinishedQuantity));

    let err = ManufacturingEngine
        .plan_production_plan("PP", &[plan_item("LAIN", "BOM-FG", 1)], &boms())
        .unwrap_err();
    assert!(matches!(err, ManufacturingError::InvalidWorkOrderInput(_)));

    let err = ManufacturingEngine
        .plan_production_plan("PP", &[plan_item("FG", "BOM-TIDAK-ADA", 1)], &boms())
        .unwrap_err();
    assert!(matches!(err, ManufacturingError::BomNotFound { .. }));
}

#[test]
fn routing_hour_rate_raises_hpp_by_exactly_rate_times_time() {
    // Workstation tanpa tarif: satu-satunya biaya operasi berasal dari routing.
    let workstations = BTreeMap::from([(
        "WS1".to_owned(),
        Workstation {
            name: "WS1".to_owned(),
            hourly_rate: Money::new(Decimal::ZERO),
            overhead_rate: Money::new(Decimal::ZERO),
        },
    )]);
    let bom = finished_bom();
    let explosion = ManufacturingEngine
        .validate_and_explode_bom("BOM-FG", &boms(), Decimal::from(10))
        .unwrap();

    let base = ManufacturingEngine
        .compute_manufacture_costing(
            &explosion,
            &bom.operations,
            &workstations,
            Decimal::ZERO,
            None,
        )
        .unwrap();
    assert_eq!(base.operation_cost, Money::new(Decimal::ZERO));

    let routing_rate = Decimal::from(250);
    let routing_mins = Decimal::from(30);
    let routing = vec![BomOperation {
        hour_rate: Some(Money::new(routing_rate)),
        time_in_mins: routing_mins,
        ..bom.operations[0].clone()
    }];
    let routed = ManufacturingEngine
        .compute_manufacture_costing(&explosion, &routing, &workstations, Decimal::ZERO, None)
        .unwrap();

    let expected = routing_rate * routing_mins / Decimal::from(60);
    assert_eq!(
        routed.operation_cost.as_decimal() - base.operation_cost.as_decimal(),
        expected
    );
    assert_eq!(
        routed.hpp_per_unit.as_decimal() - base.hpp_per_unit.as_decimal(),
        expected / Decimal::from(10)
    );
}

#[test]
fn job_card_hour_rate_costs_exactly_rate_times_time() {
    let workstations = BTreeMap::from([(
        "WS1".to_owned(),
        Workstation {
            name: "WS1".to_owned(),
            hourly_rate: Money::new(Decimal::ZERO),
            overhead_rate: Money::new(Decimal::ZERO),
        },
    )]);
    let work_order = WorkOrder {
        name: "WO-001".to_owned(),
        item_code: "FG".to_owned(),
        bom_no: "BOM-FG".to_owned(),
        qty: Quantity::new(Decimal::from(10)),
        produced_qty: Quantity::default(),
    };
    let job_card = JobCard {
        name: "JC-001".to_owned(),
        work_order: "WO-001".to_owned(),
        operation: "Assembly".to_owned(),
        workstation: "WS1".to_owned(),
        operator: None,
        start_time: None,
        end_time: None,
        qty_passed: Quantity::new(Decimal::from(5)),
        qty_rejected: Quantity::default(),
        time_in_mins: Decimal::from(90),
        hour_rate: Some(Money::new(Decimal::from(200))),
    };

    let cost = ManufacturingEngine
        .plan_job_card(&job_card, &work_order, &workstations)
        .unwrap();
    assert_eq!(
        cost.operation_cost,
        Money::new(Decimal::from(200) * Decimal::from(90) / Decimal::from(60))
    );
}
