use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::history_entry::HistoryEntry;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntryView {
    pub at: String,
    pub event: String,
    pub from: String,
    pub to: String,
    pub note: Option<String>,
}

/// Everything that happened to a task, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HistoryView(pub Vec<HistoryEntryView>);

impl From<HistoryEntry> for HistoryEntryView {
    fn from(entry: HistoryEntry) -> Self {
        Self {
            at: entry.at.to_rfc3339(),
            event: entry.event,
            from: entry.from.to_string(),
            to: entry.to.to_string(),
            note: entry.note,
        }
    }
}

impl From<Vec<HistoryEntry>> for HistoryView {
    fn from(entries: Vec<HistoryEntry>) -> Self {
        Self(entries.into_iter().map(HistoryEntryView::from).collect())
    }
}

impl fmt::Display for HistoryView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|entry| {
            let at = entry.at.get(..19).unwrap_or(&entry.at).replace('T', " ");
            let phases = if entry.from == entry.to {
                format!("[{}]", entry.from)
            } else {
                format!("[{}] -> [{}]", entry.from, entry.to)
            };
            let note = entry
                .note
                .as_ref()
                .map(|note| format!(": {note}"))
                .unwrap_or_default();
            writeln!(f, "{at}  {phases}  {}{note}", entry.event)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_every_entry_oldest_first() {
        let view = HistoryView(vec![
            entry(
                "2026-01-01T10:00:00+00:00",
                "created",
                "backlog",
                "backlog",
                None,
            ),
            entry(
                "2026-01-01T10:05:30.123456+00:00",
                "gate failed",
                "building",
                "building",
                Some("test"),
            ),
            entry(
                "2026-01-01T11:00:00+00:00",
                "advanced",
                "building",
                "verification",
                Some("built"),
            ),
        ]);

        assert_eq!(
            view.to_string(),
            "2026-01-01 10:00:00  [backlog]  created\n\
             2026-01-01 10:05:30  [building]  gate failed: test\n\
             2026-01-01 11:00:00  [building] -> [verification]  advanced: built\n"
        );
    }

    #[test]
    fn it_should_show_a_time_shorter_than_a_full_one_as_it_is() {
        let view = HistoryView(vec![entry(
            "2026-01-01T10",
            "created",
            "backlog",
            "backlog",
            None,
        )]);

        assert_eq!(view.to_string(), "2026-01-01 10  [backlog]  created\n");
    }

    #[test]
    fn it_should_show_nothing_for_an_empty_history() {
        assert_eq!(HistoryView(vec![]).to_string(), "");
    }

    fn entry(at: &str, event: &str, from: &str, to: &str, note: Option<&str>) -> HistoryEntryView {
        HistoryEntryView {
            at: at.to_string(),
            event: event.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            note: note.map(String::from),
        }
    }
}
