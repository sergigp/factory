use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::finding::finding::Finding;
use crate::domain::gate::gate_check::GateCheck;
use crate::domain::gate::gate_report::GateReport;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::{MISSING_WORKTREE, Worktree};
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::shell_check_runner::CheckRunner;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

const WORK_COMMITTED: &str = "work committed";
const FINDINGS_SETTLED: &str = "findings settled";
const QUESTIONS_ANSWERED: &str = "questions answered";
const PULL_REQUEST_OPEN: &str = "pull request open";
const WORK_PUSHED: &str = "work pushed";
const COMMENTS_ANSWERED: &str = "comments answered";

#[derive(Clone)]
pub struct GateChecker {
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    check_runner: Arc<dyn CheckRunner>,
    findings: Arc<dyn FindingRepository>,
    questions: Arc<dyn QuestionRepository>,
    comments: Arc<dyn CommentRepository>,
}

impl GateChecker {
    pub fn new(
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        check_runner: Arc<dyn CheckRunner>,
        findings: Arc<dyn FindingRepository>,
        questions: Arc<dyn QuestionRepository>,
        comments: Arc<dyn CommentRepository>,
    ) -> Self {
        Self {
            configs,
            pull_requests,
            worktrees,
            check_runner,
            findings,
            questions,
            comments,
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
        let checks = match task.phase {
            Phase::Planning => self.declared_checks(task)?,
            Phase::Building => self.building_checks(task)?,
            Phase::Verification => self.verification_checks(task)?,
            Phase::Publishing => self.publishing_checks(task)?,
            _ => return Ok(GateReport::new(vec![])),
        };
        let answered = self.questions_answered(&task.slug)?;
        Ok(GateReport::new([vec![answered], checks].concat()))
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
            None => GateCheck::fail(WORK_COMMITTED, MISSING_WORKTREE),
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

    /// A phase is not over while something the agent asked waits for a
    /// human: an agent that asks must stop and report that it needs one.
    fn questions_answered(&self, slug: &TaskSlug) -> Result<GateCheck, TaskError> {
        let questions = self.questions.list(slug)?;
        let open: Vec<String> = questions
            .iter()
            .filter(|question| question.is_open())
            .map(|question| question.id.to_string())
            .collect();
        Ok(if open.is_empty() {
            GateCheck::pass(QUESTIONS_ANSWERED, asked(questions.len()))
        } else {
            GateCheck::fail(
                QUESTIONS_ANSWERED,
                format!("open: {}; report needs-human instead", open.join(", ")),
            )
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
}

fn asked(total: usize) -> String {
    match total {
        0 => "no questions".to_string(),
        total => format!("{total} question(s), none open"),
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
