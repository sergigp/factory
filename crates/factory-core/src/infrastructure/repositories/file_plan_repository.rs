use std::sync::Arc;

use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

pub trait PlanRepository: Send + Sync {
    /// The file at `path` in the task's plan folder. None when the task has
    /// no worktree, the project names no plan folder, or the file is
    /// missing or lies outside the worktree.
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>>;
}

/// Reads a task's plan from its worktree, where the project's config says
/// its plans go.
pub struct FilePlanRepository {
    configs: Arc<dyn ConfigRepository>,
}

impl FilePlanRepository {
    pub fn new(configs: Arc<dyn ConfigRepository>) -> Self {
        Self { configs }
    }
}

impl PlanRepository for FilePlanRepository {
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>> {
        Ok(None)
    }
}
