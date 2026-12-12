//! PG16 integration: Production Plan → Work Order action and manufacturing
//! reports (Task P2).

use std::path::Path;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::domain_provider::server_domain_provider;
use countimo_server::reports_routes::{
    RunReportRequest, manufacturing_cost, work_order_progress,
};
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use rust_decimal::Decimal;
use std::str::FromStr;
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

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
    Decimal::from_str(value.as_str().expect("decimal diserialisasi sebagai string")).unwrap()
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
    insert_child(pool, "doc_bom_item", &format!("{sub_bom}-1"), &sub_bom, "BOM", "items", 1).await;
    sqlx::query(
        "UPDATE doc_bom_item SET item_code = 'RAW-B', qty = 10, rate = 50 WHERE parent = $1",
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
    insert_child(pool, "doc_bom_item", &format!("{fg_bom}-1"), &fg_bom, "BOM", "items", 1).await;
    sqlx::query("UPDATE doc_bom_item SET item_code = 'RAW-A', qty = 10, rate = 100 WHERE parent = $1")
        .bind(&fg_bom)
        .execute(pool)
        .await
        .unwrap();
    insert_child(pool, "doc_bom_item", &format!("{fg_bom}-2"), &fg_bom, "BOM", "items", 2).await;
    sqlx::query("UPDATE doc_bom_item SET item_code = 'SUB', qty = 5, rate = 100 WHERE parent = $1 AND idx = 2")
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
        "INSERT INTO doc_production_plan (name, company, status, docstatus) \
         VALUES ($1, $2, 'Draft', 0)",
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
        .call_domain_action(&principal, "make_work_orders_from_production_plan", args.clone())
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
    assert_eq!(dec(&row["total_cost"]), Decimal::from(3150));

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
}
