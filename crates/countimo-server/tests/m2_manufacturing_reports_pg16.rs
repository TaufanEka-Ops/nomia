//! PG16 integration: Production Plan → Work Order action and manufacturing
//! reports (Task P2).

use std::path::Path;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::domain_provider::server_domain_provider;
use countimo_server::reports_routes::{RunReportRequest, manufacturing_cost, work_order_progress};
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::str::FromStr;

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("connect PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

fn dec(value: &serde_json::Value) -> Decimal {
    Decimal::from_str(
        value
            .as_str()
            .expect("decimal diserialisasi sebagai string"),
    )
    .unwrap()
}

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap())
}

fn principal(company: &str, suffix: u128) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-mfg-{suffix}"),
        user_id: format!("mfg-{suffix}@example.id"),
        username: "mfg-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-mfg-{suffix}"),
        session_id: format!("sess-mfg-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn insert_child(
    pool: &PgPool,
    table: &str,
    name: &str,
    parent: &str,
    parenttype: &str,
    parentfield: &str,
    idx: i32,
) {
    sqlx::query(&format!(
        "INSERT INTO \"{table}\" (name, parent, parenttype, parentfield, idx) VALUES ($1, $2, $3, $4, $5)"
    ))
    .bind(name)
    .bind(parent)
    .bind(parenttype)
    .bind(parentfield)
    .bind(idx)
    .execute(pool)
    .await
    .unwrap();
}

async fn wo_item_warehouse(pool: &PgPool, wo: &str, item: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT source_warehouse FROM doc_work_order_item WHERE parent = $1 AND item_code = $2",
    )
    .bind(wo)
    .bind(item)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn seed_production_plan(pool: &PgPool, company: &str, plan: &str) {
    let sub_bom = format!("BOM-SUB-{plan}");
    let fg_bom = format!("BOM-FG-{plan}");
    // Sub-assembly BOM: 10 RAW-B per 5 SUB.
    sqlx::query(
        "INSERT INTO doc_bom (name, company, item, quantity, is_active, docstatus) \
         VALUES ($1, $2, 'SUB', 5, TRUE, 1)",
    )
    .bind(&sub_bom)
    .bind(company)
    .bind(company)
    .execute(pool)
    .await
    .unwrap();
    insert_child(
        pool,
        "doc_bom_item",
        &format!("{sub_bom}-1"),
        &sub_bom,
        "BOM",
        "items",
        1,
    )
    .await;
    sqlx::query(
        "UPDATE doc_bom_item SET item_code = 'RAW-B', qty = 10, rate = 50, include_item_in_manufacturing = TRUE WHERE parent = $1",
    )
    .bind(&sub_bom)
    .execute(pool)
    .await
    .unwrap();

    // Finished BOM: 10 RAW-A + 5 SUB per 10 FG, one routing operation.
    sqlx::query(
        "INSERT INTO doc_bom (name, company, item, quantity, is_active, docstatus) \
         VALUES ($1, $2, 'FG', 10, TRUE, 1)",
    )
    .bind(&fg_bom)
    .bind(company)
    .bind(company)
    .execute(pool)
    .await
    .unwrap();
    insert_child(
        pool,
        "doc_bom_item",
        &format!("{fg_bom}-1"),
        &fg_bom,
        "BOM",
        "items",
        1,
    )
    .await;
    sqlx::query("UPDATE doc_bom_item SET item_code = 'RAW-A', qty = 10, rate = 100, source_warehouse = 'GUDANG-KHUSUS', include_item_in_manufacturing = TRUE WHERE parent = $1")
        .bind(&fg_bom)
        .execute(pool)
        .await
        .unwrap();
    insert_child(
        pool,
        "doc_bom_item",
        &format!("{fg_bom}-2"),
        &fg_bom,
        "BOM",
        "items",
        2,
    )
    .await;
    sqlx::query("UPDATE doc_bom_item SET item_code = 'SUB', qty = 5, rate = 100, include_item_in_manufacturing = TRUE WHERE parent = $1 AND idx = 2")
        .bind(&fg_bom)
        .execute(pool)
        .await
        .unwrap();
    insert_child(
        pool,
        "doc_bom_operation",
        &format!("{fg_bom}-OP1"),
        &fg_bom,
        "BOM",
        "operations",
        1,
    )
    .await;
    sqlx::query(
        "UPDATE doc_bom_operation SET operation = 'Assembly', workstation = 'WS1', \
         time_in_mins = 60, hour_rate = 150 WHERE parent = $1",
    )
    .bind(&fg_bom)
    .execute(pool)
    .await
    .unwrap();

    // Production Plan + one item row.
    sqlx::query(
        "INSERT INTO doc_production_plan (name, company, status, docstatus, for_warehouse) \
         VALUES ($1, $2, 'Submitted', 1, 'GUDANG-JADI')",
    )
    .bind(plan)
    .bind(company)
    .execute(pool)
    .await
    .unwrap();
    insert_child(
        pool,
        "doc_production_plan_item",
        &format!("{plan}-ITM-1"),
        plan,
        "Production Plan",
        "po_items",
        1,
    )
    .await;
    sqlx::query(
        "UPDATE doc_production_plan_item SET item_code = 'FG', bom_no = $2, planned_qty = 20 \
         WHERE name = $1",
    )
    .bind(format!("{plan}-ITM-1"))
    .bind(&fg_bom)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn production_plan_action_is_idempotent_and_reports_match_seed() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT MFG {suffix}");
    let plan = format!("MFG-PP-{suffix}");
    let principal = principal(&company, suffix);
    let state = AppState::new(pool.clone(), registry());
    seed_production_plan(&pool, &company, &plan).await;

    sqlx::query(
        "INSERT INTO doc_workstation (name, hour_rate, docstatus) VALUES ('WS1', 100, 0) \
         ON CONFLICT (name) DO NOTHING",
    )
    .execute(&pool)
    .await
    .unwrap();

    let provider = server_domain_provider(registry(), pool.clone());
    let args = json!({ "company": company, "source_name": plan });
    let first = provider
        .call_domain_action(
            &principal,
            "make_work_orders_from_production_plan",
            args.clone(),
        )
        .await
        .unwrap();
    assert_eq!(first["created"], 1);
    assert_eq!(first["skipped"], 0);

    // Idempotent on the (production_plan, production_plan_item) key.
    let second = provider
        .call_domain_action(&principal, "make_work_orders_from_production_plan", args)
        .await
        .unwrap();
    assert_eq!(second["created"], 0);
    assert_eq!(second["skipped"], 1);

    let work_orders: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_work_order WHERE production_plan = $1")
            .bind(&plan)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(work_orders, 1);

    let wo: String =
        sqlx::query_scalar("SELECT name FROM doc_work_order WHERE production_plan = $1")
            .bind(&plan)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query("UPDATE doc_work_order SET docstatus = 1 WHERE name = $1")
        .bind(&wo)
        .execute(&pool)
        .await
        .unwrap();
    let qty: Decimal = sqlx::query_scalar("SELECT qty FROM doc_work_order WHERE name = $1")
        .bind(&wo)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(qty, Decimal::from(20));
    let required: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_work_order_item WHERE parent = $1")
            .bind(&wo)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(required, 2, "RAW-A dan RAW-B dari ekspansi multi-level");
    // BOM line warehouse wins; the plan warehouse is only the fallback.
    assert_eq!(
        wo_item_warehouse(&pool, &wo, "RAW-A").await.as_deref(),
        Some("GUDANG-KHUSUS")
    );
    assert_eq!(
        wo_item_warehouse(&pool, &wo, "RAW-B").await.as_deref(),
        Some("GUDANG-JADI")
    );
    let (header_source, header_fg): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT source_warehouse, fg_warehouse FROM doc_work_order WHERE name = $1")
            .bind(&wo)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        header_source, None,
        "source warehouse per baris, bukan header"
    );
    assert_eq!(header_fg.as_deref(), Some("GUDANG-JADI"));

    // Seed an executed Job Card for the progress report; the action already
    // created the Work Order operation row from the BOM routing.
    sqlx::query(
        "INSERT INTO doc_job_card \
            (name, work_order, operation, workstation, total_completed_qty, process_loss_qty, \
             total_time_in_mins, hour_rate, company, docstatus) \
         VALUES ($1, $2, 'Assembly', 'WS1', 5, 1, 60, 120, $3, 1)",
    )
    .bind(format!("{wo}-JC1"))
    .bind(&wo)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "UPDATE doc_work_order SET docstatus = 1, additional_operating_cost = 10, corrective_operation_cost = 25 \
         WHERE name = $1",
    )
    .bind(&wo)
    .execute(&pool)
    .await
    .unwrap();

    let request = RunReportRequest {
        company: company.clone(),
        from_date: None,
        to_date: None,
    };
    let cost = manufacturing_cost(&state, &principal, &request)
        .await
        .unwrap();
    assert_eq!(cost["report"], "manufacturing_cost");
    let row = &cost["items"][0];
    assert_eq!(row["work_order"], json!(wo));
    // RAW-A 20 x 100 + RAW-B 20 x 50.
    assert_eq!(dec(&row["material_cost"]), Decimal::from(3000));
    // Routing/operation row: 60 mins x 150/jam.
    assert_eq!(dec(&row["operation_cost"]), Decimal::from(150));
    assert_eq!(dec(&row["additional_cost"]), Decimal::from(10));
    assert_eq!(dec(&row["corrective_cost"]), Decimal::from(25));
    assert_eq!(dec(&row["total_cost"]), Decimal::from(3185));
    assert_eq!(dec(&cost["total_additional_cost"]), Decimal::from(10));
    assert_eq!(dec(&cost["total_corrective_cost"]), Decimal::from(25));
    assert_eq!(
        dec(&cost["total_cost"]),
        dec(&cost["total_material_cost"])
            + dec(&cost["total_operation_cost"])
            + dec(&cost["total_additional_cost"])
            + dec(&cost["total_corrective_cost"])
    );

    let progress = work_order_progress(&state, &principal, &request)
        .await
        .unwrap();
    assert_eq!(progress["report"], "work_order_progress");
    let row = &progress["items"][0];
    assert_eq!(row["work_order"], json!(wo));
    assert_eq!(dec(&row["planned_qty"]), Decimal::from(20));
    assert_eq!(dec(&row["passed_qty"]), Decimal::from(5));
    assert_eq!(dec(&row["rejected_qty"]), Decimal::from(1));
    // Job Card rate 120 wins over workstation 100: 60 mins x 120/jam.
    assert_eq!(dec(&row["operation_cost"]), Decimal::from(120));

    // AI tool path resolves the same report branches.
    let via_ai = provider
        .run_domain_report(
            &principal,
            "work_order_progress",
            json!({ "company": company }),
            100,
        )
        .await
        .unwrap();
    assert_eq!(via_ai["report"], "work_order_progress");
    assert_eq!(via_ai["total"], 1);

    // The include flag is threaded all the way to Work Order items: exclude
    // RAW-A from the BOM and create a Work Order from a second plan item.
    let fg_bom = format!("BOM-FG-{plan}");
    insert_child(
        &pool,
        "doc_production_plan_item",
        &format!("{plan}-ITM-2"),
        &plan,
        "Production Plan",
        "po_items",
        2,
    )
    .await;
    sqlx::query(
        "UPDATE doc_production_plan_item SET item_code = 'FG', bom_no = $2, planned_qty = 20 \
         WHERE name = $1",
    )
    .bind(format!("{plan}-ITM-2"))
    .bind(&fg_bom)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE doc_bom_item SET include_item_in_manufacturing = FALSE \
         WHERE parent = $1 AND item_code = 'RAW-A'",
    )
    .bind(&fg_bom)
    .execute(&pool)
    .await
    .unwrap();
    let third = provider
        .call_domain_action(
            &principal,
            "make_work_orders_from_production_plan",
            json!({ "company": company, "source_name": plan }),
        )
        .await
        .unwrap();
    assert_eq!(third["created"], 1);
    let second_wo: String = sqlx::query_scalar(
        "SELECT name FROM doc_work_order WHERE production_plan = $1 AND production_plan_item = $2",
    )
    .bind(&plan)
    .bind(format!("{plan}-ITM-2"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let included: Vec<(String, bool)> = sqlx::query_as(
        "SELECT item_code, include_item_in_manufacturing FROM doc_work_order_item \
         WHERE parent = $1 ORDER BY item_code",
    )
    .bind(&second_wo)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        included,
        vec![("RAW-A".to_owned(), false), ("RAW-B".to_owned(), true)],
        "flag include harus tersimpan per baris Work Order"
    );
}

/// Seeds one BOM/production-plan fixture and returns
/// `(persisted_wo_hour_rate, persisted_planned_cost, pure_engine_operation_cost)`.
/// `routing_hour_rate = None` means the BOM operation left the rate unset.
async fn run_rate_case(
    routing_hour_rate: Option<i64>,
    workstation_hour_rate: i64,
    overhead: i64,
) -> (Decimal, Decimal, Decimal) {
    use std::collections::BTreeMap;

    use countimo_manufacturing::{Bom, BomLine, BomOperation, ManufacturingEngine, Workstation};
    use countimo_types::{Money, Quantity};

    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT MFG WS {suffix}");
    let plan = format!("MFG-PP-WS-{suffix}");
    let bom_no = format!("BOM-WS-{suffix}");
    let workstation = format!("WS-FALLBACK-{suffix}");
    let principal = principal(&company, suffix);

    sqlx::query("INSERT INTO doc_workstation (name, hour_rate, docstatus) VALUES ($1, $2, 0)")
        .bind(&workstation)
        .bind(Decimal::from(workstation_hour_rate))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO doc_workstation_cost (name, parent, parenttype, parentfield, idx, operating_cost) \
         VALUES ($1, $2, 'Workstation', 'operating_cost', 1, $3)",
    )
    .bind(format!("{workstation}-COST-1"))
    .bind(&workstation)
    .bind(Decimal::from(overhead))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom (name, company, item, quantity, is_active, docstatus) \
         VALUES ($1, $2, 'FG2', 1, TRUE, 1)",
    )
    .bind(&bom_no)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    insert_child(
        &pool,
        "doc_bom_item",
        &format!("{bom_no}-1"),
        &bom_no,
        "BOM",
        "items",
        1,
    )
    .await;
    sqlx::query("UPDATE doc_bom_item SET item_code = 'RAW-X', qty = 1, rate = 10, include_item_in_manufacturing = TRUE WHERE parent = $1")
        .bind(&bom_no)
        .execute(&pool)
        .await
        .unwrap();
    insert_child(
        &pool,
        "doc_bom_operation",
        &format!("{bom_no}-OP1"),
        &bom_no,
        "BOM",
        "operations",
        1,
    )
    .await;
    sqlx::query(
        "UPDATE doc_bom_operation SET operation = 'Assembly', workstation = $1, \
         time_in_mins = 60, hour_rate = $2 WHERE parent = $3",
    )
    .bind(&workstation)
    .bind(routing_hour_rate.map(Decimal::from))
    .bind(&bom_no)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_production_plan (name, company, status, docstatus) \
         VALUES ($1, $2, 'Submitted', 1)",
    )
    .bind(&plan)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    insert_child(
        &pool,
        "doc_production_plan_item",
        &format!("{plan}-ITM-1"),
        &plan,
        "Production Plan",
        "po_items",
        1,
    )
    .await;
    sqlx::query(
        "UPDATE doc_production_plan_item SET item_code = 'FG2', bom_no = $2, planned_qty = 1 \
         WHERE name = $1",
    )
    .bind(format!("{plan}-ITM-1"))
    .bind(&bom_no)
    .execute(&pool)
    .await
    .unwrap();

    let provider = server_domain_provider(registry(), pool.clone());
    provider
        .call_domain_action(
            &principal,
            "make_work_orders_from_production_plan",
            json!({ "company": company, "source_name": plan }),
        )
        .await
        .unwrap();

    let wo: String =
        sqlx::query_scalar("SELECT name FROM doc_work_order WHERE production_plan = $1")
            .bind(&plan)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query("UPDATE doc_work_order SET docstatus = 1 WHERE name = $1")
        .bind(&wo)
        .execute(&pool)
        .await
        .unwrap();
    let (hour_rate, planned_cost): (Decimal, Decimal) = sqlx::query_as(
        "SELECT hour_rate, planned_operating_cost FROM doc_work_order_operation WHERE parent = $1",
    )
    .bind(&wo)
    .fetch_one(&pool)
    .await
    .unwrap();

    // The persisted cost matches the pure engine HPP for the same fixture.
    let bom = Bom {
        name: bom_no.clone(),
        item_code: "FG2".to_owned(),
        qty: Quantity::new(Decimal::ONE),
        lines: vec![BomLine::material(
            None,
            "RAW-X",
            Decimal::ONE,
            Decimal::from(10),
        )],
        operations: vec![BomOperation {
            detail_no: None,
            operation: "Assembly".to_owned(),
            workstation: workstation.clone(),
            time_in_mins: Decimal::from(60),
            hour_rate: routing_hour_rate.map(|rate| Money::new(Decimal::from(rate))),
        }],
        process_loss_percentage: Decimal::ZERO,
        is_active: true,
    };
    let boms = BTreeMap::from([(bom_no.clone(), bom)]);
    let workstations = BTreeMap::from([(
        workstation.clone(),
        Workstation {
            name: workstation,
            hourly_rate: Money::new(Decimal::from(workstation_hour_rate)),
            overhead_rate: Money::new(Decimal::from(overhead)),
        },
    )]);
    let explosion = ManufacturingEngine
        .validate_and_explode_bom(&bom_no, &boms, Decimal::ONE)
        .unwrap();
    let costing = ManufacturingEngine
        .compute_manufacture_costing(
            &explosion,
            &boms[&bom_no].operations,
            &workstations,
            Decimal::ZERO,
            None,
        )
        .unwrap();

    // The report must mirror the engine's operation-cost rule (hourly + overhead).
    let state = AppState::new(pool.clone(), registry());
    let request = RunReportRequest {
        company: company.clone(),
        from_date: None,
        to_date: None,
    };
    let report = manufacturing_cost(&state, &principal, &request)
        .await
        .unwrap();
    let row = report["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["work_order"] == json!(wo))
        .expect("baris Work Order pada laporan");
    assert_eq!(
        dec(&row["operation_cost"]),
        costing.operation_cost.as_decimal(),
        "operation_cost laporan harus sama dengan engine"
    );

    (hour_rate, planned_cost, costing.operation_cost.as_decimal())
}

#[tokio::test]
async fn workstation_rate_is_persisted_when_routing_has_no_rate() {
    // Routing unset (NULL) -> workstation hourly 100 + overhead 25 = 125.
    let (persisted, planned_cost, engine_cost) = run_rate_case(None, 100, 25).await;
    assert_eq!(persisted, Decimal::from(125));
    assert_eq!(planned_cost, Decimal::from(125));
    assert_eq!(
        planned_cost, engine_cost,
        "laporan harus sama dengan engine"
    );
}

#[tokio::test]
async fn explicit_zero_operation_rate_does_not_fallback() {
    // Routing explicitly 0 -> a legitimately free operation; no workstation fallback.
    let (persisted, planned_cost, engine_cost) = run_rate_case(Some(0), 100, 25).await;
    assert_eq!(persisted, Decimal::ZERO);
    assert_eq!(planned_cost, Decimal::ZERO);
    assert_eq!(
        planned_cost, engine_cost,
        "laporan harus sama dengan engine"
    );
}

fn work_order_payload(company: &str, plan_item: Option<(&str, &str)>) -> serde_json::Value {
    let mut payload = json!({
        "company": company,
        "naming_series": "MFG-WO-.YYYY.-",
        "production_item": "FG",
        "bom_no": "BOM-GENERIC",
        "qty": 1,
        "planned_start_date": "2026-12-12T00:00:00Z",
    });
    if let Some((plan, item)) = plan_item {
        payload["production_plan"] = json!(plan);
        payload["production_plan_item"] = json!(item);
    }
    payload
}

async fn create_work_order(
    state: &AppState,
    principal: &AuthPrincipal,
    payload: serde_json::Value,
) -> Result<serde_json::Value, countimo_server::ServerError> {
    countimo_server::crud::v1_create_doc(
        axum::extract::State(state.clone()),
        axum::extract::Path("work_order".to_owned()),
        countimo_server::auth_routes::ApiV1Principal(principal.clone()),
        axum::Json(payload),
    )
    .await
    .map(|(_, axum::Json(value))| value)
}

#[tokio::test]
async fn generic_work_order_create_rejects_duplicate_production_plan_item() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT MFG CRUD {suffix}");
    let principal = principal(&company, suffix);
    let state = AppState::new(pool.clone(), registry());
    let plan = format!("PP-CRUD-{suffix}");
    let item = format!("PPI-CRUD-{suffix}");

    let first = create_work_order(
        &state,
        &principal,
        work_order_payload(&company, Some((&plan, &item))),
    )
    .await
    .unwrap();

    let duplicate = create_work_order(
        &state,
        &principal,
        work_order_payload(&company, Some((&plan, &item))),
    )
    .await;
    assert!(
        matches!(duplicate, Err(countimo_server::ServerError::Conflict(_))),
        "duplikat harus ditolak, dapat {duplicate:?}"
    );

    // Unrelated Work Order without production plan fields still succeeds.
    create_work_order(&state, &principal, work_order_payload(&company, None))
        .await
        .unwrap();

    // Updating an unrelated Work Order onto the same tuple is rejected too.
    let unrelated: String = sqlx::query_scalar(
        "SELECT name FROM doc_work_order WHERE company = $1 AND production_plan IS NULL LIMIT 1",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    let updated = countimo_server::crud::v1_update_doc(
        axum::extract::State(state.clone()),
        axum::extract::Path(("work_order".to_owned(), unrelated)),
        countimo_server::auth_routes::ApiV1Principal(principal.clone()),
        axum::Json(json!({
            "production_plan": plan,
            "production_plan_item": item,
        })),
    )
    .await;
    assert!(
        matches!(updated, Err(countimo_server::ServerError::Conflict(_))),
        "update ke tuple yang sama harus ditolak, dapat {updated:?}"
    );
    assert_eq!(first["production_plan"], json!(plan));
}

/// I1: producing Work Orders from a Production Plan must require Read access on the source
/// Production Plan, not only Write access on Work Order.
#[tokio::test]
async fn production_plan_action_requires_read_on_source_plan() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT MFG IZIN {suffix}");
    let plan = format!("MFG-PP-IZIN-{suffix}");
    let role = format!("Warehouse Clerk {suffix}");
    seed_production_plan(&pool, &company, &plan).await;
    sqlx::query(
        "INSERT INTO doc_workstation (name, hour_rate, docstatus) VALUES ('WS1', 100, 0) \
         ON CONFLICT (name) DO NOTHING",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Custom DocPerm overrides the default Work Order DocPerm for this role.
    let cdp_wo = format!("cdp-wo-{suffix}");
    let cdp_pp = format!("cdp-pp-{suffix}");
    sqlx::query(
        "INSERT INTO sys_rbac_custom_docperm \
            (\"id\", \"parent\", \"role\", \"permlevel\", \"if_owner\", \"read\", \"write\", \"create\") \
         VALUES ($1, 'Work Order', $2, 0, FALSE, TRUE, TRUE, TRUE)",
    )
    .bind(&cdp_wo)
    .bind(&role)
    .execute(&pool)
    .await
    .unwrap();

    let principal = AuthPrincipal {
        auth_account_id: format!("acc-mfg-izin-{suffix}"),
        user_id: format!("mfg-izin-{suffix}@example.id"),
        username: "warehouse-clerk".to_owned(),
        tier: UserTier::Tier1AdminOps,
        device_id: format!("dev-mfg-izin-{suffix}"),
        session_id: format!("sess-mfg-izin-{suffix}"),
        roles: vec![role.clone()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };

    let provider = server_domain_provider(registry(), pool.clone());
    let args = json!({ "company": company, "source_name": plan });
    let denied = provider
        .call_domain_action(
            &principal,
            "make_work_orders_from_production_plan",
            args.clone(),
        )
        .await;
    let work_orders: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_work_order WHERE production_plan = $1")
            .bind(&plan)
            .fetch_one(&pool)
            .await
            .unwrap();

    // Grant Read on the source plan: the same action now succeeds.
    let created = if denied.is_err() && work_orders == 0 {
        let insert_pp = sqlx::query(
            "INSERT INTO sys_rbac_custom_docperm \
                (\"id\", \"parent\", \"role\", \"permlevel\", \"if_owner\", \"read\") \
             VALUES ($1, 'Production Plan', $2, 0, FALSE, TRUE)",
        )
        .bind(&cdp_pp)
        .bind(&role)
        .execute(&pool)
        .await;
        if let Err(err) = insert_pp {
            let _ = sqlx::query("DELETE FROM sys_rbac_custom_docperm WHERE id IN ($1, $2)")
                .bind(&cdp_wo)
                .bind(&cdp_pp)
                .execute(&pool)
                .await;
            panic!("gagal insert Custom DocPerm Production Plan: {err}");
        }
        Some(
            provider
                .call_domain_action(&principal, "make_work_orders_from_production_plan", args)
                .await,
        )
    } else {
        None
    };

    // Always clean up Custom DocPerm test rows so Decision 2C doesn't override specs in shared DB.
    sqlx::query("DELETE FROM sys_rbac_custom_docperm WHERE id IN ($1, $2)")
        .bind(&cdp_wo)
        .bind(&cdp_pp)
        .execute(&pool)
        .await
        .unwrap();

    let denied = denied.unwrap_err();
    assert!(
        denied.to_string().contains("akses ditolak"),
        "harus ditolak karena tidak punya Read Production Plan: {denied}"
    );
    assert_eq!(work_orders, 0, "tidak boleh ada Work Order saat ditolak");
    assert_eq!(created.unwrap().unwrap()["created"], 1);
}

#[tokio::test]
async fn multi_operation_wo_progress_uses_min_per_operation_and_excludes_draft_or_cancelled() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT I4 WO {suffix}");
    let p = principal(&company, suffix);
    let state = AppState::new(pool.clone(), registry());

    let wo_active = format!("WO-MULTI-{suffix}");
    let wo_cancelled = format!("WO-CAN-{suffix}");
    let wo_draft = format!("WO-DRF-{suffix}");
    for (name, ds) in [(&wo_active, 1i16), (&wo_cancelled, 2i16), (&wo_draft, 0i16)] {
        sqlx::query(
            "INSERT INTO doc_work_order (name, company, production_item, qty, produced_qty, status, docstatus) \
             VALUES ($1, $2, 'FG-MULTI', 10, 0, 'In Process', $3)",
        )
        .bind(name)
        .bind(&company)
        .bind(ds)
        .execute(&pool)
        .await
        .unwrap();
    }
    for (idx, op) in [(1, "Cutting"), (2, "Assembly")] {
        insert_child(
            &pool,
            "doc_work_order_operation",
            &format!("{wo_active}-OP{idx}"),
            &wo_active,
            "Work Order",
            "operations",
            idx,
        )
        .await;
        sqlx::query("UPDATE doc_work_order_operation SET operation = $2 WHERE name = $1")
            .bind(format!("{wo_active}-OP{idx}"))
            .bind(op)
            .execute(&pool)
            .await
            .unwrap();
    }
    // Two submitted Job Cards (10 each across 2 operations) + one draft Job Card + one Job Card on cancelled WO
    for (jc_name, wo_ref, op, qty, ds) in [
        (format!("JC-CUT-{suffix}"), &wo_active, "Cutting", 10, 1i16),
        (format!("JC-ASM-{suffix}"), &wo_active, "Assembly", 10, 1i16),
        (format!("JC-DRF-{suffix}"), &wo_active, "Assembly", 5, 0i16),
        (
            format!("JC-CAN-{suffix}"),
            &wo_cancelled,
            "Cutting",
            10,
            1i16,
        ),
    ] {
        sqlx::query(
            "INSERT INTO doc_job_card \
                (name, work_order, operation, workstation, total_completed_qty, process_loss_qty, \
                 total_time_in_mins, hour_rate, company, docstatus) \
             VALUES ($1, $2, $3, 'WS-I4', $4, 0, 30, 100, $5, $6)",
        )
        .bind(jc_name)
        .bind(wo_ref)
        .bind(op)
        .bind(Decimal::from(qty))
        .bind(&company)
        .bind(ds)
        .execute(&pool)
        .await
        .unwrap();
    }

    let progress = work_order_progress(
        &state,
        &p,
        &RunReportRequest {
            company,
            from_date: None,
            to_date: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(
        progress["total"], 1,
        "WO draft & cancelled tidak boleh dihitung"
    );
    let row = &progress["items"][0];
    assert_eq!(row["work_order"], json!(wo_active));
    assert_eq!(dec(&row["passed_qty"]), Decimal::from(10));
    assert_eq!(dec(&row["progress_percent"]), Decimal::from(100));
}

/// I4: a Production Plan must be submitted before its Work Orders can be generated.
#[tokio::test]
async fn production_plan_action_rejects_draft_plan() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT MFG STATUS {suffix}");
    let plan = format!("MFG-PP-STATUS-{suffix}");
    seed_production_plan(&pool, &company, &plan).await;
    sqlx::query(
        "INSERT INTO doc_workstation (name, hour_rate, docstatus) VALUES ('WS1', 100, 0) \
         ON CONFLICT (name) DO NOTHING",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE doc_production_plan SET docstatus = 0, status = 'Draft' WHERE name = $1")
        .bind(&plan)
        .execute(&pool)
        .await
        .unwrap();

    let principal = principal(&company, suffix);
    let provider = server_domain_provider(registry(), pool.clone());
    let args = json!({ "company": company, "source_name": plan });
    let denied = provider
        .call_domain_action(
            &principal,
            "make_work_orders_from_production_plan",
            args.clone(),
        )
        .await
        .unwrap_err();
    assert!(
        denied.to_string().contains("draft"),
        "pesan status draft harus jelas: {denied}"
    );

    sqlx::query(
        "UPDATE doc_production_plan SET docstatus = 1, status = 'Submitted' WHERE name = $1",
    )
    .bind(&plan)
    .execute(&pool)
    .await
    .unwrap();
    let created = provider
        .call_domain_action(&principal, "make_work_orders_from_production_plan", args)
        .await
        .unwrap();
    assert_eq!(created["created"], 1);
}
