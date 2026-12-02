use std::sync::Arc;

use countimo_types::{PreparedChallenge, SignedConfirmationApproval};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain_provider::BoxFuture;
use crate::llm::LlmProvider;
use crate::secrets::SecretStore;
use crate::ui_bridge::UiBridge;

/// Server AI Gate client seam (`/api/v1/ai/tools/read`, `/prepare`, `/execute`) mocked in `S1C-1`.
pub trait ServerGateway: Send + Sync {
    fn read_tool<'a>(&'a self, tool_name: &'a str, args: Value) -> BoxFuture<'a, Value>;
    fn prepare_tool<'a>(
        &'a self,
        session_id: &'a str,
        tool_name: &'a str,
        args: Value,
        tainted: bool,
    ) -> BoxFuture<'a, PreparedChallenge>;
    fn execute_tool<'a>(
        &'a self,
        approval: SignedConfirmationApproval,
        args: Value,
    ) -> BoxFuture<'a, Value>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTurnRequest {
    pub session_id: String,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTurnResponse {
    pub reply: String,
    #[serde(default)]
    pub pending_challenge: Option<PreparedChallenge>,
}

/// Core Zero-Trust desktop agent loop orchestrator (`Sub-Milestone 1C`).
pub struct AgentOrchestrator<L, G, U, S> {
    llm: Arc<L>,
    gateway: Arc<G>,
    ui_bridge: Arc<U>,
    secrets: Arc<S>,
}

impl<L, G, U, S> AgentOrchestrator<L, G, U, S>
where
    L: LlmProvider,
    G: ServerGateway,
    U: UiBridge,
    S: SecretStore,
{
    pub fn new(llm: Arc<L>, gateway: Arc<G>, ui_bridge: Arc<U>, secrets: Arc<S>) -> Self {
        Self {
            llm,
            gateway,
            ui_bridge,
            secrets,
        }
    }

    pub fn llm(&self) -> &L {
        &self.llm
    }

    pub fn gateway(&self) -> &G {
        &self.gateway
    }

    pub fn ui_bridge(&self) -> &U {
        &self.ui_bridge
    }

    pub fn secrets(&self) -> &S {
        &self.secrets
    }
}
