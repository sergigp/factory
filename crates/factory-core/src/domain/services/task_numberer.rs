use std::sync::Arc;

use crate::domain::task::errors::TaskError;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

/// Gives the tasks stored before numbers theirs.
pub struct TaskNumberer {
    tasks: Arc<dyn TaskRepository>,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskNumberer {
    pub fn new(tasks: Arc<dyn TaskRepository>, locks: Arc<dyn TaskLockRepository>) -> Self {
        Self { tasks, locks }
    }
}

pub trait TaskNumbererApi: Send + Sync {
    /// Numbers the project's unnumbered tasks, by creation date, holding the
    /// creation lock so no task is created meanwhile.
    fn number_all(&self) -> Result<(), TaskError>;
    /// Numbers the project's unnumbered tasks, by creation date, each under
    /// its own lock. The caller holds the creation lock.
    fn number_unnumbered(&self) -> Result<(), TaskError>;
}

impl TaskNumbererApi for TaskNumberer {
    fn number_all(&self) -> Result<(), TaskError> {
        let _lock = self.locks.acquire_creation()?;
        self.number_unnumbered()
    }

    fn number_unnumbered(&self) -> Result<(), TaskError> {
        for (slug, number) in self.unnumbered()? {
            let _lock = self.locks.acquire(&slug)?;
            self.number(&slug, number)?;
        }
        Ok(())
    }
}

impl TaskNumberer {
    /// The numbers the project's unnumbered tasks get, by creation date.
    fn unnumbered(&self) -> Result<Vec<(TaskSlug, TaskNumber)>, TaskError> {
        Ok(TaskNumber::for_unnumbered(&self.tasks.list()?))
    }

    /// Gives the task `number` unless it has one already.
    fn number(&self, slug: &TaskSlug, number: TaskNumber) -> Result<(), TaskError> {
        let task = self
            .tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))?;
        if task.number.is_some() {
            return Ok(());
        }
        Ok(self.tasks.save(&task.with_number(number))?)
    }
}
