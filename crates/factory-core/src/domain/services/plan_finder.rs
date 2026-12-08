use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_plan_repository::PlanRepository;

pub struct PlanFinder {
    finder: TaskFinder,
    plans: Arc<dyn PlanRepository>,
}

impl PlanFinder {
    pub fn new(finder: TaskFinder, plans: Arc<dyn PlanRepository>) -> Self {
        Self { finder, plans }
    }
}

pub trait PlanFinderApi: Send + Sync {
    /// The files of the task's plan, as they are in its worktree now. None
    /// while the task has no worktree or the project does not say where
    /// its plans go. Fails with `NotFound` if the task does not exist.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<PlanFile>, TaskError>;
}

impl PlanFinderApi for PlanFinder {
    fn list(&self, slug: &TaskSlug) -> Result<Vec<PlanFile>, TaskError> {
        let task = self.finder.find(slug)?;
        Ok(self.plans.list(&task)?)
    }
}
