use super::timeline_entry::TimelineEntry;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_title::TaskTitle;

/// One timeline entry with the task it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEntry {
    pub task: TaskSlug,
    pub number: Option<TaskNumber>,
    pub title: Option<TaskTitle>,
    pub entry: TimelineEntry,
}
