use std::collections::HashSet;
use std::fmt::Display;
use std::hash::Hash;
use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::decision::Decision;
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::question::errors::QuestionError;
use crate::domain::question::question::Question;
use crate::domain::question::question_id::QuestionId;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::errors::{AnswerError, TaskError};
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct TaskAnswerer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskAnswerer {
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

pub trait TaskAnswererApi: Send + Sync {
    /// A human answers a task: its questions by id, the findings of
    /// verification by id (fix, leave, or change the plan), and anything
    /// else in their own words. Nothing is recorded if any answer or
    /// decision is not valid.
    ///
    /// A blocked task resumes in the same phase with its rounds reset, once
    /// no finding waits for a decision; a question left open is then handed
    /// to the agent's recommendation, so resuming never leaves a question
    /// waiting. While a finding still waits, the decisions given are
    /// recorded and the task stays blocked. A task that is not blocked only
    /// takes decisions, which is how a human overrules a finding the agent
    /// left.
    fn answer(
        &self,
        slug: &TaskSlug,
        answers: &[(QuestionId, String)],
        decisions: &[(FindingId, Decision)],
        comment: Option<String>,
    ) -> Result<Task, AnswerError>;
}

impl TaskAnswererApi for TaskAnswerer {
    fn answer(
        &self,
        slug: &TaskSlug,
        answers: &[(QuestionId, String)],
        decisions: &[(FindingId, Decision)],
        comment: Option<String>,
    ) -> Result<Task, AnswerError> {
        let task = self.finder.find(slug)?;
        ensure_blocked_for(&task, answers)?;
        ensure_said_once(answers, decisions)?;
        let questions = self.questions.list(slug)?;
        let answered = answered(&questions, answers)?;
        let decided = self.decided(&task, decisions)?;
        let undecided = self.undecided_after(slug, &decided)?;
        let resumes = undecided.is_empty() && task.blocked.is_some();
        let left = left_to_the_agent(&questions, answers, resumes);
        let note = note(decisions, answers, &left, &comment);
        let now = self.clock.now();
        let next = match (resumes, decisions.is_empty()) {
            (true, _) => task.answer(note, comment, now)?,
            (false, false) => task.decide(note.unwrap_or_default(), comment, now),
            (false, true) => return Err(not_answerable(slug, &undecided)),
        };

        self.save_findings(slug, &decided)?;
        self.save_questions(slug, &answered)?;
        if resumes {
            self.leave_the_rest_to_the_agent(slug)?;
        }
        self.tasks.save(&next)?;
        Ok(next)
    }
}

impl TaskAnswerer {
    /// The findings as the decisions leave them. Findings belong to
    /// verification, so decisions are only taken there.
    fn decided(
        &self,
        task: &Task,
        decisions: &[(FindingId, Decision)],
    ) -> Result<Vec<Finding>, AnswerError> {
        if decisions.is_empty() {
            return Ok(vec![]);
        }
        Finding::ensure_phase(task.phase)?;
        let findings = self.findings.list(&task.slug)?;
        Ok(decisions
            .iter()
            .map(|(id, decision)| Finding::find_in(&findings, *id)?.decide(*decision))
            .collect::<Result<Vec<Finding>, _>>()?)
    }

    /// The findings that would still wait for a decision once `decided` is
    /// saved.
    fn undecided_after(
        &self,
        slug: &TaskSlug,
        decided: &[Finding],
    ) -> Result<Vec<FindingId>, AnswerError> {
        Ok(self
            .findings
            .list(slug)?
            .iter()
            .filter(|finding| finding.awaits_decision())
            .map(|finding| finding.id)
            .filter(|id| decided.iter().all(|decided| decided.id != *id))
            .collect())
    }

    fn save_findings(&self, slug: &TaskSlug, findings: &[Finding]) -> Result<(), AnswerError> {
        Ok(findings
            .iter()
            .try_for_each(|finding| self.findings.save(slug, finding))?)
    }

    fn save_questions(&self, slug: &TaskSlug, questions: &[Question]) -> Result<(), AnswerError> {
        Ok(questions
            .iter()
            .try_for_each(|question| self.questions.save(slug, question))?)
    }

    fn leave_the_rest_to_the_agent(&self, slug: &TaskSlug) -> Result<(), AnswerError> {
        let defaulted: Vec<Question> = self
            .questions
            .list(slug)?
            .into_iter()
            .filter(Question::is_open)
            .map(Question::left_to_recommendation)
            .collect();
        self.save_questions(slug, &defaulted)
    }
}

/// Questions are only answered while the task waits on a human: a task
/// that is not blocked takes decisions only.
fn ensure_blocked_for(task: &Task, answers: &[(QuestionId, String)]) -> Result<(), AnswerError> {
    if answers.is_empty() || task.blocked.is_some() {
        return Ok(());
    }
    Err(TaskError::NotBlocked.into())
}

/// A human says one thing about each question and each finding in a call.
fn ensure_said_once(
    answers: &[(QuestionId, String)],
    decisions: &[(FindingId, Decision)],
) -> Result<(), AnswerError> {
    given_once(answers.iter().map(|(id, _)| *id)).map_err(QuestionError::from)?;
    given_once(decisions.iter().map(|(id, _)| *id)).map_err(FindingError::from)?;
    Ok(())
}

fn given_once<Id>(ids: impl Iterator<Item = Id>) -> Result<(), ValidationError>
where
    Id: Copy + Eq + Hash + Display,
{
    let mut seen = HashSet::new();
    match ids.into_iter().find(|id| !seen.insert(*id)) {
        Some(id) => Err(ValidationError(format!("{id} is given more than once"))),
        None => Ok(()),
    }
}

fn answered(
    questions: &[Question],
    answers: &[(QuestionId, String)],
) -> Result<Vec<Question>, AnswerError> {
    Ok(answers
        .iter()
        .map(|(id, answer)| Question::find_in(questions, *id)?.answer(answer.clone()))
        .collect::<Result<Vec<Question>, _>>()?)
}

/// The open questions a human resumed the task without answering.
fn left_to_the_agent(
    questions: &[Question],
    answers: &[(QuestionId, String)],
    resumes: bool,
) -> Vec<QuestionId> {
    questions
        .iter()
        .filter(|question| resumes && question.is_open())
        .map(|question| question.id)
        .filter(|id| answers.iter().all(|(answered, _)| answered != id))
        .collect()
}

/// Why an answer with no decisions changes nothing: findings wait for one,
/// or the task is not blocked.
fn not_answerable(slug: &TaskSlug, undecided: &[FindingId]) -> AnswerError {
    if undecided.is_empty() {
        return TaskError::NotBlocked.into();
    }
    let ids = |render: fn(&FindingId) -> String, separator: &str| {
        undecided
            .iter()
            .map(render)
            .collect::<Vec<_>>()
            .join(separator)
    };
    AnswerError::DecisionsPending {
        slug: slug.clone(),
        waiting: ids(|id| id.to_string(), ", "),
        decisions: ids(|id| format!("{id}=<fix|leave|plan>"), " "),
    }
}

/// The answer as the task's history keeps it: `F2=fix, Q1=a, Q2 left to the
/// recommendation; and keep it small`.
fn note(
    decisions: &[(FindingId, Decision)],
    answers: &[(QuestionId, String)],
    left: &[QuestionId],
    comment: &Option<String>,
) -> Option<String> {
    let by_id = decisions
        .iter()
        .map(|(id, decision)| format!("{id}={decision}"))
        .chain(
            answers
                .iter()
                .map(|(id, answer)| format!("{id}={}", answer.trim())),
        )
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
