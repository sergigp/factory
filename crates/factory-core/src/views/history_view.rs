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
