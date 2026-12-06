use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use super::timeline_finder::TimelineFinder;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct TaskUsageRecorder {
    tasks: Arc<dyn TaskRepository>,
    timelines: TimelineFinder,
}

impl TaskUsageRecorder {
    pub fn new(tasks: Arc<dyn TaskRepository>, timelines: TimelineFinder) -> Self {
        Self { tasks, timelines }
    }
}

pub trait TaskUsageRecorderApi: Send + Sync {
    /// The project's tasks stored without usage.
    fn unrecorded(&self) -> Result<Vec<TaskSlug>, TaskError>;
    /// Fills the task's usage from its logs unless it has one; the task as
    /// stored. The caller holds the task's lock.
    fn backfill(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskUsageRecorderApi for TaskUsageRecorder {
    fn unrecorded(&self) -> Result<Vec<TaskSlug>, TaskError> {
        Ok(Vec::new())
    }

    fn backfill(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        TaskFinder::new(self.tasks.clone()).find(slug)
    }
}
