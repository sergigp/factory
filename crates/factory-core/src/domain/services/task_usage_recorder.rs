use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use super::timeline_finder::{TimelineFinder, TimelineFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_usage::TaskUsage;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskUsageRecorder {
    tasks: Arc<dyn TaskRepository>,
    timelines: TimelineFinder,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskUsageRecorder {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        timelines: TimelineFinder,
        locks: Arc<dyn TaskLockRepository>,
    ) -> Self {
        Self {
            tasks,
            timelines,
            locks,
        }
    }
}

pub trait TaskUsageRecorderApi: Send + Sync {
    /// Fills the usage of every task stored without one from its logs, each
    /// under its own lock. One that fails does not stop the others; the
    /// first failure is the error. A lock that cannot be taken stops them.
    fn backfill_all(&self) -> Result<(), TaskError>;
}

impl TaskUsageRecorderApi for TaskUsageRecorder {
    fn backfill_all(&self) -> Result<(), TaskError> {
        let mut failure = None;
        for slug in self.unrecorded()? {
            let _lock = self.locks.acquire(&slug)?;
            if let Err(error) = self.backfill(&slug) {
                failure.get_or_insert(error);
            }
        }
        failure.map_or(Ok(()), Err)
    }
}

impl TaskUsageRecorder {
    /// The project's tasks stored without usage, and those whose record
    /// cannot be read, so that backfilling them says why.
    fn unrecorded(&self) -> Result<Vec<TaskSlug>, TaskError> {
        Ok(self
            .tasks
            .slugs()?
            .into_iter()
            .filter(|slug| {
                self.tasks
                    .find(slug)
                    .map_or(true, |task| task.is_some_and(|task| task.usage.is_none()))
            })
            .collect())
    }

    /// Fills the task's usage from its logs unless it has one.
    fn backfill(&self, slug: &TaskSlug) -> Result<(), TaskError> {
        let task = TaskFinder::new(self.tasks.clone()).find(slug)?;
        if task.usage.is_some() {
            return Ok(());
        }
        let usage = TaskUsage::from_timeline(&self.timelines.find(slug)?);
        Ok(self.tasks.save(&task.with_usage(usage))?)
    }
}
