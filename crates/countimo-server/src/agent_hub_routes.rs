//! AI Hub routes (Phase 1 & Phase 2):
//! - ERP Skills (`agentskills.io`-style Markdown + progressive disclosure summaries)
//! - 2-way MCP Registry (Client links to ArtCraft/Deskcraft/Obsidian + Countimo MCP Server)
//! - Layered Memory & Obsidian-style Knowledge Graph (`nodes` + `edges`)
//! - Hermes-style Self-Improvement Review Loop (creates `pending_review` proposals)
//! - Activity Logs & Safe CLI/API Tool Allowlist
//! - Live Countimo MCP Server endpoint (`POST /api/v1/mcp`, JSON-RPC 2.0, JWT + RBAC)

use std::collections::HashSet;
use std::time::Duration;

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use chrono::{DateTime, Utc};
use countimo_agent_core::FLOW_TOOLS;
use countimo_rbac::{AuthorizedTx, PolicyGate};
use countimo_types::PermissionAction;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::authz;

fn nonempty(raw: Option<String>) -> Option<String> {
    raw.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn normalize_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_owned()
}

fn normalize_tags(raw: Option<Vec<String>>) -> Vec<String> {
    let mut out = Vec::new();
    for item in raw.unwrap_or_default() {
        let tag = item.trim().to_ascii_lowercase();
        if !tag.is_empty() && !out.contains(&tag) {
            out.push(tag);
        }
    }
    out
}

async fn write_hub_log(
    conn: &mut PgConnection,
    event_type: &str,
    actor: &str,
    summary: &str,
    detail: Value,
) {
    let _ = sqlx::query(
        "INSERT INTO sys_agent_log (id, event_type, actor, summary, detail_json) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(event_type)
    .bind(actor)
    .bind(summary)
    .bind(detail)
    .execute(&mut *conn)
    .await;
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        // Skills
        .route(
            "/api/v1/agent-hub/skills",
            get(list_skills).post(create_skill),
        )
        .route(
            "/api/v1/agent-hub/skills/{id}",
            put(update_skill).delete(delete_skill),
        )
        // MCP (2-way)
        .route("/api/v1/agent-hub/mcp", get(list_mcp).post(create_mcp))
        .route(
            "/api/v1/agent-hub/mcp/{id}",
            put(update_mcp).delete(delete_mcp),
        )
        .route("/api/v1/agent-hub/mcp/{id}/ping", post(ping_mcp))
        // Safe tools & API/CLI catalog
        .route("/api/v1/agent-hub/tools", get(list_tools_catalog))
        // Memory & Knowledge Graph
        .route(
            "/api/v1/agent-hub/memories",
            get(list_memories).post(create_memory),
        )
        .route(
            "/api/v1/agent-hub/memories/{id}",
            put(update_memory).delete(delete_memory),
        )
        .route("/api/v1/agent-hub/graph", get(get_knowledge_graph))
        .route("/api/v1/agent-hub/logs", get(list_logs))
        // Phase 2: Hermes-style self-improvement & progressive disclosure context
        .route(
            "/api/v1/agent-hub/self-improve/review",
            post(run_self_improvement_review),
        )
        .route("/api/v1/agent-hub/prompt-context", get(get_prompt_context))
        // Phase 2: Live Countimo MCP Server (JSON-RPC 2.0)
        .route("/api/v1/mcp", post(handle_mcp_rpc))
}

// ---------------------------------------------------------------------------
// Skills CRUD
// ---------------------------------------------------------------------------

fn require_hub_writer(principal: &countimo_types::AuthPrincipal) -> Result<(), ServerError> {
    if matches!(
        principal.tier,
        countimo_types::UserTier::Tier0AdminServer
            | countimo_types::UserTier::Tier1AdminOps
            | countimo_types::UserTier::Tier2Head
    ) {
        Ok(())
    } else {
        Err(ServerError::Forbidden(
            "perubahan konfigurasi Agent Hub hanya diizinkan untuk Tier 0–2".to_owned(),
        ))
    }
}

#[derive(Debug, Deserialize)]
struct SkillRequest {
    name: String,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    content_md: Option<String>,
    #[serde(default)]
    enabled: Option<bool>,
    #[serde(default)]
    tags: Option<Vec<String>>,
}

async fn list_skills(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT id, slug, name, category, summary, content_md, enabled, is_builtin, tags_json, updated_at \
         FROM sys_agent_skill ORDER BY is_builtin DESC, name ASC",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "id": row.get::<String, _>("id"),
                "slug": row.get::<String, _>("slug"),
                "name": row.get::<String, _>("name"),
                "category": row.get::<String, _>("category"),
                "summary": row.get::<String, _>("summary"),
                "content_md": row.get::<String, _>("content_md"),
                "enabled": row.get::<bool, _>("enabled"),
                "is_builtin": row.get::<bool, _>("is_builtin"),
                "tags": row.get::<Value, _>("tags_json"),
                "updated_at": row.get::<DateTime<Utc>, _>("updated_at"),
            })
        })
        .collect();
    Ok(Json(json!({ "items": items, "total": items.len() })))
}

async fn create_skill(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<SkillRequest>,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let name = nonempty(Some(req.name))
        .ok_or_else(|| ServerError::Validation("nama skill wajib diisi".to_owned()))?;
    let slug = normalize_slug(&name);
    if slug.is_empty() {
        return Err(ServerError::Validation("slug skill tidak valid".to_owned()));
    }
    let category = nonempty(req.category).unwrap_or_else(|| "kustom".to_owned());
    let summary = req.summary.unwrap_or_default().trim().to_owned();
    let content_md = req.content_md.unwrap_or_default();
    let enabled = req.enabled.unwrap_or(true);
    let tags = normalize_tags(req.tags);
    let id = format!("skill-{slug}-{}", &Uuid::new_v4().to_string()[..6]);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let row = sqlx::query(
        "INSERT INTO sys_agent_skill \
            (id, slug, name, category, summary, content_md, enabled, is_builtin, tags_json) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, FALSE, $8) \
         RETURNING id, slug, name, category, summary, content_md, enabled, is_builtin, tags_json, updated_at",
    )
    .bind(&id)
    .bind(&slug)
    .bind(&name)
    .bind(&category)
    .bind(&summary)
    .bind(&content_md)
    .bind(enabled)
    .bind(json!(tags))
    .fetch_one(&mut **conn)
    .await
    .map_err(|e| ServerError::Validation(format!("gagal menambah skill: {e}")))?;

    write_hub_log(
        conn,
        "skill_created",
        &principal.user_id,
        &format!("Menambahkan skill kustom '{name}'"),
        json!({ "skill_id": id, "slug": slug }),
    )
    .await;
    tx.commit().await?;

    Ok(Json(json!({
        "item": {
            "id": row.get::<String, _>("id"),
            "slug": row.get::<String, _>("slug"),
            "name": row.get::<String, _>("name"),
            "category": row.get::<String, _>("category"),
            "summary": row.get::<String, _>("summary"),
            "content_md": row.get::<String, _>("content_md"),
            "enabled": row.get::<bool, _>("enabled"),
            "is_builtin": row.get::<bool, _>("is_builtin"),
            "tags": row.get::<Value, _>("tags_json"),
            "updated_at": row.get::<DateTime<Utc>, _>("updated_at"),
        }
    })))
}

async fn update_skill(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<SkillRequest>,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let name = nonempty(Some(req.name))
        .ok_or_else(|| ServerError::Validation("nama skill wajib diisi".to_owned()))?;
    let category = nonempty(req.category).unwrap_or_else(|| "umum".to_owned());
    let summary = req.summary.unwrap_or_default().trim().to_owned();
    let content_md = req.content_md.unwrap_or_default();
    let enabled = req.enabled.unwrap_or(true);
    let tags = normalize_tags(req.tags);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let row = sqlx::query(
        "UPDATE sys_agent_skill \
         SET name = $2, category = $3, summary = $4, content_md = $5, enabled = $6, \
             tags_json = $7, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING id, slug, name, category, summary, content_md, enabled, is_builtin, tags_json, updated_at",
    )
    .bind(&id)
    .bind(&name)
    .bind(&category)
    .bind(&summary)
    .bind(&content_md)
    .bind(enabled)
    .bind(json!(tags))
    .fetch_optional(&mut **conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("skill '{id}' tidak ditemukan")))?;

    write_hub_log(
        conn,
        "skill_updated",
        &principal.user_id,
        &format!("Memperbarui skill '{name}' (aktif: {enabled})"),
        json!({ "skill_id": id, "enabled": enabled }),
    )
    .await;
    tx.commit().await?;

    Ok(Json(json!({
        "item": {
            "id": row.get::<String, _>("id"),
            "slug": row.get::<String, _>("slug"),
            "name": row.get::<String, _>("name"),
            "category": row.get::<String, _>("category"),
            "summary": row.get::<String, _>("summary"),
            "content_md": row.get::<String, _>("content_md"),
            "enabled": row.get::<bool, _>("enabled"),
            "is_builtin": row.get::<bool, _>("is_builtin"),
            "tags": row.get::<Value, _>("tags_json"),
            "updated_at": row.get::<DateTime<Utc>, _>("updated_at"),
        }
    })))
}

async fn delete_skill(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let row = sqlx::query("SELECT is_builtin, name FROM sys_agent_skill WHERE id = $1")
        .bind(&id)
        .fetch_optional(&mut **conn)
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("skill '{id}' tidak ditemukan")))?;
    if row.get::<bool, _>("is_builtin") {
        return Err(ServerError::Validation(
            "Skill bawaan tidak dapat dihapus; silakan nonaktifkan saja.".to_owned(),
        ));
    }
    let name: String = row.get("name");
    sqlx::query("DELETE FROM sys_agent_skill WHERE id = $1")
        .bind(&id)
        .execute(&mut **conn)
        .await?;
    write_hub_log(
        conn,
        "skill_deleted",
        &principal.user_id,
        &format!("Menghapus skill kustom '{name}'"),
        json!({ "skill_id": id }),
    )
    .await;
    tx.commit().await?;
    Ok(Json(json!({ "deleted": id })))
}

// ---------------------------------------------------------------------------
// MCP 2-way CRUD & Ping
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct McpRequest {
    name: String,
    #[serde(default)]
    direction: Option<String>,
    #[serde(default)]
    transport: Option<String>,
    endpoint_or_cmd: String,
    #[serde(default)]
    args: Option<Vec<String>>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    enabled: Option<bool>,
}

fn validate_mcp_fields(req: &McpRequest) -> Result<(String, String, String, String), ServerError> {
    let name = nonempty(Some(req.name.clone()))
        .ok_or_else(|| ServerError::Validation("nama MCP wajib diisi".to_owned()))?;
    let direction = match req
        .direction
        .as_deref()
        .unwrap_or("client")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "client" => "client".to_owned(),
        "server" => "server".to_owned(),
        other => {
            return Err(ServerError::Validation(format!(
                "direction MCP tidak valid: '{other}' (client|server)"
            )));
        }
    };
    let transport = match req
        .transport
        .as_deref()
        .unwrap_or("streamable_http")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "stdio" => "stdio".to_owned(),
        "http_sse" => "http_sse".to_owned(),
        "streamable_http" => "streamable_http".to_owned(),
        other => {
            return Err(ServerError::Validation(format!(
                "transport MCP tidak valid: '{other}' (stdio|http_sse|streamable_http)"
            )));
        }
    };
    let endpoint = nonempty(Some(req.endpoint_or_cmd.clone()))
        .ok_or_else(|| ServerError::Validation("URL / perintah MCP wajib diisi".to_owned()))?;
    Ok((name, direction, transport, endpoint))
}

fn mcp_row_json(row: &sqlx::postgres::PgRow) -> Value {
    json!({
        "id": row.get::<String, _>("id"),
        "name": row.get::<String, _>("name"),
        "direction": row.get::<String, _>("direction"),
        "transport": row.get::<String, _>("transport"),
        "endpoint_or_cmd": row.get::<String, _>("endpoint_or_cmd"),
        "args": row.get::<Value, _>("args_json"),
        "description": row.get::<String, _>("description"),
        "enabled": row.get::<bool, _>("enabled"),
        "status": row.get::<String, _>("status"),
        "last_checked_at": row.get::<Option<DateTime<Utc>>, _>("last_checked_at"),
        "last_error": row.get::<Option<String>, _>("last_error"),
    })
}

async fn list_mcp(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT id, name, direction, transport, endpoint_or_cmd, args_json, description, \
                enabled, status, last_checked_at, last_error \
         FROM sys_agent_mcp_server ORDER BY direction DESC, name ASC",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows.iter().map(mcp_row_json).collect();
    Ok(Json(json!({ "items": items, "total": items.len() })))
}

async fn create_mcp(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<McpRequest>,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let (name, direction, transport, endpoint) = validate_mcp_fields(&req)?;
    let id = format!("mcp-{}", &Uuid::new_v4().to_string()[..8]);
    let args = req.args.unwrap_or_default();
    let description = req.description.unwrap_or_default().trim().to_owned();
    let enabled = req.enabled.unwrap_or(true);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let row = sqlx::query(
        "INSERT INTO sys_agent_mcp_server \
            (id, name, direction, transport, endpoint_or_cmd, args_json, description, enabled, status) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'untested') \
         RETURNING id, name, direction, transport, endpoint_or_cmd, args_json, description, \
                   enabled, status, last_checked_at, last_error",
    )
    .bind(&id)
    .bind(&name)
    .bind(&direction)
    .bind(&transport)
    .bind(&endpoint)
    .bind(json!(args))
    .bind(&description)
    .bind(enabled)
    .fetch_one(&mut **conn)
    .await
    .map_err(|e| ServerError::Validation(format!("gagal menambah MCP server: {e}")))?;

    write_hub_log(
        conn,
        "mcp_added",
        &principal.user_id,
        &format!("Menambahkan MCP '{name}' ({direction} / {transport})"),
        json!({ "mcp_id": id, "direction": direction, "transport": transport }),
    )
    .await;
    tx.commit().await?;
    Ok(Json(json!({ "item": mcp_row_json(&row) })))
}

async fn update_mcp(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<McpRequest>,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let (name, direction, transport, endpoint) = validate_mcp_fields(&req)?;
    let args = req.args.unwrap_or_default();
    let description = req.description.unwrap_or_default().trim().to_owned();
    let enabled = req.enabled.unwrap_or(true);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = sqlx::query(
        "UPDATE sys_agent_mcp_server \
         SET name = $2, direction = $3, transport = $4, endpoint_or_cmd = $5, args_json = $6, \
             description = $7, enabled = $8, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING id, name, direction, transport, endpoint_or_cmd, args_json, description, \
                   enabled, status, last_checked_at, last_error",
    )
    .bind(&id)
    .bind(&name)
    .bind(&direction)
    .bind(&transport)
    .bind(&endpoint)
    .bind(json!(args))
    .bind(&description)
    .bind(enabled)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("MCP '{id}' tidak ditemukan")))?;
    tx.commit().await?;
    Ok(Json(json!({ "item": mcp_row_json(&row) })))
}

async fn delete_mcp(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    if id == "mcp-countimo-server" {
        return Err(ServerError::Validation(
            "Nomia MCP Server bawaan tidak dapat dihapus; silakan nonaktifkan jika tidak dipakai."
                .to_owned(),
        ));
    }
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let affected = sqlx::query("DELETE FROM sys_agent_mcp_server WHERE id = $1")
        .bind(&id)
        .execute(&mut **tx.tx_mut())
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ServerError::NotFound(format!("MCP '{id}' tidak ditemukan")));
    }
    tx.commit().await?;
    Ok(Json(json!({ "deleted": id })))
}

async fn ping_mcp(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = sqlx::query(
        "SELECT id, name, direction, transport, endpoint_or_cmd FROM sys_agent_mcp_server WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("MCP '{id}' tidak ditemukan")))?;
    tx.commit().await?;

    let direction: String = row.get("direction");
    let transport: String = row.get("transport");
    let endpoint: String = row.get("endpoint_or_cmd");
    let name: String = row.get("name");

    let (status, last_error) = if direction == "server" && id == "mcp-countimo-server" {
        ("ready".to_owned(), None)
    } else if transport == "stdio" {
        (
            "configured".to_owned(),
            Some("Transport stdio dijalankan dari host klien/desktop saat sesi aktif.".to_owned()),
        )
    } else if endpoint.starts_with("http://") || endpoint.starts_with("https://") {
        let (client, validated) = crate::net_guard::build_pinned_http_client(
            &endpoint,
            crate::net_guard::allow_loopback_outbound(),
            Duration::from_secs(5),
        )
        .await?;
        let probe = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "clientInfo": { "name": "countimo-erp", "version": "0.1.0" },
                "capabilities": {}
            }
        });
        match client.post(validated).json(&probe).send().await {
            Ok(resp) if resp.status().is_success() => ("connected".to_owned(), None),
            Ok(resp) => (
                "error".to_owned(),
                Some(format!("Server merespons HTTP {}", resp.status())),
            ),
            Err(err) => (
                "offline".to_owned(),
                Some(format!("Gagal terhubung: {err}")),
            ),
        }
    } else {
        (
            "error".to_owned(),
            Some("URL harus diawali http:// atau https://".to_owned()),
        )
    };

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let updated = sqlx::query(
        "UPDATE sys_agent_mcp_server \
         SET status = $2, last_checked_at = NOW(), last_error = $3, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING id, name, direction, transport, endpoint_or_cmd, args_json, description, \
                   enabled, status, last_checked_at, last_error",
    )
    .bind(&id)
    .bind(&status)
    .bind(&last_error)
    .fetch_one(&mut **conn)
    .await?;
    write_hub_log(
        conn,
        "mcp_ping",
        &principal.user_id,
        &format!("Uji koneksi MCP '{name}' → {status}"),
        json!({ "mcp_id": id, "status": status, "error": last_error }),
    )
    .await;
    tx.commit().await?;

    Ok(Json(json!({ "item": mcp_row_json(&updated) })))
}

// ---------------------------------------------------------------------------
// Safe Tools & CLI/API Allowlist
// ---------------------------------------------------------------------------

async fn list_tools_catalog(
    ApiV1Principal(_principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let tools: Vec<Value> = FLOW_TOOLS
        .iter()
        .map(|t| {
            json!({
                "id": t.id,
                "legacy_id": t.legacy_id,
                "requires_confirmation": t.requires_confirmation,
                "risk_class": t.risk_class,
                "phase1_live": t.phase1_live,
                "tier0_only": t.tier0_only,
                "description": t.description_id,
            })
        })
        .collect();
    let cli_apis = vec![
        json!({ "id": "api-docs", "kind": "REST API", "target": "/api/v1/docs/{slug}", "access": "RBAC + RLS", "status": "active" }),
        json!({ "id": "api-reports", "kind": "REST API", "target": "/api/v1/reports/{id}/run", "access": "Read-Only", "status": "active" }),
        json!({ "id": "api-print", "kind": "REST API", "target": "/api/v1/print/formats", "access": "Print Designer", "status": "active" }),
        json!({ "id": "api-tracking", "kind": "REST API", "target": "/api/v1/production-tracking/orders", "access": "Semua Tier (Maker-Checker)", "status": "active" }),
        json!({ "id": "api-mcp", "kind": "MCP JSON-RPC", "target": "POST /api/v1/mcp", "access": "JWT Bearer + RBAC", "status": "active" }),
        json!({ "id": "cli-codegen", "kind": "CLI Internal", "target": "countimo-codegen check", "access": "Developer Only", "status": "read_only" }),
    ];
    Ok(Json(json!({ "tools": tools, "cli_apis": cli_apis })))
}

// ---------------------------------------------------------------------------
// Memory, Knowledge Graph & Activity Logs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct MemoryRequest {
    title: String,
    #[serde(default)]
    layer: Option<String>,
    content: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    source_session: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct MemoryUpdateRequest {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    layer: Option<String>,
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
}

fn memory_row_json(row: &sqlx::postgres::PgRow) -> Value {
    json!({
        "id": row.get::<String, _>("id"),
        "title": row.get::<String, _>("title"),
        "layer": row.get::<String, _>("layer"),
        "content": row.get::<String, _>("content"),
        "status": row.get::<String, _>("status"),
        "source_session": row.get::<Option<String>, _>("source_session"),
        "tags": row.get::<Value, _>("tags_json"),
        "created_by": row.get::<String, _>("created_by"),
        "reviewed_by": row.get::<Option<String>, _>("reviewed_by"),
        "updated_at": row.get::<DateTime<Utc>, _>("updated_at"),
    })
}

async fn list_memories(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT id, title, layer, content, status, source_session, tags_json, created_by, reviewed_by, updated_at \
         FROM sys_agent_memory ORDER BY CASE status WHEN 'pending_review' THEN 0 WHEN 'approved' THEN 1 ELSE 2 END, updated_at DESC",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows.iter().map(memory_row_json).collect();
    let pending_count = items
        .iter()
        .filter(|i| i["status"] == "pending_review")
        .count();
    Ok(Json(json!({
        "items": items,
        "total": items.len(),
        "pending_review": pending_count,
    })))
}

async fn create_memory(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<MemoryRequest>,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let title = nonempty(Some(req.title))
        .ok_or_else(|| ServerError::Validation("judul memori wajib diisi".to_owned()))?;
    let content = nonempty(Some(req.content))
        .ok_or_else(|| ServerError::Validation("isi memori wajib diisi".to_owned()))?;
    let layer =
        match req
            .layer
            .as_deref()
            .unwrap_or("company_rule")
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            v @ ("prompt_memory" | "company_rule" | "user_preference" | "session_lesson"
            | "entity") => v.to_owned(),
            other => {
                return Err(ServerError::Validation(format!(
                    "layer memori tidak valid: '{other}'"
                )));
            }
        };
    let status = match req
        .status
        .as_deref()
        .unwrap_or("approved")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        v @ ("approved" | "pending_review" | "rejected") => v.to_owned(),
        _ => "approved".to_owned(),
    };
    let tags = normalize_tags(req.tags);
    let id = format!("mem-{}", &Uuid::new_v4().to_string()[..8]);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let row = sqlx::query(
        "INSERT INTO sys_agent_memory \
            (id, title, layer, content, status, source_session, tags_json, created_by, reviewed_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id, title, layer, content, status, source_session, tags_json, created_by, reviewed_by, updated_at",
    )
    .bind(&id)
    .bind(&title)
    .bind(&layer)
    .bind(&content)
    .bind(&status)
    .bind(nonempty(req.source_session))
    .bind(json!(tags))
    .bind(&principal.user_id)
    .bind(if status == "approved" {
        Some(principal.user_id.as_str())
    } else {
        None
    })
    .fetch_one(&mut **conn)
    .await?;

    write_hub_log(
        conn,
        if status == "pending_review" {
            "memory_proposed"
        } else {
            "memory_created"
        },
        &principal.user_id,
        &format!("Menyimpan memori '{title}' ({layer}, {status})"),
        json!({ "memory_id": id, "layer": layer, "status": status }),
    )
    .await;
    tx.commit().await?;
    Ok(Json(json!({ "item": memory_row_json(&row) })))
}

async fn update_memory(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<MemoryUpdateRequest>,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let existing = sqlx::query(
        "SELECT title, layer, content, status, tags_json FROM sys_agent_memory WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&mut **conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("memori '{id}' tidak ditemukan")))?;

    let title = nonempty(req.title).unwrap_or_else(|| existing.get("title"));
    let layer = nonempty(req.layer).unwrap_or_else(|| existing.get("layer"));
    let content = nonempty(req.content).unwrap_or_else(|| existing.get("content"));
    let status = nonempty(req.status).unwrap_or_else(|| existing.get("status"));
    let tags = match req.tags {
        Some(t) => json!(normalize_tags(Some(t))),
        None => existing.get("tags_json"),
    };

    let row = sqlx::query(
        "UPDATE sys_agent_memory \
         SET title = $2, layer = $3, content = $4, status = $5, tags_json = $6, \
             reviewed_by = CASE WHEN $5 IN ('approved','rejected') THEN $7 ELSE reviewed_by END, \
             updated_at = NOW() \
         WHERE id = $1 \
         RETURNING id, title, layer, content, status, source_session, tags_json, created_by, reviewed_by, updated_at",
    )
    .bind(&id)
    .bind(&title)
    .bind(&layer)
    .bind(&content)
    .bind(&status)
    .bind(&tags)
    .bind(&principal.user_id)
    .fetch_one(&mut **conn)
    .await?;

    write_hub_log(
        conn,
        &format!("memory_{status}"),
        &principal.user_id,
        &format!("Memori '{title}' diubah menjadi {status}"),
        json!({ "memory_id": id, "status": status }),
    )
    .await;
    tx.commit().await?;
    Ok(Json(json!({ "item": memory_row_json(&row) })))
}

async fn delete_memory(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    require_hub_writer(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let affected = sqlx::query("DELETE FROM sys_agent_memory WHERE id = $1")
        .bind(&id)
        .execute(&mut **conn)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(ServerError::NotFound(format!(
            "memori '{id}' tidak ditemukan"
        )));
    }
    sqlx::query(
        "DELETE FROM sys_agent_memory_link WHERE (source_kind = 'memory' AND source_id = $1) OR (target_kind = 'memory' AND target_id = $1)",
    )
    .bind(&id)
    .execute(&mut **conn)
    .await?;
    write_hub_log(
        conn,
        "memory_deleted",
        &principal.user_id,
        &format!("Menghapus memori '{id}'"),
        json!({ "memory_id": id }),
    )
    .await;
    tx.commit().await?;
    Ok(Json(json!({ "deleted": id })))
}

async fn get_knowledge_graph(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let skills = sqlx::query("SELECT id, name, category, enabled, tags_json FROM sys_agent_skill")
        .fetch_all(&mut **conn)
        .await?;
    let memories = sqlx::query("SELECT id, title, layer, status, tags_json FROM sys_agent_memory")
        .fetch_all(&mut **conn)
        .await?;
    let mcps = sqlx::query("SELECT id, name, direction, status, enabled FROM sys_agent_mcp_server")
        .fetch_all(&mut **conn)
        .await?;
    let links = sqlx::query("SELECT source_id, target_id, relation FROM sys_agent_memory_link")
        .fetch_all(&mut **conn)
        .await?;
    tx.commit().await?;

    let mut nodes: Vec<Value> = Vec::new();
    let mut tag_map: std::collections::BTreeMap<String, Vec<String>> = Default::default();

    for r in &skills {
        let id: String = r.get("id");
        let tags: Value = r.get("tags_json");
        if let Some(arr) = tags.as_array() {
            for t in arr.iter().filter_map(Value::as_str) {
                tag_map.entry(t.to_owned()).or_default().push(id.clone());
            }
        }
        nodes.push(json!({
            "id": id,
            "label": r.get::<String, _>("name"),
            "kind": "skill",
            "group": r.get::<String, _>("category"),
            "active": r.get::<bool, _>("enabled"),
        }));
    }
    for r in &memories {
        let id: String = r.get("id");
        let tags: Value = r.get("tags_json");
        if let Some(arr) = tags.as_array() {
            for t in arr.iter().filter_map(Value::as_str) {
                tag_map.entry(t.to_owned()).or_default().push(id.clone());
            }
        }
        nodes.push(json!({
            "id": id,
            "label": r.get::<String, _>("title"),
            "kind": "memory",
            "group": r.get::<String, _>("layer"),
            "status": r.get::<String, _>("status"),
            "active": r.get::<String, _>("status") == "approved",
        }));
    }
    for r in &mcps {
        nodes.push(json!({
            "id": r.get::<String, _>("id"),
            "label": r.get::<String, _>("name"),
            "kind": "mcp",
            "group": r.get::<String, _>("direction"),
            "status": r.get::<String, _>("status"),
            "active": r.get::<bool, _>("enabled"),
        }));
    }

    let mut edges: Vec<Value> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for r in &links {
        let s: String = r.get("source_id");
        let t: String = r.get("target_id");
        let rel: String = r.get("relation");
        if seen.insert((s.clone(), t.clone())) {
            edges.push(json!({ "source": s, "target": t, "relation": rel }));
        }
    }
    // Add shared-tag connections so the Obsidian-style graph connects related concepts automatically.
    for (tag, ids) in tag_map {
        for pair in ids.windows(2) {
            let key = (pair[0].clone(), pair[1].clone());
            if key.0 != key.1 && seen.insert(key.clone()) {
                edges.push(
                    json!({ "source": key.0, "target": key.1, "relation": format!("#{tag}") }),
                );
            }
        }
    }

    Ok(Json(json!({ "nodes": nodes, "edges": edges })))
}

async fn list_logs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT id, event_type, actor, summary, detail_json, created_at \
         FROM sys_agent_log ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "id": row.get::<String, _>("id"),
                "event_type": row.get::<String, _>("event_type"),
                "actor": row.get::<String, _>("actor"),
                "summary": row.get::<String, _>("summary"),
                "detail": row.get::<Value, _>("detail_json"),
                "created_at": row.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect();
    Ok(Json(json!({ "items": items, "total": items.len() })))
}

// ---------------------------------------------------------------------------
// Phase 2: Hermes-style Self-Improvement Review Loop & Progressive Context
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct SelfImproveReviewRequest {
    transcript_or_note: String,
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
}

async fn run_self_improvement_review(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<SelfImproveReviewRequest>,
) -> Result<Json<Value>, ServerError> {
    let text = req.transcript_or_note.trim();
    if text.len() < 10 {
        return Err(ServerError::Validation(
            "Catatan atau ringkasan sesi minimal 10 karakter untuk dianalisis.".to_owned(),
        ));
    }
    let lower = text.to_ascii_lowercase();
    let layer = if lower.contains("selalu")
        || lower.contains("wajib")
        || lower.contains("termin")
        || lower.contains("pajak")
        || lower.contains("npwp")
        || lower.contains("net ")
    {
        "company_rule"
    } else if lower.contains("lebih suka") || lower.contains("format") || lower.contains("bahasa") {
        "user_preference"
    } else {
        "session_lesson"
    };

    let title_snippet: String = text
        .lines()
        .next()
        .unwrap_or(text)
        .chars()
        .take(64)
        .collect();
    let title = format!("Usulan: {title_snippet}");
    let id = format!("mem-rev-{}", &Uuid::new_v4().to_string()[..8]);
    let mut tags = normalize_tags(req.tags);
    if !tags.contains(&"hermes-review".to_owned()) {
        tags.push("hermes-review".to_owned());
    }
    let session = nonempty(req.session_id).unwrap_or_else(|| "manual-review".to_owned());

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let row = sqlx::query(
        "INSERT INTO sys_agent_memory \
            (id, title, layer, content, status, source_session, tags_json, created_by) \
         VALUES ($1, $2, $3, $4, 'pending_review', $5, $6, $7) \
         RETURNING id, title, layer, content, status, source_session, tags_json, created_by, reviewed_by, updated_at",
    )
    .bind(&id)
    .bind(&title)
    .bind(layer)
    .bind(text)
    .bind(&session)
    .bind(json!(tags))
    .bind(&principal.user_id)
    .fetch_one(&mut **conn)
    .await?;

    // Link proposal to the Self-Improvement meta skill in the knowledge graph.
    let _ = sqlx::query(
        "INSERT INTO sys_agent_memory_link (id, source_kind, source_id, target_kind, target_id, relation) \
         VALUES ($1, 'skill', 'skill-self-improvement', 'memory', $2, 'proposed')",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&id)
    .execute(&mut **conn)
    .await;

    write_hub_log(
        conn,
        "self_improve_proposed",
        &principal.user_id,
        &format!("Self-improvement mengusulkan memori baru ({layer}): '{title}'"),
        json!({ "memory_id": id, "session_id": session, "layer": layer }),
    )
    .await;
    tx.commit().await?;

    Ok(Json(json!({
        "item": memory_row_json(&row),
        "message": "Usulan pembelajaran ditambahkan ke antrean Review (menunggu persetujuan sebelum diterapkan ke prompt AI)."
    })))
}

async fn get_prompt_context(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn = tx.tx_mut();
    let skills = sqlx::query(
        "SELECT name, summary FROM sys_agent_skill WHERE enabled = TRUE ORDER BY is_builtin DESC, name ASC",
    )
    .fetch_all(&mut **conn)
    .await?;
    let memories = sqlx::query(
        "SELECT layer, title, content FROM sys_agent_memory WHERE status = 'approved' ORDER BY updated_at DESC LIMIT 30",
    )
    .fetch_all(&mut **conn)
    .await?;
    tx.commit().await?;

    let skill_summaries: Vec<String> = skills
        .iter()
        .map(|r| {
            format!(
                "{} — {}",
                r.get::<String, _>("name"),
                r.get::<String, _>("summary")
            )
        })
        .collect();
    let approved_memories: Vec<String> = memories
        .iter()
        .map(|r| {
            format!(
                "[{}] {}: {}",
                r.get::<String, _>("layer"),
                r.get::<String, _>("title"),
                r.get::<String, _>("content")
            )
        })
        .collect();

    Ok(Json(json!({
        "skill_summaries": skill_summaries,
        "approved_memories": approved_memories,
    })))
}

// ---------------------------------------------------------------------------
// Phase 2: Live Countimo MCP Server (`POST /api/v1/mcp`, JSON-RPC 2.0)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    #[serde(default)]
    id: Value,
    method: String,
    #[serde(default)]
    params: Value,
}

async fn handle_mcp_rpc(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(rpc): Json<JsonRpcRequest>,
) -> Result<Json<Value>, ServerError> {
    PolicyGate::check_ai_policy(&principal, "cari_entitas", false, false, None)?;
    let id = rpc.id;
    let result = match rpc.method.as_str() {
        "initialize" => json!({
            "protocolVersion": "2025-03-26",
            "serverInfo": { "name": "countimo-erp", "version": "0.1.0" },
            "capabilities": {
                "tools": {},
                "resources": {}
            }
        }),
        "tools/list" => json!({
            "tools": [
                {
                    "name": "countimo_list_skills",
                    "description": "Daftar skill ERP Nomia yang aktif (progressive disclosure).",
                    "inputSchema": { "type": "object", "properties": {} }
                },
                {
                    "name": "countimo_list_memories",
                    "description": "Membaca memori perusahaan yang sudah disetujui.",
                    "inputSchema": { "type": "object", "properties": {} }
                },
                {
                    "name": "countimo_tracking_orders",
                    "description": "Melihat daftar antrean & status Tracking Produksi terkini.",
                    "inputSchema": { "type": "object", "properties": {} }
                },
                {
                    "name": "countimo_list_print_formats",
                    "description": "Melihat daftar format cetak/dokumen yang tersedia di Nomia.",
                    "inputSchema": { "type": "object", "properties": {} }
                }
            ]
        }),
        "tools/call" => {
            let tool_name = rpc.params["name"].as_str().unwrap_or("");
            let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
            let conn = tx.tx_mut();
            let payload: Value = match tool_name {
                "countimo_list_skills" => {
                    let rows = sqlx::query(
                        "SELECT slug, name, category, summary FROM sys_agent_skill WHERE enabled = TRUE ORDER BY name",
                    )
                    .fetch_all(&mut **conn)
                    .await?;
                    json!(
                        rows.iter()
                            .map(|r| json!({
                                "slug": r.get::<String, _>("slug"),
                                "name": r.get::<String, _>("name"),
                                "category": r.get::<String, _>("category"),
                                "summary": r.get::<String, _>("summary"),
                            }))
                            .collect::<Vec<_>>()
                    )
                }
                "countimo_list_memories" => {
                    let rows = sqlx::query(
                        "SELECT id, layer, title, content FROM sys_agent_memory WHERE status = 'approved' ORDER BY updated_at DESC LIMIT 50",
                    )
                    .fetch_all(&mut **conn)
                    .await?;
                    json!(
                        rows.iter()
                            .map(|r| json!({
                                "id": r.get::<String, _>("id"),
                                "layer": r.get::<String, _>("layer"),
                                "title": r.get::<String, _>("title"),
                                "content": r.get::<String, _>("content"),
                            }))
                            .collect::<Vec<_>>()
                    )
                }
                "countimo_tracking_orders" => {
                    let rows = sqlx::query(
                        "SELECT queue_no, order_no, spk_no, customer_name, product_name, current_stage_name, status, status_note \
                         FROM sys_production_tracker ORDER BY queue_no ASC LIMIT 50",
                    )
                    .fetch_all(&mut **conn)
                    .await?;
                    json!(rows.iter().map(|r| json!({
                        "queue_no": r.get::<i32, _>("queue_no"),
                        "order_no": r.get::<Option<String>, _>("order_no"),
                        "spk_no": r.get::<Option<String>, _>("spk_no"),
                        "customer_name": r.get::<String, _>("customer_name"),
                        "product_name": r.get::<String, _>("product_name"),
                        "current_stage_name": r.get::<Option<String>, _>("current_stage_name"),
                        "status": r.get::<String, _>("status"),
                        "status_note": r.get::<String, _>("status_note"),
                    })).collect::<Vec<_>>())
                }
                "countimo_list_print_formats" => {
                    if let Some(spec) = state.registry.get("print_format") {
                        authz::authorize_doctype_action(
                            &state,
                            &principal,
                            spec,
                            PermissionAction::Read,
                        )
                        .await?;
                    }
                    let rows = sqlx::query(
                        "SELECT name, doc_type, paper_size, disabled FROM doc_print_format ORDER BY name LIMIT 50",
                    )
                    .fetch_all(&mut **conn)
                    .await?;
                    json!(
                        rows.iter()
                            .map(|r| json!({
                                "name": r.get::<String, _>("name"),
                                "doc_type": r.get::<Option<String>, _>("doc_type"),
                                "paper_size": r.get::<Option<String>, _>("paper_size"),
                                "disabled": r.get::<bool, _>("disabled"),
                            }))
                            .collect::<Vec<_>>()
                    )
                }
                other => {
                    return Ok(Json(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": format!("MCP tool tidak dikenal: {other}") }
                    })));
                }
            };
            write_hub_log(
                conn,
                "mcp_tool_call",
                &principal.user_id,
                &format!("MCP eksternal memanggil tool '{tool_name}'"),
                json!({ "tool": tool_name }),
            )
            .await;
            tx.commit().await?;
            json!({
                "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap_or_default() }]
            })
        }
        "resources/list" => json!({
            "resources": [
                { "uri": "countimo://skills", "name": "Nomia ERP Skills", "mimeType": "application/json" },
                { "uri": "countimo://memory", "name": "Nomia Approved Memory", "mimeType": "application/json" }
            ]
        }),
        "resources/read" => {
            let uri = rpc.params["uri"].as_str().unwrap_or("");
            let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
            let conn = tx.tx_mut();
            let text = match uri {
                "countimo://skills" => {
                    let rows = sqlx::query("SELECT slug, name, summary, content_md FROM sys_agent_skill WHERE enabled = TRUE")
                        .fetch_all(&mut **conn)
                        .await?;
                    serde_json::to_string_pretty(
                        &rows
                            .iter()
                            .map(|r| {
                                json!({
                                    "slug": r.get::<String, _>("slug"),
                                    "name": r.get::<String, _>("name"),
                                    "summary": r.get::<String, _>("summary"),
                                    "content_md": r.get::<String, _>("content_md"),
                                })
                            })
                            .collect::<Vec<_>>(),
                    )
                    .unwrap_or_default()
                }
                "countimo://memory" => {
                    let rows = sqlx::query("SELECT id, layer, title, content FROM sys_agent_memory WHERE status = 'approved'")
                        .fetch_all(&mut **conn)
                        .await?;
                    serde_json::to_string_pretty(
                        &rows
                            .iter()
                            .map(|r| {
                                json!({
                                    "id": r.get::<String, _>("id"),
                                    "layer": r.get::<String, _>("layer"),
                                    "title": r.get::<String, _>("title"),
                                    "content": r.get::<String, _>("content"),
                                })
                            })
                            .collect::<Vec<_>>(),
                    )
                    .unwrap_or_default()
                }
                other => {
                    return Ok(Json(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32002, "message": format!("Resource tidak ditemukan: {other}") }
                    })));
                }
            };
            tx.commit().await?;
            json!({ "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }] })
        }
        other => {
            return Ok(Json(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Metode MCP tidak didukung: {other}") }
            })));
        }
    };

    Ok(Json(json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })))
}
