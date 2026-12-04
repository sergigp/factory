use std::path::Path;
use std::sync::Arc;

use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::text_files;

pub trait PlanRepository: Send + Sync {
    /// The file at `path` in the task's plan folder. None when the task has
    /// no worktree, the project names no plan folder, or the file is
    /// missing or lies outside the worktree.
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>>;
}

/// Reads a task's plan from its worktree, where the project's config says
/// its plans go. Nothing outside the worktree is read, through `..` or a
/// link.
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
        let Some(worktree) = task.worktree_path.as_deref().map(Path::new) else {
            return Ok(None);
        };
        let Some(plan) = self
            .configs
            .find()?
            .and_then(|config| config.plan_path(&task.slug))
        else {
            return Ok(None);
        };
        let file = worktree.join(plan).join(path);
        Ok(text_files::read_within(worktree, &file)?
            .into_iter()
            .next()
            .map(|read| PlanFile {
                path: path.to_string(),
                content: read.content,
            }))
    }
}
