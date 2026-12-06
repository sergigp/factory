use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct OutcomeReporter {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl OutcomeReporter {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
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
        let reported = self
            .finder
            .find(slug)?
            .report(outcome, note, risk, self.clock.now())?;
        self.tasks.save(&reported)?;
        Ok(reported)
    }
}
