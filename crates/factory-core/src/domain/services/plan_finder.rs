use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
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
        let files = self.plans.list(&task)?;
        if !files.is_empty() {
            return Ok(Plan {
                source: PlanSource::Worktree,
                files,
            });
        }
        if let Some(archived) = self.plans.find_archived(&task)? {
            return Ok(archived);
        }
        let ended = matches!(task.phase, Phase::Closed | Phase::Cancelled);
        if !ended || task.worktree_path.is_some() {
            return Ok(Plan::none());
        }
        // A repository git cannot read hides the plan, not the task.
        Ok(self
            .committed
            .find(&task)
            .ok()
            .flatten()
            .unwrap_or_else(Plan::none))
    }
}
