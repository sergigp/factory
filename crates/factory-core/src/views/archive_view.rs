use std::fmt;

use serde::{Deserialize, Serialize};

use super::micro_dollars::{self, dollars_text};
use crate::domain::task::archive_sort::ArchiveSort;

use crate::domain::task::archive::Archive;
use crate::domain::task::archive_counts::ArchiveCounts;
use crate::domain::task::task::Task;

/// A page of the archived tasks, in the order asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveView {
    pub tasks: Vec<ArchivedTaskView>,
    pub counts: ArchiveCountsView,
    pub more: bool,
    /// The offset asked for, to say the next one in the text. Not sent.
    #[serde(skip)]
    pub offset: usize,
    /// The sort asked for, to say it in the `more:` line. Not sent.
    #[serde(skip)]
    pub sort: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivedTaskView {
    pub slug: String,
    pub number: Option<u32>,
    pub title: Option<String>,
    pub description: String,
    /// merged, closed or cancelled.
    pub outcome: String,
    pub pull_request_url: Option<String>,
    /// RFC 3339.
    pub closed_at: String,
    #[serde(with = "micro_dollars")]
    pub cost_usd: u64,
    pub agent_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveCountsView {
    pub all: usize,
    pub merged: usize,
    pub closed: usize,
    pub cancelled: usize,
}

impl ArchiveView {
    pub fn new(archive: Archive, offset: usize, sort: ArchiveSort) -> Self {
        Self {
            tasks: archive
                .tasks
                .into_iter()
                .filter_map(ArchivedTaskView::new)
                .collect(),
            counts: archive.counts.into(),
            more: archive.more,
            offset,
            sort: sort.as_str().to_string(),
        }
    }
}

impl ArchivedTaskView {
    fn new(task: Task) -> Option<Self> {
        let (ended_at, ending) = (task.ended_at()?, task.ending()?);
        let usage = task.usage.unwrap_or_default();
        Some(Self {
            slug: task.slug.to_string(),
            number: task.number.map(|number| number.value()),
            title: task.title.map(|title| title.to_string()),
            description: task.description.to_string(),
            outcome: ending.as_str().to_string(),
            pull_request_url: task.pull_request_url,
            closed_at: ended_at.to_rfc3339(),
            cost_usd: usage.cost_micros(),
            agent_seconds: usage.seconds(),
        })
    }

    /// `PR #<n>` from the last segment of the pull request's URL, or `-`.
    fn pull_request_text(&self) -> String {
        self.pull_request_url
            .as_deref()
            .and_then(|url| url.rsplit('/').next())
            .and_then(|number| number.parse::<u32>().ok())
            .map_or_else(|| "-".to_string(), |number| format!("PR #{number}"))
    }
}

/// Agent time as the list says it: "-" for none, "<1 m", "40 m",
/// "3 h 10 m".
pub fn took_text(seconds: u64) -> String {
    let minutes = seconds / 60;
    match (seconds, minutes / 60) {
        (0, _) => "-".to_string(),
        (1..60, _) => "<1 m".to_string(),
        (_, 0) => format!("{minutes} m"),
        (_, hours) => format!("{hours} h {:02} m", minutes % 60),
    }
}

impl From<ArchiveCounts> for ArchiveCountsView {
    fn from(counts: ArchiveCounts) -> Self {
        Self {
            all: counts.all,
            merged: counts.merged,
            closed: counts.closed,
            cancelled: counts.cancelled,
        }
    }
}

/// `<YYYY-MM-DD>  <outcome:9> <PR #n or -:8> <took:9> <cost:8> <slug>[  <title>]`
/// per task, then `more: factory list --archived[ --sort <s>] --offset <n>`;
/// or `no archived tasks`.
impl fmt::Display for ArchiveView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.tasks.is_empty() {
            return writeln!(f, "no archived tasks");
        }
        for task in &self.tasks {
            write!(
                f,
                "{}  {:<9} {:<8} {:<9} {:<8} {}",
                task.closed_at.get(..10).unwrap_or(&task.closed_at),
                task.outcome,
                task.pull_request_text(),
                took_text(task.agent_seconds),
                dollars_text(task.cost_usd),
                task.slug
            )?;
            if let Some(title) = &task.title {
                write!(f, "  {title}")?;
            }
            writeln!(f)?;
        }
        if self.more {
            let sort = if self.sort == ArchiveSort::Newest.as_str() {
                String::new()
            } else {
                format!(" --sort {}", self.sort)
            };
            writeln!(
                f,
                "more: factory list --archived{sort} --offset {}",
                self.offset + self.tasks.len()
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_print_one_line_per_archived_task() {
        let view = view(
            vec![
                task(
                    "pin-todos",
                    "merged",
                    Some("https://github.com/o/r/pull/41"),
                    Some("Pin todos"),
                ),
                task("remote-sync", "cancelled", None, None),
            ],
            true,
        );

        assert_eq!(
            view.to_string(),
            "2026-12-01  merged    PR #41   -         $0.00    pin-todos  Pin todos\n\
             2026-12-01  cancelled -        -         $0.00    remote-sync\n\
             more: factory list --archived --offset 52\n"
        );
    }

    #[test]
    fn it_should_say_agent_time_in_hours_and_minutes() {
        assert_eq!(
            [0, 59, 2_400, 11_400, 14_700].map(took_text),
            ["-", "<1 m", "40 m", "3 h 10 m", "4 h 05 m"]
        );
    }

    #[test]
    fn it_should_say_there_are_no_archived_tasks_in_text() {
        assert_eq!(view(vec![], false).to_string(), "no archived tasks\n");
    }

    fn task(slug: &str, outcome: &str, url: Option<&str>, title: Option<&str>) -> ArchivedTaskView {
        ArchivedTaskView {
            slug: slug.to_string(),
            number: None,
            title: title.map(str::to_string),
            description: "d".to_string(),
            outcome: outcome.to_string(),
            pull_request_url: url.map(str::to_string),
            closed_at: "2026-12-01T10:00:00+00:00".to_string(),
            cost_usd: 0,
            agent_seconds: 0,
        }
    }

    fn view(tasks: Vec<ArchivedTaskView>, more: bool) -> ArchiveView {
        ArchiveView {
            tasks,
            counts: ArchiveCountsView {
                all: 0,
                merged: 0,
                closed: 0,
                cancelled: 0,
            },
            more,
            offset: 50,
            sort: "newest".to_string(),
        }
    }
}
