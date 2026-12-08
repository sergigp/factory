use serde::{Deserialize, Serialize};

use super::logged_check::LoggedCheck;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum TaskLogEvent {
    /// A run that held the task failed, readiness included.
    RunFailed { message: String },
    /// An agent's session ended: its log's name, how it ended, and how
    /// long it ran in whole seconds.
    SessionEnded {
        log: String,
        ended: String,
        seconds: u64,
    },
    /// `advance` checked the phase's gate.
    Gate {
        passed: bool,
        checks: Vec<LoggedCheck>,
    },
}
