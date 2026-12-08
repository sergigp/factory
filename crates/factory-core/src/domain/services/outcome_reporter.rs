use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::waiting_on::WaitingOn;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct OutcomeReporter {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl OutcomeReporter {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        findings: Arc<dyn FindingRepository>,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            questions,
            findings,
            locks,
            clock,
        }
    }
}

pub trait OutcomeReporterApi: Send + Sync {
    /// Records the outcome of the task's current phase. It does not move the
    /// task: that is `advance`, after the gate.
    fn report(
        &self,
        slug: &TaskSlug,
        outcome: Outcome,
        note: Option<String>,
        risk: Option<RiskReport>,
    ) -> Result<Task, TaskError>;
}

impl OutcomeReporterApi for OutcomeReporter {
    fn report(
        &self,
        slug: &TaskSlug,
        outcome: Outcome,
        note: Option<String>,
        risk: Option<RiskReport>,
    ) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        let waiting_on = self.waiting_on(slug, outcome)?;
        let reported = task.report(outcome, note, risk, waiting_on, self.clock.now())?;
        self.tasks.save(&reported)?;
        Ok(reported)
    }
}

impl OutcomeReporter {
    /// What a needs-human report waits on; nothing to read for another outcome.
    fn waiting_on(&self, slug: &TaskSlug, outcome: Outcome) -> Result<WaitingOn, TaskError> {
        if outcome != Outcome::NeedsHuman {
            return Ok(WaitingOn::Other);
        }
        Ok(WaitingOn::of(
            &self.questions.list(slug)?,
            &self.findings.list(slug)?,
        ))
    }
}
