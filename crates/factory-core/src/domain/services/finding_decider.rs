use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::decision::Decision;
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct FindingDecider {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    findings: Arc<dyn FindingRepository>,
    clock: Arc<dyn Clock>,
}

impl FindingDecider {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        findings: Arc<dyn FindingRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            findings,
            clock,
        }
    }
}

pub trait FindingDeciderApi: Send + Sync {
    /// A human decides findings that were left for them: fix or leave.
    /// Nothing is decided if any of them had nothing to decide. Once no
    /// finding waits for a decision, a task that needed a human resumes in
    /// verification, the decisions being the answer. Returns every finding
    /// of the task.
    fn decide(
        &self,
        slug: &TaskSlug,
        decisions: &[(FindingId, Decision)],
    ) -> Result<Vec<Finding>, FindingError>;
}

impl FindingDeciderApi for FindingDecider {
    fn decide(
        &self,
        slug: &TaskSlug,
        decisions: &[(FindingId, Decision)],
    ) -> Result<Vec<Finding>, FindingError> {
        let task = self.finder.find(slug)?;
        Finding::ensure_phase(task.phase)?;
        let findings = self.findings.list(slug)?;
        let decided = decisions
            .iter()
            .map(|(id, decision)| Finding::find_in(&findings, *id)?.decide(*decision))
            .collect::<Result<Vec<Finding>, FindingError>>()?;
        decided
            .iter()
            .try_for_each(|finding| self.findings.save(slug, finding))?;

        let findings = self.findings.list(slug)?;
        self.resume_if_all_decided(task, &findings, decisions)?;
        Ok(findings)
    }
}

impl FindingDecider {
    fn resume_if_all_decided(
        &self,
        task: Task,
        findings: &[Finding],
        decisions: &[(FindingId, Decision)],
    ) -> Result<(), TaskError> {
        if task.needs_human.is_none() || findings.iter().any(Finding::awaits_decision) {
            return Ok(());
        }
        let resumed = task.answer(Some(answer(decisions)), None, self.clock.now())?;
        Ok(self.tasks.save(&resumed)?)
    }
}

/// The decisions as the task's history keeps them: `F2=fix, F3=leave`.
fn answer(decisions: &[(FindingId, Decision)]) -> String {
    decisions
        .iter()
        .map(|(id, decision)| format!("{id}={decision}"))
        .collect::<Vec<_>>()
        .join(", ")
}
