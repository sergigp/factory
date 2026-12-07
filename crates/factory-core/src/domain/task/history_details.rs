use serde::{Deserialize, Serialize};

use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::finding::finding::Finding;
use crate::domain::question::question::Question;

/// What a history entry means beyond its event, for the events whose
/// meaning is more than their name: how a stalled agent ended, and what a
/// task stopped for a human waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum HistoryDetails {
    AgentStalled { exit: StallExit },
    Waiting { on: WaitingOn },
}

/// How the session of an agent that stalled ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StallExit {
    Ended,
    Failed,
    Killed,
    TimedOut,
}

/// What a task stopped for a human waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitingOn {
    Questions,
    Findings,
    Other,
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

impl WaitingOn {
    /// Open questions first, then findings awaiting a decision.
    pub fn of(questions: &[Question], findings: &[Finding]) -> Self {
        if questions.iter().any(Question::is_open) {
            WaitingOn::Questions
        } else if findings.iter().any(Finding::awaits_decision) {
            WaitingOn::Findings
        } else {
            WaitingOn::Other
        }
    }
}
