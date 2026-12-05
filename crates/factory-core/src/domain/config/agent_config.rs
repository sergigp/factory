use serde::{Deserialize, Serialize};

const COMMAND: &str = "claude";
const TIMEOUT_MINUTES: u64 = 60;
const ALLOWED_TOOLS: [&str; 9] = [
    "Read",
    "Edit",
    "Write",
    "Glob",
    "Grep",
    "Bash(git *)",
    "Bash(gh *)",
    "Bash(factory *)",
    "Bash(openspec *)",
];

/// How the factory starts the agent that does a phase's work, and what that
/// agent may do with nobody present to approve it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentConfig {
    /// The program that runs a headless agent session.
    #[serde(default = "default_command")]
    pub command: String,
    /// How long one phase's agent may run before it is stopped.
    #[serde(default = "default_timeout_minutes")]
    pub timeout_minutes: u64,
    /// The tools the agent may use without asking. Anything else is refused.
    #[serde(default = "default_allowed_tools")]
    pub allowed_tools: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Passed as `--effort`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// The built-in tools the session loads, passed as `--tools`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    /// The MCP servers the session loads, by name; set, only those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<String>>,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            command: default_command(),
            timeout_minutes: default_timeout_minutes(),
            allowed_tools: default_allowed_tools(),
            model: None,
            effort: None,
            tools: None,
            mcp_servers: None,
        }
    }
}

fn default_command() -> String {
    COMMAND.to_string()
}

fn default_timeout_minutes() -> u64 {
    TIMEOUT_MINUTES
}

fn default_allowed_tools() -> Vec<String> {
    ALLOWED_TOOLS.map(String::from).to_vec()
}
