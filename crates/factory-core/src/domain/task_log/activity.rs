use super::activity_page::ActivityPage;
use super::timeline::{Timeline, TimelineEntry};
use crate::domain::task::task::Task;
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

/// Every task's timeline entries, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity(pub Vec<ActivityEntry>);

impl Activity {
    /// Newest first (ties by slug), only older than `page.before()`, at most
    /// `page.limit()`.
    pub fn of(timelines: Vec<(Task, Timeline)>, page: &ActivityPage) -> Self {
        let mut entries: Vec<ActivityEntry> = timelines
            .into_iter()
            .flat_map(|(task, timeline)| {
                timeline
                    .0
                    .into_iter()
                    .rev()
                    .map(move |entry| ActivityEntry {
                        task: task.slug.clone(),
                        number: task.number,
                        title: task.title.clone(),
                        entry,
                    })
            })
            .filter(|activity| {
                page.before()
                    .is_none_or(|before| activity.entry.at() < before)
            })
            .collect();
        entries.sort_by(|a, b| {
            b.entry
                .at()
                .cmp(&a.entry.at())
                .then_with(|| a.task.as_str().cmp(b.task.as_str()))
        });
        entries.truncate(page.limit());
        Self(entries)
    }
}
