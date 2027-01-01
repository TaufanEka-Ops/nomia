//! Flow Knowledge Base ingestion and lexical retrieval (Tahap 3-J).
//!
//! Supports Text, URL, File-content, and DocType sources. Content is chunked
//! deterministically (with overlap), hashed with SHA-256, stored in
//! `doc_flow_knowledge_chunk`, and searched with token scoring suitable for
//! local UMKM SOP documents.

use std::time::Duration;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use countimo_metadata::FieldType;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn value_string(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(text)) => nonempty(Some(text.clone())),
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    }
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Deterministic character-based chunker with overlap.
pub fn chunk_text(
    content: &str,
    chunk_size: usize,
    chunk_overlap: usize,
) -> Result<Vec<String>, ServerError> {
    if chunk_size == 0 {
        return Err(validation("chunk_size harus lebih besar dari 0"));
    }
    if chunk_overlap >= chunk_size {
        return Err(validation(
            "chunk_overlap harus lebih kecil dari chunk_size",
        ));
    }
    let chars: Vec<char> = content.chars().collect();
    if chars.is_empty() {
        return Ok(Vec::new());
    }
    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let end = (start + chunk_size).min(chars.len());
        let mut actual_end = end;
        if end < chars.len()
            && let Some(position) = chars[start..end]
                .iter()
                .rposition(|character| character.is_whitespace())
            && start + position > start
        {
            actual_end = start + position;
        }
        let text: String = chars[start..actual_end].iter().collect();
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            chunks.push(trimmed.to_owned());
        }
        if actual_end >= chars.len() {
            break;
        }
        let next = actual_end.saturating_sub(chunk_overlap);
        start = if next > start { next } else { start + 1 };
    }
    Ok(chunks)
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/knowledge-bases/ingest", post(ingest_endpoint))
        .route(
            "/api/v1/knowledge-bases/{name}/ingest",
            post(ingest_path_endpoint),
        )
        .route("/api/v1/knowledge/search", get(search_endpoint))
        .route(
            "/api/v1/knowledge-bases/{name}/retrieve",
            post(retrieve_path_endpoint),
        )
        .route("/api/v1/knowledge-bases", get(list_knowledge_bases))
        .route(
            "/api/v1/knowledge-bases/{name}/sources",
            get(list_knowledge_sources),
        )
}

fn strip_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for character in raw.chars() {
        match character {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(character),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

async fn fetch_url_content(url: &str) -> Result<String, ServerError> {
    let (client, pinned_url) = crate::net_guard::build_pinned_http_client(
        url,
        crate::net_guard::allow_loopback_outbound(),
        Duration::from_secs(10),
    )
    .await?;
    let response = client
        .get(pinned_url)
        .send()
        .await
        .map_err(|err| validation(format!("gagal mengambil URL '{url}': {err}")))?;
    if !response.status().is_success() {
        return Err(validation(format!(
            "URL '{url}' mengembalikan status {}",
            response.status().as_u16()
        )));
    }
    const MAX_KB_URL_BYTES: usize = 256 * 1024;
    let bytes = crate::net_guard::read_bounded_bytes(response, MAX_KB_URL_BYTES).await?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(strip_html(&text).trim().to_owned())
}

async fn load_doctype_content(
    conn: &mut PgConnection,
    state: &AppState,
    principal: &AuthPrincipal,
    reference_doctype: &str,
    content_fields: Option<&str>,
    filters: &Value,
) -> Result<String, ServerError> {
    let spec = state
        .registry
        .get_by_name(reference_doctype)
        .ok_or_else(|| {
            validation(format!(
                "DocType sumber '{reference_doctype}' tidak dikenal"
            ))
        })?;
    let perm =
        crate::authz::authorize_doctype_action(state, principal, spec, PermissionAction::Read)
            .await?;
    let scopes = crate::authz::load_user_permission_scopes(state, principal).await?;
    let is_readable = |f: &countimo_metadata::FieldSpec| {
        f.fieldtype != FieldType::Password
            && (perm.max_readable_permlevel == u32::MAX
                || f.permlevel <= perm.max_readable_permlevel)
    };
    let fields: Vec<String> = if let Some(raw) = nonempty(content_fields.map(str::to_owned)) {
        let parsed: Vec<String> = raw
            .split([',', ';', '\n'])
            .map(str::trim)
            .filter(|field| !field.is_empty())
            .map(str::to_owned)
            .collect();
        for field in &parsed {
            let fspec = spec
                .fields
                .iter()
                .find(|f| f.fieldname == *field)
                .ok_or_else(|| {
                    validation(format!(
                        "content_fields '{field}' tidak ada pada {reference_doctype}"
                    ))
                })?;
            if !is_readable(fspec) {
                return Err(ServerError::Forbidden(format!(
                    "kolom '{field}' pada {reference_doctype} bersifat rahasia atau terkunci oleh permlevel"
                )));
            }
        }
        parsed
    } else {
        spec.fields
            .iter()
            .filter(|field| {
                is_readable(field)
                    && matches!(
                        field.fieldtype,
                        FieldType::Data
                            | FieldType::SmallText
                            | FieldType::Text
                            | FieldType::TextEditor
                            | FieldType::LongText
                            | FieldType::Select
                            | FieldType::Link
                    )
            })
            .take(12)
            .map(|field| field.fieldname.clone())
            .collect()
    };
    if fields.is_empty() {
        return Err(validation(format!(
            "{reference_doctype} tidak memiliki field teks untuk diindeks"
        )));
    }
    let table = format!("doc_{}", spec.slug);
    let mut conditions = vec!["TRUE".to_owned()];
    let mut bindings = Vec::new();
    if let Some(filter_map) = filters.as_object() {
        for (key, value) in filter_map {
            if key != "name" {
                let fspec = spec
                    .fields
                    .iter()
                    .find(|f| f.fieldname == *key)
                    .ok_or_else(|| {
                        validation(format!(
                            "filter '{}' tidak ada pada {}",
                            key, reference_doctype
                        ))
                    })?;
                if !is_readable(fspec) {
                    return Err(ServerError::Forbidden(format!(
                        "filter pada kolom terlarang '{key}' ditolak"
                    )));
                }
            }
            bindings.push(value_string(Some(value)).unwrap_or_else(|| value.to_string()));
            conditions.push(format!("\"{key}\"::text = ${}", bindings.len()));
        }
    }
    let rls = countimo_rbac::RlsCompiler::compile_where_with_offset(
        principal,
        spec,
        perm.if_owner_only,
        &scopes,
        bindings.len() + 1,
    );
    if !rls.sql_where_fragment.is_empty() {
        conditions.push(format!("({})", rls.sql_where_fragment));
        bindings.extend(rls.bind_values);
    }
    let select_fields = fields
        .iter()
        .map(|field| format!("\"{field}\"::text"))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT name, {select_fields} FROM \"{table}\" WHERE {} ORDER BY name LIMIT 200",
        conditions.join(" AND ")
    );
    let mut query = sqlx::query(&sql);
    for binding in &bindings {
        query = query.bind(binding);
    }
    let rows = query.fetch_all(&mut *conn).await?;
    let mut blocks = Vec::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        let mut lines = vec![format!("Dokumen: {name}")];
        for (index, field) in fields.iter().enumerate() {
            let column = index + 1;
            if let Ok(Some(value)) = row.try_get::<Option<String>, _>(column)
                && !value.trim().is_empty()
            {
                lines.push(format!("{field}: {}", value.trim()));
            }
        }
        blocks.push(lines.join("\n"));
    }
    Ok(blocks.join("\n\n"))
}

#[derive(Debug, Default, Deserialize)]
struct IngestRequest {
    #[serde(default)]
    knowledge_base: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    source_type: Option<String>,
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    reference_doctype: Option<String>,
    #[serde(default)]
    filters: Option<Value>,
    #[serde(default)]
    content_fields: Option<String>,
    #[serde(default)]
    auto_sync: Option<bool>,
    #[serde(default)]
    chunk_size: Option<i64>,
    #[serde(default)]
    chunk_overlap: Option<i64>,
    #[serde(default)]
    description: Option<String>,
}

async fn ingest_knowledge_base(
    state: &AppState,
    principal: &AuthPrincipal,
    path_kb: Option<&str>,
    request: Value,
) -> Result<Value, ServerError> {
    ensure_policy(
        state,
        principal,
        "flow_knowledge_base",
        PermissionAction::Write,
    )
    .await?;
    ensure_policy(
        state,
        principal,
        "flow_knowledge_source",
        PermissionAction::Write,
    )
    .await?;
    ensure_policy(
        state,
        principal,
        "flow_knowledge_chunk",
        PermissionAction::Write,
    )
    .await?;
    let mut body: IngestRequest = serde_json::from_value(request)
        .map_err(|err| validation(format!("payload ingest tidak valid: {err}")))?;
    if let Some(path_kb) = path_kb.map(str::trim).filter(|kb| !kb.is_empty()) {
        body.knowledge_base = Some(path_kb.to_owned());
    }
    let source_type = nonempty(body.source_type.clone()).unwrap_or_else(|| {
        if body.reference_doctype.is_some() {
            "DocType".to_owned()
        } else if body.url.is_some() && body.content.is_none() && body.text.is_none() {
            "URL".to_owned()
        } else {
            "Text".to_owned()
        }
    });
    if !matches!(source_type.as_str(), "Text" | "URL" | "File" | "DocType") {
        return Err(validation(format!(
            "source_type '{source_type}' tidak didukung"
        )));
    }
    let chunk_size = body.chunk_size.unwrap_or(800);
    let chunk_overlap = body.chunk_overlap.unwrap_or(80);
    if chunk_size <= 0 || chunk_size > 20_000 {
        return Err(validation("chunk_size harus di antara 1 dan 20000"));
    }
    if chunk_overlap < 0 || chunk_overlap >= chunk_size {
        return Err(validation(
            "chunk_overlap harus >= 0 dan lebih kecil dari chunk_size",
        ));
    }
    let chunk_size = chunk_size as usize;
    let chunk_overlap = chunk_overlap as usize;

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let title = nonempty(body.title.clone())
        .or_else(|| nonempty(body.reference_doctype.clone()).map(|dt| format!("Data {dt}")))
        .unwrap_or_else(|| "SOP UMKM".to_owned());
    let kb_name = match nonempty(body.knowledge_base.clone()) {
        Some(name) => name,
        None => title.clone(),
    };
    let filters = body.filters.clone().unwrap_or_else(|| json!({}));
    let content = match source_type.as_str() {
        "DocType" => {
            let reference_doctype = nonempty(body.reference_doctype.clone()).ok_or_else(|| {
                validation("source_type DocType wajib memiliki reference_doctype")
            })?;
            load_doctype_content(
                conn,
                state,
                principal,
                &reference_doctype,
                body.content_fields.as_deref(),
                &filters,
            )
            .await?
        }
        "URL" => {
            if let Some(content) = nonempty(body.content.clone()).or(nonempty(body.text.clone())) {
                content
            } else {
                let url = nonempty(body.url.clone())
                    .ok_or_else(|| validation("source_type URL wajib memiliki url"))?;
                fetch_url_content(&url).await?
            }
        }
        "File" => nonempty(body.content.clone())
            .or(nonempty(body.text.clone()))
            .ok_or_else(|| {
                validation("source_type File memerlukan content teks (lampiran diekstrak di klien)")
            })?,
        _ => nonempty(body.content.clone())
            .or(nonempty(body.text.clone()))
            .ok_or_else(|| validation("source teks wajib memiliki content"))?,
    };
    if content.trim().is_empty() {
        return Err(validation("konten sumber pengetahuan tidak boleh kosong"));
    }
    let chunks = chunk_text(&content, chunk_size, chunk_overlap)?;
    if chunks.is_empty() {
        return Err(validation("konten tidak menghasilkan potongan pengetahuan"));
    }

    let kb_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_flow_knowledge_base WHERE name = $1)")
            .bind(&kb_name)
            .fetch_one(&mut *conn)
            .await?;
    if !kb_exists {
        sqlx::query(
            "INSERT INTO doc_flow_knowledge_base \
                (name, title, enabled, is_system_generated, description, owner, modified_by) \
             VALUES ($1, $1, TRUE, FALSE, $2, $3, $3)",
        )
        .bind(&kb_name)
        .bind(nonempty(body.description.clone()))
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
    }
    let existing_source: Option<String> = sqlx::query_scalar(
        "SELECT name FROM doc_flow_knowledge_source \
         WHERE knowledge_base = $1 AND title = $2 ORDER BY name LIMIT 1",
    )
    .bind(&kb_name)
    .bind(&title)
    .fetch_optional(&mut *conn)
    .await?;
    let source_name = if let Some(existing) = existing_source {
        sqlx::query(
            "UPDATE doc_flow_knowledge_source SET \
                source_type = $2, content = $3, file = COALESCE($4, file), \
                url = COALESCE($5, url), reference_doctype = COALESCE($6, reference_doctype), \
                filters = $7::jsonb, content_fields = COALESCE($8, content_fields), \
                auto_sync = COALESCE($9, auto_sync), chunk_size = $10, chunk_overlap = $11, \
                status = 'Processing', chunk_count = 0, error_log = NULL, \
                modified = NOW(), modified_by = $12 \
             WHERE name = $1",
        )
        .bind(&existing)
        .bind(&source_type)
        .bind(&content)
        .bind(nonempty(body.file.clone()))
        .bind(nonempty(body.url.clone()))
        .bind(nonempty(body.reference_doctype.clone()))
        .bind(filters.to_string())
        .bind(nonempty(body.content_fields.clone()))
        .bind(body.auto_sync)
        .bind(chunk_size as i64)
        .bind(chunk_overlap as i64)
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
        sqlx::query("DELETE FROM doc_flow_knowledge_chunk WHERE source = $1")
            .bind(&existing)
            .execute(&mut *conn)
            .await?;
        existing
    } else {
        let source_name = format!("FKS-{}", Uuid::new_v4().simple());
        sqlx::query(
            "INSERT INTO doc_flow_knowledge_source \
                (name, title, knowledge_base, source_type, is_system_generated, content, \
                 file, url, reference_doctype, filters, content_fields, auto_sync, \
                 chunk_size, chunk_overlap, status, owner, modified_by) \
             VALUES ($1, $2, $3, $4, FALSE, $5, $6, $7, $8, $9::jsonb, $10, COALESCE($11, FALSE), \
                     $12, $13, 'Processing', $14, $14)",
        )
        .bind(&source_name)
        .bind(&title)
        .bind(&kb_name)
        .bind(&source_type)
        .bind(&content)
        .bind(nonempty(body.file.clone()))
        .bind(nonempty(body.url.clone()))
        .bind(nonempty(body.reference_doctype.clone()))
        .bind(filters.to_string())
        .bind(nonempty(body.content_fields.clone()))
        .bind(body.auto_sync)
        .bind(chunk_size as i64)
        .bind(chunk_overlap as i64)
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
        source_name
    };
    let reference_doctype = nonempty(body.reference_doctype.clone());
    let reference_name: Option<String> = None;
    let mut chunk_payloads = Vec::with_capacity(chunks.len());
    for (index, chunk) in chunks.iter().enumerate() {
        let chunk_name = format!("FKC-{}", Uuid::new_v4().simple());
        let hash = sha256_hex(chunk);
        sqlx::query(
            "INSERT INTO doc_flow_knowledge_chunk \
                (name, idx, knowledge_base, source, chunk_index, reference_doctype, \
                 reference_name, content, content_hash, owner, modified_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)",
        )
        .bind(&chunk_name)
        .bind(index as i32 + 1)
        .bind(&kb_name)
        .bind(&source_name)
        .bind(index as i64)
        .bind(&reference_doctype)
        .bind(&reference_name)
        .bind(chunk)
        .bind(&hash)
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
        chunk_payloads.push(json!({
            "name": chunk_name,
            "chunk_index": index,
            "content_hash": hash,
            "content": chunk,
        }));
    }
    sqlx::query(
        "UPDATE doc_flow_knowledge_source SET \
            status = 'Completed', chunk_count = $2, last_synced_at = NOW(), error_log = NULL, \
            modified = NOW(), modified_by = $3 \
         WHERE name = $1",
    )
    .bind(&source_name)
    .bind(chunks.len() as i64)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(json!({
        "knowledge_base": kb_name,
        "source": source_name,
        "title": title,
        "source_type": source_type,
        "status": "Completed",
        "chunk_count": chunks.len(),
        "chunks": chunk_payloads,
    }))
}

async fn ingest_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        ingest_knowledge_base(&state, &principal, None, body).await?,
    ))
}

async fn ingest_path_endpoint(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        ingest_knowledge_base(&state, &principal, Some(&name), body).await?,
    ))
}

#[derive(Debug, Default, Deserialize)]
struct SearchQuery {
    q: Option<String>,
    query: Option<String>,
    knowledge_base: Option<String>,
    limit: Option<usize>,
}

async fn search_chunks(
    state: &AppState,
    principal: &AuthPrincipal,
    knowledge_base: Option<&str>,
    query: &str,
    limit: usize,
) -> Result<Vec<Value>, ServerError> {
    ensure_policy(
        state,
        principal,
        "flow_knowledge_base",
        PermissionAction::Read,
    )
    .await?;
    ensure_policy(
        state,
        principal,
        "flow_knowledge_chunk",
        PermissionAction::Read,
    )
    .await?;
    let terms: Vec<String> = query
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .map(str::to_owned)
        .filter(|term| term.chars().count() >= 2)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT c.name, c.knowledge_base, c.source, c.chunk_index, c.content, \
                c.reference_doctype, c.reference_name, COALESCE(s.title, '') AS source_title \
         FROM doc_flow_knowledge_chunk c \
         JOIN doc_flow_knowledge_source s ON s.name = c.source \
         JOIN doc_flow_knowledge_base b ON b.name = c.knowledge_base \
         WHERE COALESCE(b.enabled, TRUE) = TRUE \
           AND ($1::text IS NULL OR $1 = '' OR c.knowledge_base = $1) \
         ORDER BY c.knowledge_base, c.source, c.chunk_index LIMIT 5000",
    )
    .bind(knowledge_base)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    let sys_rows = sqlx::query(
        "SELECT entry_id, category, title, body, source_ref FROM sys_knowledge_entry \
         WHERE ($1 = '' OR title ILIKE '%' || $1 || '%' OR body ILIKE '%' || $1 || '%') \
         ORDER BY entry_id LIMIT 20",
    )
    .bind(query.trim())
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut matches: Vec<(u64, Value)> = Vec::new();
    for row in rows {
        let content: String = row.try_get("content")?;
        let source_title: String = row.try_get("source_title")?;
        let lower_content = content.to_lowercase();
        let lower_title = source_title.to_lowercase();
        let mut score = 0u64;
        if terms.is_empty() {
            score = 1;
        } else {
            for term in &terms {
                let occurrences = lower_content.matches(term).count() as u64;
                if occurrences > 0 {
                    score += 100 + occurrences * 5;
                }
                if lower_title.contains(term) {
                    score += 30;
                }
            }
        }
        if score == 0 {
            continue;
        }
        let knowledge_base: String = row.try_get("knowledge_base")?;
        let source: String = row.try_get("source")?;
        let chunk_index: i64 = row.try_get("chunk_index")?;
        let snippet: String = content.chars().take(500).collect();
        matches.push((
            score,
            json!({
                "kind": "knowledge_chunk",
                "knowledge_base": knowledge_base,
                "source": source,
                "source_title": source_title,
                "chunk_name": row.try_get::<String, _>("name")?,
                "chunk_index": chunk_index,
                "reference_doctype": row.try_get::<Option<String>, _>("reference_doctype")?,
                "reference_name": row.try_get::<Option<String>, _>("reference_name")?,
                "snippet": snippet,
                "content": content,
                "score": score,
                "citation": format!("{knowledge_base}/{source}#{chunk_index}"),
            }),
        ));
    }
    for row in sys_rows {
        let title: String = row
            .try_get::<Option<String>, _>("title")?
            .unwrap_or_default();
        let body: String = row
            .try_get::<Option<String>, _>("body")?
            .unwrap_or_default();
        let lower = format!("{title} {body}").to_lowercase();
        let matched = terms.is_empty() || terms.iter().any(|term| lower.contains(term));
        if !matched {
            continue;
        }
        let entry_id: String = row.try_get("entry_id")?;
        matches.push((
            80,
            json!({
                "kind": "sys_knowledge",
                "knowledge_base": Value::Null,
                "source": Value::Null,
                "source_title": title,
                "chunk_name": entry_id,
                "chunk_index": 0,
                "snippet": body.chars().take(500).collect::<String>(),
                "content": body,
                "score": 80,
                "citation": format!("sys_knowledge:{entry_id}"),
            }),
        ));
    }
    matches.sort_by(|a, b| {
        b.0.cmp(&a.0).then_with(|| {
            a.1.get("citation")
                .and_then(Value::as_str)
                .cmp(&b.1.get("citation").and_then(Value::as_str))
        })
    });
    let limit = limit.clamp(1, 100);
    Ok(matches
        .into_iter()
        .take(limit)
        .map(|(_, value)| value)
        .collect())
}

#[allow(clippy::too_many_arguments)]
pub async fn search_knowledge(
    state: &AppState,
    principal: &AuthPrincipal,
    knowledge_base: Option<&str>,
    query: &str,
    limit: usize,
) -> Result<Value, ServerError> {
    let matches = search_chunks(state, principal, knowledge_base, query, limit).await?;
    let total = matches.len();
    Ok(json!({
        "query": query,
        "knowledge_base": knowledge_base,
        "matches": matches,
        "total": total,
        "status": "phase_3_knowledge_base",
    }))
}

async fn search_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, ServerError> {
    let text = nonempty(query.q)
        .or_else(|| nonempty(query.query))
        .unwrap_or_default();
    let limit = query.limit.unwrap_or(10);
    Ok(Json(
        search_knowledge(
            &state,
            &principal,
            query.knowledge_base.as_deref(),
            &text,
            limit,
        )
        .await?,
    ))
}

#[derive(Debug, Default, Deserialize)]
struct RetrieveRequest {
    #[serde(default)]
    query: Option<String>,
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

async fn retrieve_path_endpoint(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<RetrieveRequest>,
) -> Result<Json<Value>, ServerError> {
    let query = nonempty(body.query)
        .or_else(|| nonempty(body.q))
        .unwrap_or_default();
    let limit = body.limit.unwrap_or(10);
    Ok(Json(
        search_knowledge(&state, &principal, Some(&name), &query, limit).await?,
    ))
}

async fn list_knowledge_bases(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "flow_knowledge_base",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT b.name, b.title, b.enabled, b.description, \
                (SELECT COUNT(*) FROM doc_flow_knowledge_source s WHERE s.knowledge_base = b.name) AS sources, \
                (SELECT COUNT(*) FROM doc_flow_knowledge_chunk c WHERE c.knowledge_base = b.name) AS chunks \
         FROM doc_flow_knowledge_base b ORDER BY b.title, b.name",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "title": row.try_get::<Option<String>, _>("title").ok().flatten(),
                "enabled": row.try_get::<bool, _>("enabled").ok(),
                "description": row.try_get::<Option<String>, _>("description").ok().flatten(),
                "sources": row.try_get::<i64, _>("sources").ok(),
                "chunks": row.try_get::<i64, _>("chunks").ok(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({"items": items, "total": total})))
}

async fn list_knowledge_sources(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "flow_knowledge_source",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, title, source_type, status, chunk_count, last_synced_at \
         FROM doc_flow_knowledge_source WHERE knowledge_base = $1 ORDER BY title, name",
    )
    .bind(&name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "title": row.try_get::<Option<String>, _>("title").ok().flatten(),
                "source_type": row.try_get::<Option<String>, _>("source_type").ok().flatten(),
                "status": row.try_get::<Option<String>, _>("status").ok().flatten(),
                "chunk_count": row.try_get::<Option<i32>, _>("chunk_count").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(
        json!({"knowledge_base": name, "items": items, "total": total}),
    ))
}

/// Provider bridge for knowledge actions.
pub async fn call_domain_action(
    state: &AppState,
    principal: &AuthPrincipal,
    method: &str,
    args: Value,
) -> Result<Value, ServerError> {
    match method {
        "ingest_knowledge_base" | "sync_knowledge_source" => {
            let kb = value_string(args.get("knowledge_base"));
            ingest_knowledge_base(state, principal, kb.as_deref(), args).await
        }
        "search_knowledge_base" | "retrieve_knowledge_base" => {
            let query = value_string(args.get("query"))
                .or_else(|| value_string(args.get("q")))
                .unwrap_or_default();
            let kb = value_string(args.get("knowledge_base"));
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(10) as usize;
            search_knowledge(state, principal, kb.as_deref(), &query, limit).await
        }
        other => Err(validation(format!(
            "aksi pengetahuan '{other}' tidak dikenal"
        ))),
    }
}
