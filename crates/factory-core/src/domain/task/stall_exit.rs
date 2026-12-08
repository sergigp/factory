use serde::{Deserialize, Serialize};

use crate::domain::agent::agent_exit::AgentExit;

/// How the session of an agent that stalled ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StallExit {
    Ended,
    Failed,
    Killed,
    TimedOut,
}

impl From<AgentExit> for StallExit {
    /// A usage-limited session never stalls: it reads as ended.
    fn from(exit: AgentExit) -> Self {
        match exit {
            AgentExit::Failed(Some(_)) => StallExit::Failed,
            AgentExit::Failed(None) => StallExit::Killed,
            AgentExit::TimedOut => StallExit::TimedOut,
            AgentExit::Completed | AgentExit::UsageLimited(_) => StallExit::Ended,
        }
    }
}
