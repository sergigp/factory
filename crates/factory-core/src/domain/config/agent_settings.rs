/// A phase's agent settings once its `agent` table is laid over `[agent]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSettings {
    pub model: Option<String>,
    pub effort: Option<String>,
    pub timeout_minutes: u64,
    /// The phase's allowed tools in effect: its list, then the programs of
    /// every declared check and command.
    pub allowed_tools: Vec<String>,
    pub tools: Option<Vec<String>>,
    pub mcp_servers: Option<Vec<String>>,
}
