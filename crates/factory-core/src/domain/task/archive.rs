use chrono::{DateTime, Utc};

use super::archive_page::ArchivePage;
use super::archive_sort::ArchiveSort;
use super::ending::Ending;
use super::task::Task;

/// How many archived tasks matching the search ended each way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArchiveCounts {
    pub all: usize,
    pub merged: usize,
    pub closed: usize,
    pub cancelled: usize,
}

/// A page of the archived tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    pub tasks: Vec<Task>,
    /// Over the tasks matching the search, whatever the ending and page.
    pub counts: ArchiveCounts,
    pub more: bool,
}

impl Archive {
    /// Archived tasks matching the search, counted; then the ending kept,
    /// ordered by `page.sort()`: newest `ended_at`, highest cost or most
    /// agent seconds first; ties newest `ended_at`, then slug. Then `offset`
    /// skipped, `limit` taken.
    pub fn of(tasks: Vec<Task>, start_of_today: DateTime<Utc>, page: &ArchivePage) -> Self {
        let mut matching: Vec<(DateTime<Utc>, Ending, Task)> = tasks
            .into_iter()
            .filter(|task| task.is_archived(start_of_today))
            .filter(|task| Self::matches(task, page.search()))
            .filter_map(|task| Some((task.ended_at()?, task.ending()?, task)))
            .collect();
        let counts = Self::count(matching.iter().map(|(_, ending, _)| *ending));
        matching.retain(|(_, ending, _)| page.ending().is_none_or(|kept| kept == *ending));
        matching.sort_by(|(a_at, _, a), (b_at, _, b)| {
            Self::rank(b, page.sort())
                .cmp(&Self::rank(a, page.sort()))
                .then(b_at.cmp(a_at))
                .then(a.slug.as_str().cmp(b.slug.as_str()))
        });
        let after_offset = matching.len().saturating_sub(page.offset());
        Self {
            more: after_offset > page.limit(),
            tasks: matching
                .into_iter()
                .skip(page.offset())
                .take(page.limit())
                .map(|(_, _, task)| task)
                .collect(),
            counts,
        }
    }

    /// What the sort orders by before the end time: nothing for newest.
    fn rank(task: &Task, sort: ArchiveSort) -> u64 {
        let usage = task.usage.unwrap_or_default();
        match sort {
            ArchiveSort::Newest => 0,
            ArchiveSort::Cost => usage.cost_micros(),
            ArchiveSort::Longest => usage.seconds(),
        }
    }

    fn matches(task: &Task, search: Option<&str>) -> bool {
        let Some(search) = search else {
            return true;
        };
        task.description.as_str().to_lowercase().contains(search)
            || task
                .title
                .as_ref()
                .is_some_and(|title| title.to_string().to_lowercase().contains(search))
    }

    fn count(endings: impl Iterator<Item = Ending>) -> ArchiveCounts {
        endings.fold(ArchiveCounts::default(), |counts, ending| ArchiveCounts {
            all: counts.all + 1,
            merged: counts.merged + usize::from(ending == Ending::Merged),
            closed: counts.closed + usize::from(ending == Ending::PullRequestClosed),
            cancelled: counts.cancelled + usize::from(ending == Ending::Cancelled),
        })
    }
}
