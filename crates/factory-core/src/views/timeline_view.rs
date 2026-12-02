use std::fmt;

use serde::{Deserialize, Serialize};

use super::gate_view::GateCheckView;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::timeline::{Timeline, TimelineEntry};

/// What happened to a task and what the factory did with it, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineView {
    pub slug: String,
    pub entries: Vec<TimelineEntryView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum TimelineEntryView {
    History {
        at: String,
        phase: String,
        event: String,
        from: String,
        to: String,
        note: Option<String>,
    },
    Session {
        at: String,
        phase: String,
        log: String,
        ended: Option<String>,
        seconds: Option<u64>,
        outcome: Option<String>,
    },
    Gate {
        at: String,
        phase: String,
        passed: bool,
        checks: Vec<GateCheckView>,
    },
    RunFailed {
        at: String,
        phase: String,
        message: String,
    },
}

impl TimelineView {
    pub fn new(slug: &TaskSlug, timeline: Timeline) -> Self {
        Self {
            slug: slug.to_string(),
            entries: timeline
                .0
                .into_iter()
                .map(TimelineEntryView::from)
                .collect(),
        }
    }
}

impl From<TimelineEntry> for TimelineEntryView {
    fn from(entry: TimelineEntry) -> Self {
        match entry {
            TimelineEntry::History(entry) => Self::History {
                at: entry.at.to_rfc3339(),
                phase: entry.from.to_string(),
                event: entry.event,
                from: entry.from.to_string(),
                to: entry.to.to_string(),
                note: entry.note,
            },
            TimelineEntry::Session {
                at,
                phase,
                log,
                ended,
                seconds,
                outcome,
            } => Self::Session {
                at: at.to_rfc3339(),
                phase: phase.to_string(),
                log,
                ended,
                seconds,
                outcome: outcome.map(|outcome| outcome.to_string()),
            },
            TimelineEntry::Gate {
                at,
                phase,
                passed,
                checks,
            } => Self::Gate {
                at: at.to_rfc3339(),
                phase: phase.to_string(),
                passed,
                checks: checks.into_iter().map(GateCheckView::from).collect(),
            },
            TimelineEntry::RunFailed { at, phase, message } => Self::RunFailed {
                at: at.to_rfc3339(),
                phase: phase.to_string(),
                message,
            },
        }
    }
}

impl fmt::Display for TimelineView {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
