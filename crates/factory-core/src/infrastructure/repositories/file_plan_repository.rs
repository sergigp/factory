use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::plan::Plan;
use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::text_files;

pub trait PlanRepository: Send + Sync {
    /// Every file in the task's plan folder, by its path relative to it,
    /// in order. None when the task has no worktree, the project names no
    /// plan folder, or the folder is missing or lies outside the worktree.
    fn list(&self, task: &Task) -> anyhow::Result<Vec<PlanFile>>;
    /// The file at `path` in the task's plan folder. None when the task has
    /// no worktree, the project names no plan folder, or the file is
    /// missing or lies outside the worktree.
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>>;
    /// The newest `archive/<date>-<slug>/` folder beside the task's plan
    /// folder in its worktree, read as `list` reads (nothing outside the
    /// worktree). None without a worktree, a plan path, or such a folder.
    fn find_archived(&self, task: &Task) -> anyhow::Result<Option<Plan>>;
}

/// Reads a task's plan from its worktree, where the project's config says
/// its plans go. Nothing outside the worktree is read, through `..` or a
/// link: this is the one place that rule is kept.
pub struct FilePlanRepository {
    configs: Arc<dyn ConfigRepository>,
    paths: FactoryPaths,
}

impl FilePlanRepository {
    pub fn new(configs: Arc<dyn ConfigRepository>, paths: FactoryPaths) -> Self {
        Self { configs, paths }
    }
}

impl PlanRepository for FilePlanRepository {
    fn list(&self, task: &Task) -> anyhow::Result<Vec<PlanFile>> {
        let Some((worktree, folder)) = self.plan_folder(task) else {
            return Ok(vec![]);
        };
        Ok(text_files::read_within(&worktree, &folder)?
            .into_iter()
            .map(|read| PlanFile {
                path: read.path,
                content: read.content,
            })
            .collect())
    }

    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>> {
        let Some((worktree, folder)) = self.plan_folder(task) else {
            return Ok(None);
        };
        Ok(text_files::read_within(&worktree, &folder.join(path))?
            .into_iter()
            .next()
            .map(|read| PlanFile {
                path: path.to_string(),
                content: read.content,
            }))
    }

    fn find_archived(&self, _task: &Task) -> anyhow::Result<Option<Plan>> {
        Ok(None)
    }
}

impl FilePlanRepository {
    /// The task's worktree and its plan folder in it, while the task has a
    /// worktree and the project says where its plans go. A configuration
    /// that cannot be read, or is no project's, names no plan folder.
    fn plan_folder(&self, task: &Task) -> Option<(PathBuf, PathBuf)> {
        let worktree = Path::new(task.worktree_path.as_deref()?);
        let plan = self.project_config()?.plan_path(&task.slug)?;
        Some((worktree.to_path_buf(), worktree.join(plan)))
    }

    fn project_config(&self) -> Option<FactoryConfig> {
        self.configs.find().ok().flatten().filter(|config| {
            config
                .ensure_project(self.paths.root(), self.paths.home())
                .is_ok()
        })
    }
}
