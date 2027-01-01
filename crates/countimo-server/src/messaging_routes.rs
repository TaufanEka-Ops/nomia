//! Email SMTP queue/flush, Notification processing, and Webhook dispatch (Tahap 3-G).

use std::collections::BTreeMap;
use std::time::Duration;

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use chrono::{DateTime, Utc};
use countimo_metadata::{EvalContext, ExprKind, MetadataRegistry, SafeExpr};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::authz;
use crate::lifecycle::ensure_policy;
use countimo_metadata::FieldType;
use countimo_rbac::{PURPOSE_DOC_PASSWORD, PURPOSE_WEBHOOK_SECRET, RlsCompiler, SecretCipher};

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/email/queue", get(list_email_queue))
        .route(
            "/api/v1/email/queue/flush",
            post(flush_email_queue_endpoint),
        )
        .route("/api/v1/email/queue/pending", get(list_pending_email))
        .route(
            "/api/v1/email/queue/{name}/send",
            post(send_email_queue_item),
        )
        .route(
            "/api/v1/notifications/process",
            post(process_notifications_endpoint),
        )
        .route(
            "/api/v1/notifications/{name}/trigger",
            post(trigger_notification_endpoint),
        )
        .route("/api/v1/notifications/logs", get(list_notification_logs))
        .route("/api/v1/webhooks/trigger", post(trigger_webhooks_endpoint))
        .route("/api/v1/webhooks/{name}/test", post(test_webhook_endpoint))
        .route("/api/v1/webhooks/logs", get(list_webhook_logs))
}

// ---------------------------------------------------------------------------
// Email queue + SMTP
// ---------------------------------------------------------------------------

struct SmtpConfig {
    host: String,
    port: u16,
    from: String,
    username: Option<String>,
    password: Option<String>,
    no_auth: bool,
}

fn extract_email_address(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(start) = trimmed.find('<')
        && let Some(end) = trimmed[start + 1..].find('>')
    {
        return trimmed[start + 1..start + 1 + end].trim().to_owned();
    }
    trimmed.to_owned()
}

async fn resolve_smtp_config(
    conn: &mut PgConnection,
    email_account: Option<&str>,
    sender: Option<&str>,
) -> Result<SmtpConfig, ServerError> {
    let account_row = if let Some(name) = email_account.map(str::trim).filter(|n| !n.is_empty()) {
        sqlx::query(
            "SELECT email_id, smtp_server, smtp_port, login_id, password, \
                    no_smtp_authentication, use_ssl_for_outgoing, use_tls \
             FROM doc_email_account WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(&mut *conn)
        .await?
    } else {
        sqlx::query(
            "SELECT email_id, smtp_server, smtp_port, login_id, password, \
                    no_smtp_authentication, use_ssl_for_outgoing, use_tls \
             FROM doc_email_account \
             WHERE COALESCE(default_outgoing, FALSE) = TRUE OR COALESCE(enable_outgoing, FALSE) = TRUE \
             ORDER BY COALESCE(default_outgoing, FALSE) DESC, name LIMIT 1",
        )
        .fetch_optional(&mut *conn)
        .await?
    };
    let env_host = std::env::var("COUNTIMO_SMTP_HOST")
        .ok()
        .and_then(|value| nonempty(Some(value)));
    let env_port = std::env::var("COUNTIMO_SMTP_PORT")
        .ok()
        .and_then(|value| value.trim().parse::<u16>().ok());
    let env_from = std::env::var("COUNTIMO_SMTP_FROM")
        .ok()
        .and_then(|value| nonempty(Some(value)));
    let env_user = std::env::var("COUNTIMO_SMTP_USER")
        .ok()
        .and_then(|value| nonempty(Some(value)));
    let env_password = std::env::var("COUNTIMO_SMTP_PASSWORD")
        .ok()
        .and_then(|value| nonempty(Some(value)));
    let env_no_auth = std::env::var("COUNTIMO_SMTP_NO_AUTH")
        .ok()
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let mut host: Option<String> = None;
    let mut port_raw: Option<String> = None;
    let mut from: Option<String> = None;
    let mut username: Option<String> = None;
    let mut password: Option<String> = None;
    let mut no_auth = env_no_auth;
    if let Some(row) = account_row {
        host = nonempty(row.try_get("smtp_server")?);
        port_raw = nonempty(row.try_get("smtp_port")?);
        from = nonempty(row.try_get("email_id")?);
        username = nonempty(row.try_get("login_id")?).or_else(|| from.clone());
        let password_bytes: Option<Vec<u8>> = row.try_get("password")?;
        if let Some(bytes) = password_bytes {
            let cipher = SecretCipher::from_env_checked()?;
            let plain = cipher.decrypt_bytes_or_legacy(PURPOSE_DOC_PASSWORD, &bytes)?;
            password = Some(
                String::from_utf8(plain.to_vec())
                    .map_err(|_| validation("password SMTP tersimpan bukan UTF-8 valid"))?,
            );
        }
        no_auth = no_auth
            || row
                .try_get::<bool, _>("no_smtp_authentication")
                .unwrap_or(false);
        let use_ssl = row
            .try_get::<bool, _>("use_ssl_for_outgoing")
            .unwrap_or(false);
        let use_tls = row.try_get::<bool, _>("use_tls").unwrap_or(false);
        if use_ssl || use_tls {
            return Err(validation(
                "SMTP SSL/TLS langsung belum didukung; gunakan relay lokal/STARTTLS server",
            ));
        }
    }
    let host = host.or(env_host).ok_or_else(|| {
        validation("server SMTP belum dikonfigurasi (doc_email_account atau COUNTIMO_SMTP_HOST)")
    })?;
    let port = port_raw
        .and_then(|value| value.parse::<u16>().ok())
        .or(env_port)
        .unwrap_or(25);
    let from = nonempty(sender.map(str::to_owned))
        .or(from)
        .or(env_from)
        .ok_or_else(|| validation("alamat pengirim email wajib diisi"))?;
    username = username.or(env_user);
    password = password.or(env_password);
    if no_auth {
        username = None;
        password = None;
    }
    Ok(SmtpConfig {
        host,
        port,
        from: extract_email_address(&from),
        username,
        password,
        no_auth,
    })
}

async fn read_smtp_response(
    reader: &mut BufReader<tokio::net::tcp::OwnedReadHalf>,
) -> Result<(u16, String), String> {
    let mut full = String::new();
    loop {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .await
            .map_err(|err| format!("gagal membaca respons SMTP: {err}"))?;
        if n == 0 {
            return Err("koneksi SMTP ditutup sebelum respons lengkap".to_owned());
        }
        full.push_str(&line);
        let bytes = line.as_bytes();
        if bytes.len() < 4 || bytes[3] == b' ' {
            let code = line
                .get(..3)
                .and_then(|s| s.parse::<u16>().ok())
                .ok_or_else(|| format!("respons SMTP tidak valid: {line:?}"))?;
            return Ok((code, full));
        }
    }
}

async fn write_smtp_line(
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    line: &str,
) -> Result<(), String> {
    writer
        .write_all(format!("{line}\r\n").as_bytes())
        .await
        .map_err(|err| format!("gagal menulis SMTP: {err}"))
}

fn reject_smtp_crlf(value: &str, field_name: &str) -> Result<(), String> {
    if value.contains('\r') || value.contains('\n') || value.contains('\0') {
        return Err(format!(
            "karakter baris baru/kontrol terlarang terdeteksi pada kolom SMTP '{field_name}'"
        ));
    }
    Ok(())
}

async fn send_smtp_message(
    config: &SmtpConfig,
    recipients: &[String],
    subject: &str,
    body: &str,
    raw_html: bool,
) -> Result<(), String> {
    reject_smtp_crlf(&config.from, "from")?;
    reject_smtp_crlf(subject, "subject")?;
    for recipient in recipients {
        reject_smtp_crlf(recipient, "recipient")?;
    }
    let allow_internal_smtp = std::env::var("COUNTIMO_ALLOW_INTERNAL_SMTP")
        .ok()
        .is_some_and(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"))
        || crate::net_guard::allow_loopback_outbound();
    if !allow_internal_smtp {
        crate::net_guard::validate_outbound_url(
            &format!("http://{}:{}", config.host, config.port),
            false,
        )
        .await
        .map_err(|e| format!("host SMTP ditolak oleh anti-SSRF: {e}"))?;
    }
    let operation = async {
        let stream = tokio::net::TcpStream::connect((config.host.as_str(), config.port))
            .await
            .map_err(|err| {
                format!(
                    "gagal terhubung SMTP {}:{}: {err}",
                    config.host, config.port
                )
            })?;
        let (read_half, mut writer) = stream.into_split();
        let mut reader = BufReader::new(read_half);
        let (code, greeting) = read_smtp_response(&mut reader).await?;
        if code != 220 {
            return Err(format!("SMTP menolak koneksi ({code}): {greeting}"));
        }
        write_smtp_line(&mut writer, "EHLO localhost").await?;
        let (code, response) = read_smtp_response(&mut reader).await?;
        if code != 250 {
            write_smtp_line(&mut writer, "HELO localhost").await?;
            let (helo_code, helo_resp) = read_smtp_response(&mut reader).await?;
            if helo_code != 250 {
                return Err(format!("EHLO/HELO gagal ({helo_code}): {helo_resp}"));
            }
        } else {
            let _ = response;
        }
        if !config.no_auth
            && let Some(username) = config.username.as_deref()
        {
            write_smtp_line(&mut writer, "AUTH LOGIN").await?;
            let (code, resp) = read_smtp_response(&mut reader).await?;
            if code != 334 {
                return Err(format!("AUTH LOGIN ditolak ({code}): {resp}"));
            }
            write_smtp_line(&mut writer, &BASE64.encode(username.as_bytes())).await?;
            let (code, resp) = read_smtp_response(&mut reader).await?;
            if code != 334 {
                return Err(format!("username SMTP ditolak ({code}): {resp}"));
            }
            let password = config.password.as_deref().unwrap_or("");
            write_smtp_line(&mut writer, &BASE64.encode(password.as_bytes())).await?;
            let (code, resp) = read_smtp_response(&mut reader).await?;
            if code != 235 {
                return Err(format!("autentikasi SMTP gagal ({code}): {resp}"));
            }
        }
        write_smtp_line(&mut writer, &format!("MAIL FROM:<{}>", config.from)).await?;
        let (code, resp) = read_smtp_response(&mut reader).await?;
        if code != 250 {
            return Err(format!("MAIL FROM ditolak ({code}): {resp}"));
        }
        for recipient in recipients {
            let address = extract_email_address(recipient);
            if address.is_empty() {
                continue;
            }
            write_smtp_line(&mut writer, &format!("RCPT TO:<{address}>")).await?;
            let (code, resp) = read_smtp_response(&mut reader).await?;
            if code != 250 && code != 251 {
                return Err(format!("RCPT TO <{address}> ditolak ({code}): {resp}"));
            }
        }
        write_smtp_line(&mut writer, "DATA").await?;
        let (code, resp) = read_smtp_response(&mut reader).await?;
        if code != 354 {
            return Err(format!("DATA ditolak ({code}): {resp}"));
        }
        let content_type = if raw_html {
            "text/html; charset=UTF-8"
        } else {
            "text/plain; charset=UTF-8"
        };
        let to_header = recipients
            .iter()
            .map(|value| extract_email_address(value))
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let message = format!(
            "From: {}\r\nTo: {}\r\nSubject: {}\r\nMIME-Version: 1.0\r\nContent-Type: {}\r\n\r\n{}",
            config.from, to_header, subject, content_type, body
        );
        let mut stuffed = String::with_capacity(message.len() + 16);
        for line in message.split("\r\n") {
            if line.starts_with('.') {
                stuffed.push('.');
            }
            stuffed.push_str(line);
            stuffed.push_str("\r\n");
        }
        writer
            .write_all(stuffed.as_bytes())
            .await
            .map_err(|err| format!("gagal menulis isi email: {err}"))?;
        writer
            .write_all(b".\r\n")
            .await
            .map_err(|err| format!("gagal menutup DATA email: {err}"))?;
        let (code, resp) = read_smtp_response(&mut reader).await?;
        if code != 250 {
            return Err(format!("email ditolak server ({code}): {resp}"));
        }
        let _ = write_smtp_line(&mut writer, "QUIT").await;
        let _ = read_smtp_response(&mut reader).await;
        Ok::<(), String>(())
    };
    match tokio::time::timeout(Duration::from_secs(15), operation).await {
        Ok(result) => result,
        Err(_) => Err("pengiriman SMTP melebihi batas waktu 15 detik".to_owned()),
    }
}

struct QueueRow {
    sender: Option<String>,
    message: Option<String>,
    raw_html: bool,
    email_account: Option<String>,
    retry: i64,
}

async fn load_queue_row(conn: &mut PgConnection, name: &str) -> Result<QueueRow, ServerError> {
    let row = sqlx::query(
        "SELECT name, sender, message, raw_html, email_account, retry \
         FROM doc_email_queue WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Email Queue '{name}' tidak ditemukan")))?;
    Ok(QueueRow {
        sender: row.try_get("sender")?,
        message: row.try_get("message")?,
        raw_html: row.try_get::<bool, _>("raw_html").unwrap_or(false),
        email_account: row.try_get("email_account")?,
        retry: row.try_get::<Option<i64>, _>("retry")?.unwrap_or(0),
    })
}

async fn send_queue_item(conn: &mut PgConnection, name: &str) -> Result<(), ServerError> {
    let queue = load_queue_row(&mut *conn, name).await?;
    let recipient_rows = sqlx::query(
        "SELECT name, recipient, status FROM doc_email_queue_recipient \
         WHERE parent = $1 AND parentfield = 'recipients' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let recipients: Vec<String> = recipient_rows
        .iter()
        .filter_map(|row| row.try_get::<Option<String>, _>("recipient").ok().flatten())
        .filter(|value| !value.trim().is_empty())
        .collect();
    if recipients.is_empty() {
        let message = "Email Queue tidak memiliki penerima";
        sqlx::query(
            "UPDATE doc_email_queue SET status = 'Error', error = $2, retry = retry + 1, \
                    modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .bind(message)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "UPDATE doc_email_queue_recipient SET status = 'Not Sent', error = $2 \
             WHERE parent = $1",
        )
        .bind(name)
        .bind(message)
        .execute(&mut *conn)
        .await?;
        return Err(validation(message));
    }
    let config = resolve_smtp_config(
        &mut *conn,
        queue.email_account.as_deref(),
        queue.sender.as_deref(),
    )
    .await;
    let config = match config {
        Ok(config) => config,
        Err(err) => {
            let message = err.to_string();
            sqlx::query(
                "UPDATE doc_email_queue SET status = 'Error', error = $2, \
                        retry = retry + 1, modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .bind(&message)
            .execute(&mut *conn)
            .await?;
            return Err(err);
        }
    };
    let subject = format!("Nomia Notification - {name}");
    let body = queue.message.unwrap_or_default();
    match send_smtp_message(&config, &recipients, &subject, &body, queue.raw_html).await {
        Ok(()) => {
            sqlx::query(
                "UPDATE doc_email_queue SET status = 'Sent', error = NULL, \
                        message_id = COALESCE(message_id, $2), modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .bind(format!("<{}@{}>", Uuid::new_v4().simple(), config.host))
            .execute(&mut *conn)
            .await?;
            sqlx::query(
                "UPDATE doc_email_queue_recipient SET status = 'Sent', error = NULL \
                 WHERE parent = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            Ok(())
        }
        Err(error) => {
            sqlx::query(
                "UPDATE doc_email_queue SET status = 'Error', error = $2, \
                        retry = COALESCE(retry, 0) + 1, modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .bind(&error)
            .execute(&mut *conn)
            .await?;
            sqlx::query(
                "UPDATE doc_email_queue_recipient SET status = 'Not Sent', error = $2 \
                 WHERE parent = $1",
            )
            .bind(name)
            .bind(&error)
            .execute(&mut *conn)
            .await?;
            let _ = queue.retry;
            Err(validation(error))
        }
    }
}

pub(crate) async fn flush_email_queue_on_conn(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<(u64, u64), ServerError> {
    let rows = sqlx::query(
        "SELECT name FROM doc_email_queue \
         WHERE status IN ('Not Sent', 'Sending', 'Error', 'Partially Sent') \
           AND (send_after IS NULL OR send_after <= $1) \
           AND COALESCE(retry, 0) < 5 \
         ORDER BY priority DESC NULLS LAST, creation \
         LIMIT 100 FOR UPDATE SKIP LOCKED",
    )
    .bind(now)
    .fetch_all(&mut *conn)
    .await?;
    let mut sent = 0u64;
    let mut failed = 0u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        match send_queue_item(&mut *conn, &name).await {
            Ok(()) => sent += 1,
            Err(_) => failed += 1,
        }
    }
    Ok((sent, failed))
}

async fn list_email_queue(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "email_queue", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, sender, status, error, reference_doctype, reference_name, \
                send_after, priority, retry, creation \
         FROM doc_email_queue ORDER BY creation DESC LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "sender": row.try_get::<Option<String>, _>("sender").ok().flatten(),
                "status": row.try_get::<Option<String>, _>("status").ok().flatten(),
                "error": row.try_get::<Option<String>, _>("error").ok().flatten(),
                "reference_doctype": row.try_get::<Option<String>, _>("reference_doctype").ok().flatten(),
                "reference_name": row.try_get::<Option<String>, _>("reference_name").ok().flatten(),
                "priority": row.try_get::<Option<i64>, _>("priority").ok().flatten(),
                "retry": row.try_get::<Option<i64>, _>("retry").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn list_pending_email(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "email_queue", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, sender, status, send_after, priority, retry \
         FROM doc_email_queue \
         WHERE status IN ('Not Sent', 'Sending', 'Error', 'Partially Sent') \
         ORDER BY priority DESC NULLS LAST, creation LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "status": row.try_get::<Option<String>, _>("status").ok().flatten(),
                "retry": row.try_get::<Option<i64>, _>("retry").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn flush_email_queue_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "email_queue", PermissionAction::Write).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let (sent, failed) = flush_email_queue_on_conn(tx.tx_mut(), Utc::now()).await?;
    tx.commit().await?;
    Ok(Json(json!({ "sent": sent, "failed": failed })))
}

async fn send_email_queue_item(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "email_queue", PermissionAction::Write).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    send_queue_item(tx.tx_mut(), &name).await?;
    tx.commit().await?;
    Ok(Json(json!({ "name": name, "status": "Sent" })))
}

// ---------------------------------------------------------------------------
// Notification
// ---------------------------------------------------------------------------

fn slug_from_doctype(doctype: &str, registry: Option<&MetadataRegistry>) -> Option<String> {
    if let Some(spec) = registry.and_then(|reg| reg.get_by_name(doctype)) {
        return Some(spec.slug.clone());
    }
    let slug = doctype
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>();
    if slug.is_empty() { None } else { Some(slug) }
}

async fn load_doc_json_rows(
    conn: &mut PgConnection,
    table: &str,
) -> Result<Vec<Value>, ServerError> {
    let rows = sqlx::query(&format!(
        "SELECT row_to_json(t)::text AS doc_json FROM \
         (SELECT * FROM \"{table}\" WHERE COALESCE(docstatus, 0) < 2 \
          ORDER BY name LIMIT 200) t"
    ))
    .fetch_all(&mut *conn)
    .await?;
    let mut docs = Vec::with_capacity(rows.len());
    for row in rows {
        let text: String = row.try_get("doc_json")?;
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            docs.push(value);
        }
    }
    Ok(docs)
}

async fn resolve_notification_recipients(
    conn: &mut PgConnection,
    notification: &str,
    doc: &Value,
) -> Result<Vec<String>, ServerError> {
    let rows = sqlx::query(
        "SELECT receiver_by_document_field, receiver_by_role, cc, bcc \
         FROM doc_notification_recipient \
         WHERE parent = $1 AND parentfield = 'recipients' ORDER BY idx, name",
    )
    .bind(notification)
    .fetch_all(&mut *conn)
    .await?;
    let mut recipients = Vec::new();
    for row in rows {
        if let Some(field) = nonempty(row.try_get("receiver_by_document_field")?)
            && let Some(value) = doc.get(&field).and_then(Value::as_str)
            && !value.trim().is_empty()
        {
            recipients.push(value.trim().to_owned());
        }
        if let Some(role) = nonempty(row.try_get("receiver_by_role")?) {
            let accounts = sqlx::query(
                "SELECT user_id, roles FROM sys_auth_account \
                 WHERE COALESCE(is_active, TRUE) = TRUE ORDER BY user_id",
            )
            .fetch_all(&mut *conn)
            .await?;
            for account in accounts {
                let roles_val: Value = account.try_get("roles")?;
                let has_role = roles_val.as_array().is_some_and(|items| {
                    items
                        .iter()
                        .any(|item| item.as_str().is_some_and(|r| r == role))
                });
                if has_role
                    && let Some(user) = nonempty(account.try_get::<Option<String>, _>("user_id")?)
                {
                    recipients.push(user);
                }
            }
        }
        for field in ["cc", "bcc"] {
            if let Some(value) = nonempty(row.try_get(field)?) {
                for part in value.split([',', ';', '\n']) {
                    let trimmed = part.trim();
                    if !trimmed.is_empty() {
                        recipients.push(trimmed.to_owned());
                    }
                }
            }
        }
    }
    recipients.sort();
    recipients.dedup();
    Ok(recipients)
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn create_notification_log(
    conn: &mut PgConnection,
    notification: &str,
    notification_type: Option<&str>,
    subject: Option<&str>,
    message: Option<&str>,
    doctype: &str,
    doc_name: &str,
    for_user: Option<&str>,
    owner: &str,
) -> Result<String, ServerError> {
    let log_name: String = format!("NL-{}", Uuid::new_v4().simple())
        .chars()
        .take(140)
        .collect();
    sqlx::query(
        "INSERT INTO doc_notification_log \
            (name, type, title, description, document_type, document_name, \
             source_doctype, source_name, app, for_user, from_user, read, subject, \
             email_content, owner, modified_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $5, $6, 'countimo', $7, $8, FALSE, $3, $4, $9, $9)",
    )
    .bind(&log_name)
    .bind(notification_type.unwrap_or(notification))
    .bind(subject.unwrap_or("Notifikasi Nomia"))
    .bind(message.unwrap_or(""))
    .bind(doctype)
    .bind(doc_name)
    .bind(for_user)
    .bind(owner)
    .bind(owner)
    .execute(&mut *conn)
    .await?;
    Ok(log_name)
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn queue_notification_email(
    conn: &mut PgConnection,
    notification: &str,
    sender_email: Option<&str>,
    email_account: Option<&str>,
    _subject: Option<&str>,
    message: Option<&str>,
    doctype: &str,
    doc_name: &str,
    recipients: &[String],
    owner: &str,
) -> Result<String, ServerError> {
    let queue_name: String = format!("EQ-{}", Uuid::new_v4().simple())
        .chars()
        .take(140)
        .collect();
    sqlx::query(
        "INSERT INTO doc_email_queue \
            (name, sender, message, status, reference_doctype, reference_name, \
             email_account, priority, retry, owner, modified_by) \
         VALUES ($1, $2, $3, 'Not Sent', $4, $5, $6, 0, 0, $7, $7)",
    )
    .bind(&queue_name)
    .bind(sender_email)
    .bind(message.unwrap_or(""))
    .bind(doctype)
    .bind(doc_name)
    .bind(email_account)
    .bind(owner)
    .execute(&mut *conn)
    .await?;
    for (idx, recipient) in recipients.iter().enumerate() {
        sqlx::query(
            "INSERT INTO doc_email_queue_recipient \
                (name, parent, parenttype, parentfield, idx, recipient, status, owner, modified_by) \
             VALUES ($1, $2, 'Email Queue', 'recipients', $3, $4, 'Not Sent', $5, $5)",
        )
        .bind(format!("{queue_name}-R{}", idx + 1).chars().take(140).collect::<String>())
        .bind(&queue_name)
        .bind(idx as i32 + 1)
        .bind(recipient)
        .bind(owner)
        .execute(&mut *conn)
        .await?;
    }
    let _ = notification;
    Ok(queue_name)
}

pub(crate) async fn process_notifications_on_conn(
    conn: &mut PgConnection,
    registry: Option<&MetadataRegistry>,
    now: DateTime<Utc>,
) -> Result<(u64, u64), ServerError> {
    let notifications = sqlx::query(
        "SELECT name, enabled, channel, subject, event, document_type, method, \
                date_changed, datetime_changed, days_in_advance, minutes_offset, \
                sender, sender_email, notification_type, condition, filters, message, \
                send_system_notification \
         FROM doc_notification \
         WHERE COALESCE(enabled, TRUE) = TRUE ORDER BY name",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut logs_created = 0u64;
    let mut emails_queued = 0u64;
    let today = now.date_naive();
    for notification in notifications {
        let name: String = notification.try_get("name")?;
        let channel = nonempty(notification.try_get("channel")?)
            .unwrap_or_else(|| "System Notification".to_owned());
        let document_type = match nonempty(notification.try_get("document_type")?) {
            Some(value) => value,
            None => continue,
        };
        let Some(slug) = slug_from_doctype(&document_type, registry) else {
            continue;
        };
        let event = nonempty(notification.try_get("event")?).unwrap_or_else(|| "New".to_owned());
        let subject = nonempty(notification.try_get("subject")?);
        let message = nonempty(notification.try_get("message")?);
        let notification_type = nonempty(notification.try_get("notification_type")?);
        let condition_text = nonempty(notification.try_get("condition")?);
        let filters_text = nonempty(notification.try_get("filters")?);
        let date_changed = nonempty(notification.try_get("date_changed")?);
        let datetime_changed = nonempty(notification.try_get("datetime_changed")?);
        let date_field = date_changed.or(datetime_changed);
        let days_advance = notification
            .try_get::<Option<i64>, _>("days_in_advance")?
            .unwrap_or(0);
        let minutes_offset = notification
            .try_get::<Option<i64>, _>("minutes_offset")?
            .unwrap_or(0);
        let sender_email = nonempty(notification.try_get("sender_email")?);
        let sender_account = nonempty(notification.try_get("sender")?);
        let safe_condition = match condition_text.as_deref() {
            Some(raw) if raw.trim_start().starts_with('{') => {
                serde_json::from_str::<SafeExpr>(raw).ok()
            }
            _ => None,
        };
        let filters: Option<Map<String, Value>> = filters_text
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Map<String, Value>>(raw).ok());
        let table = format!("doc_{slug}");
        let docs = match load_doc_json_rows(&mut *conn, &table).await {
            Ok(docs) => docs,
            Err(_) => continue,
        };
        for doc in docs {
            let doc_name = match doc.get("name").and_then(Value::as_str) {
                Some(name) => name.to_owned(),
                None => continue,
            };
            if let Some(filters) = &filters {
                let all_match = filters
                    .iter()
                    .all(|(key, expected)| doc.get(key).is_some_and(|actual| actual == expected));
                if !all_match {
                    continue;
                }
            }
            if let Some(expr) = &safe_condition {
                let doc_map = match doc.as_object() {
                    Some(map) => map.clone(),
                    None => continue,
                };
                let eval_ctx = EvalContext {
                    doc: &doc_map,
                    parent: None,
                    parent_doctype: None,
                    is_local: false,
                    docstatus: doc_map
                        .get("docstatus")
                        .and_then(Value::as_i64)
                        .unwrap_or(0) as i16,
                    current_user: None,
                };
                if !expr.evaluate(ExprKind::Visibility, &eval_ctx) {
                    continue;
                }
            }
            // Date/datetime based due check.
            if event.contains("Days") || event.contains("Minutes") {
                let Some(field) = date_field.as_deref() else {
                    continue;
                };
                let Some(raw_value) = doc.get(field).and_then(Value::as_str) else {
                    continue;
                };
                let parsed_date = if let Ok(dt) = DateTime::parse_from_rfc3339(raw_value) {
                    dt.with_timezone(&Utc)
                } else if let Ok(dt) =
                    chrono::NaiveDateTime::parse_from_str(raw_value, "%Y-%m-%d %H:%M:%S")
                {
                    dt.and_utc()
                } else if let Ok(date) = chrono::NaiveDate::parse_from_str(raw_value, "%Y-%m-%d") {
                    date.and_hms_opt(0, 0, 0).unwrap().and_utc()
                } else {
                    continue;
                };
                let due = match event.as_str() {
                    "Days Before" => {
                        now >= parsed_date - chrono::Duration::days(days_advance)
                            && now <= parsed_date + chrono::Duration::hours(1)
                    }
                    "Days After" => now >= parsed_date + chrono::Duration::days(days_advance),
                    "Minutes Before" => {
                        now >= parsed_date - chrono::Duration::minutes(minutes_offset)
                            && now <= parsed_date + chrono::Duration::minutes(1)
                    }
                    "Minutes After" => {
                        now >= parsed_date + chrono::Duration::minutes(minutes_offset)
                    }
                    _ => true,
                };
                if !due {
                    continue;
                }
            }
            let already_logged: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM doc_notification_log \
                 WHERE source_doctype = $1 AND source_name = $2 \
                   AND COALESCE(type, '') = COALESCE($3, '') \
                   AND COALESCE(subject, '') = COALESCE($4, ''))",
            )
            .bind(&document_type)
            .bind(&doc_name)
            .bind(&notification_type)
            .bind(&subject)
            .fetch_one(&mut *conn)
            .await?;
            if already_logged {
                continue;
            }
            let recipients = resolve_notification_recipients(&mut *conn, &name, &doc).await?;
            let primary_user = recipients.first().map(String::as_str);
            create_notification_log(
                &mut *conn,
                &name,
                notification_type.as_deref(),
                subject.as_deref(),
                message.as_deref(),
                &document_type,
                &doc_name,
                primary_user,
                "Administrator",
            )
            .await?;
            logs_created += 1;
            if channel == "Email" && !recipients.is_empty() {
                queue_notification_email(
                    &mut *conn,
                    &name,
                    sender_email.as_deref(),
                    sender_account.as_deref(),
                    subject.as_deref(),
                    message.as_deref(),
                    &document_type,
                    &doc_name,
                    &recipients,
                    "Administrator",
                )
                .await?;
                emails_queued += 1;
            }
        }
        sqlx::query(
            "UPDATE doc_notification SET datetime_last_run = $2, modified = NOW() WHERE name = $1",
        )
        .bind(&name)
        .bind(today.and_hms_opt(0, 0, 0).unwrap().and_utc())
        .execute(&mut *conn)
        .await?;
    }
    Ok((logs_created, emails_queued))
}

async fn process_notifications_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "notification", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let (logs_created, emails_queued) =
        process_notifications_on_conn(tx.tx_mut(), Some(&state.registry), Utc::now()).await?;
    tx.commit().await?;
    Ok(Json(json!({
        "logs_created": logs_created,
        "emails_queued": emails_queued,
    })))
}

#[derive(Debug, Default, Deserialize)]
struct TriggerNotificationRequest {
    #[serde(default)]
    document_type: Option<String>,
    #[serde(default)]
    document_name: Option<String>,
}

async fn trigger_notification_endpoint(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<TriggerNotificationRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "notification", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let row = sqlx::query(
        "SELECT channel, subject, document_type, sender, sender_email, notification_type, \
                message \
         FROM doc_notification WHERE name = $1 FOR UPDATE",
    )
    .bind(&name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Notification '{name}' tidak ditemukan")))?;
    let document_type = body
        .document_type
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            row.try_get::<Option<String>, _>("document_type")
                .ok()
                .flatten()
        });
    let document_name = body.document_name.filter(|value| !value.trim().is_empty());
    let (Some(document_type), Some(document_name)) = (document_type, document_name) else {
        return Err(validation(
            "document_type dan document_name wajib diisi untuk memicu Notification",
        ));
    };
    let spec = state
        .registry
        .get_by_name(&document_type)
        .ok_or_else(|| validation(format!("DocType '{document_type}' tidak dikenal")))?;
    let perm =
        authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Read).await?;
    let scopes = authz::load_user_permission_scopes(&state, &principal).await?;
    let table = format!("doc_{}", spec.slug);
    let doc_text: Option<String> = sqlx::query_scalar(&format!(
        "SELECT row_to_json(t)::text FROM (SELECT * FROM \"{table}\" WHERE name = $1) t"
    ))
    .bind(&document_name)
    .fetch_optional(&mut *conn)
    .await?;
    let mut doc: Value = match doc_text {
        Some(text) => serde_json::from_str(&text)
            .map_err(|err| ServerError::Internal(format!("JSON dokumen tidak valid: {err}")))?,
        None => {
            return Err(ServerError::NotFound(format!(
                "dokumen '{document_name}' tidak ditemukan"
            )));
        }
    };
    authz::verify_row_rls_access_on(
        conn,
        &principal,
        spec,
        &document_name,
        perm.if_owner_only,
        &scopes,
        "dokumen ini berada di luar cakupan User Permission / kepemilikan akun Anda",
    )
    .await?;
    if let Some(obj) = doc.as_object_mut() {
        for field in &spec.fields {
            if field.fieldtype == FieldType::Password {
                obj.remove(&field.fieldname);
            }
        }
        RlsCompiler::redact_document_fields(obj, spec, perm.max_readable_permlevel);
    }
    let channel =
        nonempty(row.try_get("channel")?).unwrap_or_else(|| "System Notification".to_owned());
    let subject = nonempty(row.try_get("subject")?);
    let message = nonempty(row.try_get("message")?);
    let notification_type = nonempty(row.try_get("notification_type")?);
    let sender_email = nonempty(row.try_get("sender_email")?);
    let sender_account = nonempty(row.try_get("sender")?);
    let recipients = resolve_notification_recipients(&mut *conn, &name, &doc).await?;
    let log_name = create_notification_log(
        &mut *conn,
        &name,
        notification_type.as_deref(),
        subject.as_deref(),
        message.as_deref(),
        &document_type,
        &document_name,
        recipients.first().map(String::as_str),
        &principal.user_id,
    )
    .await?;
    let mut email_queue = None;
    if channel == "Email" && !recipients.is_empty() {
        email_queue = Some(
            queue_notification_email(
                &mut *conn,
                &name,
                sender_email.as_deref(),
                sender_account.as_deref(),
                subject.as_deref(),
                message.as_deref(),
                &document_type,
                &document_name,
                &recipients,
                &principal.user_id,
            )
            .await?,
        );
    }
    tx.commit().await?;
    Ok(Json(json!({
        "notification": name,
        "log": log_name,
        "email_queue": email_queue,
        "recipients": recipients,
    })))
}

async fn list_notification_logs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "notification_log",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, type, title, document_type, document_name, for_user, read, \
                subject, creation \
         FROM doc_notification_log ORDER BY creation DESC LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "type": row.try_get::<Option<String>, _>("type").ok().flatten(),
                "title": row.try_get::<Option<String>, _>("title").ok().flatten(),
                "document_type": row.try_get::<Option<String>, _>("document_type").ok().flatten(),
                "document_name": row.try_get::<Option<String>, _>("document_name").ok().flatten(),
                "for_user": row.try_get::<Option<String>, _>("for_user").ok().flatten(),
                "read": row.try_get::<bool, _>("read").ok(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

// ---------------------------------------------------------------------------
// Webhook
// ---------------------------------------------------------------------------

fn hmac_sha256_hex(key: &[u8], data: &[u8]) -> String {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        let digest = Sha256::digest(key);
        block[..digest.len()].copy_from_slice(&digest);
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for index in 0..64 {
        ipad[index] ^= block[index];
        opad[index] ^= block[index];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    apply_hex(&outer.finalize())
}

fn apply_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

struct WebhookConfig {
    name: String,
    doctype: Option<String>,
    url: String,
    method: String,
    timeout: u64,
    request_structure: String,
    security: bool,
    secret: Option<Vec<u8>>,
    json_template: Option<String>,
    headers: Vec<(String, String)>,
    data_fields: Vec<(String, String)>,
}

async fn load_webhook_configs(
    conn: &mut PgConnection,
    doctype: &str,
    event: &str,
    only_name: Option<&str>,
) -> Result<Vec<WebhookConfig>, ServerError> {
    let rows = if let Some(name) = only_name {
        sqlx::query(
            "SELECT name, webhook_doctype, webhook_docevent, request_url, request_method, \
                    timeout, request_structure, enable_security, webhook_secret, webhook_json \
             FROM doc_webhook WHERE name = $1",
        )
        .bind(name)
        .fetch_all(&mut *conn)
        .await?
    } else {
        sqlx::query(
            "SELECT name, webhook_doctype, webhook_docevent, request_url, request_method, \
                    timeout, request_structure, enable_security, webhook_secret, webhook_json \
             FROM doc_webhook \
             WHERE COALESCE(enabled, TRUE) = TRUE AND webhook_doctype = $1 \
               AND (webhook_docevent = $2 OR webhook_docevent IS NULL OR webhook_docevent = '') \
             ORDER BY name",
        )
        .bind(doctype)
        .bind(event)
        .fetch_all(&mut *conn)
        .await?
    };
    let mut configs = Vec::with_capacity(rows.len());
    for row in rows {
        let name: String = row.try_get("name")?;
        let headers_rows = sqlx::query(
            "SELECT key, value FROM doc_webhook_header WHERE parent = $1 ORDER BY idx, name",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        let mut headers = Vec::new();
        for header in headers_rows {
            if let (Some(key), Some(value)) = (
                nonempty(header.try_get("key")?),
                nonempty(header.try_get("value")?),
            ) {
                headers.push((key, value));
            }
        }
        let data_rows = sqlx::query(
            "SELECT fieldname, key FROM doc_webhook_data WHERE parent = $1 ORDER BY idx, name",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        let mut data_fields = Vec::new();
        for data in data_rows {
            if let (Some(field), Some(key)) = (
                nonempty(data.try_get("fieldname")?),
                nonempty(data.try_get("key")?),
            ) {
                data_fields.push((field, key));
            }
        }
        let method = nonempty(row.try_get("request_method")?)
            .unwrap_or_else(|| "POST".to_owned())
            .to_ascii_uppercase();
        configs.push(WebhookConfig {
            name,
            doctype: row.try_get("webhook_doctype")?,
            url: nonempty(row.try_get("request_url")?).unwrap_or_default(),
            method,
            timeout: row
                .try_get::<Option<i64>, _>("timeout")?
                .unwrap_or(5)
                .max(1) as u64,
            request_structure: nonempty(row.try_get("request_structure")?)
                .unwrap_or_else(|| "JSON".to_owned()),
            security: row.try_get::<bool, _>("enable_security").unwrap_or(false),
            secret: row.try_get::<Option<Vec<u8>>, _>("webhook_secret")?,
            json_template: nonempty(row.try_get("webhook_json")?),
            headers,
            data_fields,
        });
    }
    Ok(configs)
}

fn build_webhook_payload(config: &WebhookConfig, doc: &Value) -> Value {
    if let Some(template) = &config.json_template
        && let Ok(value) = serde_json::from_str::<Value>(template)
    {
        return value;
    }
    if !config.data_fields.is_empty() {
        let mut map = Map::new();
        for (field, key) in &config.data_fields {
            let value = doc.get(field).cloned().unwrap_or(Value::Null);
            map.insert(key.clone(), value);
        }
        return Value::Object(map);
    }
    doc.clone()
}

async fn deliver_webhook(
    conn: &mut PgConnection,
    config: &WebhookConfig,
    doctype: &str,
    doc_name: &str,
    doc: &Value,
    user: &str,
) -> Result<(), ServerError> {
    if config.url.trim().is_empty() {
        return Err(validation(format!(
            "request_url Webhook '{}' wajib diisi",
            config.name
        )));
    }
    let payload = build_webhook_payload(config, doc);
    let body = if config
        .request_structure
        .eq_ignore_ascii_case("Form URL-Encoded")
    {
        match &payload {
            Value::Object(map) => map
                .iter()
                .map(|(key, value)| {
                    let raw = match value {
                        Value::String(text) => text.clone(),
                        other => other.to_string(),
                    };
                    format!("{key}={raw}")
                })
                .collect::<Vec<_>>()
                .join("&"),
            other => other.to_string(),
        }
    } else {
        serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_owned())
    };
    let mut header_map = BTreeMap::new();
    header_map.insert(
        "Content-Type".to_owned(),
        if config
            .request_structure
            .eq_ignore_ascii_case("Form URL-Encoded")
        {
            "application/x-www-form-urlencoded".to_owned()
        } else {
            "application/json".to_owned()
        },
    );
    for (key, value) in &config.headers {
        header_map.insert(key.clone(), value.clone());
    }
    if config.security {
        let cipher = SecretCipher::from_env_checked()?;
        let secret_raw = config.secret.clone().unwrap_or_default();
        if secret_raw.is_empty() {
            return Err(validation(
                "webhook bertanda tangan HMAC wajib memiliki webhook_secret yang terkonfigurasi",
            ));
        }
        let secret = cipher
            .decrypt_bytes_or_legacy(PURPOSE_WEBHOOK_SECRET, &secret_raw)
            .or_else(|_| cipher.decrypt_bytes_or_legacy(PURPOSE_DOC_PASSWORD, &secret_raw))?;
        let signature = hmac_sha256_hex(&secret, body.as_bytes());
        header_map.insert(
            "X-Countimo-Signature".to_owned(),
            format!("sha256={signature}"),
        );
    }
    let (client, validated_url) = crate::net_guard::build_pinned_http_client(
        &config.url,
        crate::net_guard::allow_loopback_outbound(),
        Duration::from_secs(config.timeout),
    )
    .await?;
    let method = match config.method.as_str() {
        "PUT" => reqwest::Method::PUT,
        "DELETE" => reqwest::Method::DELETE,
        _ => reqwest::Method::POST,
    };
    let mut request = client.request(method, validated_url);
    for (key, value) in &header_map {
        request = request.header(key, value);
    }
    if config.method != "GET" && config.method != "DELETE" {
        request = request.body(body.clone());
    }
    let log_name: String = format!("WHL-{}", Uuid::new_v4().simple())
        .chars()
        .take(140)
        .collect();
    let redacted_headers: BTreeMap<String, String> = header_map
        .iter()
        .map(|(k, v)| {
            let kl = k.to_ascii_lowercase();
            let val = if kl.contains("authorization")
                || kl.contains("secret")
                || kl.contains("signature")
                || kl.contains("cookie")
                || kl.contains("token")
                || kl.contains("api-key")
                || kl.contains("x-api-key")
            {
                "[REDACTED]".to_owned()
            } else {
                v.clone()
            };
            (k.clone(), val)
        })
        .collect();
    let headers_json = serde_json::to_string(&redacted_headers).unwrap_or_else(|_| "{}".to_owned());
    match request.send().await {
        Ok(response) => {
            let status = response.status();
            let bytes = crate::net_guard::read_bounded_bytes(response, 8192)
                .await
                .unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes);
            let response_text: String = text.chars().take(4000).collect();
            sqlx::query(
                "INSERT INTO doc_webhook_request_log \
                    (name, webhook, reference_doctype, reference_document, headers, data, \
                     \"user\", url, response, error, owner, modified_by) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)",
            )
            .bind(&log_name)
            .bind(&config.name)
            .bind(doctype)
            .bind(doc_name)
            .bind(&headers_json)
            .bind(&body)
            .bind(user)
            .bind(&config.url)
            .bind(format!("{} {}", status.as_u16(), response_text))
            .bind(if status.is_success() {
                None::<String>
            } else {
                Some(format!("HTTP {}", status.as_u16()))
            })
            .bind(user)
            .execute(&mut *conn)
            .await?;
        }
        Err(err) => {
            let error = err.to_string();
            sqlx::query(
                "INSERT INTO doc_webhook_request_log \
                    (name, webhook, reference_doctype, reference_document, headers, data, \
                     \"user\", url, response, error, owner, modified_by) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NULL, $9, $10, $10)",
            )
            .bind(&log_name)
            .bind(&config.name)
            .bind(doctype)
            .bind(doc_name)
            .bind(&headers_json)
            .bind(&body)
            .bind(user)
            .bind(&config.url)
            .bind(&error)
            .bind(user)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

pub(crate) async fn dispatch_webhooks_on_conn(
    conn: &mut PgConnection,
    doctype: &str,
    event: &str,
    doc: &Value,
    user: &str,
) -> Result<u64, ServerError> {
    let doc_name = doc
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let configs = load_webhook_configs(&mut *conn, doctype, event, None).await?;
    let mut count = 0u64;
    for config in configs {
        deliver_webhook(&mut *conn, &config, doctype, &doc_name, doc, user).await?;
        count += 1;
    }
    Ok(count)
}

/// Best-effort hook used by CRUD and lifecycle after commit; never fails the caller.
pub async fn emit_document_webhooks(
    state: &AppState,
    principal: &AuthPrincipal,
    doctype: &str,
    event: &str,
    doc: &Value,
) {
    let mut tx = match AuthorizedTx::begin(&state.pool, principal).await {
        Ok(tx) => tx,
        Err(_) => return,
    };
    let _ = dispatch_webhooks_on_conn(tx.tx_mut(), doctype, event, doc, &principal.user_id).await;
    let _ = tx.commit().await;
}

/// Best-effort lifecycle hook: loads the document row and dispatches webhooks for `event`.
pub async fn emit_lifecycle_webhook(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    event: &str,
    name: &str,
) {
    let Some(spec) = state.registry.get(slug) else {
        return;
    };
    let mut tx = match AuthorizedTx::begin(&state.pool, principal).await {
        Ok(tx) => tx,
        Err(_) => return,
    };
    let table = format!("doc_{}", spec.slug);
    let text: Option<String> = sqlx::query_scalar(&format!(
        "SELECT row_to_json(t)::text FROM (SELECT * FROM \"{table}\" WHERE name = $1) t"
    ))
    .bind(name)
    .fetch_optional(&mut **tx.tx_mut())
    .await
    .ok()
    .flatten();
    if let Some(text) = text
        && let Ok(mut doc) = serde_json::from_str::<Value>(&text)
    {
        if let Some(obj) = doc.as_object_mut() {
            for field in &spec.fields {
                if field.fieldtype == countimo_metadata::FieldType::Password {
                    obj.remove(&field.fieldname);
                }
            }
        }
        let _ = dispatch_webhooks_on_conn(tx.tx_mut(), &spec.name, event, &doc, &principal.user_id)
            .await;
    }
    let _ = tx.commit().await;
}

pub(crate) async fn retry_failed_webhooks_on_conn(
    conn: &mut PgConnection,
) -> Result<u64, ServerError> {
    let rows = sqlx::query(
        "SELECT name, webhook FROM doc_webhook_request_log \
         WHERE error IS NOT NULL AND COALESCE(response, '') = '' \
         ORDER BY creation LIMIT 50",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut retried = 0u64;
    for row in rows {
        let log_name: String = row.try_get("name")?;
        let webhook_name: Option<String> = row.try_get("webhook")?;
        if let Some(webhook_name) = webhook_name {
            let configs = load_webhook_configs(&mut *conn, "", "", Some(&webhook_name)).await?;
            if let Some(config) = configs.first() {
                let headers: Option<String> = sqlx::query_scalar(
                    "SELECT headers FROM doc_webhook_request_log WHERE name = $1",
                )
                .bind(&log_name)
                .fetch_optional(&mut *conn)
                .await?
                .flatten();
                let _ = headers;
                let data_text: Option<String> =
                    sqlx::query_scalar("SELECT data FROM doc_webhook_request_log WHERE name = $1")
                        .bind(&log_name)
                        .fetch_optional(&mut *conn)
                        .await?
                        .flatten();
                let data = data_text
                    .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                    .unwrap_or(Value::Null);
                let doctype: Option<String> = sqlx::query_scalar(
                    "SELECT reference_doctype FROM doc_webhook_request_log WHERE name = $1",
                )
                .bind(&log_name)
                .fetch_optional(&mut *conn)
                .await?
                .flatten();
                let doc_name: Option<String> = sqlx::query_scalar(
                    "SELECT reference_document FROM doc_webhook_request_log WHERE name = $1",
                )
                .bind(&log_name)
                .fetch_optional(&mut *conn)
                .await?
                .flatten();
                deliver_webhook(
                    &mut *conn,
                    config,
                    doctype.as_deref().unwrap_or(""),
                    doc_name.as_deref().unwrap_or(""),
                    &data,
                    "Administrator",
                )
                .await?;
                sqlx::query("DELETE FROM doc_webhook_request_log WHERE name = $1")
                    .bind(&log_name)
                    .execute(&mut *conn)
                    .await?;
                retried += 1;
            }
        }
    }
    Ok(retried)
}

#[derive(Debug, Deserialize)]
struct TriggerWebhookRequest {
    doctype: String,
    event: String,
    name: Option<String>,
    #[serde(default)]
    data: Option<Value>,
}

async fn trigger_webhooks_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<TriggerWebhookRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "webhook", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let doc = if let Some(data) = body.data {
        data
    } else {
        let spec = state
            .registry
            .get_by_name(&body.doctype)
            .ok_or_else(|| validation(format!("DocType '{}' tidak dikenal", body.doctype)))?;
        let perm =
            authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Read)
                .await?;
        let scopes = authz::load_user_permission_scopes(&state, &principal).await?;
        let table = format!("doc_{}", spec.slug);
        let name = body
            .name
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| validation("name dokumen wajib diisi untuk memicu webhook"))?;
        let text: Option<String> = sqlx::query_scalar(&format!(
            "SELECT row_to_json(t)::text FROM (SELECT * FROM \"{table}\" WHERE name = $1) t"
        ))
        .bind(&name)
        .fetch_optional(&mut **tx.tx_mut())
        .await?;
        let text =
            text.ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
        authz::verify_row_rls_access(
            tx.tx_mut(),
            &principal,
            spec,
            &name,
            perm.if_owner_only,
            &scopes,
            "dokumen ini berada di luar cakupan User Permission / kepemilikan akun Anda",
        )
        .await?;
        let mut doc: Value = serde_json::from_str(&text)
            .map_err(|err| ServerError::Internal(format!("JSON dokumen tidak valid: {err}")))?;
        if let Some(obj) = doc.as_object_mut() {
            for field in &spec.fields {
                if field.fieldtype == FieldType::Password {
                    obj.remove(&field.fieldname);
                }
            }
            RlsCompiler::redact_document_fields(obj, spec, perm.max_readable_permlevel);
        }
        doc
    };
    let count = dispatch_webhooks_on_conn(
        tx.tx_mut(),
        &body.doctype,
        &body.event,
        &doc,
        &principal.user_id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "dispatched": count })))
}

async fn test_webhook_endpoint(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "webhook", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let configs = load_webhook_configs(tx.tx_mut(), "", "", Some(&name)).await?;
    let config = configs
        .first()
        .ok_or_else(|| ServerError::NotFound(format!("Webhook '{name}' tidak ditemukan")))?;
    let payload = json!({
        "event": "test",
        "webhook": name,
        "message": "Uji webhook Nomia",
        "timestamp": Utc::now().to_rfc3339(),
    });
    let doctype = config
        .doctype
        .clone()
        .unwrap_or_else(|| "Webhook Test".to_owned());
    deliver_webhook(
        tx.tx_mut(),
        config,
        &doctype,
        "test",
        &payload,
        &principal.user_id,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "webhook": name, "status": "sent" })))
}

async fn list_webhook_logs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "webhook_request_log",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, webhook, reference_doctype, reference_document, url, response, \
                error, creation FROM doc_webhook_request_log ORDER BY creation DESC LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "webhook": row.try_get::<Option<String>, _>("webhook").ok().flatten(),
                "reference_doctype": row.try_get::<Option<String>, _>("reference_doctype").ok().flatten(),
                "reference_document": row.try_get::<Option<String>, _>("reference_document").ok().flatten(),
                "response": row.try_get::<Option<String>, _>("response").ok().flatten(),
                "error": row.try_get::<Option<String>, _>("error").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

#[cfg(test)]
mod tests {
    use super::reject_smtp_crlf;

    #[test]
    fn smtp_crlf_injection_is_rejected() {
        assert!(reject_smtp_crlf("user@example.com", "recipient").is_ok());
        assert!(reject_smtp_crlf("Invoice #001", "subject").is_ok());
        assert!(reject_smtp_crlf("user@example.com\r\nBcc: evil@x.test", "recipient").is_err());
        assert!(reject_smtp_crlf("Hi\nInjected: yes", "subject").is_err());
        assert!(reject_smtp_crlf("a\0b", "from").is_err());
    }
}
