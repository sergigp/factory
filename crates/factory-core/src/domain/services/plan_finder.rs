use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::plan::Plan;
use crate::domain::task::plan_source::PlanSource;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_plan_repository::PlanRepository;
use crate::infrastructure::repositories::git_committed_plan_repository::CommittedPlanRepository;

pub struct PlanFinder {
    finder: TaskFinder,
    plans: Arc<dyn PlanRepository>,
    committed: Arc<dyn CommittedPlanRepository>,
}

impl PlanFinder {
    pub fn new(
        finder: TaskFinder,
        plans: Arc<dyn PlanRepository>,
        committed: Arc<dyn CommittedPlanRepository>,
    ) -> Self {
        Self {
            finder,
            plans,
            committed,
        }
    }
}

pub trait PlanFinderApi: Send + Sync {
    /// The task's plan: its worktree plan folder, else the change's archive
    /// in the worktree, else (closed or cancelled, no worktree) the change
    /// as committed; `Plan::none()` when nothing has it or the committed
    /// read fails. Fails with `NotFound` if the task does not exist.
    fn find(&self, slug: &TaskSlug) -> Result<Plan, TaskError>;
}

impl PlanFinderApi for PlanFinder {
    fn find(&self, slug: &TaskSlug) -> Result<Plan, TaskError> {
        let task = self.finder.find(slug)?;
        Ok(Plan {
            source: PlanSource::Worktree,
            files: self.plans.list(&task)?,
        })
    }
}
