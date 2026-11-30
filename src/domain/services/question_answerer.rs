use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct QuestionAnswerer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl QuestionAnswerer {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            clock,
        }
    }
}

pub trait QuestionAnswererApi: Send + Sync {
    /// A human answers a task that needs them. The task resumes in the same
    /// phase with its rounds reset.
    fn answer(&self, slug: &TaskSlug, answer: Option<String>) -> Result<Task, TaskError>;
}

impl QuestionAnswererApi for QuestionAnswerer {
    fn answer(&self, slug: &TaskSlug, answer: Option<String>) -> Result<Task, TaskError> {
        let resumed = self.finder.find(slug)?.answer(answer, self.clock.now())?;
        self.tasks.save(&resumed)?;
        Ok(resumed)
    }
}
