//! Countimo Per-Desktop Zero-Trust AI Agent Runtime (`Sub-Milestone 1C`).
//!
//! Deep module seams locked upfront:
//! - [`domain_provider::DomainProvider`] for the 5 Phase 2/3 domain Flow Tools.
//! - [`tools`] for the complete 25 Flow Tool registry metadata (`8` confirmation-required, `17` read/helper).
//! - [`canonical::canonical_payload_hash_hex`] for RFC 8785 canonical JSON + SHA-256 hashing & Ed25519 signing/verifying.
//! - [`fence::UntrustedDataFence`] for per-session random nonce delimiters & taint tracking.
//! - [`secrets::SecretStore`] for OS Keyring + Device Key signing (`MemorySecretStore` in tests).
//! - [`llm::LlmProvider`] for OpenAI-compat, Gemini, Anthropic, Ollama adapters & `ScriptedTestLlm`.
//! - [`ui_bridge::UiBridge`] for the 8 allowlisted `ui.*` In-App Computer Use primitives.
//! - [`orchestrator::AgentOrchestrator`] & [`orchestrator::ServerGateway`] for Zero-Trust agent loops.

pub mod canonical;
pub mod domain_provider;
pub mod extractors;
pub mod fence;
pub mod llm;
pub mod orchestrator;
pub mod secrets;
pub mod tools;
pub mod ui_bridge;

pub use canonical::{
    CHALLENGE_TTL_SECONDS, Ed25519KeyPair, canonical_json_string, canonical_payload_hash_hex,
    challenge_signing_message, sign_challenge_payload, sign_ed25519_b64,
    verify_dual_confirmation_approval, verify_ed25519_b64, verify_ed25519_jwt,
    verify_prepared_challenge_server_signature,
};
pub use domain_provider::{BoxFuture, DomainProvider, StubDomainProvider};
pub use extractors::{AttachmentExtractor, ExtractedAttachment, SUPPORTED_ATTACHMENT_EXTENSIONS};
pub use fence::{FencedContent, TaintTracker, UntrustedDataFence};
pub use llm::{
    HttpLlmProvider, LlmMessage, LlmProvider, LlmProviderConfig, LlmProviderKind, LlmResponse,
    LlmToolCall, ScriptedTestLlm, ThinkingEffort, build_llm_provider, list_available_llm_models,
    pull_ollama_model,
};
pub use orchestrator::{
    AgentOrchestrator, AgentTurnRequest, AgentTurnResponse, AttachmentInput, HttpServerGateway,
    MockServerAdapter, ServerGateway, ToolExecutionRecord, build_signed_confirmation_approval,
};
pub use secrets::{MemorySecretStore, SecretStore};
pub use tools::{FLOW_TOOLS, flow_tool_by_id, flow_tool_schemas_for_llm, is_sensitive_flow_tool};
pub use ui_bridge::{
    ChannelUiBridge, InMemoryUiBridge, PendingUiActionHub, REDACTED_VALUE, UiActionEmitter,
    UiBridge, parse_ui_action_call, redact_screen_snapshot, validate_ui_action_isolation,
};
