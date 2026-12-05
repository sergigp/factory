use serde::{Deserialize, Serialize};

use crate::domain::config::agent_settings::AgentSettings;

/// The agent settings a phase runs with, `null` where one is not set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseAgentView {
    pub model: Option<String>,
    pub effort: Option<String>,
    pub timeout_minutes: u64,
    /// What the phase's agent may use without asking.
    pub allowed_tools: Vec<String>,
    pub tools: Option<Vec<String>>,
    pub mcp_servers: Option<Vec<String>>,
}

impl From<AgentSettings> for PhaseAgentView {
    fn from(settings: AgentSettings) -> Self {
        Self {
            model: settings.model,
            effort: settings.effort,
            timeout_minutes: settings.timeout_minutes,
            allowed_tools: settings.allowed_tools,
            tools: settings.tools,
            mcp_servers: settings.mcp_servers,
        }
    }
}
