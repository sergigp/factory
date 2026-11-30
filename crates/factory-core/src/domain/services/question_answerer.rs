use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::question::errors::QuestionError;
use crate::domain::question::question::Question;
use crate::domain::question::question_id::QuestionId;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct QuestionAnswerer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    clock: Arc<dyn Clock>,
}

impl QuestionAnswerer {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        findings: Arc<dyn FindingRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            questions,
            findings,
            clock,
        }
    }
}

pub trait QuestionAnswererApi: Send + Sync {
    /// A human answers a task that needs them: its questions by id, and
    /// anything else in their own words. The task resumes in the same phase
    /// with its rounds reset. A question left open is handed to the agent's
    /// recommendation, so resuming never leaves a question waiting. Nothing
    /// is answered if any answer is not valid. A task whose findings wait
    /// for a decision is not answered: deciding them is what resumes it.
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
        self.ensure_no_decision_pending(slug)?;
        let questions = self.questions.list(slug)?;
        let answered = answers
            .iter()
            .map(|(id, answer)| Question::find_in(&questions, *id)?.answer(answer.clone()))
            .collect::<Result<Vec<Question>, QuestionError>>()?;
        let left = left_to_the_agent(&questions, answers);
        let resumed = task.answer(note(answers, &left, &comment), comment, self.clock.now())?;

        self.save_all(slug, &answered)?;
        self.leave_the_rest_to_the_agent(slug)?;
        self.tasks.save(&resumed)?;
        Ok(resumed)
    }
}

impl QuestionAnswerer {
    fn ensure_no_decision_pending(&self, slug: &TaskSlug) -> Result<(), QuestionError> {
        let waiting: Vec<String> = self
            .findings
            .list(slug)?
            .iter()
            .filter(|finding| finding.awaits_decision())
            .map(|finding| finding.id.to_string())
            .collect();
        if waiting.is_empty() {
            return Ok(());
        }
        Err(QuestionError::DecisionsPending {
            slug: slug.clone(),
            decisions: waiting
                .iter()
                .map(|id| format!("{id}=<fix|leave|plan>"))
                .collect::<Vec<_>>()
                .join(" "),
            waiting: waiting.join(", "),
        })
    }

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

/// The open questions a human resumed the task without answering.
fn left_to_the_agent(questions: &[Question], answers: &[(QuestionId, String)]) -> Vec<QuestionId> {
    questions
        .iter()
        .filter(|question| question.is_open())
        .map(|question| question.id)
        .filter(|id| answers.iter().all(|(answered, _)| answered != id))
        .collect()
}

/// The answer as the task's history keeps it: `Q1=a, Q2 left to the
/// recommendation; and keep it small`.
fn note(
    answers: &[(QuestionId, String)],
    left: &[QuestionId],
    comment: &Option<String>,
) -> Option<String> {
    let by_id = answers
        .iter()
        .map(|(id, answer)| format!("{id}={}", answer.trim()))
        .chain(
            left.iter()
                .map(|id| format!("{id} left to the recommendation")),
        )
        .collect::<Vec<_>>()
        .join(", ");
    let parts: Vec<String> = [Some(by_id), comment.clone()]
        .into_iter()
        .flatten()
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}
