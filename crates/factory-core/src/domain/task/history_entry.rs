use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::history_details::HistoryDetails;
use super::outcome::Outcome;
use super::phase::Phase;
use super::task::{AGENT_STARTED, REPORTED_PREFIX};

/// One thing that happened to a task. `from` and `to` are equal when the
/// task stayed in its phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at: DateTime<Utc>,
    pub event: String,
    pub from: Phase,
    pub to: Phase,
    pub note: Option<String>,
    /// What the entry means beyond its event, for the few events that need it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<HistoryDetails>,
}

impl HistoryEntry {
    /// Whether it records that an agent started on the task.
    pub fn is_agent_start(&self) -> bool {
        self.event == AGENT_STARTED
    }

    /// The outcome an agent reported, if this records one: `reported
    /// <outcome>`, or `needs-human` for an agent that stopped for a human.
    pub fn reported_outcome(&self) -> Option<Outcome> {
        match self.event.as_str() {
            event if event == Outcome::NeedsHuman.as_str() => Some(Outcome::NeedsHuman),
            event => event
                .strip_prefix(REPORTED_PREFIX)
                .and_then(|outcome| Outcome::parse(outcome).ok()),
        }
    }
}
