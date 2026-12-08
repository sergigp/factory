use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_log::SessionLog;

/// The log of one agent session, without its content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogSummaryView {
    /// The log's file name: when the session started and its phase.
    pub name: String,
    pub bytes: u64,
}

/// The logs of a task's agent sessions, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogListView {
    pub slug: String,
    pub logs: Vec<LogSummaryView>,
}

/// What one agent session printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogView {
    pub name: String,
    pub content: String,
}

impl LogListView {
    /// The logs in the order their sessions started: by name, a session
    /// numbered for starting in the same second as another after it.
    pub fn new(slug: &TaskSlug, logs: Vec<SessionLog>) -> Self {
        let mut logs: Vec<LogSummaryView> = logs
            .into_iter()
            .map(|log| LogSummaryView {
                name: log.name,
                bytes: log.bytes,
            })
            .collect();
        logs.sort_by(|a, b| session_order(&a.name).cmp(&session_order(&b.name)));
        Self {
            slug: slug.to_string(),
            logs,
        }
    }
}

/// Where a log's session comes among the task's: `<stem>.jsonl` is the
/// first of its second, `<stem>-<n>.jsonl` the n-th.
fn session_order(name: &str) -> (&str, u32) {
    let stem = name.strip_suffix(".jsonl").unwrap_or(name);
    stem.rsplit_once('-')
        .and_then(|(first, n)| n.parse().ok().map(|n| (first, n)))
        .unwrap_or((stem, 1))
}

impl fmt::Display for LogListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.logs.is_empty() {
            return writeln!(f, "{}  no logs", self.slug);
        }
        self.logs
            .iter()
            .try_for_each(|log| writeln!(f, "{}  {} bytes", log.name, log.bytes))
    }
}

impl fmt::Display for LogView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_list_the_logs_with_their_sizes() {
        let view = LogListView {
            slug: "add-due-dates".to_string(),
            logs: vec![
                log("20260101T100000Z-planning.jsonl", 0),
                log("20260101T110000Z-building.jsonl", 2048),
            ],
        };

        assert_eq!(
            view.to_string(),
            "20260101T100000Z-planning.jsonl  0 bytes\n\
             20260101T110000Z-building.jsonl  2048 bytes\n"
        );
    }

    #[test]
    fn it_should_say_a_task_has_no_logs() {
        let view = LogListView {
            slug: "add-due-dates".to_string(),
            logs: vec![],
        };

        assert_eq!(view.to_string(), "add-due-dates  no logs\n");
    }

    #[test]
    fn it_should_show_a_log_exactly_as_the_agent_printed_it() {
        let view = LogView {
            name: "20260101T100000Z-planning.jsonl".to_string(),
            content: "{\"type\":\"system\"}\n{\"type\":\"result\"}".to_string(),
        };

        assert_eq!(
            view.to_string(),
            "{\"type\":\"system\"}\n{\"type\":\"result\"}"
        );
    }

    fn log(name: &str, bytes: u64) -> LogSummaryView {
        LogSummaryView {
            name: name.to_string(),
            bytes,
        }
    }
}
