use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::task_log_event::TaskLogEvent;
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
