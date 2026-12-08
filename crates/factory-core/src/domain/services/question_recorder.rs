use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::question::errors::QuestionError;
use crate::domain::question::question::Question;
use crate::domain::question::question_draft::QuestionDraft;
use crate::domain::question::question_id::QuestionId;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct QuestionRecorder {
    finder: TaskFinder,
    questions: Arc<dyn QuestionRepository>,
    locks: Arc<dyn TaskLockRepository>,
}

impl QuestionRecorder {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        locks: Arc<dyn TaskLockRepository>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            questions,
            locks,
        }
    }
}

pub trait QuestionRecorderApi: Send + Sync {
    /// An agent asks a human something, in the phase the task is in. The
    /// factory names the question with the next id of the task. Asking does
    /// not pause the task: the agent reports needs human once it has asked
    /// everything.
    fn ask(&self, slug: &TaskSlug, draft: QuestionDraft) -> Result<Question, QuestionError>;
}

impl QuestionRecorderApi for QuestionRecorder {
    fn ask(&self, slug: &TaskSlug, draft: QuestionDraft) -> Result<Question, QuestionError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        let taken = self.questions.list(slug)?.into_iter().map(|asked| asked.id);
        let question = Question::ask(QuestionId::after(taken), task.phase, draft)?;
        self.questions.save(slug, &question)?;
        Ok(question)
    }
}
