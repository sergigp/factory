use crate::domain::gate::check::Check;
use crate::domain::gate::gate_check::GateCheck;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::process;

const DETAIL_LINES: usize = 30;

pub trait CheckRunner: Send + Sync {
    /// Runs a check in the task's worktree and says whether it passed.
    /// None, without running it, if the worktree is missing.
    fn run(&self, slug: &TaskSlug, check: &Check) -> anyhow::Result<Option<GateCheck>>;
}

/// Runs each check through `sh -c`; the exit status decides. A check whose
/// worktree is gone is not run.
pub struct ShellCheckRunner {
    paths: FactoryPaths,
}

impl ShellCheckRunner {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl CheckRunner for ShellCheckRunner {
    fn run(&self, slug: &TaskSlug, check: &Check) -> anyhow::Result<Option<GateCheck>> {
        let worktree = self.paths.worktree(slug);
        if !worktree.exists() {
            return Ok(None);
        }
        let output = process::run("sh", &["-c", &check.command], &worktree)?;
        Ok(Some(if output.success {
            GateCheck::pass(&check.name, check.command.as_str())
        } else {
            GateCheck::fail(&check.name, detail(check, &output.tail(DETAIL_LINES)))
        }))
    }
}

/// What a failed check printed, after the command that was run: a check
/// such as `grep -q` fails without a word.
fn detail(check: &Check, output: &str) -> String {
    if output.trim().is_empty() {
        format!("`{}` failed, printing nothing", check.command)
    } else {
        format!("`{}` failed:\n{output}", check.command)
    }
}

/// Passes every check except the ones named as failing.
#[cfg(any(test, feature = "test-support"))]
pub struct FakeCheckRunner {
    failing: Vec<String>,
    runs: std::sync::atomic::AtomicUsize,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeCheckRunner {
    pub fn passing() -> Self {
        Self::failing(&[])
    }

    pub fn failing(names: &[&str]) -> Self {
        Self {
            failing: names.iter().map(|name| name.to_string()).collect(),
            runs: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// How many checks were run.
    pub fn runs(&self) -> usize {
        self.runs.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[cfg(any(test, feature = "test-support"))]
impl CheckRunner for FakeCheckRunner {
    fn run(&self, _slug: &TaskSlug, check: &Check) -> anyhow::Result<Option<GateCheck>> {
        self.runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Some(if self.failing.contains(&check.name) {
            GateCheck::fail(&check.name, format!("`{}` failed", check.command))
        } else {
            GateCheck::pass(&check.name, check.command.as_str())
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_pass_a_check_that_exits_successfully() {
        let dir = TestFactoryDir::new();
        let slug = worktree(&dir);
        let runner = ShellCheckRunner::new(dir.paths());

        assert_eq!(
            runner.run(&slug, &Check::new("build", "true")).unwrap(),
            Some(GateCheck::pass("build", "true"))
        );
    }

    #[test]
    fn it_should_fail_a_check_with_the_end_of_its_output() {
        let dir = TestFactoryDir::new();
        let slug = worktree(&dir);
        let runner = ShellCheckRunner::new(dir.paths());

        assert_eq!(
            runner
                .run(&slug, &Check::new("test", "echo one; echo two >&2; exit 3"))
                .unwrap(),
            Some(GateCheck::fail(
                "test",
                "`echo one; echo two >&2; exit 3` failed:\none\ntwo"
            ))
        );
    }

    #[test]
    fn it_should_run_the_check_in_the_worktree() {
        let dir = TestFactoryDir::new();
        let slug = worktree(&dir);
        std::fs::write(dir.paths().worktree(&slug).join("marker"), "").unwrap();
        let runner = ShellCheckRunner::new(dir.paths());

        assert_eq!(
            runner
                .run(&slug, &Check::new("lint", "test -f marker"))
                .unwrap(),
            Some(GateCheck::pass("lint", "test -f marker"))
        );
    }

    #[test]
    fn it_should_not_run_a_check_if_the_worktree_is_missing() {
        let dir = TestFactoryDir::new();
        let slug = TaskSlug::new("add-due-dates").unwrap();
        let runner = ShellCheckRunner::new(dir.paths());

        assert_eq!(
            runner
                .run(&slug, &Check::new("build", "mkdir -p ../add-due-dates"))
                .unwrap(),
            None
        );
        assert!(!dir.paths().worktree(&slug).exists());
    }

    fn worktree(dir: &TestFactoryDir) -> TaskSlug {
        let slug = TaskSlug::new("add-due-dates").unwrap();
        std::fs::create_dir_all(dir.paths().worktree(&slug)).unwrap();
        slug
    }
}
