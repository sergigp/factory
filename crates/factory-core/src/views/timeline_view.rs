use std::fmt;

use serde::{Deserialize, Serialize};

use super::gate_view::GateCheckView;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::timeline::Timeline;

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
    pub fn new(slug: &TaskSlug, _timeline: Timeline) -> Self {
        Self {
            slug: slug.to_string(),
            entries: vec![],
        }
    }
}

impl fmt::Display for TimelineView {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
