use std::fs;

use anyhow::Context;

use crate::domain::change::change::Change;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::process;

const DETAIL_LINES: usize = 20;

pub trait ChangeRepository: Send + Sync {
    /// The task's OpenSpec change as it is in the task's worktree.
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<Change>>;
}

/// Reads the change named after the task from the task's worktree, and asks
/// the OpenSpec CLI whether it validates.
pub struct OpenspecChangeRepository {
    paths: FactoryPaths,
}

impl OpenspecChangeRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl ChangeRepository for OpenspecChangeRepository {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<Change>> {
        let worktree = self.paths.worktree(slug);
        let change_dir = worktree
            .join("openspec")
            .join("changes")
            .join(slug.as_str());
        if !change_dir.exists() {
            return Ok(None);
        }

        let validation = process::run(
            "openspec",
            &[
                "validate",
                slug.as_str(),
                "--type",
                "change",
                "--no-interactive",
            ],
            &worktree,
        )?;
        let tasks_file = change_dir.join("tasks.md");
        let tasks = if tasks_file.exists() {
            fs::read_to_string(&tasks_file)
                .with_context(|| format!("could not read {}", tasks_file.display()))?
        } else {
            String::new()
        };
        let (tasks_total, tasks_done) = count_tasks(&tasks);

        Ok(Some(Change {
            valid: validation.success,
            validation_detail: validation.tail(DETAIL_LINES),
            tasks_total,
            tasks_done,
        }))
    }
}

/// Counts the checkboxes in a change's `tasks.md`: (total, ticked).
fn count_tasks(tasks: &str) -> (u32, u32) {
    tasks
        .lines()
        .map(str::trim_start)
        .filter_map(|line| {
            line.strip_prefix("- [")
                .or_else(|| line.strip_prefix("* ["))
        })
        .filter_map(|rest| match rest.as_bytes() {
            [b' ', b']', ..] => Some(false),
            [b'x' | b'X', b']', ..] => Some(true),
            _ => None,
        })
        .fold((0, 0), |(total, done), ticked| {
            (total + 1, done + u32::from(ticked))
        })
}

#[cfg(any(test, feature = "test-support"))]
pub struct FakeChangeRepository {
    changes: std::collections::HashMap<TaskSlug, Change>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeChangeRepository {
    pub fn empty() -> Self {
        Self {
            changes: std::collections::HashMap::new(),
        }
    }

    pub fn with(slug: &TaskSlug, change: Change) -> Self {
        Self {
            changes: std::collections::HashMap::from([(slug.clone(), change)]),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ChangeRepository for FakeChangeRepository {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<Change>> {
        Ok(self.changes.get(slug).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_count_ticked_and_open_tasks() {
        let tasks = "## 1. Storage\n\n- [x] 1.1 Add the column\n- [X] 1.2 Migrate\n  - [ ] nested\n\n## 2. CLI\n* [ ] 2.1 Flag\n- not a task\n- [link](x)\n";

        assert_eq!(count_tasks(tasks), (4, 2));
    }

    #[test]
    fn it_should_count_no_tasks_in_an_empty_file() {
        assert_eq!(count_tasks(""), (0, 0));
    }

    #[test]
    fn it_should_find_nothing_if_the_worktree_has_no_change() {
        let dir = TestFactoryDir::new();
        let repository = OpenspecChangeRepository::new(dir.paths());

        assert_eq!(
            repository
                .find(&TaskSlug::new("add-due-dates").unwrap())
                .unwrap(),
            None
        );
    }
}
