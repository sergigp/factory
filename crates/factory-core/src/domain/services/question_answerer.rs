use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::question::errors::QuestionError;
use crate::domain::question::question::Question;
use crate::domain::question::question_id::QuestionId;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct QuestionAnswerer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    questions: Arc<dyn QuestionRepository>,
    clock: Arc<dyn Clock>,
}

impl QuestionAnswerer {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            questions,
            clock,
        }
    }
}

pub trait QuestionAnswererApi: Send + Sync {
    /// A human answers a task that needs them: its questions by id, and
    /// anything else in their own words. The task resumes in the same phase
    /// with its rounds reset. A question left open is handed to the agent's
    /// recommendation, so resuming never leaves a question waiting. Nothing
    /// is answered if any answer is not valid.
    fn answer(
        &self,
        slug: &TaskSlug,
        answers: &[(QuestionId, String)],
        comment: Option<String>,
    ) -> Result<Task, QuestionError>;
}

impl QuestionAnswererApi for QuestionAnswerer {
    fn answer(
        &self,
        slug: &TaskSlug,
        answers: &[(QuestionId, String)],
        comment: Option<String>,
    ) -> Result<Task, QuestionError> {
        let task = self.finder.find(slug)?;
        let resumed = task.answer(note(answers, comment), self.clock.now())?;
        let questions = self.questions.list(slug)?;
        let answered = answers
            .iter()
            .map(|(id, answer)| Question::find_in(&questions, *id)?.answer(answer.clone()))
            .collect::<Result<Vec<Question>, QuestionError>>()?;

        self.save_all(slug, &answered)?;
        self.leave_the_rest_to_the_agent(slug)?;
        self.tasks.save(&resumed)?;
        Ok(resumed)
    }
}

impl QuestionAnswerer {
    fn save_all(&self, slug: &TaskSlug, questions: &[Question]) -> Result<(), QuestionError> {
        Ok(questions
            .iter()
            .try_for_each(|question| self.questions.save(slug, question))?)
    }

    fn leave_the_rest_to_the_agent(&self, slug: &TaskSlug) -> Result<(), QuestionError> {
        let defaulted: Vec<Question> = self
            .questions
            .list(slug)?
            .into_iter()
            .filter(Question::is_open)
            .map(Question::left_to_recommendation)
            .collect();
        self.save_all(slug, &defaulted)
    }
}

/// The answer as the task's history keeps it: `Q1=a, Q2=only on weekdays;
/// and keep it small`.
fn note(answers: &[(QuestionId, String)], comment: Option<String>) -> Option<String> {
    let by_id = answers
        .iter()
        .map(|(id, answer)| format!("{id}={}", answer.trim()))
        .collect::<Vec<_>>()
        .join(", ");
    let parts: Vec<String> = [Some(by_id), comment]
        .into_iter()
        .flatten()
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}
