use chrono::{DateTime, Utc};

use super::task_log_entry::{LoggedCheck, TaskLogEntry};
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;

/// What happened to a task and what the factory did with it, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline(pub Vec<TimelineEntry>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimelineEntry {
    History(HistoryEntry),
    Session {
        at: DateTime<Utc>,
        phase: Phase,
        log: String,
        ended: Option<String>,
        seconds: Option<u64>,
        outcome: Option<Outcome>,
    },
    Gate {
        at: DateTime<Utc>,
        phase: Phase,
        passed: bool,
        checks: Vec<LoggedCheck>,
    },
    RunFailed {
        at: DateTime<Utc>,
        phase: Phase,
        message: String,
    },
}

/// A session log's start and phase, read from its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStart {
    pub at: DateTime<Utc>,
    pub phase: Phase,
    pub log: String,
}

impl SessionStart {
    pub fn from_log_name(_name: &str) -> Option<Self> {
        None
    }
}

impl Timeline {
    /// Oldest first, factory log before history on a tie; `agent started`
    /// dropped.
    pub fn merge(
        history: Vec<HistoryEntry>,
        _log: Vec<TaskLogEntry>,
        _sessions: Vec<SessionStart>,
    ) -> Self {
        Self(history.into_iter().map(TimelineEntry::History).collect())
    }
}
