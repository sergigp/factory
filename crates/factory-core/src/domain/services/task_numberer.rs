use std::sync::Arc;

use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

/// Gives the tasks stored before numbers theirs.
pub struct TaskNumberer {
    tasks: Arc<dyn TaskRepository>,
}

impl TaskNumberer {
    pub fn new(tasks: Arc<dyn TaskRepository>) -> Self {
        Self { tasks }
    }
}

pub trait TaskNumbererApi: Send + Sync {
    /// The numbers the project's unnumbered tasks get, by creation date.
    fn unnumbered(&self) -> Result<Vec<(TaskSlug, TaskNumber)>, TaskError>;
    /// Gives the task `number` unless it has one already; the task as stored.
    /// The caller holds the task's lock.
    fn number(&self, slug: &TaskSlug, number: TaskNumber) -> Result<Task, TaskError>;
}

impl TaskNumbererApi for TaskNumberer {
    fn unnumbered(&self) -> Result<Vec<(TaskSlug, TaskNumber)>, TaskError> {
        Ok(TaskNumber::for_unnumbered(&self.tasks.list()?))
    }

    fn number(&self, slug: &TaskSlug, number: TaskNumber) -> Result<Task, TaskError> {
        let task = self
            .tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))?;
        if task.number.is_some() {
            return Ok(task);
        }
        let numbered = task.with_number(number);
        self.tasks.save(&numbered)?;
        Ok(numbered)
    }
}
