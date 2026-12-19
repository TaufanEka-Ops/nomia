//! PG16 integration: Tahap 3-J Flow Knowledge Base ingest and retrieval.

use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::routing::get;
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::domain_provider::server_domain_provider;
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

fn principal() -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "acc-kb".to_owned(),
        user_id: "kb@example.id".to_owned(),
        username: "kb-admin".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "dev-kb".to_owned(),
        session_id: "sess-kb".to_owned(),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec!["PT Untung".to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn send_req(
    app: &Router,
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

async fn url_sop_handler() -> &'static str {
    "<html><body><h1>SOP Gudang</h1><p>Barang masuk wajib diperiksa label batch dan tanggal kedaluwarsa sebelum disimpan.</p></body></html>"
}

#[tokio::test]
async fn knowledge_base_ingest_chunking_retrieval_and_provider() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let p = principal();
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let kb_name = format!("SOP-UMKM-{suffix}");
    let sop_content = format!(
        "SOP Diskon Tunai {suffix}\nPelanggan yang membayar tunai maksimal mendapat diskon 10%. \
         Diskon di atas 10% memerlukan persetujuan manajer.\n\nPengiriman barang dilakukan \
         maksimal 2 hari kerja setelah pembayaran diterima."
    );
    let (st, ingested) = send_req(
        &app,
        Method::POST,
        "/api/v1/knowledge-bases/ingest",
        Some(json!({
            "knowledge_base": kb_name,
            "title": "SOP Diskon Tunai",
            "source_type": "Text",
            "content": sop_content,
            "chunk_size": 80,
            "chunk_overlap": 15
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "ingest text: {ingested}");
    assert_eq!(ingested["status"], json!("Completed"));
    let chunk_count = ingested["chunk_count"].as_u64().unwrap();
    assert!(
        chunk_count >= 2,
        "konten harus terpecah menjadi beberapa chunk"
    );
    let source_name = ingested["source"].as_str().unwrap().to_owned();
    let db_chunks: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_flow_knowledge_chunk WHERE source = $1 AND knowledge_base = $2",
    )
    .bind(&source_name)
    .bind(&kb_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(db_chunks as u64, chunk_count);
    let (status, count): (Option<String>, Option<i64>) =
        sqlx::query_as("SELECT status, chunk_count FROM doc_flow_knowledge_source WHERE name = $1")
            .bind(&source_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status.as_deref(), Some("Completed"));
    assert_eq!(count.unwrap() as u64, chunk_count);

    // Retrieval via search endpoint and path retrieve endpoint.
    let (st, search) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/knowledge/search?q=diskon%20tunai&knowledge_base={kb_name}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "search: {search}");
    let matches = search["matches"].as_array().unwrap();
    assert!(!matches.is_empty());
    assert_eq!(matches[0]["kind"], json!("knowledge_chunk"));
    assert!(
        matches
            .iter()
            .any(|item| item["content"].as_str().unwrap().contains("10%"))
    );
    assert_eq!(matches[0]["knowledge_base"], json!(kb_name));
    let (st, retrieved) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/knowledge-bases/{kb_name}/retrieve"),
        Some(json!({"query": "pengiriman barang", "limit": 3})),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "retrieve: {retrieved}");
    assert!(
        retrieved["matches"][0]["content"]
            .as_str()
            .unwrap()
            .contains("Pengiriman")
    );

    // Re-ingest same source replaces old chunks without duplicates.
    let (st, reingested) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/knowledge-bases/{kb_name}/ingest"),
        Some(json!({
            "title": "SOP Diskon Tunai",
            "source_type": "Text",
            "content": "SOP singkat: diskon tunai maksimal 5%.",
            "chunk_size": 800
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "reingest: {reingested}");
    assert_eq!(reingested["chunk_count"], json!(1));
    let db_chunks: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_flow_knowledge_chunk WHERE source = $1")
            .bind(&source_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(db_chunks, 1);

    // DocType source ingestion from Quality Goal.
    let goal_value = format!("SOP Produksi Roti {suffix}");
    let (st, goal) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_goal",
        Some(json!({"goal": goal_value})),
        &p,
    )
    .await;
    assert!(st.is_success(), "goal: {goal}");
    let goal_name = goal["name"].as_str().unwrap().to_owned();
    let doc_kb = format!("SOP-DATA-{suffix}");
    let (st, doc_ingest) = send_req(
        &app,
        Method::POST,
        "/api/v1/knowledge-bases/ingest",
        Some(json!({
            "knowledge_base": doc_kb,
            "title": "SOP Produksi dari Goal",
            "source_type": "DocType",
            "reference_doctype": "Quality Goal",
            "content_fields": "goal",
            "filters": {"name": goal_name}
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "ingest DocType: {doc_ingest}");
    assert_eq!(doc_ingest["chunk_count"], json!(1));
    let (st, doc_search) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/knowledge/search?q=Roti&knowledge_base={doc_kb}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(!doc_search["matches"].as_array().unwrap().is_empty());

    // URL source ingestion from local HTTP server.
    let url_app = Router::new().route("/sop", get(url_sop_handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, url_app).await;
    });
    let url_kb = format!("SOP-URL-{suffix}");
    let (st, url_ingest) = send_req(
        &app,
        Method::POST,
        "/api/v1/knowledge-bases/ingest",
        Some(json!({
            "knowledge_base": url_kb,
            "title": "SOP Gudang URL",
            "source_type": "URL",
            "url": format!("http://127.0.0.1:{port}/sop")
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "ingest URL: {url_ingest}");
    assert!(
        url_ingest["chunks"][0]["content"]
            .as_str()
            .unwrap()
            .contains("label batch")
    );
    server.abort();

    // Provider bridge includes chunks in search_knowledge and action dispatch.
    let provider = server_domain_provider(registry(), pool.clone());
    let kb = provider.search_knowledge(&p, "diskon tunai").await.unwrap();
    assert!(
        kb["matches"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["kind"] == json!("knowledge_chunk"))
    );
    let described = provider
        .describe_domain_action(&p, "ingest_knowledge_base", None)
        .await
        .unwrap();
    assert_eq!(described["method"], json!("ingest_knowledge_base"));
    let provider_search = provider
        .call_domain_action(
            &p,
            "search_knowledge_base",
            json!({"knowledge_base": kb_name, "query": "diskon tunai"}),
        )
        .await
        .unwrap();
    assert!(!provider_search["matches"].as_array().unwrap().is_empty());
}
