//! Countimo Per-Desktop Zero-Trust AI Agent Runtime (`Sub-Milestone 1C`).
//!
//! Deep module seams locked upfront:
//! - [`domain_provider::DomainProvider`] for the 5 Phase 2/3 domain Flow Tools.
//! - [`tools`] for the complete 25 Flow Tool registry metadata (`8` confirmation-required, `17` read/helper).
//! - [`canonical::canonical_payload_hash_hex`] for RFC 8785 canonical JSON + SHA-256 hashing.
//! - [`fence::UntrustedDataFence`] for per-session random nonce delimiters & taint tracking.
//! - [`secrets::SecretStore`] for OS Keyring + Device Key signing (`MemorySecretStore` in tests).
//! - [`llm::LlmProvider`] for OpenAI-compat, Gemini, Anthropic, and Ollama adapters.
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

pub use canonical::{canonical_json_string, canonical_payload_hash_hex};
pub use domain_provider::{BoxFuture, DomainProvider, StubDomainProvider};
pub use extractors::{AttachmentExtractor, SUPPORTED_ATTACHMENT_EXTENSIONS};
pub use fence::{FencedContent, UntrustedDataFence};
pub use llm::{LlmMessage, LlmProvider, LlmProviderConfig, LlmProviderKind, LlmResponse, LlmToolCall};
pub use orchestrator::{AgentOrchestrator, AgentTurnRequest, AgentTurnResponse, ServerGateway};
pub use secrets::{MemorySecretStore, SecretStore};
pub use tools::{FLOW_TOOLS, flow_tool_by_id};
pub use ui_bridge::{InMemoryUiBridge, UiBridge};
