use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_draft::FindingDraft;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct FindingRecorder {
    finder: TaskFinder,
    findings: Arc<dyn FindingRepository>,
}

impl FindingRecorder {
    pub fn new(tasks: Arc<dyn TaskRepository>, findings: Arc<dyn FindingRepository>) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            findings,
        }
    }
}

pub trait FindingRecorderApi: Send + Sync {
    /// An agent records something verification found. The factory names it
    /// with the next id of the task.
    fn record(&self, slug: &TaskSlug, draft: FindingDraft) -> Result<Finding, FindingError>;
}

impl FindingRecorderApi for FindingRecorder {
    fn record(&self, slug: &TaskSlug, draft: FindingDraft) -> Result<Finding, FindingError> {
        let task = self.finder.find(slug)?;
        Finding::ensure_phase(task.phase)?;
        let taken = self.findings.list(slug)?.into_iter().map(|found| found.id);
        let finding = Finding::record(FindingId::after(taken), draft)?;
        self.findings.save(slug, &finding)?;
        Ok(finding)
    }
}
