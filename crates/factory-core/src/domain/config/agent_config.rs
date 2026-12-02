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
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            command: default_command(),
            timeout_minutes: default_timeout_minutes(),
            allowed_tools: default_allowed_tools(),
            model: None,
        }
    }
}

impl AgentConfig {
    /// Fails when no agent could run: a zero timeout stops it at once.
    pub fn check_timeout(&self) -> anyhow::Result<()> {
        if self.timeout_minutes == 0 {
            anyhow::bail!("`timeout_minutes` under [agent] must be at least 1");
        }
        Ok(())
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
