//! PG16 integration: Tahap 3-F Quality Management routes and inspection lifecycle.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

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

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap())
}

fn principal(company: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "acc-qm".to_owned(),
        user_id: "qm@example.id".to_owned(),
        username: "quality-manager".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "dev-qm".to_owned(),
        session_id: "sess-qm".to_owned(),
        roles: vec![
            "System Manager".to_owned(),
            "Quality Manager".to_owned(),
            "Stock Manager".to_owned(),
        ],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
    principal: &AuthPrincipal,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    let mut req = match body {
        Some(value) => builder.body(Body::from(value.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    req.extensions_mut().insert(principal.clone());
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, body)
}

#[tokio::test]
async fn quality_inspection_evaluation_non_conformance_and_goal_review() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT QC {suffix}");
    let p = principal(&company);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    // Procedure tree.
    let (st, proc_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_procedure",
        Some(json!({
            "quality_procedure_name": format!("Prosedur-QC-{suffix}"),
            "is_group": false
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "body: {proc_body}");
    let procedure = proc_body["name"].as_str().unwrap().to_owned();
    let (st, procedures) =
        send_req(&app, Method::GET, "/api/v1/quality/procedures", None, &p).await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        procedures["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["name"] == json!(procedure))
    );

    // Inspection with out-of-range numeric reading -> Rejected.
    let (st, ins_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_inspection",
        Some(json!({
            "company": company,
            "report_date": "2026-12-12",
            "status": "Accepted",
            "inspection_type": "Incoming",
            "reference_type": "Purchase Receipt",
            "reference_name": "PR-QC-1",
            "item_code": "ITEM-QC",
            "sample_size": 1,
            "inspected_by": "Administrator",
            "readings": [{
                "specification": format!("PARAM-{suffix}"),
                "numeric": true,
                "min_value": 9,
                "max_value": 11,
                "reading_value": "12"
            }]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "body: {ins_body}");
    let inspection = ins_body["name"].as_str().unwrap().to_owned();
    let (st, evaluated) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/quality/inspections/{inspection}/evaluate"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "body: {evaluated}");
    assert_eq!(evaluated["status"], json!("Rejected"));
    assert_eq!(evaluated["readings"][0]["status"], json!("Rejected"));
    let (st, submitted) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/quality_inspection/{inspection}/submit"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "body: {submitted}");
    let (st, cancelled) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/quality_inspection/{inspection}/cancel"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "body: {cancelled}");
    let (docstatus, status): (i16, Option<String>) =
        sqlx::query_as("SELECT docstatus, status FROM doc_quality_inspection WHERE name = $1")
            .bind(&inspection)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 2);
    assert_eq!(status.as_deref(), Some("Cancelled"));

    // Non-conformance resolution creates corrective/preventive actions.
    let (st, nc_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/non_conformance",
        Some(json!({
            "subject": format!("Cacat-produk-{suffix}"),
            "procedure": procedure,
            "status": "Open"
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "body: {nc_body}");
    let nc_name = nc_body["name"].as_str().unwrap().to_owned();
    let (st, resolved) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/quality/non-conformances/{nc_name}/resolve"),
        Some(json!({"process_owner": "Administrator"})),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "body: {resolved}");
    assert_eq!(resolved["status"], json!("Resolved"));
    assert_eq!(resolved["actions"].as_array().unwrap().len(), 2);
    let action_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_quality_action WHERE procedure = $1")
            .bind(&procedure)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(action_count, 2);

    // Goal review.
    let (st, goal_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_goal",
        Some(json!({
            "goal": format!("Target-cacat-{suffix}"),
            "frequency": "Monthly",
            "procedure": procedure
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "body: {goal_body}");
    let goal_name = goal_body["name"].as_str().unwrap().to_owned();
    let (st, review) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/quality/goals/{goal_name}/review"),
        Some(json!({"status": "Passed"})),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "body: {review}");
    assert_eq!(review["status"], json!("Passed"));
    let review_name = review["name"].as_str().unwrap();
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_quality_review WHERE name = $1)")
            .bind(review_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(exists);

    // Summary reflects persisted state.
    let (st, summary) = send_req(&app, Method::GET, "/api/v1/quality/summary", None, &p).await;
    assert_eq!(st, StatusCode::OK);
    assert!(summary["inspections"].get("Cancelled").is_some());
    assert!(summary["non_conformances"].get("Resolved").is_some());
    assert!(summary["goals_total"].as_i64().unwrap() >= 1);
}
