use std::fmt;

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

/// "sonnet, 90 minutes, effort medium, tools Read, Bash, mcp servers
/// (none)": the model and timeout, then each setting that is set.
impl fmt::Display for PhaseAgentView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let model = self.model.as_deref().unwrap_or("default model");
        let effort = self
            .effort
            .as_ref()
            .map(|effort| format!("effort {effort}"));
        let tools = self
            .tools
            .as_deref()
            .map(|tools| format!("tools {}", listed(tools)));
        let mcp_servers = self
            .mcp_servers
            .as_deref()
            .map(|servers| format!("mcp servers {}", listed(servers)));
        let parts: Vec<String> = [
            Some(model.to_string()),
            Some(format!("{} minutes", self.timeout_minutes)),
            effort,
            tools,
            mcp_servers,
        ]
        .into_iter()
        .flatten()
        .collect();
        f.write_str(&parts.join(", "))
    }
}

fn listed(names: &[String]) -> String {
    match names {
        [] => "(none)".to_string(),
        names => names.join(", "),
    }
}
