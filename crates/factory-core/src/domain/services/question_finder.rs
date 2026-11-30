use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::question::errors::QuestionError;
use crate::domain::question::question::Question;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct QuestionFinder {
    finder: TaskFinder,
    questions: Arc<dyn QuestionRepository>,
}

impl QuestionFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, questions: Arc<dyn QuestionRepository>) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            questions,
        }
    }
}

pub trait QuestionFinderApi: Send + Sync {
    /// Every question the task asked, with its answer, in the order asked.
    /// Fails if the task does not exist.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Question>, QuestionError>;
}

impl QuestionFinderApi for QuestionFinder {
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Question>, QuestionError> {
        self.finder.find(slug)?;
        Ok(self.questions.list(slug)?)
    }
}
