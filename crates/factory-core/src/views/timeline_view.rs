use std::fmt;

use serde::{Deserialize, Serialize};

use super::gate_view::GateCheckView;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_usage::SessionUsage;
use crate::domain::task_log::timeline::{Timeline, TimelineEntry};

/// How far the detail of a failed check is indented, under its name.
const DETAIL_INDENT: &str = "          ";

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
        #[serde(default)]
        usage: Option<SessionUsageView>,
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

/// What one agent session used; its cost in dollars on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionUsageView {
    #[serde(with = "micro_dollars")]
    pub cost_usd: u64,
    pub output_tokens: u64,
    pub cache_write_tokens: u64,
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
                usage,
            } => Self::Session {
                at: at.to_rfc3339(),
                phase: phase.to_string(),
                log,
                ended,
                seconds,
                outcome: outcome.map(|outcome| outcome.to_string()),
                usage: usage.map(SessionUsageView::from),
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

impl From<SessionUsage> for SessionUsageView {
    fn from(usage: SessionUsage) -> Self {
        Self {
            cost_usd: usage.cost_micros,
            output_tokens: usage.output_tokens,
            cache_write_tokens: usage.cache_write_tokens,
        }
    }
}

impl fmt::Display for TimelineView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.entries.is_empty() {
            return writeln!(f, "{}  nothing logged", self.slug);
        }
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
                ..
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
            Self::Gate {
                at,
                phase,
                passed,
                checks,
            } => {
                let verdict = if *passed { "passed" } else { "failed" };
                writeln!(f, "{}  [{phase}]  gate {verdict}", when(at))?;
                checks.iter().try_for_each(|check| write_check(f, check))
            }
            Self::RunFailed { at, phase, message } => {
                writeln!(f, "{}  [{phase}]  run failed: {message}", when(at))
            }
        }
    }
}

/// A check under its gate round, and the detail of one that failed, each
/// line indented under it.
fn write_check(f: &mut fmt::Formatter<'_>, check: &GateCheckView) -> fmt::Result {
    let mark = if check.passed { "pass" } else { "FAIL" };
    writeln!(f, "    {mark}  {}", check.name)?;
    if check.passed {
        return Ok(());
    }
    check
        .detail
        .lines()
        .try_for_each(|line| writeln!(f, "{DETAIL_INDENT}{line}"))
}

/// Micro-dollars written and read as a number of dollars.
mod micro_dollars {
    use serde::{Deserialize, Deserializer, Serializer};

    const MICROS_PER_DOLLAR: f64 = 1_000_000.0;

    pub fn serialize<S: Serializer>(micros: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(*micros as f64 / MICROS_PER_DOLLAR)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        let dollars = f64::deserialize(deserializer)?;
        Ok((dollars * MICROS_PER_DOLLAR).round() as u64)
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
                usage: None,
            }],
        };

        assert_eq!(
            view.to_string(),
            "2026-12-02 11:50:00  [building]  session 20261202T115000Z-building.jsonl: the \
             agent exited with status 1, 1m 15s, reported nothing\n"
        );
    }

    #[test]
    fn it_should_print_a_failed_gate_with_its_checks() {
        let view = TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![TimelineEntryView::Gate {
                at: "2026-12-02T12:04:00+00:00".to_string(),
                phase: "building".to_string(),
                passed: false,
                checks: vec![
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", false, "`cargo clippy` failed:\nwarning: unused"),
                ],
            }],
        };

        assert_eq!(
            view.to_string(),
            "2026-12-02 12:04:00  [building]  gate failed\n\
             \x20   pass  build\n\
             \x20   pass  test\n\
             \x20   FAIL  lint\n\
             \x20         `cargo clippy` failed:\n\
             \x20         warning: unused\n"
        );
    }

    #[test]
    fn it_should_print_history_lines_with_the_phases_they_moved_between() {
        let history = |event: &str, from: &str, to: &str| TimelineEntryView::History {
            at: "2026-12-02T11:00:00+00:00".to_string(),
            phase: from.to_string(),
            event: event.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            note: None,
        };
        let view = TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog"),
                history("started", "backlog", "planning"),
            ],
        };

        assert_eq!(
            view.to_string(),
            "2026-12-02 11:00:00  [backlog]  created\n\
             2026-12-02 11:00:00  [backlog] -> [planning]  started\n"
        );
    }

    #[test]
    fn it_should_say_a_task_has_nothing_logged() {
        let view = TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![],
        };

        assert_eq!(view.to_string(), "add-due-dates  nothing logged\n");
    }

    fn check(name: &str, passed: bool, detail: &str) -> GateCheckView {
        GateCheckView {
            name: name.to_string(),
            passed,
            detail: detail.to_string(),
        }
    }
}
