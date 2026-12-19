//! PG16 integration: Tahap 3-D Workflow state machine and Automation runner.
//!
//! Covers multi-step workflow transitions, RBAC/self-approval/condition gates,
//! cross-company isolation, auto-repeat document duplication, round-robin
//! assignment rules, and scheduled job logging.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::auth_routes::ApiV1Principal;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tower::ServiceExt;

// Automation tests share global scheduler fixtures (`doc_scheduled_job_type`,
// `doc_assignment_rule`) in the dev database, so they must not drain concurrently.
static AUTOMATION_TEST_LOCK: std::sync::LazyLock<tokio::sync::Mutex<()>> =
    std::sync::LazyLock::new(|| tokio::sync::Mutex::new(()));

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(12)
        .connect(&db_url)
        .await
        .expect("connect ke PostgreSQL 16 (pastikan countimo-pg16 menyala)");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).expect("load specs"))
}

fn principal(
    company: &str,
    suffix: u128,
    user_id: &str,
    tier: UserTier,
    roles: &[&str],
) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-m3d-{suffix}"),
        user_id: user_id.to_owned(),
        username: user_id.to_owned(),
        tier,
        device_id: format!("dev-m3d-{suffix}"),
        session_id: format!("sess-m3d-{suffix}"),
        roles: roles.iter().map(|role| (*role).to_owned()).collect(),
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
        Some(v) => builder.body(Body::from(v.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    req.extensions_mut().insert(principal.clone());
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json_val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json_val)
}

async fn insert_sales_order(
    pool: &PgPool,
    name: &str,
    company: &str,
    customer: &str,
    owner: &str,
    title: &str,
    grand_total: i64,
) {
    sqlx::query(
        "INSERT INTO doc_sales_order \
            (name, company, customer, owner, title, grand_total, docstatus, modified_by) \
         VALUES ($1, $2, $3, $4, $5, $6, 0, $4)",
    )
    .bind(name)
    .bind(company)
    .bind(customer)
    .bind(owner)
    .bind(title)
    .bind(rust_decimal::Decimal::from(grand_total))
    .execute(pool)
    .await
    .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_workflow_fixture(
    pool: &PgPool,
    wf_name: &str,
    company: &str,
    include_condition: bool,
) {
    sqlx::query("UPDATE doc_workflow SET is_active = FALSE WHERE document_type = 'Sales Order'")
        .execute(pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO doc_workflow \
            (name, workflow_name, document_type, is_active, workflow_state_field, owner) \
         VALUES ($1, $1, 'Sales Order', TRUE, 'title', 'Administrator')",
    )
    .bind(wf_name)
    .execute(pool)
    .await
    .unwrap();

    let states = [("Draft", "0", 1), ("Pending", "0", 2), ("Approved", "1", 3)];
    for (state, doc_status, idx) in states {
        sqlx::query(
            "INSERT INTO doc_workflow_document_state \
                (name, parent, parenttype, parentfield, idx, state, doc_status, owner) \
             VALUES ($1, $2, 'Workflow', 'states', $3, $4, $5, 'Administrator')",
        )
        .bind(format!("{wf_name}-STATE-{state}"))
        .bind(wf_name)
        .bind(idx)
        .bind(state)
        .bind(doc_status)
        .execute(pool)
        .await
        .unwrap();
    }

    let condition = if include_condition {
        Some(
            json!({
                "op": "gt",
                "left": { "kind": "doc", "field": "grand_total" },
                "right": { "kind": "lit", "value": 0 }
            })
            .to_string(),
        )
    } else {
        None
    };

    struct TransitionSeed<'a> {
        suffix: &'a str,
        state: &'a str,
        action: &'a str,
        next_state: &'a str,
        allowed: &'a str,
        allow_self: bool,
        condition: Option<String>,
        idx: i32,
    }
    let transitions = [
        TransitionSeed {
            suffix: "Ajukan",
            state: "Draft",
            action: "Ajukan",
            next_state: "Pending",
            allowed: "Sales User",
            allow_self: true,
            condition: None,
            idx: 1,
        },
        TransitionSeed {
            suffix: "Setujui",
            state: "Pending",
            action: "Setujui",
            next_state: "Approved",
            allowed: "Sales Manager",
            allow_self: false,
            condition,
            idx: 2,
        },
    ];
    for tr in transitions {
        sqlx::query(
            "INSERT INTO doc_workflow_transition \
                (name, parent, parenttype, parentfield, idx, state, action, next_state, \
                 allowed, allow_self_approval, condition, owner) \
             VALUES ($1, $2, 'Workflow', 'transitions', $3, $4, $5, $6, $7, $8, $9, 'Administrator')",
        )
        .bind(format!("{wf_name}-TR-{}", tr.suffix))
        .bind(wf_name)
        .bind(tr.idx)
        .bind(tr.state)
        .bind(tr.action)
        .bind(tr.next_state)
        .bind(tr.allowed)
        .bind(tr.allow_self)
        .bind(tr.condition)
        .execute(pool)
        .await
        .unwrap();
    }

    let _ = company;
}

#[tokio::test]
async fn workflow_transitions_enforce_rbac_self_approval_condition_and_company_isolation() {
    let pool = setup_pool().await;
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company_a = format!("PT WF A {nanos}");
    let company_b = format!("PT WF B {nanos}");
    let wf_name = format!("WF-SO-{nanos}");
    let sales_user = format!("sales-{nanos}@contoh.id");
    let manager = format!("manager-{nanos}@contoh.id");
    let creator = format!("pembuat-{nanos}@contoh.id");

    insert_workflow_fixture(&pool, &wf_name, &company_a, true).await;

    let so_positive = format!("SO-WF-{nanos}-A");
    insert_sales_order(
        &pool,
        &so_positive,
        &company_a,
        &format!("CUST-{nanos}"),
        &creator,
        "Draft",
        100,
    )
    .await;
    let so_condition_fail = format!("SO-WF-{nanos}-B");
    insert_sales_order(
        &pool,
        &so_condition_fail,
        &company_a,
        &format!("CUST-{nanos}"),
        &creator,
        "Pending",
        0,
    )
    .await;
    let so_self_approval = format!("SO-WF-{nanos}-C");
    insert_sales_order(
        &pool,
        &so_self_approval,
        &company_a,
        &format!("CUST-{nanos}"),
        &manager,
        "Pending",
        100,
    )
    .await;
    let so_other_company = format!("SO-WF-{nanos}-D");
    insert_sales_order(
        &pool,
        &so_other_company,
        &company_b,
        &format!("CUST-{nanos}"),
        &creator,
        "Draft",
        100,
    )
    .await;

    let sales_principal = principal(
        &company_a,
        nanos,
        &sales_user,
        UserTier::Tier3Staff,
        &["Sales User"],
    );
    let manager_principal = principal(
        &company_a,
        nanos,
        &manager,
        UserTier::Tier2Head,
        &["Sales Manager"],
    );

    // 1. Draft transition visible to Sales User.
    let (status, body) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/workflows/sales_order/{so_positive}/transitions"),
        None,
        &sales_principal,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let transitions = body["transitions"].as_array().expect("transitions array");
    assert_eq!(transitions.len(), 1, "body: {body}");
    assert_eq!(transitions[0]["action"], "Ajukan");
    assert_eq!(body["current_state"], "Draft");

    // 2. Apply Draft -> Pending.
    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/sales_order/{so_positive}/apply"),
        Some(json!({ "action": "Ajukan" })),
        &sales_principal,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["state"], "Pending");

    let row = sqlx::query("SELECT title, docstatus FROM doc_sales_order WHERE name = $1")
        .bind(&so_positive)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        row.try_get::<Option<String>, _>("title")
            .unwrap()
            .as_deref(),
        Some("Pending")
    );
    assert_eq!(row.try_get::<i16, _>("docstatus").unwrap(), 0);

    let open_actions: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_workflow_action \
         WHERE reference_doctype = 'Sales Order' AND reference_name = $1 AND status = 'Open'",
    )
    .bind(&so_positive)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(open_actions, 1);

    // 3. Sales User cannot see/apply the manager-only transition.
    let (status, body) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/workflows/sales_order/{so_positive}/transitions"),
        None,
        &sales_principal,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(body["transitions"].as_array().unwrap().is_empty());
    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/sales_order/{so_positive}/apply"),
        Some(json!({ "action": "Setujui" })),
        &sales_principal,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 4. Sales Manager sees and applies the second step; docstatus syncs to 1.
    let (status, body) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/workflows/sales_order/{so_positive}/transitions"),
        None,
        &manager_principal,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let transitions = body["transitions"].as_array().unwrap();
    assert_eq!(transitions.len(), 1, "body: {body}");
    assert_eq!(transitions[0]["action"], "Setujui");

    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/sales_order/{so_positive}/apply"),
        Some(json!({ "action": "Setujui" })),
        &manager_principal,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["state"], "Approved");

    let row = sqlx::query("SELECT title, docstatus FROM doc_sales_order WHERE name = $1")
        .bind(&so_positive)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        row.try_get::<Option<String>, _>("title")
            .unwrap()
            .as_deref(),
        Some("Approved")
    );
    assert_eq!(row.try_get::<i16, _>("docstatus").unwrap(), 1);

    let completed = sqlx::query(
        "SELECT status, completed_by, completed_by_role FROM doc_workflow_action \
         WHERE reference_doctype = 'Sales Order' AND reference_name = $1 \
         ORDER BY modified DESC LIMIT 1",
    )
    .bind(&so_positive)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        completed
            .try_get::<Option<String>, _>("status")
            .unwrap()
            .as_deref(),
        Some("Completed")
    );
    assert_eq!(
        completed
            .try_get::<Option<String>, _>("completed_by")
            .unwrap()
            .as_deref(),
        Some(manager.as_str())
    );
    assert_eq!(
        completed
            .try_get::<Option<String>, _>("completed_by_role")
            .unwrap()
            .as_deref(),
        Some("Sales Manager")
    );
    let remaining_open: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_workflow_action \
         WHERE reference_doctype = 'Sales Order' AND reference_name = $1 AND status = 'Open'",
    )
    .bind(&so_positive)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(remaining_open, 0);

    // 5. Condition failure returns 422 and leaves state untouched.
    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/sales_order/{so_condition_fail}/apply"),
        Some(json!({ "action": "Setujui" })),
        &manager_principal,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
    let title: Option<String> =
        sqlx::query_scalar("SELECT title FROM doc_sales_order WHERE name = $1")
            .bind(&so_condition_fail)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(title.as_deref(), Some("Pending"));

    // 6. Self-approval block returns 403.
    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/sales_order/{so_self_approval}/apply"),
        Some(json!({ "action": "Setujui" })),
        &manager_principal,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "body: {body}");

    // 7. Cross-company document is hidden from principal allowed only company A.
    let (status, _) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/workflows/sales_order/{so_other_company}/transitions"),
        None,
        &manager_principal,
    )
    .await;
    assert!(
        status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
        "status tidak terduga: {status}"
    );
    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/sales_order/{so_other_company}/apply"),
        Some(json!({ "action": "Ajukan" })),
        &sales_principal,
    )
    .await;
    assert!(
        status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
        "status tidak terduga: {status}"
    );

    sqlx::query("UPDATE doc_workflow SET is_active = FALSE WHERE name = $1")
        .bind(&wf_name)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn automation_drain_processes_auto_repeat_and_assignment_rule_with_logs() {
    let _automation_guard = AUTOMATION_TEST_LOCK.lock().await;
    let pool = setup_pool().await;
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Auto {nanos}");
    let admin = principal(
        &company,
        nanos,
        "Administrator",
        UserTier::Tier0AdminServer,
        &["Administrator", "System Manager"],
    );

    let job_ar = format!("JOB-AR-{nanos}");
    let job_assign = format!("JOB-ASSIGN-{nanos}");
    for (job, method) in [
        (&job_ar, "countimo.automation.process_auto_repeat"),
        (&job_assign, "countimo.automation.apply_assignment_rules"),
    ] {
        sqlx::query(
            "INSERT INTO doc_scheduled_job_type \
                (name, method, frequency, stopped, create_log, last_execution) \
             VALUES ($1, $2, 'Daily', FALSE, TRUE, NULL)",
        )
        .bind(job)
        .bind(method)
        .execute(&pool)
        .await
        .unwrap();
    }

    let today = Utc::now().date_naive();
    let source_so = format!("SO-AR-{nanos}");
    let customer = format!("CUST-AR-{nanos}");
    insert_sales_order(
        &pool,
        &source_so,
        &company,
        &customer,
        "Administrator",
        "Draft",
        500,
    )
    .await;
    sqlx::query(
        "INSERT INTO doc_sales_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Sales Order', 'items', 1, 'ITEM-AR', 2, 250)",
    )
    .bind(format!("{source_so}-ITEM"))
    .bind(&source_so)
    .execute(&pool)
    .await
    .unwrap();

    let auto_repeat = format!("AR-{nanos}");
    sqlx::query(
        "INSERT INTO doc_auto_repeat \
            (name, reference_doctype, reference_document, submit_on_creation, start_date, \
             end_date, disabled, frequency, next_schedule_date, status, owner) \
         VALUES ($1, 'Sales Order', $2, FALSE, $3, $4, FALSE, 'Daily', $5, 'Active', 'Administrator')",
    )
    .bind(&auto_repeat)
    .bind(&source_so)
    .bind(today - Duration::days(1))
    .bind(today + Duration::days(30))
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();

    let issue_a = format!("ISS-AR-{nanos}-A");
    let issue_b = format!("ISS-AR-{nanos}-B");
    for issue in [&issue_a, &issue_b] {
        sqlx::query(
            "INSERT INTO doc_issue (name, subject, status, company, owner, modified_by) \
             VALUES ($1, $2, 'Open', $3, 'Administrator', 'Administrator')",
        )
        .bind(issue)
        .bind(format!("Keluhan {issue}"))
        .bind(&company)
        .execute(&pool)
        .await
        .unwrap();
    }

    let rule = format!("RULE-{nanos}");
    let assign_condition = json!({
        "op": "and",
        "args": [
            {
                "op": "eq",
                "left": { "kind": "doc", "field": "status" },
                "right": { "kind": "lit", "value": "Open" }
            },
            {
                "op": "eq",
                "left": { "kind": "doc", "field": "company" },
                "right": { "kind": "lit", "value": company }
            }
        ]
    })
    .to_string();
    sqlx::query(
        "INSERT INTO doc_assignment_rule \
            (name, document_type, priority, disabled, description, assign_condition, \
             rule, current_index, owner, modified_by) \
         VALUES ($1, 'Issue', 10, FALSE, 'Penugasan otomatis', $2, 'Round Robin', 0, \
                 'Administrator', 'Administrator')",
    )
    .bind(&rule)
    .bind(&assign_condition)
    .execute(&pool)
    .await
    .unwrap();
    for (idx, user) in [
        (1, format!("staff1-{nanos}@contoh.id")),
        (2, format!("staff2-{nanos}@contoh.id")),
    ] {
        sqlx::query(
            "INSERT INTO doc_assignment_rule_user \
                (name, parent, parenttype, parentfield, idx, \"user\", weight) \
             VALUES ($1, $2, 'Assignment Rule', 'users', $3, $4, 1)",
        )
        .bind(format!("{rule}-USER-{idx}"))
        .bind(&rule)
        .bind(idx)
        .bind(&user)
        .execute(&pool)
        .await
        .unwrap();
    }

    // HTTP read endpoints require auth + policy.
    let (status, body) = send_req(&app, Method::GET, "/api/v1/automation/jobs", None, &admin).await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(
        body["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );

    let (status, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/automation/jobs/drain",
        Some(json!({})),
        &admin,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(body["succeeded"].as_u64().unwrap_or(0) >= 2, "body: {body}");
    assert_eq!(body["failed"].as_u64().unwrap_or(1), 0, "body: {body}");

    // Auto repeat duplicated the Sales Order + child item as draft.
    let copies = sqlx::query(
        "SELECT name, docstatus, title FROM doc_sales_order \
         WHERE customer = $1 AND name <> $2",
    )
    .bind(&customer)
    .bind(&source_so)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(copies.len(), 1);
    let copy_name: String = copies[0].try_get("name").unwrap();
    assert_eq!(copies[0].try_get::<i16, _>("docstatus").unwrap(), 0);
    assert_eq!(
        copies[0]
            .try_get::<Option<String>, _>("title")
            .unwrap()
            .as_deref(),
        Some("Draft")
    );
    let copied_items: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_sales_order_item WHERE parent = $1 AND item_code = 'ITEM-AR'",
    )
    .bind(&copy_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(copied_items, 1);

    let next_date: Option<chrono::NaiveDate> =
        sqlx::query_scalar("SELECT next_schedule_date FROM doc_auto_repeat WHERE name = $1")
            .bind(&auto_repeat)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(next_date, Some(today + Duration::days(1)));
    let ar_status: Option<String> =
        sqlx::query_scalar("SELECT status FROM doc_auto_repeat WHERE name = $1")
            .bind(&auto_repeat)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(ar_status.as_deref(), Some("Active"));

    // Assignment rule rotated across both users and created ToDos.
    let todos = sqlx::query(
        "SELECT allocated_to, reference_name, status FROM doc_todo \
         WHERE reference_type = 'Issue' AND assignment_rule = $1 \
         ORDER BY reference_name, name",
    )
    .bind(&rule)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(todos.len(), 2);
    assert!(todos.iter().all(|row| {
        row.try_get::<Option<String>, _>("status")
            .unwrap()
            .as_deref()
            == Some("Open")
    }));
    let mut assignees: Vec<String> = todos
        .iter()
        .map(|row| {
            row.try_get::<Option<String>, _>("allocated_to")
                .unwrap()
                .unwrap_or_default()
        })
        .collect();
    assignees.sort();
    let mut expected = vec![
        format!("staff1-{nanos}@contoh.id"),
        format!("staff2-{nanos}@contoh.id"),
    ];
    expected.sort();
    assert_eq!(assignees, expected);

    let rule_row =
        sqlx::query("SELECT last_user, current_index FROM doc_assignment_rule WHERE name = $1")
            .bind(&rule)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        rule_row
            .try_get::<Option<String>, _>("last_user")
            .unwrap()
            .is_some()
    );
    assert_eq!(rule_row.try_get::<i64, _>("current_index").unwrap(), 2);

    // Both scheduled jobs wrote Complete logs.
    for job in [&job_ar, &job_assign] {
        let log_status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM doc_scheduled_job_log \
             WHERE scheduled_job_type = $1 ORDER BY creation DESC, name DESC LIMIT 1",
        )
        .bind(job)
        .fetch_optional(&pool)
        .await
        .unwrap()
        .flatten();
        assert_eq!(
            log_status.as_deref(),
            Some("Complete"),
            "job {job} tidak mencatat log Complete"
        );
        let last_exec: Option<chrono::DateTime<Utc>> =
            sqlx::query_scalar("SELECT last_execution FROM doc_scheduled_job_type WHERE name = $1")
                .bind(job)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(last_exec.is_some());
    }

    // Pending endpoint remains authorized and reachable.
    let (status, body) = send_req(
        &app,
        Method::GET,
        "/api/v1/automation/jobs/pending",
        None,
        &admin,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");

    // Keep repeat runs from re-triggering injected fixtures.
    sqlx::query("UPDATE doc_assignment_rule SET disabled = TRUE WHERE name = $1")
        .bind(&rule)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE doc_auto_repeat SET status = 'Disabled' WHERE name = $1")
        .bind(&auto_repeat)
        .execute(&pool)
        .await
        .unwrap();
    for job in [&job_ar, &job_assign] {
        sqlx::query("UPDATE doc_scheduled_job_type SET stopped = TRUE WHERE name = $1")
            .bind(job)
            .execute(&pool)
            .await
            .unwrap();
    }

    // Silence unused import in case the assertion path changes.
    let _ = ApiV1Principal(admin);
}

async fn insert_delivery_note_workflow(pool: &PgPool, wf_name: &str, state_field: &str) {
    sqlx::query("UPDATE doc_workflow SET is_active = FALSE WHERE document_type = 'Delivery Note'")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO doc_workflow \
            (name, workflow_name, document_type, is_active, workflow_state_field, owner) \
         VALUES ($1, $1, 'Delivery Note', TRUE, $2, 'Administrator')",
    )
    .bind(wf_name)
    .bind(state_field)
    .execute(pool)
    .await
    .unwrap();
    for (state, doc_status, idx) in [("Draft", "0", 1), ("Pending", "0", 2), ("Approved", "1", 3)] {
        sqlx::query(
            "INSERT INTO doc_workflow_document_state \
                (name, parent, parenttype, parentfield, idx, state, doc_status, owner) \
             VALUES ($1, $2, 'Workflow', 'states', $3, $4, $5, 'Administrator')",
        )
        .bind(format!("{wf_name}-STATE-{state}"))
        .bind(wf_name)
        .bind(idx)
        .bind(state)
        .bind(doc_status)
        .execute(pool)
        .await
        .unwrap();
    }
    for (suffix, state, idx) in [("Draft", "Draft", 1), ("Pending", "Pending", 2)] {
        sqlx::query(
            "INSERT INTO doc_workflow_transition \
                (name, parent, parenttype, parentfield, idx, state, action, next_state, \
                 allowed, allow_self_approval, owner) \
             VALUES ($1, $2, 'Workflow', 'transitions', $3, $4, 'Setujui', 'Approved', \
                     'System Manager', TRUE, 'Administrator')",
        )
        .bind(format!("{wf_name}-TR-{suffix}"))
        .bind(wf_name)
        .bind(idx)
        .bind(state)
        .execute(pool)
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn workflow_transition_failure_rolls_back_state_and_rejects_unpersisted_state() {
    let pool = setup_pool().await;
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT WF Atomic {nanos}");
    let admin = principal(
        &company,
        nanos,
        "Administrator",
        UserTier::Tier0AdminServer,
        &["Administrator", "System Manager"],
    );

    // 1. Lifecycle submit fails (no items) -> workflow state update must roll back too.
    let wf_name = format!("WF-DN-ATOMIC-{nanos}");
    insert_delivery_note_workflow(&pool, &wf_name, "title").await;
    let dn_name = format!("DN-WF-{nanos}");
    sqlx::query(
        "INSERT INTO doc_delivery_note \
            (name, company, title, customer, docstatus, owner, modified_by) \
         VALUES ($1, $2, 'Pending', $3, 0, 'Administrator', 'Administrator')",
    )
    .bind(&dn_name)
    .bind(&company)
    .bind(format!("CUST-{nanos}"))
    .execute(&pool)
    .await
    .unwrap();

    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/delivery_note/{dn_name}/apply"),
        Some(json!({ "action": "Setujui" })),
        &admin,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
    let row = sqlx::query("SELECT title, docstatus FROM doc_delivery_note WHERE name = $1")
        .bind(&dn_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        row.try_get::<Option<String>, _>("title")
            .unwrap()
            .as_deref(),
        Some("Pending"),
        "status workflow tidak boleh maju saat submit lifecycle gagal"
    );
    assert_eq!(row.try_get::<i16, _>("docstatus").unwrap(), 0);

    // 2. Workflow whose state column does not exist must reject instead of silently succeeding.
    let wf_missing = format!("WF-DN-MISSING-{nanos}");
    insert_delivery_note_workflow(&pool, &wf_missing, "kolom_status_tidak_ada").await;
    let dn_missing = format!("DN-WF-MISSING-{nanos}");
    sqlx::query(
        "INSERT INTO doc_delivery_note \
            (name, company, title, customer, docstatus, owner, modified_by) \
         VALUES ($1, $2, 'Draft', $3, 0, 'Administrator', 'Administrator')",
    )
    .bind(&dn_missing)
    .bind(&company)
    .bind(format!("CUST-{nanos}"))
    .execute(&pool)
    .await
    .unwrap();

    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/delivery_note/{dn_missing}/apply"),
        Some(json!({ "action": "Setujui" })),
        &admin,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
    let title: Option<String> =
        sqlx::query_scalar("SELECT title FROM doc_delivery_note WHERE name = $1")
            .bind(&dn_missing)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(title.as_deref(), Some("Draft"));

    sqlx::query("UPDATE doc_workflow SET is_active = FALSE WHERE name = ANY($1)")
        .bind(vec![wf_name, wf_missing])
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn automation_drain_endpoint_scopes_mutations_to_principal_authorized_tx() {
    let _automation_guard = AUTOMATION_TEST_LOCK.lock().await;
    let pool = setup_pool().await;
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company_a = format!("PT Scope A {nanos}");
    let company_b = format!("PT Scope B {nanos}");
    let scoped_manager = principal(
        &company_a,
        nanos,
        &format!("sysmgr-{nanos}@contoh.id"),
        UserTier::Tier2Head,
        &["System Manager"],
    );

    let job = format!("JOB-SCOPE-{nanos}");
    sqlx::query(
        "INSERT INTO doc_scheduled_job_type \
            (name, method, frequency, stopped, create_log, last_execution) \
         VALUES ($1, 'countimo.automation.apply_assignment_rules', 'Daily', FALSE, TRUE, NULL)",
    )
    .bind(&job)
    .execute(&pool)
    .await
    .unwrap();

    let issue_a = format!("ISS-SCOPE-{nanos}-A");
    let issue_b = format!("ISS-SCOPE-{nanos}-B");
    for (issue, company) in [(&issue_a, &company_a), (&issue_b, &company_b)] {
        sqlx::query(
            "INSERT INTO doc_issue (name, subject, status, company, owner, modified_by) \
             VALUES ($1, $2, 'Open', $3, 'Administrator', 'Administrator')",
        )
        .bind(issue)
        .bind(format!("Keluhan {issue}"))
        .bind(company)
        .execute(&pool)
        .await
        .unwrap();
    }

    let rule = format!("RULE-SCOPE-{nanos}");
    let condition = json!({
        "op": "or",
        "args": [
            {
                "op": "eq",
                "left": { "kind": "doc", "field": "subject" },
                "right": { "kind": "lit", "value": format!("Keluhan {issue_a}") }
            },
            {
                "op": "eq",
                "left": { "kind": "doc", "field": "subject" },
                "right": { "kind": "lit", "value": format!("Keluhan {issue_b}") }
            }
        ]
    })
    .to_string();
    sqlx::query(
        "INSERT INTO doc_assignment_rule \
            (name, document_type, priority, disabled, description, assign_condition, \
             rule, current_index, owner, modified_by) \
         VALUES ($1, 'Issue', 10, FALSE, 'Penugasan scope', $2, 'Round Robin', 0, \
                 'Administrator', 'Administrator')",
    )
    .bind(&rule)
    .bind(&condition)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_assignment_rule_user \
            (name, parent, parenttype, parentfield, idx, \"user\", weight) \
         VALUES ($1, $2, 'Assignment Rule', 'users', 1, $3, 1)",
    )
    .bind(format!("{rule}-USER-1"))
    .bind(&rule)
    .bind(format!("staff-scope-{nanos}@contoh.id"))
    .execute(&pool)
    .await
    .unwrap();

    let (status, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/automation/jobs/drain",
        Some(json!({})),
        &scoped_manager,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["failed"].as_u64().unwrap_or(1), 0, "body: {body}");

    let todo_a: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_todo \
         WHERE reference_type = 'Issue' AND reference_name = $1 AND assignment_rule = $2",
    )
    .bind(&issue_a)
    .bind(&rule)
    .fetch_one(&pool)
    .await
    .unwrap();
    let todo_b: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_todo \
         WHERE reference_type = 'Issue' AND reference_name = $1 AND assignment_rule = $2",
    )
    .bind(&issue_b)
    .bind(&rule)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        todo_a, 1,
        "Issue pada company yang diizinkan harus ditugaskan"
    );
    assert_eq!(
        todo_b, 0,
        "Issue di luar allowed_companies tidak boleh disentuh drain endpoint"
    );

    sqlx::query("UPDATE doc_assignment_rule SET disabled = TRUE WHERE name = $1")
        .bind(&rule)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE doc_scheduled_job_type SET stopped = TRUE WHERE name = $1")
        .bind(&job)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn background_scheduler_drains_due_job_and_records_failed_log() {
    let _automation_guard = AUTOMATION_TEST_LOCK.lock().await;
    let pool = setup_pool().await;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let job = format!("JOB-BG-{nanos}");
    sqlx::query(
        "INSERT INTO doc_scheduled_job_type \
            (name, method, frequency, stopped, create_log, last_execution) \
         VALUES ($1, 'countimo.test.handler_tidak_ada', 'Daily', FALSE, TRUE, NULL)",
    )
    .bind(&job)
    .execute(&pool)
    .await
    .unwrap();

    let handle = countimo_server::automation_runner::spawn_scheduler_with_interval(
        pool.clone(),
        registry(),
        std::time::Duration::from_millis(50),
    );

    let mut drained = false;
    for _ in 0..60 {
        let last_exec: Option<chrono::DateTime<Utc>> =
            sqlx::query_scalar("SELECT last_execution FROM doc_scheduled_job_type WHERE name = $1")
                .bind(&job)
                .fetch_one(&pool)
                .await
                .unwrap();
        if last_exec.is_some() {
            drained = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    handle.abort();
    let _ = handle.await;
    assert!(
        drained,
        "scheduler background tidak menjalankan job yang jatuh tempo"
    );

    let failed_log: Option<String> = sqlx::query_scalar(
        "SELECT status FROM doc_scheduled_job_log \
         WHERE scheduled_job_type = $1 ORDER BY creation DESC, name DESC LIMIT 1",
    )
    .bind(&job)
    .fetch_optional(&pool)
    .await
    .unwrap()
    .flatten();
    assert_eq!(failed_log.as_deref(), Some("Failed"));

    sqlx::query("UPDATE doc_scheduled_job_type SET stopped = TRUE WHERE name = $1")
        .bind(&job)
        .execute(&pool)
        .await
        .unwrap();
}
