use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::finding::finding::Finding;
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
use crate::infrastructure::repositories::shell_check_runner::CheckRunner;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

const WORK_COMMITTED: &str = "work committed";
const FINDINGS_SETTLED: &str = "findings settled";
const PULL_REQUEST_OPEN: &str = "pull request open";
const PULL_REQUEST_MERGED: &str = "pull request merged";

#[derive(Clone)]
pub struct GateChecker {
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    check_runner: Arc<dyn CheckRunner>,
    findings: Arc<dyn FindingRepository>,
}

impl GateChecker {
    pub fn new(
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        check_runner: Arc<dyn CheckRunner>,
        findings: Arc<dyn FindingRepository>,
    ) -> Self {
        Self {
            configs,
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
            Phase::Planning => self.declared_checks(task)?,
            Phase::Building => self.building_checks(task)?,
            Phase::Verification => self.verification_checks(task)?,
            Phase::Publishing => self.publishing_checks(task)?,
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

    /// What a plan must satisfy is the project's to say: the factory knows
    /// no plan format, so planning's gate is only the declared checks.
    fn declared_checks(&self, task: &Task) -> Result<Vec<GateCheck>, TaskError> {
        let config = self.find_config()?;
        self.run_checks(task, &config)
    }

    fn building_checks(&self, task: &Task) -> Result<Vec<GateCheck>, TaskError> {
        let config = self.find_config()?;
        let committed = self.work_committed(&task.slug, &config)?;
        Ok([vec![committed], self.run_checks(task, &config)?].concat())
    }

    fn verification_checks(&self, task: &Task) -> Result<Vec<GateCheck>, TaskError> {
        let config = self.find_config()?;
        let committed = self.work_committed(&task.slug, &config)?;
        let settled = self.findings_settled(&task.slug)?;
        Ok([vec![committed, settled], self.run_checks(task, &config)?].concat())
    }

    fn publishing_checks(&self, task: &Task) -> Result<Vec<GateCheck>, TaskError> {
        let config = self.find_config()?;
        let open = self.pull_request_open(&task.slug)?;
        Ok([vec![open], self.run_checks(task, &config)?].concat())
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
    /// decision, for the fix a human decided on, or for the plan to close a
    /// gap.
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

    /// Runs the commands the project declared for the task's phase, in the
    /// task's worktree.
    fn run_checks(&self, task: &Task, config: &FactoryConfig) -> Result<Vec<GateCheck>, TaskError> {
        config
            .checks_for(task.phase, &task.slug)
            .iter()
            .map(|check| {
                self.check_runner
                    .run(&task.slug, check)
                    .map_err(TaskError::from)
            })
            .collect()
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

fn missing_pull_request(slug: &TaskSlug) -> String {
    format!("no pull request for branch '{slug}'")
}
