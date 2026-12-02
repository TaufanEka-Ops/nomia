use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::CountimoError;

/// Five-tier security hierarchy for Countimo accounts (Tier 0 Server Admin -> Tier 4 Auditor).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum UserTier {
    Tier0AdminServer = 0,
    Tier1AdminOps = 1,
    Tier2Head = 2,
    Tier3Staff = 3,
    Tier4Auditor = 4,
}

impl UserTier {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn is_admin_server(self) -> bool {
        matches!(self, Self::Tier0AdminServer)
    }

    pub const fn label_id(self) -> &'static str {
        match self {
            Self::Tier0AdminServer => "Admin Server (Tier 0)",
            Self::Tier1AdminOps => "Admin Operasional (Tier 1)",
            Self::Tier2Head => "Kepala Divisi / Approver (Tier 2)",
            Self::Tier3Staff => "Staf Operasional (Tier 3)",
            Self::Tier4Auditor => "Auditor / Viewer (Tier 4)",
        }
    }
}

impl TryFrom<u8> for UserTier {
    type Error = CountimoError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Tier0AdminServer),
            1 => Ok(Self::Tier1AdminOps),
            2 => Ok(Self::Tier2Head),
            3 => Ok(Self::Tier3Staff),
            4 => Ok(Self::Tier4Auditor),
            other => Err(CountimoError::ValidationFailed(format!(
                "tier akun tidak dikenal: {other}"
            ))),
        }
    }
}

/// Per-account AI capability mode enforced server-side and client-side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiMode {
    #[default]
    Disabled,
    ReadOnly,
    DraftOnly,
    FullWithConfirmation,
}

/// Per-account AI policy stored in `sys_ai_account_policy` (1:1 with `AuthAccount`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiAccountPolicy {
    pub ai_enabled: bool,
    pub ai_mode: AiMode,
    #[serde(default)]
    pub allowed_llm_providers: Vec<String>,
    #[serde(with = "rust_decimal::serde::str")]
    pub max_transaction_amount_ai: Decimal,
    #[serde(default)]
    pub blocked_tools: Vec<String>,
    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub require_pin_above_amount: Option<Decimal>,
}

impl Default for AiAccountPolicy {
    fn default() -> Self {
        Self {
            ai_enabled: false,
            ai_mode: AiMode::Disabled,
            allowed_llm_providers: Vec::new(),
            max_transaction_amount_ai: Decimal::ZERO,
            blocked_tools: Vec::new(),
            require_pin_above_amount: None,
        }
    }
}

/// Authenticated principal extracted from a verified Ed25519 access token and live `SessionGate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthPrincipal {
    pub auth_account_id: String,
    pub user_id: String,
    pub username: String,
    pub tier: UserTier,
    pub device_id: String,
    pub session_id: String,
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub module_profile: Option<String>,
    #[serde(default)]
    pub allowed_companies: Vec<String>,
    #[serde(default)]
    pub ai_policy: AiAccountPolicy,
}

/// Alias matching `AuthUser` references across server and desktop crates.
pub type AuthUser = AuthPrincipal;

/// Global and per-account AI Kill-Switch state managed by Tier 0 Admin Server.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KillSwitchState {
    pub global_disabled: bool,
    #[serde(default)]
    pub disabled_accounts: Vec<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_by: Option<String>,
}

impl KillSwitchState {
    pub fn is_blocked(&self, auth_account_id: &str) -> bool {
        self.global_disabled
            || self
                .disabled_accounts
                .iter()
                .any(|id| id == auth_account_id)
    }
}

/// Granular DocPerm action flags evaluated by `PolicyGate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionAction {
    Read,
    Write,
    Create,
    Delete,
    Submit,
    Cancel,
    Amend,
    Report,
    Export,
    Import,
    Print,
    Email,
    Select,
    Share,
}

/// Registered Ed25519 device public key metadata stored in `sys_device_session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevicePublicKeyInfo {
    pub device_id: String,
    pub auth_account_id: String,
    pub device_name: String,
    pub public_key_ed25519_b64: String,
    pub fingerprint_sha256: String,
    pub is_server_device: bool,
    pub revoked: bool,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub last_seen_at: Option<DateTime<Utc>>,
}

/// Single field diff entry rendered in `AiConfirmationDialog`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldDiffPreview {
    pub fieldname: String,
    pub label_id: String,
    #[serde(default)]
    pub before: Option<Value>,
    #[serde(default)]
    pub after: Option<Value>,
}

/// Server-computed summary attached to a `PreparedChallenge` (Decision 4A).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChallengePreview {
    pub tool_name: String,
    #[serde(default)]
    pub doctype: Option<String>,
    #[serde(default)]
    pub doc_name: Option<String>,
    pub summary_id: String,
    #[serde(default)]
    pub changed_fields: Vec<FieldDiffPreview>,
    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub monetary_total: Option<Decimal>,
    #[serde(default)]
    pub gl_or_stock_impact: Option<String>,
    #[serde(default)]
    pub untrusted_taint: bool,
    #[serde(default)]
    pub taint_sources: Vec<String>,
    #[serde(default)]
    pub requires_pin_or_totp: bool,
}

/// Phase-1 challenge issued by `POST /api/v1/ai/tools/prepare` and signed by Server Ed25519 key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedChallenge {
    pub challenge_id: String,
    pub session_id: String,
    pub auth_account_id: String,
    pub tool_name: String,
    pub canonical_payload_hash_hex: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub server_key_id: String,
    pub server_signature_b64: String,
    pub preview: ChallengePreview,
}

/// Phase-2 dual-signed human confirmation submitted to `POST /api/v1/ai/tools/execute`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedConfirmationApproval {
    pub challenge_id: String,
    pub canonical_payload_hash_hex: String,
    pub device_id: String,
    pub device_signature_b64: String,
    #[serde(default)]
    pub pin_or_totp_code: Option<String>,
    pub approved_at: DateTime<Utc>,
}

/// Visual review highlight target emitted by `ui.sorot_field_butuh_review`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewHighlight {
    pub fieldname: String,
    pub note: String,
    #[serde(default)]
    pub row_index: Option<usize>,
    #[serde(default)]
    pub table_fieldname: Option<String>,
}

/// Terminal UI commit primitive routed exclusively through `/api/v1/ai/tools/prepare`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UiSubmitKind {
    #[serde(rename = "ui.simpan_draf")]
    SimpanDraf,
    #[serde(rename = "ui.jalankan_submit")]
    JalankanSubmit,
}

/// Strict allowlisted In-App Computer Use primitives (Decision 4B).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", content = "params")]
pub enum UiAction {
    #[serde(rename = "ui.baca_layar_aktif")]
    BacaLayarAktif,
    #[serde(rename = "ui.navigasi_menu")]
    NavigasiMenu { rute: String },
    #[serde(rename = "ui.buka_formulir_baru")]
    BukaFormulirBaru { doctype: String },
    #[serde(rename = "ui.isi_field_formulir")]
    IsiFieldFormulir {
        peta_field: BTreeMap<String, Value>,
    },
    #[serde(rename = "ui.isi_baris_tabel_anak")]
    IsiBarisTabelAnak {
        tabel: String,
        baris: Vec<BTreeMap<String, Value>>,
    },
    #[serde(rename = "ui.sorot_field_butuh_review")]
    SorotFieldButuhReview { fields: Vec<ReviewHighlight> },
    #[serde(rename = "ui.terapkan_filter_daftar")]
    TerapkanFilterDaftar { filters: BTreeMap<String, Value> },
    #[serde(rename = "ui.simpan_atau_submit")]
    SimpanAtauSubmit {
        kind: UiSubmitKind,
        doctype: String,
        #[serde(default)]
        doc_name: Option<String>,
    },
}

impl UiAction {
    pub const fn action_name(&self) -> &'static str {
        match self {
            Self::BacaLayarAktif => "ui.baca_layar_aktif",
            Self::NavigasiMenu { .. } => "ui.navigasi_menu",
            Self::BukaFormulirBaru { .. } => "ui.buka_formulir_baru",
            Self::IsiFieldFormulir { .. } => "ui.isi_field_formulir",
            Self::IsiBarisTabelAnak { .. } => "ui.isi_baris_tabel_anak",
            Self::SorotFieldButuhReview { .. } => "ui.sorot_field_butuh_review",
            Self::TerapkanFilterDaftar { .. } => "ui.terapkan_filter_daftar",
            Self::SimpanAtauSubmit {
                kind: UiSubmitKind::SimpanDraf,
                ..
            } => "ui.simpan_draf",
            Self::SimpanAtauSubmit {
                kind: UiSubmitKind::JalankanSubmit,
                ..
            } => "ui.jalankan_submit",
        }
    }

    pub const fn requires_confirmation(&self) -> bool {
        matches!(self, Self::SimpanAtauSubmit { .. })
    }
}

/// Risk classification for the 25 registered Flow Tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowToolRiskClass {
    ReadOnly,
    UiDraftOnly,
    MutatingConfirmRequired,
}

/// Metadata descriptor for a registered Countimo Flow Tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowToolInfo {
    pub id: String,
    pub legacy_id: String,
    pub requires_confirmation: bool,
    pub risk_class: FlowToolRiskClass,
    pub phase1_live: bool,
    pub tier0_only: bool,
    pub description_id: String,
}
