use std::fmt;

use serde::{Deserialize, Serialize};

use super::timeline_view::TimelineEntryView;
use crate::domain::task_log::activity::Activity;
use crate::domain::task_log::activity_entry::ActivityEntry;

/// What happened to the tasks of a project, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityView {
    pub entries: Vec<ActivityEntryView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityEntryView {
    pub task: String,
    #[serde(default)]
    pub number: Option<u32>,
    pub title: Option<String>,
    pub entry: TimelineEntryView,
}

impl From<Activity> for ActivityView {
    fn from(activity: Activity) -> Self {
        Self {
            entries: activity
                .0
                .into_iter()
                .map(ActivityEntryView::from)
                .collect(),
        }
    }
}

impl From<ActivityEntry> for ActivityEntryView {
    fn from(activity: ActivityEntry) -> Self {
        Self {
            task: activity.task.to_string(),
            number: activity.number.map(|number| number.value()),
            title: activity.title.map(|title| title.to_string()),
            entry: activity.entry.into(),
        }
    }
}

/// One line per entry: `<task>  <the entry as the timeline prints it>`.
impl fmt::Display for ActivityView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.entries.is_empty() {
            return writeln!(f, "nothing happened yet");
        }
        self.entries
            .iter()
            .try_for_each(|entry| write!(f, "{}  {}", entry.task, entry.entry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_print_each_activity_entry_after_its_task() {
        let entry = |task: &str, at: &str, event: &str| ActivityEntryView {
            task: task.to_string(),
            number: None,
            title: None,
            entry: TimelineEntryView::History {
                at: at.to_string(),
                phase: "backlog".to_string(),
                event: event.to_string(),
                from: "backlog".to_string(),
                to: "planning".to_string(),
                note: None,
                details: None,
            },
        };
        let view = ActivityView {
            entries: vec![
                entry("add-due-dates", "2026-12-02T12:00:00+00:00", "started"),
                entry("fix-login", "2026-12-02T11:00:00+00:00", "started"),
            ],
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  2026-12-02 12:00:00  [backlog] -> [planning]  started\n\
             fix-login  2026-12-02 11:00:00  [backlog] -> [planning]  started\n"
        );
    }

    #[test]
    fn it_should_say_nothing_happened_without_activity() {
        let view = ActivityView { entries: vec![] };

        assert_eq!(view.to_string(), "nothing happened yet\n");
    }
}
