use std::sync::Arc;

use crate::domain::change::change::Change;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::finding::finding::Finding;
use crate::domain::gate::check::Check;
use crate::domain::gate::gate_check::GateCheck;
use crate::domain::gate::gate_report::GateReport;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::openspec_change_repository::ChangeRepository;
use crate::infrastructure::repositories::shell_check_runner::CheckRunner;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

const WORK_COMMITTED: &str = "work committed";
const CHANGE_VALIDATES: &str = "change validates";
const TASKS_TICKED: &str = "all tasks ticked";
const FINDINGS_SETTLED: &str = "findings settled";
const PULL_REQUEST_OPEN: &str = "pull request open";
const PULL_REQUEST_MERGED: &str = "pull request merged";

#[derive(Clone)]
pub struct GateChecker {
    configs: Arc<dyn ConfigRepository>,
    changes: Arc<dyn ChangeRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    check_runner: Arc<dyn CheckRunner>,
    findings: Arc<dyn FindingRepository>,
}

impl GateChecker {
    pub fn new(
        configs: Arc<dyn ConfigRepository>,
        changes: Arc<dyn ChangeRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        check_runner: Arc<dyn CheckRunner>,
        findings: Arc<dyn FindingRepository>,
    ) -> Self {
        Self {
            configs,
            changes,
            pull_requests,
            worktrees,
            check_runner,
            findings,
        }
    }
}

pub trait GateCheckerApi: Send + Sync {
    /// Checks the gate of the task's current phase. The factory does the
    /// checking itself; nothing an agent says is taken into account. Phases
    /// without a gate report no checks, which passes.
    fn check(&self, task: &Task) -> Result<GateReport, TaskError>;
}

impl GateCheckerApi for GateChecker {
    fn check(&self, task: &Task) -> Result<GateReport, TaskError> {
        let slug = &task.slug;
        let checks = match task.phase {
            Phase::Planning => vec![self.change_validates(slug)?],
            Phase::Building => self.building_checks(slug)?,
            Phase::Verification => self.verification_checks(slug)?,
            Phase::Publishing => vec![self.pull_request_open(slug)?],
            Phase::ReadyToReview => vec![self.pull_request_merged(slug)?],
            _ => vec![],
        };
        Ok(GateReport::new(checks))
    }
}

impl GateChecker {
    fn find_config(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }

    fn building_checks(&self, slug: &TaskSlug) -> Result<Vec<GateCheck>, TaskError> {
        let config = self.find_config()?;
        let committed = self.work_committed(slug, &config)?;
        let commands = self.run_checks(slug, config.building_checks())?;
        Ok([vec![committed, self.tasks_ticked(slug)?], commands].concat())
    }

    fn verification_checks(&self, slug: &TaskSlug) -> Result<Vec<GateCheck>, TaskError> {
        let config = self.find_config()?;
        let committed = self.work_committed(slug, &config)?;
        let commands = self.run_checks(slug, config.verification_checks())?;
        Ok([vec![committed, self.findings_settled(slug)?], commands].concat())
    }

    /// Ticked tasks and green commands prove nothing if the work only exists
    /// as loose files: it must be committed on the task's branch.
    fn work_committed(
        &self,
        slug: &TaskSlug,
        config: &FactoryConfig,
    ) -> Result<GateCheck, TaskError> {
        let base = &config.base_branch;
        let worktree = Worktree::for_task(slug, base);
        Ok(match self.worktrees.find(&worktree)? {
            None => GateCheck::fail(WORK_COMMITTED, "the task's worktree is missing"),
            Some(state) if !state.is_clean() => GateCheck::fail(
                WORK_COMMITTED,
                format!(
                    "{} uncommitted file(s) in {}",
                    state.uncommitted_files, state.path
                ),
            ),
            Some(state) if !state.has_commits() => {
                GateCheck::fail(WORK_COMMITTED, format!("no commits ahead of {base}"))
            }
            Some(state) => GateCheck::pass(
                WORK_COMMITTED,
                format!("{} commit(s) ahead of {base}", state.commits_ahead),
            ),
        })
    }

    /// Verification is not over while a finding waits for a human's
    /// decision, or for the fix a human decided on.
    fn findings_settled(&self, slug: &TaskSlug) -> Result<GateCheck, TaskError> {
        let findings = self.findings.list(slug)?;
        let open: Vec<String> = findings
            .iter()
            .filter(|finding| finding.is_open())
            .map(|finding| format!("{} ({})", finding.id, finding.status))
            .collect();
        Ok(if open.is_empty() {
            GateCheck::pass(FINDINGS_SETTLED, recorded(&findings))
        } else {
            GateCheck::fail(FINDINGS_SETTLED, format!("open: {}", open.join(", ")))
        })
    }

    fn run_checks(&self, slug: &TaskSlug, checks: Vec<Check>) -> Result<Vec<GateCheck>, TaskError> {
        checks
            .iter()
            .map(|check| self.check_runner.run(slug, check).map_err(TaskError::from))
            .collect()
    }

    fn change_validates(&self, slug: &TaskSlug) -> Result<GateCheck, TaskError> {
        Ok(match self.changes.find(slug)? {
            Some(change) if change.valid => {
                GateCheck::pass(CHANGE_VALIDATES, change.validation_detail)
            }
            Some(change) => GateCheck::fail(CHANGE_VALIDATES, change.validation_detail),
            None => GateCheck::fail(CHANGE_VALIDATES, missing_change(slug)),
        })
    }

    fn tasks_ticked(&self, slug: &TaskSlug) -> Result<GateCheck, TaskError> {
        Ok(match self.changes.find(slug)? {
            Some(change) if change.all_tasks_ticked() => {
                GateCheck::pass(TASKS_TICKED, ticked(&change))
            }
            Some(change) => GateCheck::fail(TASKS_TICKED, ticked(&change)),
            None => GateCheck::fail(TASKS_TICKED, missing_change(slug)),
        })
    }

    fn pull_request_open(&self, slug: &TaskSlug) -> Result<GateCheck, TaskError> {
        Ok(match self.pull_requests.find(slug)? {
            Some(pull_request) if pull_request.is_open() => {
                GateCheck::pass(PULL_REQUEST_OPEN, pull_request.url)
            }
            Some(pull_request) => GateCheck::fail(
                PULL_REQUEST_OPEN,
                format!("{} is not open", pull_request.url),
            ),
            None => GateCheck::fail(PULL_REQUEST_OPEN, missing_pull_request(slug)),
        })
    }

    fn pull_request_merged(&self, slug: &TaskSlug) -> Result<GateCheck, TaskError> {
        Ok(match self.pull_requests.find(slug)? {
            Some(pull_request) if pull_request.is_merged() => {
                GateCheck::pass(PULL_REQUEST_MERGED, pull_request.url)
            }
            Some(pull_request) => GateCheck::fail(
                PULL_REQUEST_MERGED,
                format!("{} is not merged", pull_request.url),
            ),
            None => GateCheck::fail(PULL_REQUEST_MERGED, missing_pull_request(slug)),
        })
    }
}

fn recorded(findings: &[Finding]) -> String {
    match findings.len() {
        0 => "no findings".to_string(),
        total => format!("{total} finding(s), none open"),
    }
}

fn ticked(change: &Change) -> String {
    format!("{}/{} tasks ticked", change.tasks_done, change.tasks_total)
}

fn missing_change(slug: &TaskSlug) -> String {
    format!("no OpenSpec change named '{slug}' in the task's worktree")
}

fn missing_pull_request(slug: &TaskSlug) -> String {
    format!("no pull request for branch '{slug}'")
}
