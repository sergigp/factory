use std::path::{Path, PathBuf};

use crate::domain::task::task_slug::TaskSlug;

/// Where the factory keeps its files inside a repository's main checkout.
#[derive(Debug, Clone)]
pub struct FactoryPaths {
    root: PathBuf,
    worktrees_dir: PathBuf,
}

impl FactoryPaths {
    /// Worktrees default to `~/.factory/worktrees/<repository>`, outside the
    /// repository, so its tools never see a second copy of the code.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let repository = root
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("repository"));
        let worktrees_dir = home_dir()
            .join(".factory")
            .join("worktrees")
            .join(repository);
        Self {
            root,
            worktrees_dir,
        }
    }

    /// Uses the directory a repository configured: absolute, starting with
    /// `~/`, or relative to the repository root.
    pub fn with_worktrees_dir(self, configured: &str) -> Self {
        let worktrees_dir = match configured.strip_prefix("~/") {
            Some(rest) => home_dir().join(rest),
            None => self.root.join(configured),
        };
        Self {
            worktrees_dir,
            ..self
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn factory_dir(&self) -> PathBuf {
        self.root.join(".factory")
    }

    pub fn config_file(&self) -> PathBuf {
        self.factory_dir().join("config.toml")
    }

    pub fn gitignore_file(&self) -> PathBuf {
        self.factory_dir().join(".gitignore")
    }

    pub fn tasks_dir(&self) -> PathBuf {
        self.factory_dir().join("tasks")
    }

    pub fn task_dir(&self, slug: &TaskSlug) -> PathBuf {
        self.tasks_dir().join(slug.as_str())
    }

    pub fn task_file(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("task.json")
    }

    pub fn worktree(&self, slug: &TaskSlug) -> PathBuf {
        self.worktrees_dir.join(slug.as_str())
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// A fresh repository root in its own temp directory, removed when the test
/// ends, so tests run in parallel without sharing state.
#[cfg(test)]
pub struct TestFactoryDir {
    dir: tempfile::TempDir,
}

#[cfg(test)]
#[allow(clippy::new_without_default)]
impl TestFactoryDir {
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("create temp dir"),
        }
    }

    /// The repository root and the worktrees both live in the temp
    /// directory, as siblings.
    pub fn paths(&self) -> FactoryPaths {
        let root = self.dir.path().join("repository");
        std::fs::create_dir_all(&root).expect("create repository dir");
        FactoryPaths::new(root).with_worktrees_dir("../worktrees")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_put_worktrees_outside_the_repository_by_default() {
        let paths = FactoryPaths::new("/code/todo-cli");

        assert_eq!(
            paths.worktree(&TaskSlug::new("add-due-dates").unwrap()),
            home_dir().join(".factory/worktrees/todo-cli/add-due-dates")
        );
    }

    #[test]
    fn it_should_use_the_configured_worktrees_directory() {
        let slug = TaskSlug::new("add-due-dates").unwrap();
        let worktrees: Vec<PathBuf> = ["/tmp/trees", "~/.herdr/worktrees/todo-cli", ".trees"]
            .into_iter()
            .map(|configured| {
                FactoryPaths::new("/code/todo-cli")
                    .with_worktrees_dir(configured)
                    .worktree(&slug)
            })
            .collect();

        assert_eq!(
            worktrees,
            vec![
                PathBuf::from("/tmp/trees/add-due-dates"),
                home_dir().join(".herdr/worktrees/todo-cli/add-due-dates"),
                PathBuf::from("/code/todo-cli/.trees/add-due-dates"),
            ]
        );
    }
}
