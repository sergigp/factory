use std::path::PathBuf;
use std::time::Duration;

use super::mcp_server::McpServer;
use crate::domain::task::phase::Phase;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_log_location::SessionLogLocation;

/// One agent doing one phase of one task: a process of its own, which
/// starts knowing nothing but its prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    pub slug: TaskSlug,
    pub phase: Phase,
    /// Where the agent works.
    pub worktree: PathBuf,
    /// The task's files, outside the worktree, which the agent also writes.
    pub task_dir: PathBuf,
    pub prompt: String,
    /// The tools the agent may use without asking.
    pub allowed_tools: Vec<String>,
    pub timeout: Duration,
    /// Where everything the agent prints goes.
    pub log: SessionLogLocation,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub tools: Option<Vec<String>>,
    /// Set: the session loads only these, in this order.
    pub mcp_servers: Option<Vec<McpServer>>,
}
