use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::plan::Plan;
use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::plan_source::PlanSource;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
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

    fn find_archived(&self, task: &Task) -> anyhow::Result<Option<Plan>> {
        let Some((worktree, plan)) = self.plan_folder(task) else {
            return Ok(None);
        };
        let Some(changes) = plan.parent() else {
            return Ok(None);
        };
        let archive = changes.join(ARCHIVE_DIR);
        let Ok(entries) = std::fs::read_dir(&archive) else {
            return Ok(None);
        };
        let newest = entries
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| is_archive_of(name, &task.slug))
            .max();
        let Some(name) = newest else {
            return Ok(None);
        };
        let folder = archive.join(name);
        let files: Vec<PlanFile> = text_files::read_within(&worktree, &folder)?
            .into_iter()
            .map(|read| PlanFile {
                path: read.path,
                content: read.content,
            })
            .collect();
        let shown = folder.strip_prefix(&worktree).unwrap_or(&folder);
        Ok((!files.is_empty()).then(|| Plan {
            source: PlanSource::Folder {
                folder: shown.display().to_string(),
                branch: None,
            },
            files,
        }))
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

/// The folder, beside the plan folders, that holds the finished changes.
pub(crate) const ARCHIVE_DIR: &str = "archive";

/// Whether `name` is `<yyyy>-<mm>-<dd>-<slug>`: the dated folder of the
/// task's archived change, and not another task's whose slug ends alike.
pub(crate) fn is_archive_of(name: &str, slug: &TaskSlug) -> bool {
    name.strip_suffix(slug.as_str())
        .and_then(|prefix| prefix.strip_suffix('-'))
        .is_some_and(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::phase_config::PhaseConfig;
    use crate::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{config_repository, some_config, some_task};

    const ARCHIVE: &str = "openspec/changes/archive/2026-12-07-add-due-dates";

    #[test]
    fn it_should_find_the_archive_beside_the_plan_folder() {
        let dir = TestFactoryDir::new();
        let worktree = dir.paths().root().join("worktree");
        std::fs::create_dir_all(worktree.join(ARCHIVE)).unwrap();
        std::fs::write(worktree.join(ARCHIVE).join("proposal.md"), "why\n").unwrap();

        let found = repository(&dir).find_archived(&task_at(&worktree)).unwrap();

        assert_eq!(
            found,
            Some(Plan {
                source: PlanSource::Folder {
                    folder: ARCHIVE.to_string(),
                    branch: None,
                },
                files: vec![PlanFile {
                    path: "proposal.md".to_string(),
                    content: "why\n".to_string(),
                }],
            })
        );
    }

    #[cfg(unix)]
    #[test]
    fn it_should_not_find_an_archive_outside_the_worktree() {
        let dir = TestFactoryDir::new();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret"), "secret\n").unwrap();
        let worktree = dir.paths().root().join("worktree");
        std::fs::create_dir_all(worktree.join("openspec/changes/archive")).unwrap();
        std::os::unix::fs::symlink(outside.path(), worktree.join(ARCHIVE)).unwrap();

        let found = repository(&dir).find_archived(&task_at(&worktree)).unwrap();

        assert_eq!(found, None);
    }

    fn repository(dir: &TestFactoryDir) -> FilePlanRepository {
        config_repository(
            dir,
            &FactoryConfig {
                planning: PhaseConfig {
                    plan: Some("openspec/changes/{task}".to_string()),
                    ..PhaseConfig::default()
                },
                ..some_config()
            },
        );
        FilePlanRepository::new(
            Arc::new(TomlConfigRepository::new(dir.paths())),
            dir.paths(),
        )
    }

    fn task_at(worktree: &Path) -> Task {
        Task {
            worktree_path: Some(worktree.display().to_string()),
            ..some_task()
        }
    }
}
