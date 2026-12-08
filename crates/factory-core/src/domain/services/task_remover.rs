use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskRemover {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskRemover {
    pub fn new(tasks: Arc<dyn TaskRepository>, locks: Arc<dyn TaskLockRepository>) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            locks,
        }
    }
}

pub trait TaskRemoverApi: Send + Sync {
    /// Deletes the record of a task that is in the backlog, cancelled or
    /// deployed, which frees its slug. A task in flight must be cancelled
    /// first. Holds the task's lock, and forgets it with the record.
    /// Returns the task as it was.
    fn remove(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskRemoverApi for TaskRemover {
    fn remove(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        task.ensure_removable()?;
        self.tasks.delete(slug)?;
        self.locks.forget(slug)?;
        Ok(task)
    }
}
