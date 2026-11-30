use std::sync::Arc;

use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

#[derive(Clone)]
pub struct TaskFinder {
    tasks: Arc<dyn TaskRepository>,
}

impl TaskFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>) -> Self {
        Self { tasks }
    }
}

pub trait TaskFinderApi: Send + Sync {
    /// Every task, oldest first.
    fn list(&self) -> Result<Vec<Task>, TaskError>;
    /// The tasks whose next move is a human's, oldest first.
    fn list_waiting_on_human(&self) -> Result<Vec<Task>, TaskError>;
    /// Fails if the task does not exist.
    fn find(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskFinderApi for TaskFinder {
    fn list(&self) -> Result<Vec<Task>, TaskError> {
        Ok(self.tasks.list()?)
    }

    fn list_waiting_on_human(&self) -> Result<Vec<Task>, TaskError> {
        Ok(self
            .tasks
            .list()?
            .into_iter()
            .filter(Task::waits_on_human)
            .collect())
    }

    fn find(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        self.tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))
    }
}
