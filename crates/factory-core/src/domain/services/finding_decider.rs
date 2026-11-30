use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::decision::Decision;
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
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
    /// A human decides findings: fix, leave, or change the plan. Nothing is
    /// decided if any decision changes nothing. The decisions and the
    /// human's comment are recorded on the task; once no finding waits for a
    /// decision, a task that needed a human resumes in verification. Returns
    /// every finding of the task.
    fn decide(
        &self,
        slug: &TaskSlug,
        decisions: &[(FindingId, Decision)],
        comment: Option<String>,
    ) -> Result<Vec<Finding>, FindingError>;
}

impl FindingDeciderApi for FindingDecider {
    fn decide(
        &self,
        slug: &TaskSlug,
        decisions: &[(FindingId, Decision)],
        comment: Option<String>,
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
        let all_decided = !findings.iter().any(Finding::awaits_decision);
        let decided = task.decide(answer(decisions), comment, all_decided, self.clock.now());
        self.tasks.save(&decided)?;
        Ok(findings)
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
