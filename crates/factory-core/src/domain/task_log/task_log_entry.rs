use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::gate::gate_check::GateCheck;
use crate::domain::task::phase::Phase;

/// Something the factory did with a task, in the phase the task was in.
/// Kept in the task's factory log, next to its record but not in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskLogEntry {
    pub at: DateTime<Utc>,
    pub phase: Phase,
    #[serde(flatten)]
    pub event: TaskLogEvent,
}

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

/// One check of a gate round, with its detail as the gate gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

impl From<&GateCheck> for LoggedCheck {
    fn from(check: &GateCheck) -> Self {
        Self {
            name: check.name.clone(),
            passed: check.passed,
            detail: check.detail.clone(),
        }
    }
}
