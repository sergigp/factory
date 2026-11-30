use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding::Finding;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct FindingFinder {
    finder: TaskFinder,
    findings: Arc<dyn FindingRepository>,
}

impl FindingFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, findings: Arc<dyn FindingRepository>) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            findings,
        }
    }
}

pub trait FindingFinderApi: Send + Sync {
    /// Everything verification found in the task, in the order recorded.
    /// Fails if the task does not exist.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Finding>, FindingError>;
}

impl FindingFinderApi for FindingFinder {
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Finding>, FindingError> {
        self.finder.find(slug)?;
        Ok(self.findings.list(slug)?)
    }
}
