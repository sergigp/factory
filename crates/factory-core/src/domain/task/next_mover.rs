use std::fmt;

use serde::{Deserialize, Serialize};

/// Who makes a task's next move: a human answering or deciding, an agent
/// doing the phase's work, the factory watching the pull request, or
/// nobody once the task is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NextMover {
    Human,
    Agent,
    PullRequest,
    Nobody,
}

impl NextMover {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            NextMover::Human => "human",
            NextMover::Agent => "agent",
            NextMover::PullRequest => "pull-request",
            NextMover::Nobody => "nobody",
        }
    }
}

impl fmt::Display for NextMover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
