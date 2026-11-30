use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct FindingFixer {
    finder: TaskFinder,
    findings: Arc<dyn FindingRepository>,
}

impl FindingFixer {
    pub fn new(tasks: Arc<dyn TaskRepository>, findings: Arc<dyn FindingRepository>) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            findings,
        }
    }
}

pub trait FindingFixerApi: Send + Sync {
    /// An agent says it did the fixes a human decided on, or that the
    /// revised plan closes a plan gap. Nothing is marked if any of the
    /// findings was not waiting for either. Returns every
    /// finding of the task.
    fn mark_fixed(&self, slug: &TaskSlug, ids: &[FindingId]) -> Result<Vec<Finding>, FindingError>;
}

impl FindingFixerApi for FindingFixer {
    fn mark_fixed(&self, slug: &TaskSlug, ids: &[FindingId]) -> Result<Vec<Finding>, FindingError> {
        let task = self.finder.find(slug)?;
        Finding::ensure_phase(task.phase)?;
        let findings = self.findings.list(slug)?;
        let fixed = ids
            .iter()
            .map(|id| Finding::find_in(&findings, *id)?.mark_fixed())
            .collect::<Result<Vec<Finding>, FindingError>>()?;
        fixed
            .iter()
            .try_for_each(|finding| self.findings.save(slug, finding))?;
        Ok(self.findings.list(slug)?)
    }
}
