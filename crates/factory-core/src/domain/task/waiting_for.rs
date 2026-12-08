use std::fmt;

/// Who makes a task's next move: a human answering or deciding, an agent
/// doing the phase's work, the factory watching the pull request, or
/// nobody once the task is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingFor {
    Human,
    Agent,
    PullRequest,
    Nobody,
}

impl WaitingFor {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            WaitingFor::Human => "human",
            WaitingFor::Agent => "agent",
            WaitingFor::PullRequest => "pull-request",
            WaitingFor::Nobody => "nobody",
        }
    }
}

impl fmt::Display for WaitingFor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
