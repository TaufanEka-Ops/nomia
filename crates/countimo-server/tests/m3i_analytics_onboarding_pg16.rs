//! PG16 integration: Tahap 3-I Dashboard, Chart, Number Card, and Indonesian Module Onboarding.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::Utc;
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
        auth_account_id: "acc-analytics".to_owned(),
        user_id: "analytics@example.id".to_owned(),
        username: "analytics-admin".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "dev-analytics".to_owned(),
        session_id: "sess-analytics".to_owned(),
        roles: vec!["System Manager".to_owned()],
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
async fn dashboard_chart_number_card_and_indonesian_onboarding() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT-AN-{suffix}");
    let p = principal(&company);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    // Seed issues for aggregation.
    let today = Utc::now().date_naive();
    for (index, priority) in ["High", "High", "Low"].iter().enumerate() {
        let (st, body) = send_req(
            &app,
            Method::POST,
            "/api/v1/docs/issue",
            Some(json!({
                "subject": format!("Issue-{suffix}-{index}"),
                "status": "Open",
                "priority": priority,
                "company": company,
                "opening_date": today.to_string()
            })),
            &p,
        )
        .await;
        assert!(st.is_success(), "create issue: {body}");
    }

    // Count chart.
    let chart_count = format!("ChartCount-{suffix}");
    let (st, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/dashboard_chart",
        Some(json!({
            "chart_name": chart_count,
            "chart_type": "Count",
            "document_type": "Issue",
            "filters_json": "{}",
            "is_public": true
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create count chart: {body}");
    let (st, data) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/dashboard-charts/{chart_count}/data?company={company}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "chart data: {data}");
    assert_eq!(data["total"].as_str(), Some("3"));

    // Group By chart per priority.
    let chart_group = format!("ChartGroup-{suffix}");
    let (st, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/dashboard_chart",
        Some(json!({
            "chart_name": chart_group,
            "chart_type": "Group By",
            "document_type": "Issue",
            "group_by_based_on": "priority",
            "group_by_type": "Count",
            "number_of_groups": 5,
            "filters_json": "{}"
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create group chart: {body}");
    let (st, data) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/dashboard-charts/{chart_group}/data?company={company}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "group chart data: {data}");
    let labels = data["labels"].as_array().unwrap();
    let values = data["values"].as_array().unwrap();
    let label_strings: Vec<&str> = labels.iter().map(|v| v.as_str().unwrap()).collect();
    assert!(label_strings.contains(&"High"));
    assert!(label_strings.contains(&"Low"));
    let high_pos = label_strings.iter().position(|v| *v == "High").unwrap();
    let low_pos = label_strings.iter().position(|v| *v == "Low").unwrap();
    assert_eq!(values[high_pos].as_str(), Some("2"));
    assert_eq!(values[low_pos].as_str(), Some("1"));

    // Number card.
    let (st, card) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/number_card",
        Some(json!({
            "label": format!("Jumlah Issue {suffix}"),
            "type": "Document Type",
            "function": "Count",
            "document_type": "Issue",
            "filters_json": "{}"
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create number card: {card}");
    let card_name = card["name"].as_str().unwrap().to_owned();
    let (st, value) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/number-cards/{card_name}/value?company={company}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "card value: {value}");
    assert_eq!(value["value"].as_str(), Some("3"));

    // Dashboard rendering charts + cards.
    let dashboard_name = format!("Dash-{suffix}");
    let (st, dash) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/dashboard",
        Some(json!({
            "dashboard_name": dashboard_name,
            "is_public": true,
            "charts": [{"chart": chart_count, "width": "Half"}],
            "cards": [{"card": card_name}]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create dashboard: {dash}");
    let (st, rendered) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/dashboards/{dashboard_name}?company={company}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "render dashboard: {rendered}");
    assert_eq!(rendered["charts"].as_array().unwrap().len(), 1);
    assert_eq!(rendered["charts"][0]["total"].as_str(), Some("3"));
    assert_eq!(rendered["cards"][0]["value"].as_str(), Some("3"));

    // Indonesian onboarding: 9 modules, 69 steps.
    let (st, onboarding) = send_req(&app, Method::GET, "/api/v1/onboarding", None, &p).await;
    assert_eq!(st, StatusCode::OK, "onboarding: {onboarding}");
    assert_eq!(onboarding["total"], json!(9));
    assert_eq!(onboarding["total_steps"], json!(69));
    assert_eq!(onboarding["bahasa"], json!("id"));
    let setup = onboarding["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == json!("ONBOARDING-SETUP"))
        .expect("modul onboarding SETUP harus ada");
    assert_eq!(setup["steps"].as_array().unwrap().len(), 8);
    let mut module_complete = false;
    for index in 1..=8 {
        let step = format!("ONBOARDING-SETUP-{index:02}");
        let (st, result) = send_req(
            &app,
            Method::POST,
            &format!("/api/v1/onboarding/ONBOARDING-SETUP/steps/{step}/complete"),
            None,
            &p,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "complete step {step}: {result}");
        module_complete = result["module_complete"].as_bool().unwrap_or(false);
    }
    assert!(module_complete);
    let (st, onboarding2) = send_req(&app, Method::GET, "/api/v1/onboarding", None, &p).await;
    assert_eq!(st, StatusCode::OK);
    let setup2 = onboarding2["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == json!("ONBOARDING-SETUP"))
        .unwrap();
    assert_eq!(setup2["is_complete"], json!(true));
    assert_eq!(setup2["completed_steps"], json!(8));
}
