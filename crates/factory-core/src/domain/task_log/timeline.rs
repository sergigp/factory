use chrono::{DateTime, Utc};

use super::task_log_entry::{LoggedCheck, TaskLogEntry, TaskLogEvent};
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
        log: Vec<TaskLogEntry>,
        _sessions: Vec<SessionStart>,
    ) -> Self {
        let mut entries: Vec<TimelineEntry> = history
            .into_iter()
            .map(TimelineEntry::History)
            .chain(log.into_iter().filter_map(TimelineEntry::logged))
            .collect();
        entries.sort_by_key(TimelineEntry::at);
        Self(entries)
    }
}

impl TimelineEntry {
    pub fn at(&self) -> DateTime<Utc> {
        match self {
            Self::History(entry) => entry.at,
            Self::Session { at, .. } | Self::Gate { at, .. } | Self::RunFailed { at, .. } => *at,
        }
    }

    /// The entry a factory log entry stands for, if it stands for one.
    fn logged(entry: TaskLogEntry) -> Option<Self> {
        let TaskLogEntry { at, phase, event } = entry;
        match event {
            TaskLogEvent::RunFailed { message } => Some(Self::RunFailed { at, phase, message }),
            TaskLogEvent::Gate { passed, checks } => Some(Self::Gate {
                at,
                phase,
                passed,
                checks,
            }),
            TaskLogEvent::SessionEnded { .. } => None,
        }
    }
}
