use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_usage::SessionUsage;
use crate::domain::task_log::timeline::{SessionStart, Timeline};
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::text_files;

/// How much of the end of a session log is read for what the session used.
const USAGE_TAIL_BYTES: u64 = 256 * 1024;

pub struct TimelineFinder {
    finder: TaskFinder,
    log: Arc<dyn TaskLogRepository>,
    paths: FactoryPaths,
}

impl TimelineFinder {
    pub fn new(finder: TaskFinder, log: Arc<dyn TaskLogRepository>, paths: FactoryPaths) -> Self {
        Self { finder, log, paths }
    }
}

pub trait TimelineFinderApi: Send + Sync {
    /// The task's history, its factory log and its agent sessions, merged
    /// oldest first. Fails if the task does not exist.
    fn find(&self, slug: &TaskSlug) -> Result<Timeline, TaskError>;
    /// The task's timeline with no session usage: no log is read.
    fn find_without_usage(&self, task: &Task) -> Result<Timeline, TaskError>;
}

impl TimelineFinderApi for TimelineFinder {
    fn find(&self, slug: &TaskSlug) -> Result<Timeline, TaskError> {
        let task = self.finder.find(slug)?;
        Ok(Timeline::merge(
            task.history,
            self.log.list(slug)?,
            self.sessions(slug)?,
        ))
    }

    fn find_without_usage(&self, task: &Task) -> Result<Timeline, TaskError> {
        Ok(Timeline::merge(
            task.history.clone(),
            self.log.list(&task.slug)?,
            self.session_starts(&task.slug)?,
        ))
    }
}

impl TimelineFinder {
    /// The sessions of the task, by the names of their logs only.
    fn session_starts(&self, slug: &TaskSlug) -> Result<Vec<SessionStart>, TaskError> {
        let dir = self.paths.agent_logs_dir(slug);
        Ok(text_files::list(&dir)?
            .into_iter()
            .filter_map(|(name, _)| SessionStart::from_log_name(&name))
            .collect())
    }

    /// The sessions whose logs are in the task's agent logs, by when they
    /// started, with what each used; a file named like no session's log is
    /// not one.
    fn sessions(&self, slug: &TaskSlug) -> Result<Vec<SessionStart>, TaskError> {
        let dir = self.paths.agent_logs_dir(slug);
        text_files::list(&dir)?
            .into_iter()
            .filter_map(|(name, _)| SessionStart::from_log_name(&name))
            .map(|start| {
                let tail = text_files::tail(&dir.join(&start.log), USAGE_TAIL_BYTES)?;
                Ok(start.with_usage(SessionUsage::from_log_tail(&tail)))
            })
            .collect()
    }
}
