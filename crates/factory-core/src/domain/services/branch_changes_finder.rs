use std::sync::Arc;

use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::worktree::branch_changes::BranchChanges;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

pub struct BranchChangesFinder {
    configs: Arc<dyn ConfigRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
}

impl BranchChangesFinder {
    pub fn new(configs: Arc<dyn ConfigRepository>, worktrees: Arc<dyn WorktreeRepository>) -> Self {
        Self { configs, worktrees }
    }
}

pub trait BranchChangesFinderApi: Send + Sync {
    /// What the task's branch changes against the base; None without a worktree.
    fn find(&self, task: &Task) -> Result<Option<BranchChanges>, TaskError>;
}

impl BranchChangesFinderApi for BranchChangesFinder {
    fn find(&self, task: &Task) -> Result<Option<BranchChanges>, TaskError> {
        if task.worktree_path.is_none() {
            return Ok(None);
        }
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = Worktree::for_task(&task.slug, &config.base_branch);
        Ok(self.worktrees.find_changes(&worktree)?)
    }
}
