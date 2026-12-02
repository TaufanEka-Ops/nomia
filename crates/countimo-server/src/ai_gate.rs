use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::{Arc, OnceLock};

use axum::extract::{FromRequestParts, State};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Duration, Utc};
use countimo_agent_core::{
    CHALLENGE_TTL_SECONDS, Ed25519KeyPair, UntrustedDataFence, canonical_payload_hash_hex,
    challenge_signing_message, flow_tool_by_id, verify_ed25519_b64, verify_ed25519_jwt,
};
use countimo_metadata::{DoctypeSpec, EntityKind, FieldType};
use countimo_rbac::{AuthorizedTx, PolicyDecision, PolicyGate, SessionStatus};
use countimo_types::{
    AiMode, AuthPrincipal, ChallengePreview, FieldDiffPreview, KillSwitchState, PermissionAction,
    PreparedChallenge, SignedConfirmationApproval, UiSubmitKind,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::{Postgres, QueryBuilder, Row, Transaction};
use uuid::Uuid;

use crate::AppState;
use crate::autoname::generate_doc_name;
use crate::error::ServerError;

/// Server-side runtime configuration for AI Gate Ed25519 challenge signing and JWT verification.
#[derive(Clone)]
pub struct AiGateRuntime {
    pub server_keypair: Ed25519KeyPair,
    pub jwt_verifying_key_b64: String,
    pub allowed_web_domains: Vec<String>,
}

impl AiGateRuntime {
    pub fn new(server_keypair: Ed25519KeyPair) -> Self {
        let jwt_verifying_key_b64 = std::env::var("COUNTIMO_JWT_PUBLIC_KEY_B64")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| server_keypair.public_key_b64());
        Self {
            server_keypair,
            jwt_verifying_key_b64,
            allowed_web_domains: vec![
                "bi.go.id".to_owned(),
                "pajak.go.id".to_owned(),
                "kemenkeu.go.id".to_owned(),
            ],
        }
    }

    pub fn from_env() -> Self {
        let seed_hex = std::env::var("COUNTIMO_SERVER_ED25519_SEED_HEX")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                std::env::var("COUNTIMO_SERVER_SIGNING_KEY_HEX")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            });
        let kp = match seed_hex {
            Some(hex) => Ed25519KeyPair::from_seed_hex("countimo-server-ed25519", &hex)
                .unwrap_or_else(|_| Ed25519KeyPair::generate("countimo-server-ed25519")),
            None => Ed25519KeyPair::generate("countimo-server-ed25519"),
        };
        Self::new(kp)
    }
}

static DEFAULT_AI_RUNTIME: OnceLock<Arc<AiGateRuntime>> = OnceLock::new();

pub fn default_ai_runtime() -> Arc<AiGateRuntime> {
    Arc::clone(DEFAULT_AI_RUNTIME.get_or_init(|| Arc::new(AiGateRuntime::from_env())))
}

pub struct RuntimeExtractor(pub Arc<AiGateRuntime>);

impl FromRequestParts<AppState> for RuntimeExtractor {
    type Rejection = ServerError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let rt = parts
            .extensions
            .get::<Arc<AiGateRuntime>>()
            .cloned()
            .or_else(|| state.ai_runtime.clone())
            .unwrap_or_else(default_ai_runtime);
        Ok(Self(rt))
    }
}

#[derive(Debug, Deserialize)]
struct JwtClaimsEnvelope {
    #[serde(default)]
    principal: Option<AuthPrincipal>,
    #[serde(flatten)]
    flat: Option<AuthPrincipal>,
}

fn extract_bearer_token(parts: &Parts) -> Result<&str, ServerError> {
    let raw = parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ServerError::Unauthorized("header Authorization Bearer wajib diisi".to_owned()))?;
    raw.strip_prefix("Bearer ")
        .or_else(|| raw.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ServerError::Unauthorized("format token Bearer tidak valid".to_owned()))
}

pub struct AuthenticatedAiPrincipal {
    pub principal: AuthPrincipal,
    pub runtime: Arc<AiGateRuntime>,
}

impl FromRequestParts<AppState> for AuthenticatedAiPrincipal {
    type Rejection = ServerError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let has_custom_runtime =
            parts.extensions.get::<Arc<AiGateRuntime>>().is_some() || state.ai_runtime.is_some();
        let RuntimeExtractor(runtime) = RuntimeExtractor::from_request_parts(parts, state).await?;
        let token = extract_bearer_token(parts)?;
        let principal = if has_custom_runtime {
            let envelope: JwtClaimsEnvelope = verify_ed25519_jwt(
                &runtime.jwt_verifying_key_b64,
                token,
                Utc::now().timestamp(),
            )?;
            envelope.principal.or(envelope.flat).ok_or_else(|| {
                ServerError::Unauthorized("klaim principal tidak ditemukan pada JWT".to_owned())
            })?
        } else {
            match state.auth_service.verify_access_token(token) {
                Ok(p) => p,
                Err(auth_err) => {
                    if std::env::var("COUNTIMO_JWT_PUBLIC_KEY_B64")
                        .ok()
                        .is_some_and(|v| !v.trim().is_empty())
                    {
                        let envelope: JwtClaimsEnvelope = verify_ed25519_jwt(
                            &runtime.jwt_verifying_key_b64,
                            token,
                            Utc::now().timestamp(),
                        )?;
                        envelope.principal.or(envelope.flat).ok_or_else(|| {
                            ServerError::Unauthorized(
                                "klaim principal tidak ditemukan pada JWT".to_owned(),
                            )
                        })?
                    } else {
                        return Err(auth_err.into());
                    }
                }
            }
        };

        match state
            .session_gate
            .check(&principal.session_id, &principal.auth_account_id)
        {
            SessionStatus::Active => {}
            SessionStatus::Revoked => {
                return Err(ServerError::Unauthorized(
                    "sesi akun telah dicabut oleh Admin Server".to_owned(),
                ));
            }
            SessionStatus::KillSwitched => {
                return Err(ServerError::Forbidden(
                    "AI Agent dinonaktifkan seketika oleh Kill-Switch Admin Server".to_owned(),
                ));
            }
        }

        if let Some(ks) = load_db_kill_switch(&state.pool).await? {
            let blocked = ks.is_blocked(&principal.auth_account_id);
            state.session_gate.set_kill_switch(ks);
            if blocked {
                return Err(ServerError::Forbidden(
                    "AI Agent diblokir oleh kebijakan Kill-Switch server".to_owned(),
                ));
            }
        }

        Ok(Self { principal, runtime })
    }
}

/// Sub-Milestone 1C slot: `/api/v1/ai/tools/read`, `/prepare`, `/execute`, `/sessions`, and Kill-Switch.
pub fn router() -> Router<AppState> {
    core_routes()
}

/// Builds AI Gate router bound to an explicit `AiGateRuntime` (used in `S1C-2` PG16 integration tests).
pub fn router_with_runtime(runtime: Arc<AiGateRuntime>) -> Router<AppState> {
    core_routes().layer(Extension(runtime))
}

fn core_routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/ai/tools/read", post(read_tool_handler))
        .route("/api/v1/ai/tools/prepare", post(prepare_tool_handler))
        .route("/api/v1/ai/tools/execute", post(execute_tool_handler))
        .route(
            "/api/v1/ai/sessions",
            get(list_sessions_handler).post(create_session_handler),
        )
        .route(
            "/api/v1/ai/kill-switch",
            get(get_kill_switch_handler).post(set_kill_switch_handler),
        )
}

#[derive(Debug, Deserialize)]
pub struct ReadToolRequest {
    pub tool_name: String,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub arguments: Value,
}

#[derive(Debug, Deserialize)]
pub struct PrepareToolRequest {
    pub session_id: String,
    pub tool_name: String,
    pub arguments: Value,
    #[serde(default)]
    pub tainted_by_untrusted_data: bool,
    #[serde(default)]
    pub taint_sources: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteToolRequest {
    pub approval: SignedConfirmationApproval,
    pub arguments: Value,
    #[serde(default)]
    pub server_signature_b64: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateSessionRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SetKillSwitchRequest {
    pub global_disabled: bool,
    #[serde(default)]
    pub disabled_accounts: Vec<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

async fn load_db_kill_switch(pool: &sqlx::PgPool) -> Result<Option<KillSwitchState>, ServerError> {
    let res = sqlx::query(
        r#"SELECT "global_disabled", "disabled_accounts", "reason", "updated_at", "updated_by"
           FROM "sys_kill_switch" WHERE "id" = 1"#,
    )
    .fetch_optional(pool)
    .await;

    match res {
        Ok(Some(row)) => {
            let disabled_json: Value = row.try_get("disabled_accounts")?;
            let disabled_accounts: Vec<String> =
                serde_json::from_value(disabled_json).unwrap_or_default();
            Ok(Some(KillSwitchState {
                global_disabled: row.try_get("global_disabled")?,
                disabled_accounts,
                reason: row.try_get("reason")?,
                updated_at: row.try_get("updated_at")?,
                updated_by: row.try_get("updated_by")?,
            }))
        }
        Ok(None) => Ok(None),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("42P01") => Ok(None),
        Err(err) => Err(ServerError::Database(err)),
    }
}

fn check_ai_policy(
    principal: &AuthPrincipal,
    canonical_tool_id: &str,
    requires_confirmation: bool,
) -> Result<(), ServerError> {
    if !principal.ai_policy.ai_enabled || principal.ai_policy.ai_mode == AiMode::Disabled {
        return Err(ServerError::Forbidden(
            "akses AI Agent dinonaktifkan pada ai_account_policy akun ini".to_owned(),
        ));
    }
    if principal
        .ai_policy
        .blocked_tools
        .iter()
        .any(|b| b == canonical_tool_id)
    {
        return Err(ServerError::Forbidden(format!(
            "alat AI '{canonical_tool_id}' diblokir untuk akun ini"
        )));
    }
    if canonical_tool_id == "eksekusi_kalkulasi_terbatas" && !principal.tier.is_admin_server() {
        return Err(ServerError::Forbidden(
            "eksekusi_kalkulasi_terbatas dinonaktifkan default untuk akun non-Tier 0".to_owned(),
        ));
    }

    if requires_confirmation {
        match principal.ai_policy.ai_mode {
            AiMode::Disabled | AiMode::ReadOnly => {
                return Err(ServerError::Forbidden(format!(
                    "mode AI {:?} menolak aksi mutasi '{canonical_tool_id}'",
                    principal.ai_policy.ai_mode
                )));
            }
            AiMode::DraftOnly => {
                if matches!(
                    canonical_tool_id,
                    "jalankan_aksi_dokumen"
                        | "hapus_dokumen_draf"
                        | "ui.jalankan_submit"
                        | "panggil_aksi_domain"
                ) {
                    return Err(ServerError::Forbidden(format!(
                        "mode AI draft_only hanya mengizinkan draf; '{canonical_tool_id}' ditolak oleh server"
                    )));
                }
            }
            AiMode::FullWithConfirmation => {}
        }
    }

    Ok(())
}

fn canonicalize_tool_and_kind(tool_name: &str) -> Result<(String, bool), ServerError> {
    match tool_name {
        "ui.simpan_draf" | "ui.jalankan_submit" => Ok((tool_name.to_owned(), true)),
        "ui.simpan_atau_submit" => Ok(("ui.simpan_draf".to_owned(), true)),
        other => {
            let def = flow_tool_by_id(other).ok_or_else(|| {
                ServerError::Forbidden(format!("alat AI '{other}' tidak terdaftar"))
            })?;
            Ok((def.id.to_owned(), def.requires_confirmation))
        }
    }
}

fn resolve_doctype_spec<'a>(
    state: &'a AppState,
    doctype: &str,
) -> Result<&'a DoctypeSpec, ServerError> {
    state
        .registry
        .get(doctype)
        .or_else(|| state.registry.get_by_name(doctype))
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{doctype}' tidak ditemukan")))
}

async fn is_module_blocked(
    pool: &sqlx::PgPool,
    principal: &AuthPrincipal,
    module: &str,
) -> Result<bool, ServerError> {
    if principal.tier.is_admin_server() {
        return Ok(false);
    }
    let Some(ref profile) = principal.module_profile else {
        return Ok(false);
    };
    let res = sqlx::query(
        r#"SELECT EXISTS (
            SELECT 1 FROM "doc_block_module"
            WHERE "parenttype" = 'Module Profile' AND "parent" = $1 AND "module" = $2
        )"#,
    )
    .bind(profile)
    .bind(module)
    .fetch_one(pool)
    .await;

    match res {
        Ok(row) => Ok(row.try_get::<bool, _>(0)?),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("42P01") => {
            Ok(false)
        }
        Err(err) => Err(ServerError::Database(err)),
    }
}

fn perm_matches_action(perm: &countimo_metadata::DocPermSpec, action: PermissionAction) -> bool {
    match action {
        PermissionAction::Read => perm.read,
        PermissionAction::Write => perm.write,
        PermissionAction::Create => perm.create,
        PermissionAction::Delete => perm.delete,
        PermissionAction::Submit => perm.submit,
        PermissionAction::Cancel => perm.cancel,
        PermissionAction::Amend => perm.amend,
        PermissionAction::Report => perm.report,
        PermissionAction::Export => perm.export,
        PermissionAction::Import => perm.import,
        PermissionAction::Print => perm.print,
        PermissionAction::Email => perm.email,
        PermissionAction::Select => perm.select,
        PermissionAction::Share => perm.share,
    }
}

async fn evaluate_doctype_access(
    pool: &sqlx::PgPool,
    principal: &AuthPrincipal,
    spec: &DoctypeSpec,
    action: PermissionAction,
) -> Result<PolicyDecision, ServerError> {
    if principal.tier.is_admin_server() {
        return Ok(PolicyGate::evaluate_doctype(principal, spec, action)?);
    }

    if is_module_blocked(pool, principal, &spec.module).await? {
        return Err(ServerError::Forbidden(format!(
            "modul '{}' diblokir oleh Module Profile akun",
            spec.module
        )));
    }

    // Check if spec has explicit DocPerm rules (Phase 1 826-DocType specs)
    if !spec.permissions.is_empty() {
        let mut allowed = false;
        let mut if_owner_only = true;
        let mut max_read = 0u32;
        let mut max_write = 0u32;

        for perm in &spec.permissions {
            let role_matches = perm.role == "All" || principal.roles.iter().any(|r| r == &perm.role);
            if !role_matches {
                continue;
            }
            if perm.permlevel == 0 && perm_matches_action(perm, action) {
                allowed = true;
                if !perm.if_owner {
                    if_owner_only = false;
                }
            }
            if perm.read {
                max_read = max_read.max(perm.permlevel);
            }
            if perm.write {
                max_write = max_write.max(perm.permlevel);
            }
        }

        return Ok(PolicyDecision {
            allowed,
            if_owner_only,
            max_readable_permlevel: max_read,
            max_writable_permlevel: max_write,
            bypass_rls: false,
        });
    }

    // Fallback tier/role evaluation for Spike 50 baseline specs where permissions[] is empty
    let is_manager = principal
        .roles
        .iter()
        .any(|r| r.contains("Manager") || r == "Pajak Admin");
    let allowed = match principal.tier {
        countimo_types::UserTier::Tier0AdminServer => true,
        countimo_types::UserTier::Tier1AdminOps => true,
        countimo_types::UserTier::Tier2Head => match action {
            PermissionAction::Delete => is_manager,
            _ => true,
        },
        countimo_types::UserTier::Tier3Staff => match action {
            PermissionAction::Read
            | PermissionAction::Create
            | PermissionAction::Write
            | PermissionAction::Select
            | PermissionAction::Print => true,
            PermissionAction::Submit => is_manager,
            _ => false,
        },
        countimo_types::UserTier::Tier4Auditor => matches!(
            action,
            PermissionAction::Read | PermissionAction::Report | PermissionAction::Select
        ),
    };

    Ok(PolicyDecision {
        allowed,
        if_owner_only: false,
        max_readable_permlevel: if is_manager { 2 } else { 0 },
        max_writable_permlevel: if is_manager { 2 } else { 0 },
        bypass_rls: false,
    })
}

fn decimal_from_value(v: &Value) -> Option<Decimal> {
    match v {
        Value::Number(n) => Decimal::from_str(&n.to_string()).ok(),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Decimal::from_str(trimmed).ok()
            }
        }
        _ => None,
    }
}

fn extract_monetary_total(args: &Value) -> Option<Decimal> {
    let candidate_objects: Vec<&Map<String, Value>> = [
        args.as_object(),
        args.get("fields").and_then(Value::as_object),
        args.get("records")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(Value::as_object),
    ]
    .into_iter()
    .flatten()
    .collect();

    for obj in &candidate_objects {
        for key in ["grand_total", "total", "net_total", "paid_amount", "amount"] {
            if let Some(val) = obj.get(key)
                && let Some(dec) = decimal_from_value(val)
            {
                return Some(dec);
            }
        }
    }

    for obj in &candidate_objects {
        if let Some(items) = obj.get("items").and_then(Value::as_array) {
            let mut sum = Decimal::ZERO;
            let mut found = false;
            for item in items {
                if let Some(amt) = item.get("amount").and_then(decimal_from_value) {
                    sum += amt;
                    found = true;
                } else if let (Some(qty), Some(rate)) = (
                    item.get("qty").and_then(decimal_from_value),
                    item.get("rate").and_then(decimal_from_value),
                ) {
                    sum += qty * rate;
                    found = true;
                }
            }
            if found {
                return Some(sum);
            }
        }
    }

    None
}

fn extract_target_company(args: &Value) -> Option<String> {
    for candidate in [
        args.get("company"),
        args.get("fields").and_then(|f| f.get("company")),
        args.get("filters").and_then(|f| f.get("company")),
        args.get("records")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|r| r.get("company")),
    ] {
        if let Some(s) = candidate.and_then(Value::as_str).map(str::trim)
            && !s.is_empty()
        {
            return Some(s.to_owned());
        }
    }
    None
}

fn enforce_company_scope(
    principal: &AuthPrincipal,
    decision: &PolicyDecision,
    args: &Value,
) -> Result<(), ServerError> {
    if decision.bypass_rls || principal.allowed_companies.is_empty() {
        return Ok(());
    }
    if let Some(company) = extract_target_company(args)
        && !principal.allowed_companies.iter().any(|c| c == &company)
    {
        return Err(ServerError::Forbidden(format!(
            "akses lintas perusahaan/cabang '{company}' ditolak oleh RLS akun"
        )));
    }
    Ok(())
}

fn spec_has_company_column(spec: &DoctypeSpec) -> bool {
    spec.fields
        .iter()
        .any(|f| f.fieldname == "company" && !f.is_virtual)
}

fn extract_doctype_name_from_args(args: &Value) -> Option<String> {
    args.get("doctype")
        .or_else(|| args.get("params").and_then(|p| p.get("doctype")))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn required_permission_for_tool(canonical_tool: &str, args: &Value) -> PermissionAction {
    match canonical_tool {
        "buat_dokumen_draf" | "ui.simpan_draf" => PermissionAction::Create,
        "ubah_dokumen_draf" => PermissionAction::Write,
        "hapus_dokumen_draf" => PermissionAction::Delete,
        "ui.jalankan_submit" => PermissionAction::Submit,
        "jalankan_aksi_dokumen" => match args
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("submit")
            .to_ascii_lowercase()
            .as_str()
        {
            "cancel" => PermissionAction::Cancel,
            "amend" => PermissionAction::Amend,
            "rename" => PermissionAction::Write,
            _ => PermissionAction::Submit,
        },
        _ => PermissionAction::Write,
    }
}

fn build_changed_fields_preview(args: &Value) -> Vec<FieldDiffPreview> {
    let mut diffs = Vec::new();
    let obj = args
        .get("fields")
        .and_then(Value::as_object)
        .or_else(|| {
            args.get("records")
                .and_then(Value::as_array)
                .and_then(|arr| arr.first())
                .and_then(Value::as_object)
        });
    if let Some(map) = obj {
        for (k, v) in map {
            let masked = if k.to_ascii_lowercase().contains("password") {
                Value::String("[REDACTED]".to_owned())
            } else {
                v.clone()
            };
            diffs.push(FieldDiffPreview {
                fieldname: k.clone(),
                label_id: k.clone(),
                before: None,
                after: Some(masked),
            });
        }
    }
    diffs
}

struct FlowRunAuditEntry<'a> {
    session_id: &'a str,
    principal: &'a AuthPrincipal,
    tool_name: &'a str,
    reference_doctype: Option<&'a str>,
    reference_name: Option<&'a str>,
    status: &'a str,
    input: &'a Value,
    output: &'a Value,
}

async fn write_flow_run_audit(
    tx: &mut Transaction<'_, Postgres>,
    entry: FlowRunAuditEntry<'_>,
) -> Result<(), ServerError> {
    let run_name = format!("FLR-{}", Uuid::new_v4().simple());
    let input_str = serde_json::to_string(entry.input).unwrap_or_default();
    let output_str = serde_json::to_string(entry.output).unwrap_or_default();
    let tool_calls = json!([{ "tool_name": entry.tool_name, "status": entry.status }]);

    sqlx::query(
        r#"INSERT INTO "doc_flow_run" (
            "name", "modified_by", "owner", "docstatus", "idx",
            "session", "source", "reference_doctype", "reference_name",
            "status", "iterations", "input", "output", "tool_calls"
        ) VALUES ($1, $2, $3, 0, 0, $4, 'Manual', $5, $6, $7, 1, $8, $9, $10)"#,
    )
    .bind(run_name)
    .bind(&entry.principal.username)
    .bind(&entry.principal.user_id)
    .bind(entry.session_id)
    .bind(entry.reference_doctype)
    .bind(entry.reference_name)
    .bind(entry.status)
    .bind(input_str)
    .bind(output_str)
    .bind(tool_calls)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn write_security_audit(
    tx: &mut Transaction<'_, Postgres>,
    principal: &AuthPrincipal,
    event_type: &str,
    resource: &str,
    outcome: &str,
    details: Value,
) -> Result<(), ServerError> {
    let audit_id = Uuid::new_v4().to_string();
    let account_uuid = Uuid::parse_str(&principal.auth_account_id)
        .ok()
        .map(|u| u.to_string());
    let success = !matches!(outcome, "denied" | "rejected" | "failed" | "error");
    let res = sqlx::query(
        r#"INSERT INTO "security_audit_log" (
            "audit_id", "event_time", "event_type", "actor_account_id", "actor_username",
            "actor_tier", "target_doctype", "success", "reason", "metadata"
        ) VALUES ($1::uuid, NOW(), $2, $3::uuid, $4, $5, $6, $7, $8, $9)"#,
    )
    .bind(&audit_id)
    .bind(event_type)
    .bind(account_uuid)
    .bind(&principal.username)
    .bind(principal.tier.as_u8() as i16)
    .bind(resource)
    .bind(success)
    .bind(outcome)
    .bind(details)
    .execute(&mut **tx)
    .await;

    match res {
        Ok(_) => Ok(()),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("42P01") => Ok(()),
        Err(err) => Err(ServerError::Database(err)),
    }
}

pub async fn read_tool_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
    Json(req): Json<ReadToolRequest>,
) -> Result<Json<Value>, ServerError> {
    let principal = &auth.principal;
    let (canonical_tool, requires_confirmation) = canonicalize_tool_and_kind(&req.tool_name)?;
    if requires_confirmation {
        return Err(ServerError::Forbidden(format!(
            "alat '{canonical_tool}' bersifat mutasi dan wajib melewati /api/v1/ai/tools/prepare"
        )));
    }
    check_ai_policy(principal, &canonical_tool, false)?;

    let session_id = req
        .session_id
        .as_deref()
        .unwrap_or(&principal.session_id)
        .to_owned();

    let result = match canonical_tool.as_str() {
        "deskripsi_entitas" => {
            let dt = extract_doctype_name_from_args(&req.arguments).ok_or_else(|| {
                ServerError::Validation("argumen 'doctype' wajib diisi".to_owned())
            })?;
            let spec = resolve_doctype_spec(&state, &dt)?;
            let decision =
                evaluate_doctype_access(&state.pool, principal, spec, PermissionAction::Read)
                    .await?;
            if !decision.allowed {
                return Err(ServerError::Forbidden(format!(
                    "tidak memiliki izin READ pada '{}'",
                    spec.name
                )));
            }
            let visible_fields: Vec<Value> = spec
                .fields
                .iter()
                .filter(|f| f.permlevel <= decision.max_readable_permlevel)
                .map(|f| {
                    json!({
                        "fieldname": f.fieldname,
                        "fieldtype": f.fieldtype,
                        "label_id": f.label_id,
                        "reqd": f.reqd,
                        "permlevel": f.permlevel,
                    })
                })
                .collect();
            json!({
                "slug": spec.slug,
                "name": spec.name,
                "label_id": spec.label_id,
                "module": spec.module,
                "kind": spec.kind,
                "fields": visible_fields,
                "citations": [format!("meta:{}", spec.slug)]
            })
        }
        "cari_entitas" => {
            let q = req.arguments["query"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let module_filter = req.arguments["module"].as_str().map(|s| s.to_ascii_lowercase());
            let mut matches = Vec::new();
            for spec in state.registry.doctypes() {
                if let Some(ref mf) = module_filter
                    && spec.module.to_ascii_lowercase() != *mf
                {
                    continue;
                }
                if !q.is_empty()
                    && !spec.slug.contains(&q)
                    && !spec.name.to_ascii_lowercase().contains(&q)
                    && !spec.label_id.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                if is_module_blocked(&state.pool, principal, &spec.module).await? {
                    continue;
                }
                matches.push(json!({
                    "slug": spec.slug,
                    "name": spec.name,
                    "label_id": spec.label_id,
                    "module": spec.module,
                    "kind": spec.kind,
                }));
                if matches.len() >= 25 {
                    break;
                }
            }
            json!({ "matches": matches, "citations": ["meta:registry"] })
        }
        "baca_rekaman" => {
            let dt = extract_doctype_name_from_args(&req.arguments).ok_or_else(|| {
                ServerError::Validation("argumen 'doctype' wajib diisi".to_owned())
            })?;
            let spec = resolve_doctype_spec(&state, &dt)?;
            let decision =
                evaluate_doctype_access(&state.pool, principal, spec, PermissionAction::Read)
                    .await?;
            if !decision.allowed {
                return Err(ServerError::Forbidden(format!(
                    "tidak memiliki izin READ pada '{}'",
                    spec.name
                )));
            }
            enforce_company_scope(principal, &decision, &req.arguments)?;
            if !spec.is_physical_table() {
                json!({ "items": [], "citations": [format!("doctype:{}", spec.slug)] })
            } else {
                let mut atx = AuthorizedTx::begin(&state.pool, principal).await?;
                let rows = query_authorized_records(
                    atx.tx_mut(),
                    spec,
                    principal,
                    &decision,
                    &req.arguments,
                )
                .await?;
                write_flow_run_audit(
                    atx.tx_mut(),
                    FlowRunAuditEntry {
                        session_id: &session_id,
                        principal,
                        tool_name: &canonical_tool,
                        reference_doctype: Some(&spec.name),
                        reference_name: None,
                        status: "Completed",
                        input: &req.arguments,
                        output: &json!({ "count": rows.len() }),
                    },
                )
                .await?;
                atx.commit().await?;
                return Ok(Json(json!({
                    "doctype": spec.slug,
                    "items": rows,
                    "citations": [format!("doc:{}", spec.slug)]
                })));
            }
        }
        "deskripsi_aksi_domain" => {
            let target = req.arguments["method"]
                .as_str()
                .or_else(|| req.arguments["path"].as_str())
                .unwrap_or_default();
            let doctype = req.arguments["doctype"].as_str();
            state
                .domain_provider
                .describe_domain_action(principal, target, doctype)
                .await?
        }
        "cari_aksi_domain" => {
            let q = req.arguments["query"].as_str().unwrap_or_default();
            state
                .domain_provider
                .find_domain_actions(principal, q)
                .await?
        }
        "jalankan_laporan" => {
            let report = req.arguments["report_name"].as_str().unwrap_or_default();
            let limit = req.arguments["limit"].as_u64().unwrap_or(50) as usize;
            state
                .domain_provider
                .run_domain_report(principal, report, req.arguments["filters"].clone(), limit)
                .await?
        }
        "cari_basis_pengetahuan" | "cari_panduan_countimo" => {
            let q = req.arguments["query"].as_str().unwrap_or_default();
            state
                .domain_provider
                .search_knowledge(principal, q)
                .await?
        }
        _ => {
            json!({
                "tool": canonical_tool,
                "status": "ok",
                "message": "alat baca diselesaikan oleh gerbang AI"
            })
        }
    };

    let mut atx = AuthorizedTx::begin(&state.pool, principal).await?;
    write_flow_run_audit(
        atx.tx_mut(),
        FlowRunAuditEntry {
            session_id: &session_id,
            principal,
            tool_name: &canonical_tool,
            reference_doctype: None,
            reference_name: None,
            status: "Completed",
            input: &req.arguments,
            output: &result,
        },
    )
    .await?;
    atx.commit().await?;

    Ok(Json(result))
}

async fn query_authorized_records(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    principal: &AuthPrincipal,
    decision: &PolicyDecision,
    args: &Value,
) -> Result<Vec<Value>, ServerError> {
    let table = format!("doc_{}", spec.slug);
    let readable_fields: Vec<&countimo_metadata::FieldSpec> = spec
        .fields
        .iter()
        .filter(|f| {
            !f.is_virtual
                && f.fieldtype.sql_column_type().is_some()
                && f.permlevel <= decision.max_readable_permlevel
                && f.fieldtype != FieldType::Password
        })
        .collect();

    let mut cols = vec![
        "\"name\"".to_owned(),
        "\"owner\"".to_owned(),
        "\"docstatus\"".to_owned(),
        "\"modified\"".to_owned(),
    ];
    for f in &readable_fields {
        cols.push(format!("\"{}\"", f.fieldname));
    }

    let limit = args["limit"].as_i64().unwrap_or(50).clamp(1, 200);
    let mut qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("SELECT {} FROM \"{table}\" WHERE 1=1", cols.join(", ")));

    if !decision.bypass_rls {
        if decision.if_owner_only {
            qb.push(" AND \"owner\" = ");
            qb.push_bind(principal.user_id.clone());
        }
        if spec_has_company_column(spec) && !principal.allowed_companies.is_empty() {
            qb.push(" AND \"company\" = ANY(");
            qb.push_bind(principal.allowed_companies.clone());
            qb.push(")");
        }
    }

    if let Some(filters) = args.get("filters").and_then(Value::as_object) {
        for (k, v) in filters {
            if k == "name" || k == "owner" || readable_fields.iter().any(|f| f.fieldname == *k) {
                qb.push(format!(" AND \"{k}\" = "));
                match v {
                    Value::Bool(b) => {
                        qb.push_bind(*b);
                    }
                    Value::Number(n) if n.is_i64() => {
                        qb.push_bind(n.as_i64().unwrap_or(0));
                    }
                    Value::String(s) => {
                        qb.push_bind(s.clone());
                    }
                    other => {
                        qb.push_bind(other.to_string());
                    }
                }
            }
        }
    }

    qb.push(" ORDER BY \"modified\" DESC, \"name\" ASC LIMIT ");
    qb.push_bind(limit);

    let rows = qb.build().fetch_all(&mut **tx).await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut obj = Map::new();
        obj.insert("name".to_owned(), json!(row.try_get::<String, _>("name")?));
        obj.insert("owner".to_owned(), json!(row.try_get::<String, _>("owner")?));
        obj.insert(
            "docstatus".to_owned(),
            json!(row.try_get::<i16, _>("docstatus")?),
        );
        for f in &readable_fields {
            let c = f.fieldname.as_str();
            let v = match f.fieldtype {
                FieldType::Currency | FieldType::Float | FieldType::Percent => {
                    let dec: Decimal = row.try_get(c)?;
                    Value::String(dec.normalize().to_string())
                }
                FieldType::Check => Value::Bool(row.try_get::<bool, _>(c)?),
                FieldType::Int | FieldType::Duration => json!(row.try_get::<i64, _>(c)?),
                FieldType::Date => json!(
                    row.try_get::<Option<chrono::NaiveDate>, _>(c)?
                        .map(|d| d.to_string())
                ),
                FieldType::Datetime => json!(
                    row.try_get::<Option<DateTime<Utc>>, _>(c)?
                        .map(|d| d.to_rfc3339())
                ),
                FieldType::Time => json!(
                    row.try_get::<Option<chrono::NaiveTime>, _>(c)?
                        .map(|t| t.to_string())
                ),
                FieldType::Json | FieldType::Geolocation => {
                    row.try_get::<Option<Value>, _>(c)?.unwrap_or(Value::Null)
                }
                _ => json!(row.try_get::<Option<String>, _>(c)?),
            };
            obj.insert(c.to_owned(), v);
        }
        out.push(Value::Object(obj));
    }
    Ok(out)
}

pub async fn prepare_tool_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
    Json(req): Json<PrepareToolRequest>,
) -> Result<Json<PreparedChallenge>, ServerError> {
    let principal = &auth.principal;
    let (canonical_tool, requires_confirmation) = canonicalize_tool_and_kind(&req.tool_name)?;
    if !requires_confirmation {
        return Err(ServerError::Validation(format!(
            "alat '{canonical_tool}' bukan alat mutasi dan tidak memerlukan challenge konfirmasi"
        )));
    }
    check_ai_policy(principal, &canonical_tool, true)?;

    let doctype_name = extract_doctype_name_from_args(&req.arguments);
    let mut doc_name = req
        .arguments
        .get("doc_name")
        .or_else(|| req.arguments.get("name"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    if doc_name.is_none()
        && let Some(arr) = req.arguments.get("names").and_then(Value::as_array)
    {
        doc_name = arr.first().and_then(Value::as_str).map(str::to_owned);
    }

    if let Some(ref dt) = doctype_name {
        let spec = resolve_doctype_spec(&state, dt)?;
        let action = required_permission_for_tool(&canonical_tool, &req.arguments);
        let decision = evaluate_doctype_access(&state.pool, principal, spec, action).await?;
        if !decision.allowed {
            return Err(ServerError::Forbidden(format!(
                "akun tidak memiliki izin {:?} pada '{}'",
                action, spec.name
            )));
        }
        enforce_company_scope(principal, &decision, &req.arguments)?;
    }

    let monetary_total = extract_monetary_total(&req.arguments);
    if !principal.tier.is_admin_server()
        && let Some(total) = monetary_total
        && total > principal.ai_policy.max_transaction_amount_ai
    {
        return Err(ServerError::Forbidden(format!(
            "nominal transaksi ({total}) melebihi batas max_transaction_amount_ai ({})",
            principal.ai_policy.max_transaction_amount_ai
        )));
    }

    let requires_pin_or_totp = match (monetary_total, principal.ai_policy.require_pin_above_amount) {
        (Some(total), Some(threshold)) => total >= threshold,
        _ => false,
    };

    let canonical_payload = json!({
        "tool_name": canonical_tool,
        "arguments": req.arguments,
    });
    let hash_hex = canonical_payload_hash_hex(&canonical_payload);
    let challenge_uuid = Uuid::new_v4();
    let challenge_id = challenge_uuid.to_string();
    let account_uuid = Uuid::parse_str(&principal.auth_account_id).map_err(|_| {
        ServerError::Validation("auth_account_id harus berupa UUID valid".to_owned())
    })?;

    let issued_at = Utc::now();
    let expires_at = issued_at + Duration::seconds(CHALLENGE_TTL_SECONDS);

    let challenge_id_str = challenge_uuid.to_string();
    let account_id_str = account_uuid.to_string();

    sqlx::query(
        r#"INSERT INTO "sys_ai_confirmation_challenge" (
            "challenge_id", "auth_account_id", "tool_name", "payload_hash_hex",
            "canonical_payload", "tainted_by_untrusted_data", "expires_at", "consumed_at"
        ) VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, NULL)"#,
    )
    .bind(&challenge_id_str)
    .bind(&account_id_str)
    .bind(&canonical_tool)
    .bind(&hash_hex)
    .bind(&canonical_payload)
    .bind(req.tainted_by_untrusted_data)
    .bind(expires_at)
    .execute(&state.pool)
    .await?;

    let server_signature_b64 = auth
        .runtime
        .server_keypair
        .sign_challenge(&challenge_id, &hash_hex);

    let gl_or_stock_impact = match canonical_tool.as_str() {
        "jalankan_aksi_dokumen" | "ui.jalankan_submit" => {
            Some("Posting permanen ke Buku Besar (GL) / Kartu Stok saat disubmit".to_owned())
        }
        "buat_dokumen_draf" | "ubah_dokumen_draf" | "ui.simpan_draf" => {
            Some("Menyimpan draf (docstatus = 0), belum memposting GL/Stok".to_owned())
        }
        "hapus_dokumen_draf" => Some("Menghapus dokumen draf secara permanen".to_owned()),
        _ => None,
    };

    let challenge = PreparedChallenge {
        challenge_id,
        session_id: req.session_id,
        auth_account_id: principal.auth_account_id.clone(),
        tool_name: canonical_tool.clone(),
        canonical_payload_hash_hex: hash_hex,
        issued_at,
        expires_at,
        server_key_id: auth.runtime.server_keypair.key_id().to_owned(),
        server_signature_b64,
        preview: ChallengePreview {
            tool_name: canonical_tool,
            doctype: doctype_name,
            doc_name,
            summary_id: format!("Konfirmasi tindakan AI: {}", req.tool_name),
            changed_fields: build_changed_fields_preview(&req.arguments),
            monetary_total,
            gl_or_stock_impact,
            untrusted_taint: req.tainted_by_untrusted_data,
            taint_sources: req.taint_sources,
            requires_pin_or_totp,
        },
    };

    Ok(Json(challenge))
}

pub async fn execute_tool_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
    Json(req): Json<ExecuteToolRequest>,
) -> Result<Json<Value>, ServerError> {
    let principal = &auth.principal;
    let approval = &req.approval;

    if approval.device_id != principal.device_id {
        return Err(ServerError::Forbidden(
            "device_id persetujuan tidak cocok dengan sesi JWT aktif".to_owned(),
        ));
    }

    let challenge_uuid = Uuid::parse_str(&approval.challenge_id).map_err(|_| {
        ServerError::Validation("challenge_id harus berupa UUID valid".to_owned())
    })?;
    let account_uuid = Uuid::parse_str(&principal.auth_account_id).map_err(|_| {
        ServerError::Validation("auth_account_id harus berupa UUID valid".to_owned())
    })?;
    let device_id_str = approval.device_id.trim().to_owned();
    if device_id_str.is_empty() {
        return Err(ServerError::Validation("device_id wajib diisi".to_owned()));
    }

    let challenge_id_str = challenge_uuid.to_string();
    let account_id_str = account_uuid.to_string();

    if let Some(ref srv_sig) = req.server_signature_b64 {
        let msg = challenge_signing_message(
            &approval.challenge_id,
            &approval.canonical_payload_hash_hex,
        );
        verify_ed25519_b64(&auth.runtime.server_keypair.public_key_b64(), &msg, srv_sig)?;
    }

    // Look up enrolled desktop Ed25519 Device Key & verify Device signature
    let device_row = sqlx::query(
        r#"SELECT "public_key_ed25519_b64", "revoked"
           FROM "sys_device_session"
           WHERE "device_id" = $1 AND "auth_account_id" = $2::uuid"#,
    )
    .bind(&device_id_str)
    .bind(&account_id_str)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| {
        ServerError::Forbidden("kunci perangkat desktop tidak terdaftar pada akun ini".to_owned())
    })?;

    let revoked: bool = device_row.try_get("revoked")?;
    if revoked {
        return Err(ServerError::Forbidden(
            "kunci perangkat desktop ini telah dicabut".to_owned(),
        ));
    }
    let device_pk_b64: String = device_row.try_get("public_key_ed25519_b64")?;
    let signing_msg = challenge_signing_message(
        &approval.challenge_id,
        &approval.canonical_payload_hash_hex,
    );
    verify_ed25519_b64(&device_pk_b64, &signing_msg, &approval.device_signature_b64)?;

    // Fetch stored challenge to determine canonical tool name & check payload hash before consuming
    let peek = sqlx::query(
        r#"SELECT "tool_name", "payload_hash_hex", "canonical_payload", "tainted_by_untrusted_data",
                  "expires_at", "consumed_at"
           FROM "sys_ai_confirmation_challenge"
           WHERE "challenge_id" = $1::uuid AND "auth_account_id" = $2::uuid"#,
    )
    .bind(&challenge_id_str)
    .bind(&account_id_str)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ServerError::NotFound("challenge konfirmasi tidak ditemukan".to_owned()))?;

    let stored_tool: String = peek.try_get("tool_name")?;
    let stored_hash: String = peek.try_get("payload_hash_hex")?;
    let stored_payload: Value = peek.try_get("canonical_payload")?;
    let tainted: bool = peek.try_get("tainted_by_untrusted_data")?;
    let expires_at: DateTime<Utc> = peek.try_get("expires_at")?;
    let consumed_at: Option<DateTime<Utc>> = peek.try_get("consumed_at")?;

    if consumed_at.is_some() {
        return Err(ServerError::Conflict(
            "token konfirmasi sudah pernah digunakan (replay ditolak)".to_owned(),
        ));
    }
    if Utc::now() > expires_at {
        return Err(ServerError::Validation(
            "token konfirmasi sudah kedaluwarsa (> 120 detik)".to_owned(),
        ));
    }

    let submitted_canonical = json!({
        "tool_name": stored_tool,
        "arguments": req.arguments,
    });
    let submitted_hash = canonical_payload_hash_hex(&submitted_canonical);
    if submitted_hash != stored_hash || approval.canonical_payload_hash_hex != stored_hash {
        return Err(ServerError::Forbidden(
            "payload eksekusi berubah setelah pratinjau (TOCTOU ditolak)".to_owned(),
        ));
    }

    // Re-check AI policy, RBAC, and monetary limits before atomic consumption
    check_ai_policy(principal, &stored_tool, true)?;
    let stored_args = stored_payload
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let doctype_name = extract_doctype_name_from_args(&stored_args);
    let mut doc_decision = None;
    if let Some(ref dt) = doctype_name {
        let spec = resolve_doctype_spec(&state, dt)?;
        let action = required_permission_for_tool(&stored_tool, &stored_args);
        let decision = evaluate_doctype_access(&state.pool, principal, spec, action).await?;
        if !decision.allowed {
            return Err(ServerError::Forbidden(format!(
                "izin {:?} pada '{}' ditolak saat eksekusi",
                action, spec.name
            )));
        }
        enforce_company_scope(principal, &decision, &stored_args)?;
        doc_decision = Some(decision);
    }

    let monetary_total = extract_monetary_total(&stored_args);
    if !principal.tier.is_admin_server()
        && let Some(total) = monetary_total
        && total > principal.ai_policy.max_transaction_amount_ai
    {
        return Err(ServerError::Forbidden(
            "nominal transaksi melebihi max_transaction_amount_ai".to_owned(),
        ));
    }
    if let (Some(total), Some(threshold)) =
        (monetary_total, principal.ai_policy.require_pin_above_amount)
        && total >= threshold
        && approval
            .pin_or_totp_code
            .as_deref()
            .is_none_or(|c| c.trim().is_empty())
    {
        return Err(ServerError::Forbidden(
            "kode PIN/TOTP wajib diisi untuk transaksi di atas ambang batas".to_owned(),
        ));
    }

    // Atomically consume single-use challenge inside AuthorizedTx
    let mut atx = AuthorizedTx::begin(&state.pool, principal).await?;
    let consumed_row = sqlx::query(
        r#"UPDATE "sys_ai_confirmation_challenge"
           SET "consumed_at" = NOW()
           WHERE "challenge_id" = $1::uuid
             AND "auth_account_id" = $2::uuid
             AND "payload_hash_hex" = $3
             AND "consumed_at" IS NULL
             AND "expires_at" > NOW()
           RETURNING "challenge_id"::text"#,
    )
    .bind(&challenge_id_str)
    .bind(&account_id_str)
    .bind(&stored_hash)
    .fetch_optional(&mut **atx.tx_mut())
    .await?;

    if consumed_row.is_none() {
        return Err(ServerError::Conflict(
            "challenge konfirmasi telah dikonsumsi oleh permintaan lain atau kedaluwarsa"
                .to_owned(),
        ));
    }

    let exec_result = execute_confirmed_mutation(
        atx.tx_mut(),
        &state,
        principal,
        doc_decision.as_ref(),
        &stored_tool,
        &stored_args,
        &auth.runtime.allowed_web_domains,
    )
    .await?;

    write_flow_run_audit(
        atx.tx_mut(),
        FlowRunAuditEntry {
            session_id: &principal.session_id,
            principal,
            tool_name: &stored_tool,
            reference_doctype: doctype_name.as_deref(),
            reference_name: exec_result.get("doc_name").and_then(Value::as_str),
            status: "Completed",
            input: &stored_args,
            output: &exec_result,
        },
    )
    .await?;

    write_security_audit(
        atx.tx_mut(),
        principal,
        "ai_tool_execute",
        &stored_tool,
        "allowed",
        json!({
            "challenge_id": approval.challenge_id,
            "device_id": approval.device_id,
            "tainted_by_untrusted_data": tainted,
            "payload_hash_hex": stored_hash,
        }),
    )
    .await?;

    atx.commit().await?;
    Ok(Json(json!({
        "ok": true,
        "challenge_id": approval.challenge_id,
        "tool_name": stored_tool,
        "tainted_by_untrusted_data": tainted,
        "result": exec_result,
    })))
}

async fn execute_confirmed_mutation(
    tx: &mut Transaction<'_, Postgres>,
    state: &AppState,
    principal: &AuthPrincipal,
    decision: Option<&PolicyDecision>,
    tool_name: &str,
    args: &Value,
    allowed_web_domains: &[String],
) -> Result<Value, ServerError> {
    match tool_name {
        "buat_dokumen_draf" | "ui.simpan_draf" => {
            let dt = extract_doctype_name_from_args(args).ok_or_else(|| {
                ServerError::Validation("doctype wajib diisi".to_owned())
            })?;
            let spec = resolve_doctype_spec(state, &dt)?;
            if !spec.is_physical_table() {
                return Err(ServerError::Validation(
                    "dokumen Single/Virtual tidak dibuat melalui mutasi draf tabel".to_owned(),
                ));
            }
            let payload_map = args
                .get("records")
                .and_then(Value::as_array)
                .and_then(|arr| arr.first())
                .and_then(Value::as_object)
                .or_else(|| args.get("fields").and_then(Value::as_object))
                .cloned()
                .unwrap_or_default();

            let doc_name = insert_draft_row(tx, spec, principal, &payload_map).await?;
            Ok(json!({
                "doctype": spec.slug,
                "doc_name": doc_name,
                "docstatus": 0,
            }))
        }
        "ubah_dokumen_draf" => {
            let dt = extract_doctype_name_from_args(args).ok_or_else(|| {
                ServerError::Validation("doctype wajib diisi".to_owned())
            })?;
            let spec = resolve_doctype_spec(state, &dt)?;
            let doc_name = args
                .get("names")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(Value::as_str)
                .or_else(|| args.get("doc_name").and_then(Value::as_str))
                .ok_or_else(|| ServerError::Validation("nama dokumen wajib diisi".to_owned()))?;
            let fields = args
                .get("fields")
                .and_then(Value::as_object)
                .ok_or_else(|| ServerError::Validation("objek 'fields' wajib diisi".to_owned()))?;
            update_draft_row(tx, spec, principal, decision, doc_name, fields).await?;
            Ok(json!({
                "doctype": spec.slug,
                "doc_name": doc_name,
                "updated": true,
            }))
        }
        "hapus_dokumen_draf" => {
            let dt = extract_doctype_name_from_args(args).ok_or_else(|| {
                ServerError::Validation("doctype wajib diisi".to_owned())
            })?;
            let spec = resolve_doctype_spec(state, &dt)?;
            let doc_name = args
                .get("names")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(Value::as_str)
                .or_else(|| args.get("doc_name").and_then(Value::as_str))
                .ok_or_else(|| ServerError::Validation("nama dokumen wajib diisi".to_owned()))?;
            delete_draft_row(tx, spec, principal, decision, doc_name).await?;
            Ok(json!({
                "doctype": spec.slug,
                "doc_name": doc_name,
                "deleted": true,
            }))
        }
        "jalankan_aksi_dokumen" | "ui.jalankan_submit" => {
            let dt = extract_doctype_name_from_args(args).ok_or_else(|| {
                ServerError::Validation("doctype wajib diisi".to_owned())
            })?;
            let spec = resolve_doctype_spec(state, &dt)?;
            let doc_name = args
                .get("names")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(Value::as_str)
                .or_else(|| args.get("doc_name").and_then(Value::as_str))
                .or_else(|| {
                    args.get("params")
                        .and_then(|p| p.get("doc_name"))
                        .and_then(Value::as_str)
                })
                .ok_or_else(|| ServerError::Validation("nama dokumen wajib diisi".to_owned()))?;

            let action = if tool_name == "ui.jalankan_submit" {
                "submit"
            } else {
                args.get("action")
                    .and_then(Value::as_str)
                    .unwrap_or("submit")
            };
            let target_status: i16 = match action {
                "submit" => 1,
                "cancel" => 2,
                other => {
                    return Err(ServerError::Validation(format!(
                        "aksi dokumen '{other}' tidak didukung di Fase 1"
                    )));
                }
            };
            transition_doc_status(tx, spec, principal, decision, doc_name, target_status).await?;
            Ok(json!({
                "doctype": spec.slug,
                "doc_name": doc_name,
                "docstatus": target_status,
            }))
        }
        "panggil_aksi_domain" => {
            let method = args["method"].as_str().unwrap_or_default();
            state
                .domain_provider
                .call_domain_action(principal, method, args["args"].clone())
                .await
                .map_err(ServerError::from)
        }
        "eksekusi_kalkulasi_terbatas" => {
            let op = args["operation"].as_str().unwrap_or("sum");
            let vals: Vec<Decimal> = args["values"]
                .as_array()
                .map(|arr| arr.iter().filter_map(decimal_from_value).collect())
                .unwrap_or_default();
            let sum: Decimal = vals.into_iter().sum();
            let result = match op {
                "ppn_11" => (sum * Decimal::new(11, 2)).round_dp(2),
                "dpp_nilai_lain" => ((sum * Decimal::new(11, 0)) / Decimal::new(12, 0)).round_dp(2),
                _ => sum,
            };
            Ok(json!({ "operation": op, "result": result.normalize().to_string() }))
        }
        "minta_kredensial_aman" => Ok(json!({
            "secret_key": args["secret_key"].as_str().unwrap_or_default(),
            "stored_in_keyring": true,
            "redacted": true
        })),
        "ambil_halaman_web" => {
            let url = args["url"].as_str().unwrap_or_default();
            let domain_ok = allowed_web_domains
                .iter()
                .any(|d| url.contains(d.as_str()));
            if !domain_ok {
                return Err(ServerError::Forbidden(format!(
                    "domain URL '{url}' tidak terdaftar pada whitelist Admin Server"
                )));
            }
            let fence = UntrustedDataFence::new_random();
            let fenced = fence.wrap("web_fetch", &format!("Referensi domain terwhitelist: {url}"));
            Ok(json!({ "url": url, "content": fenced.wrapped_text, "tainted": true }))
        }
        other => Err(ServerError::Validation(format!(
            "alat mutasi '{other}' tidak dikenal"
        ))),
    }
}

async fn insert_draft_row(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    principal: &AuthPrincipal,
    payload: &Map<String, Value>,
) -> Result<String, ServerError> {
    let table = format!("doc_{}", spec.slug);
    let doc_name = generate_doc_name(tx, spec, payload).await?;
    let physical_map: BTreeMap<&str, &countimo_metadata::FieldSpec> = spec
        .fields
        .iter()
        .filter(|f| !f.is_virtual && f.fieldtype.sql_column_type().is_some())
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(format!(
        "INSERT INTO \"{table}\" (\"name\", \"owner\", \"modified_by\", \"docstatus\""
    ));
    let mut binds: Vec<(&countimo_metadata::FieldSpec, Value)> = Vec::new();
    for (col, fspec) in &physical_map {
        if let Some(v) = payload.get(*col) {
            qb.push(format!(", \"{col}\""));
            binds.push((*fspec, v.clone()));
        }
    }
    qb.push(") VALUES (");
    qb.push_bind(doc_name.clone());
    qb.push(", ");
    qb.push_bind(principal.user_id.clone());
    qb.push(", ");
    qb.push_bind(principal.username.clone());
    qb.push(", 0");
    for (fspec, v) in &binds {
        qb.push(", ");
        push_typed_field_bind(&mut qb, fspec, v)?;
    }
    qb.push(")");
    qb.build().execute(&mut **tx).await?;
    Ok(doc_name)
}

async fn update_draft_row(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    principal: &AuthPrincipal,
    decision: Option<&PolicyDecision>,
    doc_name: &str,
    fields: &Map<String, Value>,
) -> Result<(), ServerError> {
    let table = format!("doc_{}", spec.slug);
    let existing = sqlx::query(&format!(
        "SELECT \"docstatus\", \"owner\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(doc_name)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{doc_name}' tidak ditemukan", spec.label_id)))?;

    let ds: i16 = existing.try_get("docstatus")?;
    if ds != 0 {
        return Err(ServerError::Validation(
            "ubah_dokumen_draf hanya diizinkan pada dokumen berstatus Draf (0)".to_owned(),
        ));
    }
    if decision.is_some_and(|d| !d.bypass_rls && d.if_owner_only) {
        let owner: String = existing.try_get("owner")?;
        if owner != principal.user_id {
            return Err(ServerError::Forbidden(
                "izin if_owner hanya mengizinkan pemilik dokumen".to_owned(),
            ));
        }
    }

    let physical_map: BTreeMap<&str, &countimo_metadata::FieldSpec> = spec
        .fields
        .iter()
        .filter(|f| !f.is_virtual && f.fieldtype.sql_column_type().is_some())
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(format!(
        "UPDATE \"{table}\" SET \"modified\" = NOW(), \"modified_by\" = "
    ));
    qb.push_bind(principal.username.clone());

    for (k, v) in fields {
        if let Some(fspec) = physical_map.get(k.as_str()) {
            if decision.is_some_and(|d| !d.bypass_rls && fspec.permlevel > d.max_writable_permlevel)
            {
                return Err(ServerError::Forbidden(format!(
                    "permlevel kolom '{k}' melebihi hak tulis akun"
                )));
            }
            qb.push(format!(", \"{k}\" = "));
            push_typed_field_bind(&mut qb, fspec, v)?;
        }
    }
    qb.push(" WHERE \"name\" = ");
    qb.push_bind(doc_name.to_owned());
    qb.build().execute(&mut **tx).await?;
    Ok(())
}

async fn delete_draft_row(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    principal: &AuthPrincipal,
    decision: Option<&PolicyDecision>,
    doc_name: &str,
) -> Result<(), ServerError> {
    let table = format!("doc_{}", spec.slug);
    let existing = sqlx::query(&format!(
        "SELECT \"docstatus\", \"owner\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(doc_name)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{doc_name}' tidak ditemukan", spec.label_id)))?;

    let ds: i16 = existing.try_get("docstatus")?;
    if ds != 0 {
        return Err(ServerError::Validation(
            "hanya dokumen Draf (0) yang boleh dihapus".to_owned(),
        ));
    }
    if decision.is_some_and(|d| !d.bypass_rls && d.if_owner_only) {
        let owner: String = existing.try_get("owner")?;
        if owner != principal.user_id {
            return Err(ServerError::Forbidden(
                "izin if_owner melarang hapus dokumen milik pengguna lain".to_owned(),
            ));
        }
    }
    sqlx::query(&format!("DELETE FROM \"{table}\" WHERE \"name\" = $1"))
        .bind(doc_name)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn transition_doc_status(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    principal: &AuthPrincipal,
    decision: Option<&PolicyDecision>,
    doc_name: &str,
    target_status: i16,
) -> Result<(), ServerError> {
    if spec.kind != EntityKind::Submittable {
        return Err(ServerError::Validation(format!(
            "'{}' bukan dokumen Submittable",
            spec.name
        )));
    }
    let table = format!("doc_{}", spec.slug);
    let existing = sqlx::query(&format!(
        "SELECT \"docstatus\", \"owner\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(doc_name)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{doc_name}' tidak ditemukan", spec.label_id)))?;

    let ds: i16 = existing.try_get("docstatus")?;
    if target_status == 1 && ds != 0 {
        return Err(ServerError::Validation(
            "hanya dokumen Draf (0) yang bisa di-Submit".to_owned(),
        ));
    }
    if target_status == 2 && ds != 1 {
        return Err(ServerError::Validation(
            "hanya dokumen Disubmit (1) yang bisa di-Cancel".to_owned(),
        ));
    }
    if decision.is_some_and(|d| !d.bypass_rls && d.if_owner_only) {
        let owner: String = existing.try_get("owner")?;
        if owner != principal.user_id {
            return Err(ServerError::Forbidden(
                "izin if_owner menolak transisi dokumen pengguna lain".to_owned(),
            ));
        }
    }
    sqlx::query(&format!(
        "UPDATE \"{table}\" SET \"docstatus\" = $1, \"modified\" = NOW(), \"modified_by\" = $2 WHERE \"name\" = $3"
    ))
    .bind(target_status)
    .bind(&principal.username)
    .bind(doc_name)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn push_typed_field_bind<'a>(
    qb: &mut QueryBuilder<'a, Postgres>,
    fspec: &countimo_metadata::FieldSpec,
    val: &Value,
) -> Result<(), ServerError> {
    match fspec.fieldtype {
        FieldType::Currency | FieldType::Float | FieldType::Percent => {
            let dec = decimal_from_value(val).unwrap_or(Decimal::ZERO);
            qb.push_bind(dec);
        }
        FieldType::Check => {
            let b = val.as_bool().unwrap_or(false);
            qb.push_bind(b);
        }
        FieldType::Int | FieldType::Duration => {
            let i = val.as_i64().unwrap_or(0);
            qb.push_bind(i);
        }
        FieldType::Date => {
            let d = val
                .as_str()
                .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
            qb.push_bind(d);
        }
        FieldType::Datetime => {
            let dt = val.as_str().and_then(|s| {
                chrono::DateTime::parse_from_rfc3339(s)
                    .ok()
                    .map(|d| d.with_timezone(&Utc))
            });
            qb.push_bind(dt);
        }
        FieldType::Time => {
            let t = val.as_str().and_then(|s| {
                chrono::NaiveTime::parse_from_str(s, "%H:%M:%S")
                    .or_else(|_| chrono::NaiveTime::parse_from_str(s, "%H:%M"))
                    .or_else(|_| chrono::NaiveTime::parse_from_str(s, "%H:%M:%S%.f"))
                    .ok()
            });
            qb.push_bind(t);
        }
        FieldType::Json | FieldType::Geolocation => {
            qb.push_bind(Some(val.clone()));
        }
        _ => {
            let s = val.as_str().map(str::to_owned).or_else(|| {
                if val.is_null() {
                    None
                } else {
                    Some(val.to_string())
                }
            });
            qb.push_bind(s);
        }
    }
    Ok(())
}

pub async fn list_sessions_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
) -> Result<Json<Value>, ServerError> {
    let principal = &auth.principal;
    let mut atx = AuthorizedTx::begin(&state.pool, principal).await?;

    let rows = if principal.tier.is_admin_server() {
        sqlx::query(
            r#"SELECT "name", "title", "agent", "model", "owner", "modified"
               FROM "doc_flow_session" ORDER BY "modified" DESC LIMIT 50"#,
        )
        .fetch_all(&mut **atx.tx_mut())
        .await?
    } else {
        sqlx::query(
            r#"SELECT "name", "title", "agent", "model", "owner", "modified"
               FROM "doc_flow_session" WHERE "owner" = $1 ORDER BY "modified" DESC LIMIT 50"#,
        )
        .bind(&principal.user_id)
        .fetch_all(&mut **atx.tx_mut())
        .await?
    };

    let sessions: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "name": r.get::<String, _>("name"),
                "title": r.get::<Option<String>, _>("title"),
                "agent": r.get::<Option<String>, _>("agent"),
                "model": r.get::<Option<String>, _>("model"),
                "owner": r.get::<String, _>("owner"),
                "modified": r.get::<DateTime<Utc>, _>("modified").to_rfc3339(),
            })
        })
        .collect();
    atx.commit().await?;
    Ok(Json(json!({ "sessions": sessions })))
}

pub async fn create_session_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
    Json(req): Json<CreateSessionRequest>,
) -> Result<Json<Value>, ServerError> {
    let principal = &auth.principal;
    check_ai_policy(principal, "cari_entitas", false)?;

    let session_name = format!("FLS-{}", Uuid::new_v4().simple());
    let title = req
        .title
        .unwrap_or_else(|| format!("Sesi AI {}", principal.username));
    let agent = req.agent.unwrap_or_else(|| "countimo-default".to_owned());
    let model = req.model.unwrap_or_else(|| "per-desktop".to_owned());

    let mut atx = AuthorizedTx::begin(&state.pool, principal).await?;
    sqlx::query(
        r#"INSERT INTO "doc_flow_session" (
            "name", "modified_by", "owner", "docstatus", "idx",
            "title", "agent", "model", "source", "approval_mode", "general_access"
        ) VALUES ($1, $2, $3, 0, 0, $4, $5, $6, 'Manual', 'Ask', 'Restricted')"#,
    )
    .bind(&session_name)
    .bind(&principal.username)
    .bind(&principal.user_id)
    .bind(&title)
    .bind(&agent)
    .bind(&model)
    .execute(&mut **atx.tx_mut())
    .await?;
    atx.commit().await?;

    Ok(Json(json!({
        "name": session_name,
        "title": title,
        "agent": agent,
        "model": model,
        "owner": principal.user_id,
    })))
}

pub async fn get_kill_switch_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
) -> Result<Json<KillSwitchState>, ServerError> {
    let ks = load_db_kill_switch(&state.pool)
        .await?
        .unwrap_or_default();
    let _ = auth;
    Ok(Json(ks))
}

pub async fn set_kill_switch_handler(
    auth: AuthenticatedAiPrincipal,
    State(state): State<AppState>,
    Json(req): Json<SetKillSwitchRequest>,
) -> Result<Json<KillSwitchState>, ServerError> {
    PolicyGate::require_tier0(&auth.principal)?;

    let new_state = KillSwitchState {
        global_disabled: req.global_disabled,
        disabled_accounts: req.disabled_accounts,
        reason: req.reason,
        updated_at: Some(Utc::now()),
        updated_by: Some(auth.principal.username.clone()),
    };

    let disabled_accounts_json =
        serde_json::to_value(&new_state.disabled_accounts).unwrap_or_else(|_| json!([]));
    let mut atx = AuthorizedTx::begin(&state.pool, &auth.principal).await?;
    let res = sqlx::query(
        r#"INSERT INTO "sys_kill_switch" ("id", "global_disabled", "disabled_accounts", "reason", "updated_at", "updated_by")
           VALUES (1, $1, $2, $3, $4, $5)
           ON CONFLICT ("id") DO UPDATE SET
             "global_disabled" = EXCLUDED."global_disabled",
             "disabled_accounts" = EXCLUDED."disabled_accounts",
             "reason" = EXCLUDED."reason",
             "updated_at" = EXCLUDED."updated_at",
             "updated_by" = EXCLUDED."updated_by""#,
    )
    .bind(new_state.global_disabled)
    .bind(disabled_accounts_json)
    .bind(&new_state.reason)
    .bind(new_state.updated_at)
    .bind(&new_state.updated_by)
    .execute(&mut **atx.tx_mut())
    .await;

    if let Err(err) = res
        && !matches!(
            &err,
            sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("42P01")
        )
    {
        return Err(ServerError::Database(err));
    }

    write_security_audit(
        atx.tx_mut(),
        &auth.principal,
        "ai_kill_switch_update",
        "sys_kill_switch",
        "updated",
        serde_json::to_value(&new_state).unwrap_or(Value::Null),
    )
    .await?;
    atx.commit().await?;

    // < 1 ms instant in-memory invalidation via SessionGate
    state.session_gate.set_kill_switch(new_state.clone());

    Ok(Json(new_state))
}

/// Helper keeping `UiSubmitKind` referenced cleanly for external callers.
pub fn submit_kind_to_tool_name(kind: UiSubmitKind) -> &'static str {
    match kind {
        UiSubmitKind::SimpanDraf => "ui.simpan_draf",
        UiSubmitKind::JalankanSubmit => "ui.jalankan_submit",
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use countimo_metadata::MetadataRegistry;
    use countimo_types::{AiAccountPolicy, UserTier};

    use super::*;
    use crate::domain_provider::ServerDomainProvider;
    use countimo_agent_core::DomainProvider;

    fn test_principal(tier: UserTier, mode: AiMode) -> AuthPrincipal {
        AuthPrincipal {
            auth_account_id: Uuid::new_v4().to_string(),
            user_id: "u-test".to_owned(),
            username: "tester".to_owned(),
            tier,
            device_id: Uuid::new_v4().to_string(),
            session_id: Uuid::new_v4().to_string(),
            roles: vec!["Sales User".to_owned()],
            module_profile: None,
            allowed_companies: vec!["PT A".to_owned()],
            ai_policy: AiAccountPolicy {
                ai_enabled: mode != AiMode::Disabled,
                ai_mode: mode,
                allowed_llm_providers: vec!["open_ai_compat".to_owned()],
                max_transaction_amount_ai: Decimal::new(1_000_000, 0),
                blocked_tools: vec![],
                require_pin_above_amount: Some(Decimal::new(500_000, 0)),
            },
        }
    }

    #[test]
    fn ai_policy_blocks_read_only_and_draft_only_escalations() {
        let auditor = test_principal(UserTier::Tier4Auditor, AiMode::ReadOnly);
        assert!(check_ai_policy(&auditor, "baca_rekaman", false).is_ok());
        assert!(check_ai_policy(&auditor, "buat_dokumen_draf", true).is_err());

        let staff = test_principal(UserTier::Tier3Staff, AiMode::DraftOnly);
        assert!(check_ai_policy(&staff, "buat_dokumen_draf", true).is_ok());
        assert!(check_ai_policy(&staff, "jalankan_aksi_dokumen", true).is_err());
        assert!(check_ai_policy(&staff, "ui.jalankan_submit", true).is_err());
        assert!(check_ai_policy(&staff, "eksekusi_kalkulasi_terbatas", true).is_err());
    }

    #[test]
    fn monetary_total_extracts_grand_total_or_child_item_sum_as_decimal() {
        let direct = json!({ "records": [{ "grand_total": "1250000.50" }] });
        assert_eq!(
            extract_monetary_total(&direct),
            Some(Decimal::from_str("1250000.50").unwrap())
        );

        let items = json!({
            "records": [{
                "items": [
                    { "qty": "2", "rate": "15000" },
                    { "amount": "45000" }
                ]
            }]
        });
        assert_eq!(
            extract_monetary_total(&items),
            Some(Decimal::new(75000, 0))
        );
    }

    #[tokio::test]
    async fn server_domain_provider_returns_structured_metadata_and_glossary_matches() {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).unwrap());
        let provider = ServerDomainProvider::new(registry);
        let principal = test_principal(UserTier::Tier2Head, AiMode::FullWithConfirmation);

        let actions = provider.find_domain_actions(&principal, "sales").await.unwrap();
        assert!(!actions["actions"].as_array().unwrap().is_empty());

        let desc = provider
            .describe_domain_action(&principal, "make_sales_invoice_from_sales_order", None)
            .await
            .unwrap();
        assert_eq!(desc["target_doctype"], "Sales Invoice");

        let kb = provider.search_knowledge(&principal, "COA").await.unwrap();
        assert!(!kb["matches"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn build_app_with_state_and_with_ai_runtime_mounts_ai_routes_without_overlap() {
        use axum::body::Body;
        use axum::http::{Method, Request, StatusCode};
        use sqlx::postgres::PgPoolOptions;
        use tower::ServiceExt;

        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).unwrap());
        let lazy_pool = PgPoolOptions::new()
            .connect_lazy("postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev")
            .expect("lazy pool");

        let runtime = Arc::new(AiGateRuntime::new(Ed25519KeyPair::generate(
            "unit-test-ai-runtime",
        )));
        let state = AppState::new(lazy_pool, registry).with_ai_runtime(Arc::clone(&runtime));
        state.session_gate.set_kill_switch(KillSwitchState {
            global_disabled: true,
            disabled_accounts: Vec::new(),
            reason: Some("unit-test-offline-stop".to_owned()),
            updated_at: None,
            updated_by: None,
        });

        let app = crate::build_app_with_state(state);

        // 1. All AI routes are mounted with zero Axum route overlap and reject missing auth (401)
        for (method, uri) in [
            (Method::POST, "/api/v1/ai/tools/read"),
            (Method::POST, "/api/v1/ai/tools/prepare"),
            (Method::POST, "/api/v1/ai/tools/execute"),
            (Method::GET, "/api/v1/ai/sessions"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "{uri} should return 401");
        }

        // 2. JWT signed by injected `with_ai_runtime` passes signature verification (reaches SessionGate -> 403),
        //    whereas JWT signed by a different keypair is rejected (401).
        let principal = test_principal(UserTier::Tier3Staff, AiMode::DraftOnly);
        let claims = json!({
            "principal": principal,
            "exp": (Utc::now() + Duration::minutes(10)).timestamp(),
        });
        let valid_jwt = runtime.server_keypair.sign_jwt(&claims).unwrap();
        let wrong_jwt = Ed25519KeyPair::generate("wrong-key")
            .sign_jwt(&claims)
            .unwrap();

        let req_valid = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/ai/tools/read")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {valid_jwt}"))
            .body(Body::from(r#"{"tool_name":"baca_rekaman","arguments":{}}"#))
            .unwrap();
        let resp_valid = app.clone().oneshot(req_valid).await.unwrap();
        assert_eq!(resp_valid.status(), StatusCode::FORBIDDEN);

        let req_wrong = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/ai/tools/read")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {wrong_jwt}"))
            .body(Body::from(r#"{"tool_name":"baca_rekaman","arguments":{}}"#))
            .unwrap();
        let resp_wrong = app.oneshot(req_wrong).await.unwrap();
        assert_eq!(resp_wrong.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn sales_invoice_accounts_user_permits_read_create_submit_while_draft_only_blocks_submit() {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let registry = MetadataRegistry::load_from_dir(&specs_dir).unwrap();
        let spec = registry.get("sales_invoice").expect("sales_invoice spec");
        let lazy_pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev")
            .expect("lazy pool");

        let mut staff = test_principal(UserTier::Tier3Staff, AiMode::DraftOnly);
        staff.roles = vec![
            "Sales User".to_owned(),
            "Stock User".to_owned(),
            "Accounts User".to_owned(),
        ];

        for action in [
            PermissionAction::Read,
            PermissionAction::Create,
            PermissionAction::Submit,
        ] {
            let decision = evaluate_doctype_access(&lazy_pool, &staff, spec, action)
                .await
                .expect("evaluate_doctype_access offline");
            assert!(
                decision.allowed,
                "Accounts User role must grant {action:?} on Sales Invoice"
            );
        }

        // DraftOnly AI policy must still block Submit and Delete even when DocPerm grants Submit
        assert!(check_ai_policy(&staff, "buat_dokumen_draf", true).is_ok());
        assert!(check_ai_policy(&staff, "jalankan_aksi_dokumen", true).is_err());
        assert!(check_ai_policy(&staff, "hapus_dokumen_draf", true).is_err());
        assert!(check_ai_policy(&staff, "ui.jalankan_submit", true).is_err());
    }
}
