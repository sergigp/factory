use std::path::{Path, PathBuf};

use crate::domain::task::task_slug::TaskSlug;

pub use crate::domain::project::project::PLAYBOOKS_DIR;

/// How the factory lays out a project's files on disk.
pub trait FactoryLayout: Send + Sync {
    /// The task's files, outside its worktree.
    fn task_dir(&self, slug: &TaskSlug) -> PathBuf;
}

/// Where the factory keeps a project's files: everything lives in the
/// project's home, `~/.factory/<project>/`, so nothing is added to the
/// repository.
#[derive(Debug, Clone)]
pub struct FactoryPaths {
    root: PathBuf,
    home: PathBuf,
    worktrees_dir: PathBuf,
}

impl FactoryPaths {
    /// The project is named after the repository's directory. `FACTORY_HOME`
    /// replaces `~/.factory`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::in_home(root, factory_home())
    }

    /// The project's files in the factory whose home is `factory_home`.
    pub fn in_home(root: impl Into<PathBuf>, factory_home: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let project = root
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("repository"));
        let home = factory_home.into().join(project);
        Self::at(root, home)
    }

    /// Worktrees default to the project's home, outside the repository, so
    /// its tools never see a second copy of the code.
    pub fn at(root: impl Into<PathBuf>, home: impl Into<PathBuf>) -> Self {
        let home = home.into();
        Self {
            root: root.into(),
            worktrees_dir: home.join("worktrees"),
            home,
        }
    }

    /// Uses the directory a project configured: absolute, `~` or starting
    /// with `~/`, or relative to the repository root. Another user's home
    /// (`~bob/...`) is refused.
    pub fn with_worktrees_dir(self, configured: &str) -> anyhow::Result<Self> {
        let worktrees_dir = match configured.strip_prefix("~/") {
            Some(rest) => home_dir().join(rest),
            None if configured == "~" => home_dir(),
            None if configured.starts_with('~') => anyhow::bail!(
                "worktrees_dir `{configured}` is not supported: use an absolute path, `~`, a \
                 path starting with `~/`, or one relative to the repository"
            ),
            None => self.root.join(configured),
        };
        Ok(Self {
            worktrees_dir,
            ..self
        })
    }

    /// The repository's main checkout.
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    /// The project's own configuration, which `factory init` writes.
    pub fn config_file(&self) -> PathBuf {
        self.home.join("config.toml")
    }

    pub fn tasks_dir(&self) -> PathBuf {
        self.home.join("tasks")
    }

    pub fn task_dir(&self, slug: &TaskSlug) -> PathBuf {
        self.tasks_dir().join(slug.as_str())
    }

    pub fn task_file(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("task.json")
    }

    /// What verification found in the task, next to its record.
    pub fn findings_file(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("findings.json")
    }

    /// The last gate that passed with its commands, next to its record.
    pub fn green_gate_file(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("green_gate.json")
    }

    /// The task's pull request comments, next to its record.
    pub fn comments_file(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("comments.json")
    }

    /// What the task asked a human, and the answers, next to its record.
    pub fn questions_file(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("questions.json")
    }

    /// The images attached to the task, next to its record.
    pub fn attachments_dir(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("attachments")
    }

    /// The task's logs: the factory's and its agents'.
    pub fn logs_dir(&self, slug: &TaskSlug) -> PathBuf {
        self.task_dir(slug).join("logs")
    }

    /// What the task's agents printed, one file per session.
    pub fn agent_logs_dir(&self, slug: &TaskSlug) -> PathBuf {
        self.logs_dir(slug).join("agents")
    }

    /// What the factory did with the task, one entry per line.
    pub fn factory_log(&self, slug: &TaskSlug) -> PathBuf {
        self.logs_dir(slug).join("factory.jsonl")
    }

    /// Where a session's log goes: `<stem>.jsonl` in the task's agent
    /// logs, or `<stem>-<n>.jsonl` for the lowest free `n` from 2, so no
    /// two sessions share a log.
    pub fn session_log(&self, slug: &TaskSlug, stem: &str) -> PathBuf {
        let logs = self.agent_logs_dir(slug);
        std::iter::once(format!("{stem}.jsonl"))
            .chain((2..).map(|n| format!("{stem}-{n}.jsonl")))
            .map(|name| logs.join(name))
            .find(|log| !log.exists())
            .expect("an unbounded range of names has a free one")
    }

    pub fn worktree(&self, slug: &TaskSlug) -> PathBuf {
        self.worktrees_dir.join(slug.as_str())
    }
}

impl FactoryLayout for FactoryPaths {
    fn task_dir(&self, slug: &TaskSlug) -> PathBuf {
        FactoryPaths::task_dir(self, slug)
    }
}

/// Where every project keeps its files: `FACTORY_HOME`, or `~/.factory`.
pub fn factory_home() -> PathBuf {
    std::env::var_os("FACTORY_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".factory"))
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// A fresh repository root in its own temp directory, removed when the test
/// ends, so tests run in parallel without sharing state.
#[cfg(any(test, feature = "test-support"))]
pub struct TestFactoryDir {
    dir: tempfile::TempDir,
}

#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::new_without_default)]
impl TestFactoryDir {
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("create temp dir"),
        }
    }

    /// The repository root and the factory's home both live in the temp
    /// directory, as siblings; the project is named after the repository,
    /// as in a real factory.
    pub fn paths(&self) -> FactoryPaths {
        let root = self.dir.path().join("repository");
        std::fs::create_dir_all(&root).expect("create repository dir");
        FactoryPaths::in_home(root, self.home())
    }

    /// The factory's home, where every project keeps its files.
    pub fn home(&self) -> PathBuf {
        self.dir.path().join("home")
    }

    /// Where the playbooks every project shares would be.
    pub fn playbooks_dir(&self) -> PathBuf {
        self.dir.path().join("playbooks")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_keep_every_file_in_the_project_home() {
        let paths = FactoryPaths::at("/code/todo-cli", "/home/me/.factory/todo-cli");
        let slug = TaskSlug::new("add-due-dates").unwrap();

        assert_eq!(
            (
                paths.config_file(),
                paths.task_file(&slug),
                paths.worktree(&slug)
            ),
            (
                PathBuf::from("/home/me/.factory/todo-cli/config.toml"),
                PathBuf::from("/home/me/.factory/todo-cli/tasks/add-due-dates/task.json"),
                PathBuf::from("/home/me/.factory/todo-cli/worktrees/add-due-dates"),
            )
        );
    }

    #[test]
    fn it_should_name_the_project_after_the_repository_directory() {
        let paths = FactoryPaths::new("/code/todo-cli");

        assert_eq!(paths.home(), factory_home().join("todo-cli"));
    }

    #[test]
    fn it_should_use_the_configured_worktrees_directory() {
        let slug = TaskSlug::new("add-due-dates").unwrap();
        let worktrees: Vec<PathBuf> = ["/tmp/trees", "~/.herdr/worktrees/todo-cli", ".trees"]
            .into_iter()
            .map(|configured| {
                FactoryPaths::at("/code/todo-cli", "/home/me/.factory/todo-cli")
                    .with_worktrees_dir(configured)
                    .unwrap()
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

    #[test]
    fn it_should_put_worktrees_in_the_home_directory_for_a_bare_tilde() {
        let slug = TaskSlug::new("add-due-dates").unwrap();

        let worktree = FactoryPaths::at("/code/todo-cli", "/home/me/.factory/todo-cli")
            .with_worktrees_dir("~")
            .map(|paths| paths.worktree(&slug));

        assert_eq!(worktree.unwrap(), home_dir().join("add-due-dates"));
    }

    #[test]
    fn it_should_fail_for_a_worktrees_dir_in_another_users_home() {
        let slug = TaskSlug::new("add-due-dates").unwrap();

        let worktree = FactoryPaths::at("/code/todo-cli", "/home/me/.factory/todo-cli")
            .with_worktrees_dir("~bob/trees")
            .map(|paths| paths.worktree(&slug))
            .map_err(|error| error.to_string());

        assert_eq!(
            worktree,
            Err(
                "worktrees_dir `~bob/trees` is not supported: use an absolute path, `~`, a \
                 path starting with `~/`, or one relative to the repository"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_put_session_logs_in_the_agents_folder() {
        let paths = FactoryPaths::at("/code/todo-cli", "/home/me/.factory/todo-cli");
        let slug = TaskSlug::new("add-due-dates").unwrap();

        assert_eq!(
            paths.session_log(&slug, "20260101T000100Z-building"),
            PathBuf::from(
                "/home/me/.factory/todo-cli/tasks/add-due-dates/logs/agents/\
                 20260101T000100Z-building.jsonl"
            )
        );
    }

    #[test]
    fn it_should_number_session_logs_whose_name_is_taken() {
        let dir = TestFactoryDir::new();
        let paths = dir.paths();
        let slug = TaskSlug::new("add-due-dates").unwrap();
        let logs = paths.agent_logs_dir(&slug);
        std::fs::create_dir_all(&logs).unwrap();
        [
            "20260101T000000Z-building.jsonl",
            "20260101T000000Z-building-2.jsonl",
        ]
        .iter()
        .for_each(|name| std::fs::write(logs.join(name), "").unwrap());

        let log = paths.session_log(&slug, "20260101T000000Z-building");

        assert_eq!(log, logs.join("20260101T000000Z-building-3.jsonl"));
    }
}
