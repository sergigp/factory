use std::path::PathBuf;

use super::agent_exit::AgentExit;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;

/// What running one phase of a task came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseRun {
    pub phase: Phase,
    /// How the agent's session ended, or `None` if none was started.
    pub exit: Option<AgentExit>,
    pub log: Option<PathBuf>,
    /// The task once the factory acted on what the agent left.
    pub task: Task,
}
