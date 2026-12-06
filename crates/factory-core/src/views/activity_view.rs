use std::fmt;

use serde::{Deserialize, Serialize};

use super::timeline_view::TimelineEntryView;
use crate::domain::task_log::activity::{Activity, ActivityEntry};

/// What happened to the tasks of a project, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityView {
    pub entries: Vec<ActivityEntryView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityEntryView {
    pub task: String,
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
