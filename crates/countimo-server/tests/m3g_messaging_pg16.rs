//! PG16 integration: Tahap 3-G Email SMTP queue/flush, Notification, and Webhook.

use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::State as AxumState;
use axum::http::{Method, Request, StatusCode};
use axum::routing::post;
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::Mutex;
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

fn principal() -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "acc-msg".to_owned(),
        user_id: "msg@example.id".to_owned(),
        username: "messaging-admin".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "dev-msg".to_owned(),
        session_id: "sess-msg".to_owned(),
        roles: vec!["System Manager".to_owned(), "Email Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec!["PT Messaging".to_owned()],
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

async fn fake_smtp_server() -> (u16, Arc<Mutex<String>>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let captured = Arc::new(Mutex::new(String::new()));
    let captured_clone = Arc::clone(&captured);
    tokio::spawn(async move {
        if let Ok((stream, _)) = listener.accept().await {
            let (read_half, mut writer) = stream.into_split();
            let mut reader = BufReader::new(read_half);
            let _ = writer.write_all(b"220 localhost ESMTP\r\n").await;
            let _ = writer.flush().await;
            let mut in_data = false;
            loop {
                let mut line = String::new();
                let n = match reader.read_line(&mut line).await {
                    Ok(n) => n,
                    Err(_) => break,
                };
                if n == 0 {
                    break;
                }
                if in_data {
                    if line == ".\r\n" || line == ".\n" {
                        in_data = false;
                        let _ = writer.write_all(b"250 OK\r\n").await;
                        let _ = writer.flush().await;
                    } else {
                        captured_clone.lock().await.push_str(&line);
                    }
                    continue;
                }
                let upper = line.to_ascii_uppercase();
                if upper.starts_with("EHLO") || upper.starts_with("HELO") {
                    let _ = writer.write_all(b"250 localhost\r\n").await;
                } else if upper.starts_with("MAIL FROM") || upper.starts_with("RCPT TO") {
                    let _ = writer.write_all(b"250 OK\r\n").await;
                } else if upper.starts_with("DATA") {
                    in_data = true;
                    let _ = writer
                        .write_all(b"354 End data with <CR><LF>.<CR><LF>\r\n")
                        .await;
                } else if upper.starts_with("QUIT") {
                    let _ = writer.write_all(b"221 Bye\r\n").await;
                    let _ = writer.flush().await;
                    break;
                } else {
                    let _ = writer.write_all(b"250 OK\r\n").await;
                }
                let _ = writer.flush().await;
            }
        }
    });
    (port, captured)
}

async fn hook_handler(
    AxumState(captured): AxumState<Arc<Mutex<Vec<String>>>>,
    body: String,
) -> &'static str {
    captured.lock().await.push(body);
    "ok"
}

#[tokio::test]
async fn email_smtp_flush_notification_processing_and_webhook_dispatch() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let p = principal();
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    // 1. SMTP send of a queued email.
    let (smtp_port, smtp_capture) = fake_smtp_server().await;
    let account_name = format!("SMTP-{suffix}");
    let domain_name = format!("DOM-{suffix}");
    sqlx::query(
        "INSERT INTO doc_email_domain             (name, domain_name, smtp_server, smtp_port, use_tls, use_ssl_for_outgoing)          VALUES ($1, $1, '127.0.0.1', $2, FALSE, FALSE)",
    )
    .bind(&domain_name)
    .bind(smtp_port.to_string())
    .execute(&pool)
    .await
    .unwrap();
    let (st, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/email_account",
        Some(json!({
            "name": account_name,
            "email_account_name": account_name,
            "email_id": "pengirim@example.id",
            "domain": domain_name,
            "smtp_server": "127.0.0.1",
            "smtp_port": smtp_port.to_string(),
            "no_smtp_authentication": true,
            "default_outgoing": true,
            "use_tls": false,
            "use_ssl_for_outgoing": false
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create email account: {body}");
    let (st, queue_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/email_queue",
        Some(json!({
            "sender": "pengirim@example.id",
            "message": format!("Halo dari Countimo {suffix}"),
            "status": "Not Sent",
            "email_account": account_name,
            "recipients": [{"recipient": "tujuan@example.id"}]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create email queue: {queue_body}");
    let queue_name = queue_body["name"].as_str().unwrap().to_owned();
    let (st, flush_body) =
        send_req(&app, Method::POST, "/api/v1/email/queue/flush", None, &p).await;
    assert_eq!(st, StatusCode::OK, "body: {flush_body}");
    assert!(flush_body["sent"].as_u64().unwrap() >= 1);
    let (status, recipient_status): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT q.status, r.status FROM doc_email_queue q \
         JOIN doc_email_queue_recipient r ON r.parent = q.name WHERE q.name = $1",
    )
    .bind(&queue_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(status.as_deref(), Some("Sent"));
    assert_eq!(recipient_status.as_deref(), Some("Sent"));
    let captured = smtp_capture.lock().await.clone();
    assert!(captured.contains(&format!("Halo dari Countimo {suffix}")));
    assert!(captured.contains("tujuan@example.id"));

    // 2. Notification rule processing creates log + email queue.
    let notification_name = format!("NOTIF-{suffix}");
    let (st, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/notification",
        Some(json!({
            "name": notification_name,
            "enabled": true,
            "channel": "Email",
            "event": "New",
            "document_type": "Quality Goal",
            "subject": format!("Goal baru {suffix}"),
            "message": "Sebuah Quality Goal baru dibuat",
            "sender_email": "pengirim@example.id",
            "sender": account_name,
            "notification_type": format!("TYPE-{suffix}"),
            "recipients": [{"cc": "tujuan@example.id"}]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create notification: {body}");
    let goal_value = format!("Target Mutu {suffix}");
    let (st, goal_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_goal",
        Some(json!({ "goal": goal_value })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create quality goal: {goal_body}");
    let goal_name = goal_body["name"].as_str().unwrap().to_owned();
    let (st, process_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/notifications/process",
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "body: {process_body}");
    assert!(process_body["logs_created"].as_u64().unwrap() >= 1);
    assert!(process_body["emails_queued"].as_u64().unwrap() >= 1);
    let log_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_notification_log WHERE source_doctype = 'Quality Goal' \
         AND source_name = $1 AND type = $2",
    )
    .bind(&goal_name)
    .bind(format!("TYPE-{suffix}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(log_count, 1);
    let queued: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_email_queue WHERE reference_doctype = 'Quality Goal' \
         AND reference_name = $1 AND email_account = $2",
    )
    .bind(&goal_name)
    .bind(&account_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(queued, 1);
    // Idempotent: processing again does not duplicate the same notification.
    let (st, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/notifications/process",
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let log_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_notification_log WHERE source_doctype = 'Quality Goal' \
         AND source_name = $1 AND type = $2",
    )
    .bind(&goal_name)
    .bind(format!("TYPE-{suffix}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(log_count, 1);

    // 3. Webhook rule dispatched by CRUD create hook.
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let hook_app = Router::new()
        .route("/hook", post(hook_handler))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let hook_port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, hook_app).await;
    });
    let webhook_name = format!("WH-{suffix}");
    let (st, body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/webhook",
        Some(json!({
            "name": webhook_name,
            "webhook_doctype": "Quality Goal",
            "webhook_docevent": "after_insert",
            "enabled": true,
            "request_url": format!("http://127.0.0.1:{hook_port}/hook"),
            "request_method": "POST",
            "request_structure": "JSON",
            "timeout": 5,
            "enable_security": false,
            "webhook_headers": [{"key": "X-Test-Header", "value": "countimo"}],
            "webhook_data": [
                {"fieldname": "name", "key": "doc_name"},
                {"fieldname": "goal", "key": "goal"}
            ]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create webhook: {body}");
    let hook_goal = format!("Goal Webhook {suffix}");
    let (st, hook_goal_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_goal",
        Some(json!({ "goal": hook_goal })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create webhook goal: {hook_goal_body}");
    let hook_goal_name = hook_goal_body["name"].as_str().unwrap().to_owned();
    let mut received_ok = false;
    for _ in 0..20 {
        let bodies = captured.lock().await.clone();
        if bodies.iter().any(|body| {
            serde_json::from_str::<Value>(body).is_ok_and(|value| {
                value["doc_name"] == json!(hook_goal_name) && value["goal"] == json!(hook_goal)
            })
        }) {
            received_ok = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    assert!(received_ok, "webhook payload harus diterima server lokal");
    let log_row = sqlx::query(
        "SELECT response, error FROM doc_webhook_request_log WHERE webhook = $1 \
         ORDER BY creation DESC LIMIT 1",
    )
    .bind(&webhook_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        log_row
            .try_get::<Option<String>, _>("response")
            .unwrap()
            .is_some()
    );
    assert!(
        log_row
            .try_get::<Option<String>, _>("error")
            .unwrap()
            .is_none()
    );
    sqlx::query("UPDATE doc_webhook SET enabled = FALSE WHERE name = $1")
        .bind(&webhook_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE doc_notification SET enabled = FALSE WHERE name = $1")
        .bind(&notification_name)
        .execute(&pool)
        .await
        .unwrap();
    server.abort();
}
