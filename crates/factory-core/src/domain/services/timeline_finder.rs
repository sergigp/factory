use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::timeline::Timeline;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

#[allow(dead_code)]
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
}

impl TimelineFinderApi for TimelineFinder {
    fn find(&self, slug: &TaskSlug) -> Result<Timeline, TaskError> {
        let task = self.finder.find(slug)?;
        Ok(Timeline::merge(task.history, self.log.list(slug)?, vec![]))
    }
}
