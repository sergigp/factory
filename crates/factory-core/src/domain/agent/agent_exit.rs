use std::fmt;

/// How an agent's session ended. It says nothing about the work: what the
/// agent reported to the factory is the only record of that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentExit {
    Completed,
    /// The process ended with this status, or was killed by a signal.
    Failed(Option<i32>),
    TimedOut,
}

impl fmt::Display for AgentExit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentExit::Completed => f.write_str("the agent ended"),
            AgentExit::Failed(Some(status)) => write!(f, "the agent exited with status {status}"),
            AgentExit::Failed(None) => f.write_str("the agent was killed"),
            AgentExit::TimedOut => f.write_str("the agent ran out of time and was stopped"),
        }
    }
}
