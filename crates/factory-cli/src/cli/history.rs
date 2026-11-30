use std::fmt;

use serde::Serialize;

use super::error::CliError;
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::history_entry::HistoryEntry;
use factory_core::domain::task::task_slug::TaskSlug;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HistoryEntryView {
    pub at: String,
    pub event: String,
    pub from: String,
    pub to: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct HistoryView(pub Vec<HistoryEntryView>);

pub fn run(finder: &TaskFinder, task: String) -> Result<HistoryView, CliError> {
    let slug = TaskSlug::new(task)?;
    let entries = finder.find(&slug)?.history;
    Ok(HistoryView(
        entries.into_iter().map(HistoryEntryView::from).collect(),
    ))
}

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
    use crate::cli::test_support::{SLUG, after, some_task, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_show_everything_that_happened_to_a_task() {
        let dir = TestFactoryDir::new();
        let task = after(
            after(
                some_task(),
                "started",
                Phase::Backlog,
                Phase::Planning,
                None,
            ),
            "gate failed",
            Phase::Planning,
            Phase::Planning,
            Some("change validates"),
        );
        let finder = TaskFinder::new(task_repository(&dir, &[task]));

        let response = run(&finder, SLUG.to_string());

        assert_eq!(
            response,
            Ok(HistoryView(vec![
                entry("created", "backlog", "backlog", None),
                entry("started", "backlog", "planning", None),
                entry(
                    "gate failed",
                    "planning",
                    "planning",
                    Some("change validates")
                ),
            ]))
        );
    }

    #[test]
    fn it_should_fail_to_show_the_history_of_a_missing_task() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(
            run(&finder, SLUG.to_string()),
            Err(CliError::new("task 'add-due-dates' not found"))
        );
    }

    fn entry(event: &str, from: &str, to: &str, note: Option<&str>) -> HistoryEntryView {
        HistoryEntryView {
            at: "2026-01-01T00:00:00+00:00".to_string(),
            event: event.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            note: note.map(String::from),
        }
    }
}
