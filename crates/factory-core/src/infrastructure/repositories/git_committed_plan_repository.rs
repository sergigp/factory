use std::sync::Arc;

use crate::domain::task::plan::Plan;
use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::plan_source::PlanSource;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_plan_repository::{ARCHIVE_DIR, is_archive_of};
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::process;

pub trait CommittedPlanRepository: Send + Sync {
    /// The task's change as committed in the main checkout: the newest
    /// `archive/<date>-<slug>/` beside the plan path on `origin/<base>`, else
    /// on `<base>`, else the plan path on the branch named after the task;
    /// when none has it, `git fetch origin <base>` and the archive on
    /// `origin/<base>` again. `branch` is reported without a remote prefix.
    /// None when none has it, or the project names no plan path. A ref that
    /// does not exist, or a fetch that fails, is None, not an error.
    fn find(&self, task: &Task) -> anyhow::Result<Option<Plan>>;
}

/// Reads a task's committed plan from the project's main checkout with git.
pub struct GitCommittedPlanRepository {
    configs: Arc<dyn ConfigRepository>,
    paths: FactoryPaths,
}

impl GitCommittedPlanRepository {
    pub fn new(configs: Arc<dyn ConfigRepository>, paths: FactoryPaths) -> Self {
        Self { configs, paths }
    }
}

impl CommittedPlanRepository for GitCommittedPlanRepository {
    fn find(&self, task: &Task) -> anyhow::Result<Option<Plan>> {
        let Some(config) = self.configs.find()?.filter(|config| {
            config
                .ensure_project(self.paths.root(), self.paths.home())
                .is_ok()
        }) else {
            return Ok(None);
        };
        let Some(plan_path) = config.plan_path(&task.slug) else {
            return Ok(None);
        };
        let plan_path = plan_path.trim_end_matches('/');
        let archive = match plan_path.rsplit_once('/') {
            Some((changes, _)) => format!("{changes}/{ARCHIVE_DIR}"),
            None => ARCHIVE_DIR.to_string(),
        };
        let base = config.base_branch.as_str();
        let remote = format!("refs/remotes/origin/{base}");
        for reference in [&remote, &format!("refs/heads/{base}")] {
            if let Some(plan) = self.read_archive(reference, &archive, task, base)? {
                return Ok(Some(plan));
            }
        }
        let branch = task.slug.as_str();
        if let Some(plan) = self.read_folder(&format!("refs/heads/{branch}"), plan_path, branch)? {
            return Ok(Some(plan));
        }
        // A merge the main checkout has not fetched yet.
        let fetched = process::run(
            "git",
            &["fetch", "--quiet", "origin", base],
            self.paths.root(),
        )?;
        if !fetched.success {
            return Ok(None);
        }
        self.read_archive(&remote, &archive, task, base)
    }
}

impl GitCommittedPlanRepository {
    /// The task's newest folder under `archive` on `reference`, shown as read
    /// on `branch`; None if it has none.
    fn read_archive(
        &self,
        reference: &str,
        archive: &str,
        task: &Task,
        branch: &str,
    ) -> anyhow::Result<Option<Plan>> {
        let newest = self
            .list_tree(&["--name-only", reference, "--", &format!("{archive}/")])?
            .into_iter()
            .filter(|path| {
                let name = path.rsplit('/').next().unwrap_or(path);
                is_archive_of(name, &task.slug)
            })
            .max();
        match newest {
            Some(folder) => self.read_folder(reference, &folder, branch),
            None => Ok(None),
        }
    }

    /// The files committed under `folder` on `reference`, shown as read on
    /// `branch`; None if it has none, or there is no such reference.
    fn read_folder(
        &self,
        reference: &str,
        folder: &str,
        branch: &str,
    ) -> anyhow::Result<Option<Plan>> {
        let prefix = format!("{folder}/");
        let files = self
            .list_tree(&["-r", "--name-only", reference, "--", &prefix])?
            .into_iter()
            .map(|path| {
                let object = format!("{reference}:{path}");
                let shown = process::run("git", &["show", &object], self.paths.root())?;
                if !shown.success {
                    anyhow::bail!("`git show {object}` failed: {}", shown.stderr.trim());
                }
                Ok(PlanFile {
                    path: path.strip_prefix(&prefix).unwrap_or(&path).to_string(),
                    content: shown.stdout,
                })
            })
            .collect::<anyhow::Result<Vec<PlanFile>>>()?;
        Ok((!files.is_empty()).then(|| Plan {
            source: PlanSource::Folder {
                folder: folder.to_string(),
                branch: Some(branch.to_string()),
            },
            files,
        }))
    }

    /// The paths `git ls-tree` lists; none if it refuses, as for a
    /// reference that does not exist.
    fn list_tree(&self, args: &[&str]) -> anyhow::Result<Vec<String>> {
        let args: Vec<&str> = ["ls-tree", "-z"].iter().chain(args).copied().collect();
        let listed = process::run("git", &args, self.paths.root())?;
        if !listed.success {
            return Ok(vec![]);
        }
        Ok(listed
            .stdout
            .split_terminator('\0')
            .map(str::to_string)
            .collect())
    }
}

#[cfg(any(test, feature = "test-support"))]
pub use fake::InMemoryCommittedPlanRepository;

#[cfg(any(test, feature = "test-support"))]
mod fake {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use super::CommittedPlanRepository;
    use crate::domain::task::plan::Plan;
    use crate::domain::task::task::Task;
    use crate::domain::task::task_slug::TaskSlug;

    /// Committed plans by slug, or a read that always fails.
    pub struct InMemoryCommittedPlanRepository {
        plans: HashMap<String, Plan>,
        failing: bool,
        asked: Mutex<Vec<TaskSlug>>,
    }

    impl InMemoryCommittedPlanRepository {
        pub fn empty() -> Self {
            Self {
                plans: HashMap::new(),
                failing: false,
                asked: Mutex::new(vec![]),
            }
        }

        pub fn with(mut self, slug: &TaskSlug, plan: Plan) -> Self {
            self.plans.insert(slug.to_string(), plan);
            self
        }

        pub fn failing() -> Self {
            Self {
                failing: true,
                ..Self::empty()
            }
        }

        /// The slugs `find` was called for, to assert no read happened.
        pub fn asked(&self) -> Vec<TaskSlug> {
            self.asked.lock().unwrap().clone()
        }
    }

    impl CommittedPlanRepository for InMemoryCommittedPlanRepository {
        fn find(&self, task: &Task) -> anyhow::Result<Option<Plan>> {
            self.asked.lock().unwrap().push(task.slug.clone());
            if self.failing {
                anyhow::bail!("git failed");
            }
            Ok(self.plans.get(task.slug.as_str()).cloned())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::domain::config::factory_config::FactoryConfig;
    use crate::domain::config::phase_config::PhaseConfig;
    use crate::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{config_repository, some_config, some_task};

    const ARCHIVE: &str = "openspec/changes/archive/2026-12-07-add-due-dates";

    #[test]
    fn it_should_find_the_archive_on_the_base_branch() {
        let dir = repository_dir();
        commit_file(
            dir.paths().root(),
            &format!("{ARCHIVE}/proposal.md"),
            "why\n",
        );
        commit_file(
            dir.paths().root(),
            &format!("{ARCHIVE}/specs/due/spec.md"),
            "what\n",
        );

        let found = repository(&dir).find(&some_task()).unwrap();

        assert_eq!(
            found,
            Some(plan(
                ARCHIVE,
                "main",
                &[("proposal.md", "why\n"), ("specs/due/spec.md", "what\n")]
            ))
        );
    }

    #[test]
    fn it_should_prefer_the_remote_base_branch() {
        let dir = repository_dir();
        let root = dir.paths().root().to_path_buf();
        let remote = tempfile::tempdir().unwrap();
        git(
            remote.path(),
            &["clone", "--quiet", &root.display().to_string(), "."],
        );
        commit_file(remote.path(), &format!("{ARCHIVE}/proposal.md"), "merged\n");
        git(
            &root,
            &[
                "remote",
                "add",
                "origin",
                &remote.path().display().to_string(),
            ],
        );
        git(&root, &["fetch", "--quiet", "origin"]);

        let found = repository(&dir).find(&some_task()).unwrap();

        assert_eq!(
            found,
            Some(plan(ARCHIVE, "main", &[("proposal.md", "merged\n")]))
        );
    }

    #[test]
    fn it_should_pick_the_newest_archive_of_the_task() {
        let dir = repository_dir();
        let older = "openspec/changes/archive/2026-11-01-add-due-dates";
        commit_file(dir.paths().root(), &format!("{older}/proposal.md"), "old\n");
        commit_file(
            dir.paths().root(),
            &format!("{ARCHIVE}/proposal.md"),
            "new\n",
        );

        let found = repository(&dir).find(&some_task()).unwrap();

        assert_eq!(
            found,
            Some(plan(ARCHIVE, "main", &[("proposal.md", "new\n")]))
        );
    }

    #[test]
    fn it_should_find_the_change_on_the_task_branch() {
        let dir = repository_dir();
        let root = dir.paths().root().to_path_buf();
        git(&root, &["checkout", "--quiet", "-b", "add-due-dates"]);
        commit_file(
            &root,
            "openspec/changes/add-due-dates/proposal.md",
            "kept\n",
        );
        git(&root, &["checkout", "--quiet", "main"]);

        let found = repository(&dir).find(&some_task()).unwrap();

        assert_eq!(
            found,
            Some(plan(
                "openspec/changes/add-due-dates",
                "add-due-dates",
                &[("proposal.md", "kept\n")]
            ))
        );
    }

    #[test]
    fn it_should_find_nothing_if_no_branch_has_it() {
        let dir = repository_dir();

        let found = repository(&dir).find(&some_task()).unwrap();

        assert_eq!(found, None);
    }

    #[test]
    fn it_should_fetch_the_base_branch_if_no_reference_has_the_plan() {
        let dir = repository_dir();
        let root = dir.paths().root().to_path_buf();
        let remote = tempfile::tempdir().unwrap();
        git(
            remote.path(),
            &["clone", "--quiet", &root.display().to_string(), "."],
        );
        git(
            &root,
            &[
                "remote",
                "add",
                "origin",
                &remote.path().display().to_string(),
            ],
        );
        git(&root, &["fetch", "--quiet", "origin"]);
        commit_file(remote.path(), &format!("{ARCHIVE}/proposal.md"), "merged\n");

        let found = repository(&dir).find(&some_task()).unwrap();

        assert_eq!(
            found,
            Some(plan(ARCHIVE, "main", &[("proposal.md", "merged\n")]))
        );
    }

    #[test]
    fn it_should_find_nothing_if_the_base_branch_cannot_be_fetched() {
        let dir = repository_dir();

        let found = repository(&dir).find(&some_task());

        assert_eq!(found.unwrap(), None);
    }

    fn repository(dir: &TestFactoryDir) -> GitCommittedPlanRepository {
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
        GitCommittedPlanRepository::new(
            Arc::new(TomlConfigRepository::new(dir.paths())),
            dir.paths(),
        )
    }

    fn repository_dir() -> TestFactoryDir {
        let dir = TestFactoryDir::new();
        git(
            dir.paths().root(),
            &["init", "--quiet", "--initial-branch=main"],
        );
        commit_file(dir.paths().root(), "README.md", "sample\n");
        dir
    }

    fn commit_file(root: &Path, path: &str, content: &str) {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
        git(root, &["add", path]);
        git(
            root,
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.test",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                "change",
            ],
        );
    }

    fn git(dir: &Path, args: &[&str]) {
        assert!(process::run("git", args, dir).unwrap().success);
    }

    fn plan(folder: &str, branch: &str, files: &[(&str, &str)]) -> Plan {
        Plan {
            source: PlanSource::Folder {
                folder: folder.to_string(),
                branch: Some(branch.to_string()),
            },
            files: files
                .iter()
                .map(|(path, content)| PlanFile {
                    path: path.to_string(),
                    content: content.to_string(),
                })
                .collect(),
        }
    }
}
