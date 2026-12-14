use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::finding::finding::Finding;
use crate::domain::gate::check::Check;
use crate::domain::gate::gate_check::GateCheck;
use crate::domain::gate::gate_report::GateReport;
use crate::domain::gate::green_gate::GreenGate;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::{MISSING_WORKTREE, Worktree};
use crate::domain::worktree::worktree_state::WorktreeState;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_green_gate_repository::GreenGateRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::shell_check_runner::CheckRunner;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::heavy_slots::HeavySlotRepository;

const WORK_COMMITTED: &str = "work committed";
const FINDINGS_SETTLED: &str = "findings settled";
const QUESTIONS_ANSWERED: &str = "questions answered";
const PULL_REQUEST_OPEN: &str = "pull request open";
const WORK_PUSHED: &str = "work pushed";
const COMMENTS_ANSWERED: &str = "comments answered";

/// The gate's build, test and lint, and the commit of the clean worktree
/// they ran on, if they ran.
#[derive(Default)]
struct CommandChecks {
    checks: Vec<GateCheck>,
    ran_on: Option<String>,
}

/// The checks of one phase's gate, before the questions and the commands.
type PhaseChecks = fn(&GateChecker, &Task, &FactoryConfig) -> Result<Vec<GateCheck>, TaskError>;

#[derive(Clone)]
pub struct GateChecker {
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    check_runner: Arc<dyn CheckRunner>,
    findings: Arc<dyn FindingRepository>,
    questions: Arc<dyn QuestionRepository>,
    comments: Arc<dyn CommentRepository>,
    green_gates: Arc<dyn GreenGateRepository>,
    slots: Arc<dyn HeavySlotRepository>,
    clock: Arc<dyn Clock>,
}

impl GateChecker {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        check_runner: Arc<dyn CheckRunner>,
        findings: Arc<dyn FindingRepository>,
        questions: Arc<dyn QuestionRepository>,
        comments: Arc<dyn CommentRepository>,
        green_gates: Arc<dyn GreenGateRepository>,
        slots: Arc<dyn HeavySlotRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            configs,
            pull_requests,
            worktrees,
            check_runner,
            findings,
            questions,
            comments,
            green_gates,
            slots,
            clock,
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
        let phase_checks: PhaseChecks = match task.phase {
            Phase::Planning => Self::run_declared,
            Phase::Building => Self::building_checks,
            Phase::Verification => Self::verification_checks,
            Phase::Publishing => Self::publishing_checks,
            Phase::Revise => Self::revise_checks,
            _ => return Ok(GateReport::new(vec![])),
        };
        let config = self.find_config()?;
        let checks = phase_checks(self, task, &config)?;
        let answered = self.questions_answered(&task.slug)?;
        let commands = self.command_checks(task, &config)?;
        let report = GateReport::new([vec![answered], checks, commands.checks].concat());
        self.record_green(task, &report, commands.ran_on)?;
        Ok(report)
    }
}

impl GateChecker {
    fn find_config(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }

    fn building_checks(
        &self,
        task: &Task,
        config: &FactoryConfig,
    ) -> Result<Vec<GateCheck>, TaskError> {
        let committed = self.work_committed(&task.slug, config)?;
        Ok([vec![committed], self.run_declared(task, config)?].concat())
    }

    fn verification_checks(
        &self,
        task: &Task,
        config: &FactoryConfig,
    ) -> Result<Vec<GateCheck>, TaskError> {
        let committed = self.work_committed(&task.slug, config)?;
        let settled = self.findings_settled(&task.slug)?;
        Ok([vec![committed, settled], self.run_declared(task, config)?].concat())
    }

    fn publishing_checks(
        &self,
        task: &Task,
        config: &FactoryConfig,
    ) -> Result<Vec<GateCheck>, TaskError> {
        let open = self.pull_request_open(&task.slug)?;
        Ok([vec![open], self.run_declared(task, config)?].concat())
    }

    fn revise_checks(
        &self,
        task: &Task,
        config: &FactoryConfig,
    ) -> Result<Vec<GateCheck>, TaskError> {
        let pushed = self.work_pushed(&task.slug, config)?;
        let answered = self.comments_answered(task)?;
        let settled = self.findings_settled(&task.slug)?;
        Ok([
            vec![pushed, answered, settled],
            self.run_declared(task, config)?,
        ]
        .concat())
    }

    /// A revise round is over only once its commits are on the pull
    /// request: the reviewers see nothing else.
    fn work_pushed(&self, slug: &TaskSlug, config: &FactoryConfig) -> Result<GateCheck, TaskError> {
        let worktree = Worktree::for_task(slug, &config.base_branch);
        let Some(state) = self.worktrees.find(&worktree)? else {
            return Ok(GateCheck::fail(WORK_PUSHED, MISSING_WORKTREE));
        };
        if !state.is_clean() {
            return Ok(GateCheck::fail(
                WORK_PUSHED,
                format!(
                    "{} uncommitted file(s) in {}",
                    state.uncommitted_files, state.path
                ),
            ));
        }
        Ok(match self.pull_requests.find(slug)? {
            None => GateCheck::fail(WORK_PUSHED, missing_pull_request(slug)),
            Some(pull_request) if pull_request.head == state.head => {
                GateCheck::pass(WORK_PUSHED, format!("{} pushed", short(&state.head)))
            }
            Some(pull_request) => GateCheck::fail(
                WORK_PUSHED,
                format!(
                    "{} is not pushed: the pull request is at {}",
                    short(&state.head),
                    short(&pull_request.head)
                ),
            ),
        })
    }

    /// Every comment handed to the current revise round needs an outcome.
    fn comments_answered(&self, task: &Task) -> Result<GateCheck, TaskError> {
        let round: Vec<_> = self
            .comments
            .list(&task.slug)?
            .into_iter()
            .filter(|comment| comment.round == Some(task.revise_round))
            .collect();
        let unanswered: Vec<String> = round
            .iter()
            .filter(|comment| comment.outcome.is_none())
            .map(|comment| comment.id.to_string())
            .collect();
        Ok(match (round.len(), unanswered.is_empty()) {
            (0, _) => GateCheck::pass(COMMENTS_ANSWERED, "no comments this round"),
            (answered, true) => {
                GateCheck::pass(COMMENTS_ANSWERED, format!("{answered} comment(s) answered"))
            }
            (_, false) => GateCheck::fail(
                COMMENTS_ANSWERED,
                format!("unanswered: {}", unanswered.join(", ")),
            ),
        })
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

    /// Runs the checks the project declared for the task's phase, in the
    /// task's worktree. What a plan must satisfy is the project's to say:
    /// the factory knows no plan format, so planning's gate is only these.
    fn run_declared(
        &self,
        task: &Task,
        config: &FactoryConfig,
    ) -> Result<Vec<GateCheck>, TaskError> {
        self.run(task, &config.declared_checks_for(task.phase, &task.slug))
    }

    /// The build, the tests and the lint of the phase, not run again on
    /// the commit they last passed on.
    fn command_checks(
        &self,
        task: &Task,
        config: &FactoryConfig,
    ) -> Result<CommandChecks, TaskError> {
        let commands = config.command_checks_for(task.phase, &task.slug);
        if commands.is_empty() {
            return Ok(CommandChecks::default());
        }
        let worktree = Worktree::for_task(&task.slug, &config.base_branch);
        let state = self.worktrees.find(&worktree)?;
        let green = self.green_gates.find(&task.slug)?;
        if let Some(green) =
            green.filter(|green| state.as_ref().is_some_and(|now| green.covers(now)))
        {
            return Ok(CommandChecks {
                checks: skipped(&commands, &green),
                ran_on: None,
            });
        }
        Ok(CommandChecks {
            checks: self.run_in_a_slot(task, &commands)?,
            ran_on: state
                .filter(WorktreeState::is_clean)
                .map(|clean| clean.head),
        })
    }

    fn run_in_a_slot(&self, task: &Task, checks: &[Check]) -> Result<Vec<GateCheck>, TaskError> {
        let _slot = self.slots.acquire(&task.slug)?;
        self.run(task, checks)
    }

    /// Remembers the commit a passing gate ran its commands on. A gate
    /// that skipped them leaves the record of the one that ran them.
    fn record_green(
        &self,
        task: &Task,
        report: &GateReport,
        ran_on: Option<String>,
    ) -> Result<(), TaskError> {
        let Some(commit) = ran_on.filter(|_| report.passed()) else {
            return Ok(());
        };
        let green = GreenGate {
            commit,
            phase: task.phase,
            at: self.clock.now(),
        };
        Ok(self.green_gates.save(&task.slug, &green)?)
    }

    fn run(&self, task: &Task, checks: &[Check]) -> Result<Vec<GateCheck>, TaskError> {
        checks
            .iter()
            .map(|check| {
                let run = self.check_runner.run(&task.slug, check)?;
                Ok(run.unwrap_or_else(|| GateCheck::worktree_missing(&check.name)))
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

/// A commit as people read it: its first 7 characters.
pub(crate) fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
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

fn skipped(commands: &[Check], green: &GreenGate) -> Vec<GateCheck> {
    commands
        .iter()
        .map(|check| GateCheck::pass(&check.name, green.skipped_detail()))
        .collect()
}

fn missing_pull_request(slug: &TaskSlug) -> String {
    format!("no pull request for branch '{slug}'")
}
