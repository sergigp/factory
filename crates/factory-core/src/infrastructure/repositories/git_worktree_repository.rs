use std::path::Path;

use anyhow::{Context, bail};

use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::branch_changes::BranchChanges;
use crate::domain::worktree::rebase_stopped::RebaseStopped;
use crate::domain::worktree::worktree::Worktree;
use crate::domain::worktree::worktree_state::WorktreeState;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::process;

pub trait WorktreeRepository: Send + Sync {
    /// Creates the worktree and its branch. Does nothing if it already exists.
    fn create(&self, worktree: &Worktree) -> anyhow::Result<()>;
    /// What is in the task's worktree, compared with its base branch.
    fn find(&self, worktree: &Worktree) -> anyhow::Result<Option<WorktreeState>>;
    /// Removes the worktree and its branch, for work that has been merged.
    /// Fails if the worktree has uncommitted files.
    fn delete(&self, slug: &TaskSlug) -> anyhow::Result<()>;
    /// Removes the worktree with whatever is in it, and keeps the branch.
    fn detach(&self, slug: &TaskSlug) -> anyhow::Result<()>;
    /// Fetches `origin <base>` and rebases the branch onto `origin/<base>`;
    /// aborts and fails on a conflict; fails on uncommitted files.
    fn rebase(&self, worktree: &Worktree) -> anyhow::Result<()>;
    /// `git push --force-with-lease origin <slug>`.
    fn push(&self, worktree: &Worktree) -> anyhow::Result<()>;
    /// `git diff --numstat <base>...HEAD` in the worktree; None if it is missing.
    fn find_changes(&self, worktree: &Worktree) -> anyhow::Result<Option<BranchChanges>>;
}

/// Keeps each task's worktree under the factory's worktrees directory.
pub struct GitWorktreeRepository {
    paths: FactoryPaths,
}

impl GitWorktreeRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl WorktreeRepository for GitWorktreeRepository {
    fn create(&self, worktree: &Worktree) -> anyhow::Result<()> {
        self.prune()?;
        let path = self.paths.worktree(&worktree.slug);
        if path.exists() {
            return Ok(());
        }
        let path = path.to_string_lossy().into_owned();
        let branch = worktree.slug.as_str();
        if self.branch_exists(&worktree.slug)? {
            self.git(&["worktree", "add", &path, branch])
        } else {
            self.git(&[
                "worktree",
                "add",
                "-b",
                branch,
                &path,
                &worktree.base_branch,
            ])
        }
    }

    fn find(&self, worktree: &Worktree) -> anyhow::Result<Option<WorktreeState>> {
        let path = self.paths.worktree(&worktree.slug);
        if !path.exists() {
            return Ok(None);
        }
        let status = git_in(&path, &["status", "--porcelain"])?;
        let range = format!("{}..HEAD", worktree.base_branch);
        let ahead = git_in(&path, &["rev-list", "--count", &range])?;
        let head = git_in(&path, &["rev-parse", "HEAD"])?;

        Ok(Some(WorktreeState {
            path: path.to_string_lossy().into_owned(),
            uncommitted_files: status.lines().filter(|line| !line.is_empty()).count() as u32,
            commits_ahead: ahead
                .trim()
                .parse()
                .with_context(|| format!("unexpected commit count '{}'", ahead.trim()))?,
            head: head.trim().to_string(),
        }))
    }

    fn find_changes(&self, worktree: &Worktree) -> anyhow::Result<Option<BranchChanges>> {
        let path = self.paths.worktree(&worktree.slug);
        if !path.exists() {
            return Ok(None);
        }
        let range = format!("{}...HEAD", worktree.base_branch);
        let numstat = git_in(&path, &["diff", "--numstat", &range])?;
        Ok(Some(parse_numstat(&numstat)))
    }

    fn delete(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        self.remove_worktree(slug, false)?;
        if self.branch_exists(slug)? {
            self.git(&["branch", "-D", slug.as_str()])?;
        }
        Ok(())
    }

    fn detach(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        self.remove_worktree(slug, true)
    }

    fn rebase(&self, worktree: &Worktree) -> anyhow::Result<()> {
        let path = self.paths.worktree(&worktree.slug);
        let status = git_in(&path, &["status", "--porcelain"])?;
        let uncommitted = status.lines().filter(|line| !line.is_empty()).count();
        if uncommitted > 0 {
            return Err(RebaseStopped(format!(
                "cannot rebase '{}': its worktree has {uncommitted} uncommitted file(s)",
                worktree.slug
            ))
            .into());
        }
        let base = worktree.base_branch.as_str();
        git_in(&path, &["fetch", "origin", base])?;
        let onto = format!("origin/{base}");
        if let Err(stopped) = git_in(&path, &["rebase", &onto]) {
            git_in(&path, &["rebase", "--abort"])
                .context("could not abort the rebase that stopped")?;
            return Err(RebaseStopped(format!("{stopped:#}")).into());
        }
        Ok(())
    }

    fn push(&self, worktree: &Worktree) -> anyhow::Result<()> {
        let path = self.paths.worktree(&worktree.slug);
        let pushed = git_in(
            &path,
            &[
                "push",
                "--force-with-lease",
                "origin",
                worktree.slug.as_str(),
            ],
        );
        match pushed {
            Ok(_) => Ok(()),
            Err(refused) if refused.to_string().contains("[rejected]") => {
                Err(RebaseStopped(format!("{refused:#}")).into())
            }
            Err(failed) => Err(failed),
        }
    }
}

impl GitWorktreeRepository {
    fn remove_worktree(&self, slug: &TaskSlug, force: bool) -> anyhow::Result<()> {
        let path = self.paths.worktree(slug);
        if path.exists() {
            let path = path.to_string_lossy().into_owned();
            let args: Vec<&str> = ["worktree", "remove"]
                .into_iter()
                .chain(force.then_some("--force"))
                .chain([path.as_str()])
                .collect();
            self.git(&args)?;
        }
        self.prune()
    }

    /// Forgets worktrees whose folder was deleted by hand, which would
    /// otherwise keep their branch locked.
    fn prune(&self) -> anyhow::Result<()> {
        self.git(&["worktree", "prune"])
    }

    fn git(&self, args: &[&str]) -> anyhow::Result<()> {
        git_in(self.paths.root(), args).map(|_| ())
    }

    fn branch_exists(&self, slug: &TaskSlug) -> anyhow::Result<bool> {
        let reference = format!("refs/heads/{slug}");
        process::run(
            "git",
            &["show-ref", "--verify", "--quiet", &reference],
            self.paths.root(),
        )
        .map(|output| output.success)
    }
}

/// Sums `git diff --numstat`: one file per line, a binary file as `-\t-`
/// with no lines.
fn parse_numstat(numstat: &str) -> BranchChanges {
    numstat.lines().filter(|line| !line.is_empty()).fold(
        BranchChanges {
            files: 0,
            insertions: 0,
            deletions: 0,
        },
        |sum, line| {
            let mut columns = line.split('\t');
            let mut count = || {
                columns
                    .next()
                    .and_then(|column| column.parse::<u32>().ok())
                    .unwrap_or(0)
            };
            let (insertions, deletions) = (count(), count());
            BranchChanges {
                files: sum.files + 1,
                insertions: sum.insertions + insertions,
                deletions: sum.deletions + deletions,
            }
        },
    )
}

fn git_in(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    let output = process::run("git", args, dir)?;
    if !output.success {
        bail!("`git {}` failed: {}", args.join(" "), output.stderr.trim());
    }
    Ok(output.stdout)
}

/// The commit every worktree held in memory is at.
#[cfg(any(test, feature = "test-support"))]
pub const FAKE_HEAD: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f901234567";

/// Worktrees and branches held in memory. A created worktree is clean and
/// has no commits; `with` seeds one in any state.
#[cfg(any(test, feature = "test-support"))]
pub struct InMemoryWorktreeRepository {
    worktrees: std::sync::Mutex<Vec<(Worktree, WorktreeState)>>,
    branches: std::sync::Mutex<Vec<TaskSlug>>,
    /// Why removing a worktree fails, if it does.
    failing_removal: Option<String>,
    /// Why rebasing stops, if it does.
    failing_rebase: Option<String>,
    /// Why fetching the base fails, if it does.
    failing_fetch: Option<String>,
    rebased: std::sync::Mutex<Vec<TaskSlug>>,
    pushed: std::sync::Mutex<Vec<TaskSlug>>,
    /// What each task's branch changes, where seeded.
    changes: std::sync::Mutex<Vec<(TaskSlug, BranchChanges)>>,
}

#[cfg(any(test, feature = "test-support"))]
impl InMemoryWorktreeRepository {
    pub fn empty() -> Self {
        Self {
            worktrees: std::sync::Mutex::new(vec![]),
            branches: std::sync::Mutex::new(vec![]),
            failing_removal: None,
            failing_rebase: None,
            failing_fetch: None,
            rebased: std::sync::Mutex::new(vec![]),
            pushed: std::sync::Mutex::new(vec![]),
            changes: std::sync::Mutex::new(vec![]),
        }
    }

    /// The branch of `slug` changes what `changes` says.
    pub fn with_changes(self, slug: &TaskSlug, changes: BranchChanges) -> Self {
        self.changes.lock().unwrap().push((slug.clone(), changes));
        self
    }

    /// `rebase` stops with `problem`, as on a conflict.
    pub fn failing_rebase(self, problem: &str) -> Self {
        Self {
            failing_rebase: Some(problem.to_string()),
            ..self
        }
    }

    /// `rebase` fails with `problem` before it starts, as when the base
    /// cannot be fetched.
    pub fn failing_fetch(self, problem: &str) -> Self {
        Self {
            failing_fetch: Some(problem.to_string()),
            ..self
        }
    }

    /// The branches rebased, in order.
    pub fn rebased(&self) -> Vec<TaskSlug> {
        self.rebased.lock().unwrap().clone()
    }

    /// The branches pushed, in order.
    pub fn pushed(&self) -> Vec<TaskSlug> {
        self.pushed.lock().unwrap().clone()
    }

    pub fn with(worktree: Worktree, uncommitted_files: u32, commits_ahead: u32) -> Self {
        let state = WorktreeState {
            path: fake_path(&worktree.slug),
            uncommitted_files,
            commits_ahead,
            head: FAKE_HEAD.to_string(),
        };
        Self {
            branches: std::sync::Mutex::new(vec![worktree.slug.clone()]),
            worktrees: std::sync::Mutex::new(vec![(worktree, state)]),
            ..Self::empty()
        }
    }

    /// Every worktree held has its branch at `head`.
    pub fn at_head(self, head: &str) -> Self {
        let worktrees = (self.worktrees.into_inner().unwrap().into_iter())
            .map(|(worktree, state)| {
                let state = WorktreeState {
                    head: head.to_string(),
                    ..state
                };
                (worktree, state)
            })
            .collect();
        Self {
            worktrees: std::sync::Mutex::new(worktrees),
            ..self
        }
    }

    /// `delete` and `detach` fail with `problem` and change nothing.
    pub fn failing_removal(self, problem: &str) -> Self {
        Self {
            failing_removal: Some(problem.to_string()),
            ..self
        }
    }

    pub fn list(&self) -> Vec<Worktree> {
        self.worktrees
            .lock()
            .unwrap()
            .iter()
            .map(|(worktree, _)| worktree.clone())
            .collect()
    }

    pub fn branches(&self) -> Vec<TaskSlug> {
        self.branches.lock().unwrap().clone()
    }

    fn remove(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        if let Some(problem) = &self.failing_removal {
            bail!("{problem}");
        }
        self.worktrees
            .lock()
            .unwrap()
            .retain(|(worktree, _)| &worktree.slug != slug);
        Ok(())
    }
}

#[cfg(any(test, feature = "test-support"))]
pub fn fake_path(slug: &TaskSlug) -> String {
    format!("/worktrees/{slug}")
}

#[cfg(any(test, feature = "test-support"))]
impl WorktreeRepository for InMemoryWorktreeRepository {
    fn create(&self, worktree: &Worktree) -> anyhow::Result<()> {
        let state = WorktreeState {
            path: fake_path(&worktree.slug),
            uncommitted_files: 0,
            commits_ahead: 0,
            head: FAKE_HEAD.to_string(),
        };
        self.worktrees
            .lock()
            .unwrap()
            .push((worktree.clone(), state));
        self.branches.lock().unwrap().push(worktree.slug.clone());
        Ok(())
    }

    fn find(&self, worktree: &Worktree) -> anyhow::Result<Option<WorktreeState>> {
        Ok(self
            .worktrees
            .lock()
            .unwrap()
            .iter()
            .find(|(stored, _)| stored.slug == worktree.slug)
            .map(|(_, state)| state.clone()))
    }

    fn delete(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        self.remove(slug)?;
        self.branches
            .lock()
            .unwrap()
            .retain(|branch| branch != slug);
        Ok(())
    }

    fn detach(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        self.remove(slug)
    }

    fn rebase(&self, worktree: &Worktree) -> anyhow::Result<()> {
        if let Some(problem) = &self.failing_fetch {
            bail!("{problem}");
        }
        if let Some(problem) = &self.failing_rebase {
            return Err(RebaseStopped(problem.clone()).into());
        }
        self.rebased.lock().unwrap().push(worktree.slug.clone());
        Ok(())
    }

    fn push(&self, worktree: &Worktree) -> anyhow::Result<()> {
        self.pushed.lock().unwrap().push(worktree.slug.clone());
        Ok(())
    }

    fn find_changes(&self, worktree: &Worktree) -> anyhow::Result<Option<BranchChanges>> {
        Ok(self
            .changes
            .lock()
            .unwrap()
            .iter()
            .find(|(slug, _)| slug == &worktree.slug)
            .map(|(_, changes)| *changes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_create_a_worktree_on_a_new_branch() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());

        repository.create(&worktree()).unwrap();

        assert_eq!(
            (
                dir.paths().worktree(&slug()).join("README.md").exists(),
                current_branch(&dir.paths().worktree(&slug()))
            ),
            (true, "add-due-dates".to_string())
        );
    }

    #[test]
    fn it_should_skip_creating_a_worktree_that_exists() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();

        assert_eq!(
            repository
                .create(&worktree())
                .map_err(|error| error.to_string()),
            Ok(())
        );
    }

    #[test]
    fn it_should_create_a_worktree_again_after_its_folder_was_deleted() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        std::fs::remove_dir_all(dir.paths().worktree(&slug())).unwrap();

        repository.create(&worktree()).unwrap();

        assert_eq!(
            current_branch(&dir.paths().worktree(&slug())),
            "add-due-dates".to_string()
        );
    }

    #[test]
    fn it_should_find_a_fresh_worktree_clean_and_without_commits() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();

        assert_eq!(
            repository.find(&worktree()).unwrap(),
            Some(WorktreeState {
                path: dir.paths().worktree(&slug()).to_string_lossy().into_owned(),
                uncommitted_files: 0,
                commits_ahead: 0,
                head: head_of(&dir.paths().worktree(&slug())),
            })
        );
    }

    #[test]
    fn it_should_count_uncommitted_files_and_commits_ahead() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        let path = dir.paths().worktree(&slug());
        std::fs::write(path.join("committed.txt"), "one\n").unwrap();
        commit_all(&path);
        std::fs::write(path.join("untracked.txt"), "two\n").unwrap();
        std::fs::write(path.join("README.md"), "changed\n").unwrap();

        assert_eq!(
            repository.find(&worktree()).unwrap(),
            Some(WorktreeState {
                path: path.to_string_lossy().into_owned(),
                uncommitted_files: 2,
                commits_ahead: 1,
                head: head_of(&path),
            })
        );
    }

    #[test]
    fn it_should_find_nothing_if_the_worktree_is_missing() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());

        assert_eq!(repository.find(&worktree()).unwrap(), None);
    }

    #[test]
    fn it_should_count_the_files_and_lines_a_branch_changes() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        let path = dir.paths().worktree(&slug());
        std::fs::write(path.join("notes.md"), "one\ntwo\nthree\n").unwrap();
        std::fs::write(path.join("README.md"), "changed\n").unwrap();
        commit_all(&path);
        std::fs::write(path.join("uncommitted.md"), "left out\n").unwrap();

        let changes = repository.find_changes(&worktree()).unwrap();

        assert_eq!(
            changes,
            Some(BranchChanges {
                files: 2,
                insertions: 4,
                deletions: 1
            })
        );
    }

    #[test]
    fn it_should_count_a_binary_file_without_lines() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        let path = dir.paths().worktree(&slug());
        std::fs::write(path.join("logo.png"), [0x89, b'P', 0, 0, 1, 2]).unwrap();
        commit_all(&path);

        let changes = repository.find_changes(&worktree()).unwrap();

        assert_eq!(
            changes,
            Some(BranchChanges {
                files: 1,
                insertions: 0,
                deletions: 0
            })
        );
    }

    #[test]
    fn it_should_find_no_changes_if_the_worktree_is_missing() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());

        assert_eq!(repository.find_changes(&worktree()).unwrap(), None);
    }

    #[test]
    fn it_should_delete_the_worktree_and_its_branch() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();

        repository.delete(&slug()).unwrap();

        assert_eq!(
            (
                dir.paths().worktree(&slug()).exists(),
                repository.branch_exists(&slug()).unwrap()
            ),
            (false, false)
        );
    }

    #[test]
    fn it_should_fail_to_delete_a_worktree_with_uncommitted_files() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        std::fs::write(dir.paths().worktree(&slug()).join("draft.txt"), "wip\n").unwrap();

        assert_eq!(
            (
                repository.delete(&slug()).is_err(),
                dir.paths().worktree(&slug()).join("draft.txt").exists()
            ),
            (true, true)
        );
    }

    #[test]
    fn it_should_delete_the_branch_of_a_worktree_removed_by_hand() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        std::fs::remove_dir_all(dir.paths().worktree(&slug())).unwrap();

        repository.delete(&slug()).unwrap();

        assert!(!repository.branch_exists(&slug()).unwrap());
    }

    #[test]
    fn it_should_skip_deleting_a_worktree_that_is_gone() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());

        assert_eq!(
            repository
                .delete(&slug())
                .map_err(|error| error.to_string()),
            Ok(())
        );
    }

    #[test]
    fn it_should_detach_a_dirty_worktree_and_keep_its_branch() {
        let dir = repository_dir();
        let repository = GitWorktreeRepository::new(dir.paths());
        repository.create(&worktree()).unwrap();
        std::fs::write(dir.paths().worktree(&slug()).join("draft.txt"), "wip\n").unwrap();

        repository.detach(&slug()).unwrap();

        assert_eq!(
            (
                dir.paths().worktree(&slug()).exists(),
                repository.branch_exists(&slug()).unwrap()
            ),
            (false, true)
        );
    }

    #[test]
    fn it_should_rebase_a_branch_onto_its_fetched_base_and_push_it() {
        let (dir, origin) = with_origin();
        let repository = GitWorktreeRepository::new(dir.paths());
        let path = task_committed(&repository, &dir, "due.txt", "due dates\n");
        advance_origin_main(&dir, &[("one.txt", "1\n"), ("two.txt", "2\n")]);

        repository.rebase(&worktree()).unwrap();
        repository.push(&worktree()).unwrap();

        let on_top = git_in(&path, &["log", "--format=%s", "origin/main..HEAD"]).unwrap();
        let pushed = git_in(&origin, &["rev-parse", "add-due-dates"]).unwrap();
        assert_eq!(
            (
                on_top,
                git_in(
                    &path,
                    &["merge-base", "--is-ancestor", "origin/main", "HEAD"]
                )
                .is_ok(),
                pushed.trim().to_string()
            ),
            ("change\n".to_string(), true, head_of(&path))
        );
    }

    #[test]
    fn it_should_abort_a_rebase_that_conflicts() {
        let (dir, origin) = with_origin();
        let repository = GitWorktreeRepository::new(dir.paths());
        let path = task_committed(&repository, &dir, "README.md", "the task's line\n");
        let before = head_of(&path);
        let pushed_before = git_in(&origin, &["rev-parse", "add-due-dates"]).unwrap();
        advance_origin_main(&dir, &[("README.md", "main's line\n")]);

        let rebased = repository.rebase(&worktree());

        assert_eq!(
            (
                rebased.is_err(),
                head_of(&path),
                git_in(&path, &["status", "--porcelain"]).unwrap(),
                git_in(&origin, &["rev-parse", "add-due-dates"]).unwrap()
            ),
            (true, before, String::new(), pushed_before)
        );
    }

    #[test]
    fn it_should_refuse_to_rebase_a_worktree_with_uncommitted_files() {
        let (dir, _origin) = with_origin();
        let repository = GitWorktreeRepository::new(dir.paths());
        let path = task_committed(&repository, &dir, "due.txt", "due dates\n");
        std::fs::write(path.join("draft.txt"), "wip\n").unwrap();

        assert_eq!(
            repository
                .rebase(&worktree())
                .map_err(|problem| problem.to_string()),
            Err(
                "cannot rebase 'add-due-dates': its worktree has 1 uncommitted file(s)".to_string()
            )
        );
    }

    #[test]
    fn it_should_tell_a_stopped_rebase_from_a_failed_fetch() {
        let (dir, origin) = with_origin();
        let repository = GitWorktreeRepository::new(dir.paths());
        let path = task_committed(&repository, &dir, "README.md", "the task's line\n");
        advance_origin_main(&dir, &[("README.md", "main's line\n")]);
        let conflicting = repository.rebase(&worktree());
        std::fs::write(path.join("draft.txt"), "wip\n").unwrap();
        let uncommitted = repository.rebase(&worktree());
        std::fs::remove_file(path.join("draft.txt")).unwrap();
        std::fs::remove_dir_all(&origin).unwrap();
        let unfetched = repository.rebase(&worktree());

        let stopped = |result: anyhow::Result<()>| result.map_err(|e| e.is::<RebaseStopped>());
        assert_eq!(
            [conflicting, uncommitted, unfetched].map(stopped),
            [Err(true), Err(true), Err(false)]
        );
    }

    #[test]
    fn it_should_tell_a_push_refused_by_its_lease_from_one_that_failed() {
        let (dir, origin) = with_origin();
        let repository = GitWorktreeRepository::new(dir.paths());
        let path = task_committed(&repository, &dir, "due.txt", "due dates\n");
        let other = dir.home().join("other");
        let other_path = other.to_string_lossy().into_owned();
        let origin_path = origin.to_string_lossy().into_owned();
        git_in(
            &dir.home(),
            &["clone", "--quiet", &origin_path, &other_path],
        )
        .unwrap();
        git_in(&other, &["checkout", "--quiet", "add-due-dates"]).unwrap();
        std::fs::write(other.join("theirs.txt"), "theirs\n").unwrap();
        commit_all(&other);
        git_in(&other, &["push", "--quiet", "origin", "add-due-dates"]).unwrap();
        std::fs::write(path.join("ours.txt"), "ours\n").unwrap();
        commit_all(&path);

        let pushed = repository.push(&worktree());
        std::fs::remove_dir_all(&origin).unwrap();
        let unreachable = repository.push(&worktree());

        let stopped = |result: anyhow::Result<()>| result.map_err(|e| e.is::<RebaseStopped>());
        assert_eq!([pushed, unreachable].map(stopped), [Err(true), Err(false)]);
    }

    /// A repository whose `origin` is a bare repository next to it, with
    /// `main` pushed, and an identity for the commits a rebase makes.
    fn with_origin() -> (TestFactoryDir, std::path::PathBuf) {
        let dir = repository_dir();
        let root = dir.paths().root().to_path_buf();
        let origin = dir.home().join("origin.git");
        std::fs::create_dir_all(dir.home()).unwrap();
        let origin_path = origin.to_string_lossy().into_owned();
        git_in(&root, &["init", "--quiet", "--bare", &origin_path]).unwrap();
        git_in(&root, &["config", "user.name", "test"]).unwrap();
        git_in(&root, &["config", "user.email", "test@example.test"]).unwrap();
        git_in(&root, &["config", "commit.gpgsign", "false"]).unwrap();
        git_in(&root, &["remote", "add", "origin", &origin_path]).unwrap();
        git_in(&root, &["push", "--quiet", "origin", "main"]).unwrap();
        (dir, origin)
    }

    /// The task's worktree with one commit writing `file`, pushed to
    /// `origin`.
    fn task_committed(
        repository: &GitWorktreeRepository,
        dir: &TestFactoryDir,
        file: &str,
        content: &str,
    ) -> std::path::PathBuf {
        repository.create(&worktree()).unwrap();
        let path = dir.paths().worktree(&slug());
        std::fs::write(path.join(file), content).unwrap();
        commit_all(&path);
        git_in(&path, &["push", "--quiet", "origin", "add-due-dates"]).unwrap();
        path
    }

    /// Commits `files` on `main` and pushes it, as others merging would.
    fn advance_origin_main(dir: &TestFactoryDir, files: &[(&str, &str)]) {
        let root = dir.paths().root().to_path_buf();
        for (file, content) in files {
            std::fs::write(root.join(file), content).unwrap();
            commit_all(&root);
        }
        git_in(&root, &["push", "--quiet", "origin", "main"]).unwrap();
    }

    fn slug() -> TaskSlug {
        TaskSlug::new("add-due-dates").unwrap()
    }

    fn worktree() -> Worktree {
        Worktree::for_task(&slug(), "main")
    }

    fn repository_dir() -> TestFactoryDir {
        let dir = TestFactoryDir::new();
        let root = dir.paths().root().to_path_buf();
        std::fs::write(root.join("README.md"), "sample\n").unwrap();
        assert!(
            process::run("git", &["init", "--quiet", "--initial-branch=main"], &root)
                .unwrap()
                .success
        );
        commit_all(&root);
        dir
    }

    fn commit_all(dir: &Path) {
        [
            vec!["add", "."],
            vec![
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
        ]
        .iter()
        .for_each(|args| assert!(process::run("git", args, dir).unwrap().success));
    }

    fn head_of(path: &Path) -> String {
        git_in(path, &["rev-parse", "HEAD"])
            .unwrap()
            .trim()
            .to_string()
    }

    fn current_branch(dir: &Path) -> String {
        process::run("git", &["branch", "--show-current"], dir)
            .unwrap()
            .stdout
            .trim()
            .to_string()
    }
}
