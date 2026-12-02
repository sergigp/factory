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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.entries.iter().try_for_each(|entry| entry.fmt(f))
    }
}

/// One line, `YYYY-MM-DD HH:MM:SS  [<phase>]  <what>`.
impl fmt::Display for TimelineEntryView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::History {
                at,
                event,
                from,
                to,
                note,
                ..
            } => {
                let phases = match from == to {
                    true => format!("[{from}]"),
                    false => format!("[{from}] -> [{to}]"),
                };
                let note = note.as_ref().map(|note| format!(": {note}"));
                writeln!(
                    f,
                    "{}  {phases}  {event}{}",
                    when(at),
                    note.unwrap_or_default()
                )
            }
            Self::Session {
                at,
                phase,
                log,
                ended,
                seconds,
                outcome,
            } => {
                let ended = ended.as_deref().unwrap_or("no end recorded");
                let duration = seconds
                    .map(|seconds| format!(", {}m {}s", seconds / 60, seconds % 60))
                    .unwrap_or_default();
                let outcome = outcome.as_deref().unwrap_or("nothing");
                writeln!(
                    f,
                    "{}  [{phase}]  session {log}: {ended}{duration}, reported {outcome}",
                    when(at)
                )
            }
            Self::Gate { .. } => Ok(()),
            Self::RunFailed { at, phase, message } => {
                writeln!(f, "{}  [{phase}]  run failed: {message}", when(at))
            }
        }
    }
}

/// An RFC 3339 time as `YYYY-MM-DD HH:MM:SS`; one shorter is shown as it is.
fn when(at: &str) -> String {
    at.get(..19).unwrap_or(at).replace('T', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_print_a_session_line() {
        let view = TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![TimelineEntryView::Session {
                at: "2026-12-02T11:50:00+00:00".to_string(),
                phase: "building".to_string(),
                log: "20261202T115000Z-building.jsonl".to_string(),
                ended: Some("the agent exited with status 1".to_string()),
                seconds: Some(75),
                outcome: None,
            }],
        };

        assert_eq!(
            view.to_string(),
            "2026-12-02 11:50:00  [building]  session 20261202T115000Z-building.jsonl: the \
             agent exited with status 1, 1m 15s, reported nothing\n"
        );
    }
}
