use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_start::SessionStart;
use crate::domain::task_log::timeline::Timeline;
use crate::infrastructure::repositories::claude_session_log_repository::SessionLogRepository;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;

pub struct TimelineFinder {
    finder: TaskFinder,
    log: Arc<dyn TaskLogRepository>,
    session_logs: Arc<dyn SessionLogRepository>,
}

impl TimelineFinder {
    pub fn new(
        finder: TaskFinder,
        log: Arc<dyn TaskLogRepository>,
        session_logs: Arc<dyn SessionLogRepository>,
    ) -> Self {
        Self {
            finder,
            log,
            session_logs,
        }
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
            self.session_logs.list(&task.slug)?,
        ))
    }
}

impl TimelineFinder {
    /// The sessions whose logs are in the task's agent logs, by when they
    /// started, with what each used.
    fn sessions(&self, slug: &TaskSlug) -> Result<Vec<SessionStart>, TaskError> {
        self.session_logs
            .list(slug)?
            .into_iter()
            .map(|start| {
                let usage = self.session_logs.find_usage(slug, &start.log)?;
                Ok(start.with_usage(usage))
            })
            .collect()
    }
}
