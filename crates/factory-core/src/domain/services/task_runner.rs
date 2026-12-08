use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::anyhow;
use chrono::{DateTime, Utc};

use super::phase_instructions::{PhaseInstructions, PhaseInstructionsApi};
use super::pull_request_watcher::{PullRequestWatcher, PullRequestWatcherApi};
use super::readiness_checker::{ReadinessChecker, ReadinessCheckerApi, missing_mcp_server};
use super::task_advancer::{TaskAdvancer, TaskAdvancerApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::agent_session::AgentSession;
use crate::domain::agent::mcp_server::McpServer;
use crate::domain::agent::phase_run::PhaseRun;
use crate::domain::agent::run_observer::RunObserver;
use crate::domain::agent::task_run::TaskRun;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::stall_exit::StallExit;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_start::LOG_TIMESTAMP;
use crate::domain::task_log::session_usage::SessionUsage;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::claude_agent_runner::AgentRunner;
use crate::infrastructure::repositories::claude_mcp_server_repository::McpServerRepository;
use crate::infrastructure::repositories::claude_session_log_repository::SessionLogRepository;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::factory_paths::FactoryLayout;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

const SECONDS_PER_MINUTE: u64 = 60;

pub struct TaskRunner {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    instructions: PhaseInstructions,
    advancer: TaskAdvancer,
    agents: Arc<dyn AgentRunner>,
    mcp_servers: Arc<dyn McpServerRepository>,
    task_log: Arc<dyn TaskLogRepository>,
    readiness: ReadinessChecker,
    locks: Arc<dyn TaskLockRepository>,
    layout: Arc<dyn FactoryLayout>,
    session_logs: Arc<dyn SessionLogRepository>,
    clock: Arc<dyn Clock>,
    watcher: PullRequestWatcher,
}

impl TaskRunner {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        advancer: TaskAdvancer,
        agents: Arc<dyn AgentRunner>,
        mcp_servers: Arc<dyn McpServerRepository>,
        task_log: Arc<dyn TaskLogRepository>,
        readiness: ReadinessChecker,
        locks: Arc<dyn TaskLockRepository>,
        layout: Arc<dyn FactoryLayout>,
        session_logs: Arc<dyn SessionLogRepository>,
        clock: Arc<dyn Clock>,
        comments: Arc<dyn CommentRepository>,
        watcher: PullRequestWatcher,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            instructions: PhaseInstructions::new(TaskFinder::new(tasks.clone()), comments),
            watcher,
            tasks,
            configs,
            advancer,
            agents,
            mcp_servers,
            task_log,
            readiness,
            locks,
            layout,
            session_logs,
            clock,
        }
    }
}

pub trait TaskRunnerApi: Send + Sync {
    /// Drives a task for as long as the next move is an agent's: starts a
    /// fresh agent for the task's phase, waits for it, acts on what it
    /// reported, and goes on with the next phase. It stops, with nothing
    /// wrong, when the task waits on a human or has nothing left to do, or
    /// before a phase when the observer says not to go on; a task that
    /// waits on nobody's agent is returned as it is.
    ///
    /// Nothing is started unless the task's project is ready (see
    /// `ReadinessChecker`).
    ///
    /// The caller must not hold the task's lock: the agent's own commands
    /// take it.
    fn run(&self, slug: &TaskSlug, observer: &dyn RunObserver) -> Result<TaskRun, TaskError>;
}

impl TaskRunnerApi for TaskRunner {
    fn run(&self, slug: &TaskSlug, observer: &dyn RunObserver) -> Result<TaskRun, TaskError> {
        let found = self.finder.find(slug)?;
        let _running = self
            .locks
            .try_acquire_run(slug)?
            .ok_or_else(|| TaskError::AlreadyRunning(slug.clone()))?;
        observer.run_held(slug);
        let phase = found.phase;
        self.drive(found, observer)
            .inspect_err(|error| self.log_failure(slug, phase, error))
    }
}

impl TaskRunner {
    /// Runs the task's phases while the next move is an agent's, and
    /// watches its pull request while it waits on it: a watch that leaves
    /// it waiting on its pull request ends the run.
    fn drive(&self, found: Task, observer: &dyn RunObserver) -> Result<TaskRun, TaskError> {
        let mut task = found;
        let mut phases = vec![];
        let mut ready = false;
        if task.waits_on_agent() {
            self.readiness.ensure_ready()?;
            ready = true;
        }
        observer.run_accepted(&task.slug);
        loop {
            if task.waits_on_pull_request() {
                task = self.watcher.watch(&task.slug)?;
                observer.watched(&task);
                if task.waits_on_pull_request() {
                    break;
                }
            }
            if !task.waits_on_agent() {
                break;
            }
            if !ready {
                self.readiness.ensure_ready()?;
                ready = true;
            }
            let Some(run) = self.run_phase(&task, observer)? else {
                break;
            };
            observer.phase_ended(&run);
            task = run.task.clone();
            let ends = ends_run(&run);
            phases.push(run);
            if ends {
                break;
            }
        }
        Ok(TaskRun { phases, task })
    }

    /// Writes why the run failed to the task's factory log, in the phase
    /// the task is in now. The run's own error is what the caller gets:
    /// one the log cannot take is not worth hiding it.
    fn log_failure(&self, slug: &TaskSlug, started_in: Phase, error: &TaskError) {
        let phase = self.finder.find(slug).map_or(started_in, |task| task.phase);
        let entry = TaskLogEntry {
            at: self.clock.now(),
            phase,
            event: TaskLogEvent::RunFailed {
                message: error.to_string(),
            },
        };
        let _ = self.task_log.append(slug, &entry);
    }

    /// Runs the task's phase, or nothing if the observer says not to go
    /// on.
    fn run_phase(
        &self,
        task: &Task,
        observer: &dyn RunObserver,
    ) -> Result<Option<PhaseRun>, TaskError> {
        let (slug, phase) = (&task.slug, task.phase);
        if task.reported.is_some() {
            return match observer.goes_on(task) {
                true => self.act_on_report(slug).map(Some),
                false => Ok(None),
            };
        }
        let session = self.session_for(task)?;
        if !self.agents.finds_worktree(&session) {
            return self.block_without_worktree(slug);
        }
        let Some(started) = self.record_start(slug, observer)? else {
            return Ok(None);
        };
        observer.agent_started(slug, phase, &session.log);
        let started_at = self.clock.now();
        let exit = self.agents.run(&session)?;
        let seconds = self.log_session_end(&started, &session.log, exit, started_at)?;
        self.record_usage(&started, &session.log, seconds)?;
        Ok(Some(PhaseRun {
            phase,
            exit: Some(exit),
            task: self.settle(&started, exit, &session.log)?,
            log: Some(session.log),
        }))
    }

    /// An outcome was reported and never acted on, as when the run that
    /// started its agent was stopped: no agent is needed to act on it.
    fn act_on_report(&self, slug: &TaskSlug) -> Result<PhaseRun, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let phase = self.finder.find(slug)?.phase;
        Ok(PhaseRun {
            phase,
            exit: None,
            log: None,
            task: self.advancer.advance(slug)?.task,
        })
    }

    /// No agent can work without the task's worktree: a human must see to
    /// it. Nothing, if the task no longer waits on an agent, as when it was
    /// cancelled since the run last read it: its worktree went with it.
    fn block_without_worktree(&self, slug: &TaskSlug) -> Result<Option<PhaseRun>, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        if !task.waits_on_agent() {
            return Ok(None);
        }
        let phase = task.phase;
        let blocked = task.lose_worktree(self.clock.now());
        self.tasks.save(&blocked)?;
        Ok(Some(PhaseRun {
            phase,
            exit: None,
            log: None,
            task: blocked,
        }))
    }

    fn session_for(&self, task: &Task) -> Result<AgentSession, TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = task
            .worktree_path
            .as_ref()
            .ok_or_else(|| anyhow!("task '{}' has no worktree to work in", task.slug))?;
        let settings = config.agent_settings(task.phase);
        Ok(AgentSession {
            slug: task.slug.clone(),
            phase: task.phase,
            worktree: PathBuf::from(worktree),
            task_dir: self.layout.task_dir(&task.slug),
            prompt: self.instructions.find(&task.slug)?,
            timeout: minutes(settings.timeout_minutes),
            log: self.log_for(task),
            mcp_servers: self.mcp_definitions(
                settings.mcp_servers.as_deref(),
                &mcp_servers_table(&config, task.phase),
            )?,
            allowed_tools: settings.allowed_tools,
            model: settings.model,
            effort: settings.effort,
            tools: settings.tools,
        })
    }

    /// The definition of each MCP server named, in order, if any are. A
    /// name Claude Code does not define fails as readiness says it, naming
    /// `table`.
    fn mcp_definitions(
        &self,
        names: Option<&[String]>,
        table: &str,
    ) -> Result<Option<Vec<McpServer>>, TaskError> {
        let Some(names) = names else {
            return Ok(None);
        };
        names
            .iter()
            .map(|name| {
                self.mcp_servers
                    .find(name)?
                    .ok_or_else(|| TaskError::from(anyhow!(missing_mcp_server(name, table))))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }

    fn log_for(&self, task: &Task) -> PathBuf {
        let at = self.clock.now().format(LOG_TIMESTAMP);
        self.session_logs
            .locate(&task.slug, &format!("{at}-{}", task.phase))
    }

    /// Records that an agent starts, unless the observer says not to go
    /// on. It is asked last, with the task in hand, so that nothing the
    /// run has to wait for comes between its yes and the agent.
    fn record_start(
        &self,
        slug: &TaskSlug,
        observer: &dyn RunObserver,
    ) -> Result<Option<Task>, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let found = self.finder.find(slug)?;
        if !observer.goes_on(&found) {
            return Ok(None);
        }
        let started = found.agent_started(self.clock.now());
        self.tasks.save(&started)?;
        Ok(Some(started))
    }

    /// Writes how the agent's session ended to the task's factory log,
    /// before the run acts on what the agent left.
    fn log_session_end(
        &self,
        started: &Task,
        log: &Path,
        exit: AgentExit,
        started_at: DateTime<Utc>,
    ) -> Result<u64, TaskError> {
        let now = self.clock.now();
        let seconds = u64::try_from((now - started_at).num_seconds()).unwrap_or(0);
        let entry = TaskLogEntry {
            at: now,
            phase: started.phase,
            event: TaskLogEvent::SessionEnded {
                log: log
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                ended: exit.to_string(),
                seconds,
            },
        };
        self.task_log.append(&started.slug, &entry)?;
        Ok(seconds)
    }

    /// Under the task's lock, adds the ended session to the task's usage:
    /// its log's result cost (none, no log or an unreadable one = 0) and
    /// `seconds`, in `started.phase`.
    fn record_usage(&self, started: &Task, log: &Path, seconds: u64) -> Result<(), TaskError> {
        let _lock = self.locks.acquire(&started.slug)?;
        let task = self.finder.find(&started.slug)?;
        // An agent that left no log, or one that cannot be read, cost
        // nothing; its time still counts and the run goes on to settle.
        let cost_micros = self
            .session_usage(&started.slug, log)
            .map_or(0, |usage| usage.cost_micros);
        let task = task.with_session_usage(started.phase, cost_micros, seconds);
        Ok(self.tasks.save(&task)?)
    }

    /// Acts on what the agent left on the task. The agent's word is only
    /// what it reported: how its session ended matters when it left nothing.
    /// A session cut short by the usage limit is no stall: nothing is
    /// counted against the task.
    fn settle(&self, started: &Task, exit: AgentExit, log: &Path) -> Result<Task, TaskError> {
        let slug = &started.slug;
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        if left(&task, started.phase) {
            Ok(task)
        } else if task.reported.is_some() {
            Ok(self.advancer.advance(slug)?.task)
        } else if task.history.len() > started.history.len()
            || matches!(exit, AgentExit::UsageLimited(_))
        {
            Ok(task)
        } else {
            self.stall(task, exit, log)
        }
    }

    /// What the session whose log is `log` used; none if it says nothing
    /// or cannot be read.
    fn session_usage(&self, slug: &TaskSlug, log: &Path) -> Option<SessionUsage> {
        let name = log.file_name()?.to_string_lossy();
        self.session_logs.find_usage(slug, &name).ok().flatten()
    }

    fn stall(&self, task: Task, exit: AgentExit, log: &Path) -> Result<Task, TaskError> {
        let reason = format!(
            "{exit} without reporting an outcome; its log is {}",
            log.display()
        );
        let stalled = task.stall(reason, StallExit::from(exit), self.clock.now());
        self.tasks.save(&stalled)?;
        Ok(stalled)
    }
}

/// Whether the task is no longer the phase's agent's to work on: it moved,
/// or it waits on a human.
fn left(task: &Task, phase: Phase) -> bool {
    task.phase != phase || task.blocked.is_some()
}

/// Whether the run stops after this phase: its session hit the usage limit.
fn ends_run(run: &PhaseRun) -> bool {
    matches!(run.exit, Some(AgentExit::UsageLimited(_)))
}

/// The table the phase's MCP servers come from: its own when it names
/// some, else `[agent]`.
fn mcp_servers_table(config: &FactoryConfig, phase: Phase) -> String {
    let own = format!("{phase}.agent");
    if config
        .declared_mcp_servers()
        .iter()
        .any(|declared| declared.table == own)
    {
        own
    } else {
        "agent".to_string()
    }
}

fn minutes(minutes: u64) -> Duration {
    Duration::from_secs(minutes * SECONDS_PER_MINUTE)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::api::error::ApiError;
    use crate::domain::agent::agent_exit::AgentExit;
    use crate::domain::agent::mcp_server::McpServer;
    use crate::domain::agent::silent_observer::SilentObserver;
    use crate::domain::config::agent_config::AgentConfig;
    use crate::domain::config::factory_config::FactoryConfig;
    use crate::domain::config::phase_agent_config::PhaseAgentConfig;
    use crate::domain::config::phase_config::PhaseConfig;
    use crate::domain::pull_request::checks_state::ChecksState;
    use crate::domain::pull_request::pull_request::PullRequest;
    use crate::domain::pull_request::pull_request_review::PullRequestReview;
    use crate::domain::pull_request::pull_request_state::PullRequestState;
    use crate::domain::pull_request::pull_request_status::PullRequestStatus;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;
    use crate::domain::review_comment::comment_outcome::CommentOutcome;
    use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
    use crate::domain::review_comment::review_comment::ReviewComment;
    use crate::domain::services::gate_checker::GateChecker;
    use crate::domain::services::outcome_reporter::OutcomeReporterApi;
    use crate::domain::services::playbook_finder::PlaybookFinder;
    use crate::domain::services::route_decider::RouteDecider;
    use crate::domain::services::task_advancer::{TaskAdvancer, TaskAdvancerApi};
    use crate::domain::services::task_closer::TaskCloser;
    use crate::domain::shared::error_code::ErrorCode;
    use crate::domain::task::complexity::Complexity;
    use crate::domain::task::history_details::HistoryDetails;
    use crate::domain::task::outcome::Outcome;
    use crate::domain::task::review_wait::ReviewWait;
    use crate::domain::task::risk_report::RiskReport;
    use crate::domain::task::route::Route;
    use crate::domain::task::route_basis::RouteBasis;
    use crate::domain::task::route_kind::RouteKind;
    use crate::domain::task::route_reason::RouteReason;
    use crate::domain::task::waiting_on::WaitingOn;
    use crate::domain::worktree::worktree::Worktree;
    use crate::infrastructure::repositories::claude_agent_runner::{
        AgentScript, InMemoryAgentRunner,
    };
    use crate::infrastructure::repositories::claude_mcp_server_repository::FakeMcpServerRepository;
    use crate::infrastructure::repositories::claude_session_log_repository::ClaudeSessionLogRepository;
    use crate::infrastructure::repositories::file_comment_repository::FileCommentRepository;
    use crate::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use crate::infrastructure::repositories::git_worktree_repository::{
        FAKE_HEAD, InMemoryWorktreeRepository, WorktreeRepository,
    };
    use crate::infrastructure::repositories::github_pull_request_repository::{
        FakePullRequestRepository, PullRequestRepository,
    };
    use crate::infrastructure::repositories::path_program_finder::FakeProgramFinder;
    use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
    use crate::test_support::{
        REVIEW_HEAD, after, clock, config_repository, detailed, finding_repository,
        outcome_reporter, playbook, playbook_repository, playbooks_for_every_phase,
        question_repository, readiness_checker, reported_in, slug, some_config, some_review,
        task_in, task_log_repository, task_repository,
    };

    const WORKTREE: &str = "/worktrees/add-due-dates";
    const PULL_REQUEST: &str = "https://example.test/pr/1";

    #[test]
    fn it_should_run_every_phase_until_the_pull_request_is_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
        ]));
        let reviews = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            PullRequestReview {
                checks: ChecksState::Pending,
                ..some_review()
            },
        ));
        let runner = task_runner_watching(
            &dir,
            tasks.clone(),
            advancer,
            agents.clone(),
            &declared(),
            reviews.clone(),
        );
        let built = passed(
            in_worktree(Phase::Building),
            Phase::Building,
            Phase::Verification,
        );
        let verified = passed(built.clone(), Phase::Verification, Phase::Publishing);
        let published = Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            ..passed(verified.clone(), Phase::Publishing, Phase::Review)
        };
        let watched = Task {
            waiting_for: Some(ReviewWait::Checks),
            pull_request_status: Some(PullRequestStatus::of(&PullRequestReview {
                checks: ChecksState::Pending,
                ..some_review()
            })),
            ..published
                .clone()
                .with_route(never_merges_alone(), clock().now())
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Building, AgentExit::Completed, &built),
                    phase_run(&dir, Phase::Verification, AgentExit::Completed, &verified),
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &published),
                ],
                task: watched.clone(),
            })
        );
        assert_eq!(
            (tasks.list().unwrap(), reviews.labels()),
            (
                vec![watched],
                vec![(some_review().pull_request, RouteKind::Human)]
            )
        );
        assert_eq!(
            started(&agents),
            vec![
                session(&dir, Phase::Building),
                session(&dir, Phase::Verification),
                session(&dir, Phase::Publishing),
            ]
        );
    }

    #[test]
    fn it_should_watch_a_task_in_review_and_run_its_revise_agent() {
        let dir = TestFactoryDir::new();
        let reviewing = Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            route: Some(Route {
                kind: RouteKind::Auto,
                reasons: vec![],
                set_by_person: true,
                basis: RouteBasis {
                    head: REVIEW_HEAD.to_string(),
                    reports: 0,
                    ..RouteBasis::default()
                },
            }),
            ..in_worktree(Phase::Review)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let reviews = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            PullRequestReview {
                comments: vec![comment("r12")],
                ..some_review()
            },
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![revises(
            &dir,
            tasks.clone(),
            reviews.clone(),
        )]));
        let runner = task_runner_watching(
            &dir,
            tasks.clone(),
            advancer,
            agents.clone(),
            &declared(),
            reviews,
        );

        let response = run(&runner).map(|run| {
            let phases: Vec<(Phase, Option<AgentExit>)> = run
                .phases
                .iter()
                .map(|phase| (phase.phase, phase.exit))
                .collect();
            (phases, run.task.phase, events_since(&reviewing, &run.task))
        });

        assert_eq!(
            response,
            Ok((
                vec![(Phase::Revise, Some(AgentExit::Completed))],
                Phase::Closed,
                [
                    "revise",
                    "agent started",
                    "reported done",
                    "done",
                    "merged outside"
                ]
                .map(String::from)
                .to_vec(),
            ))
        );
        assert_eq!(
            (tasks.list().unwrap()[0].phase, started(&agents)),
            (Phase::Closed, vec![session(&dir, Phase::Revise)])
        );
    }

    #[test]
    fn it_should_stop_where_a_human_judges_the_plan() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::Done,
            None,
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents, &declared());
        let planned = passed(
            in_worktree(Phase::Planning),
            Phase::Planning,
            Phase::ReadyToBuild,
        );

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Planning,
                    AgentExit::Completed,
                    &planned
                )],
                task: planned.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![planned]);
    }

    #[test]
    fn it_should_block_a_task_whose_worktree_is_missing_instead_of_starting_its_agent() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]).without_worktree());
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let blocked = Task {
            blocked: Some("the task's worktree is missing".to_string()),
            ..after(
                in_worktree(Phase::Planning),
                "worktree missing",
                Phase::Planning,
                Phase::Planning,
                None,
            )
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![PhaseRun {
                    phase: Phase::Planning,
                    exit: None,
                    log: None,
                    task: blocked.clone(),
                }],
                task: blocked.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![blocked]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_not_block_a_task_cancelled_between_two_phases_whose_worktree_went_with_it() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(CancelledOnceASessionRan {
            agents: InMemoryAgentRunner::with(vec![reports(tasks.clone(), Outcome::Done, None)]),
            tasks: tasks.clone(),
        });
        let runner = TaskRunner {
            agents,
            ..task_runner(
                &dir,
                tasks.clone(),
                advancer,
                Arc::new(InMemoryAgentRunner::with(vec![])),
                &declared(),
            )
        };
        let built = passed(
            in_worktree(Phase::Building),
            Phase::Building,
            Phase::Verification,
        );
        let cancelled = built.clone().cancel(clock().now()).unwrap();

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Building,
                    AgentExit::Completed,
                    &built
                )],
                task: built.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![cancelled]);
    }

    #[test]
    fn it_should_stop_if_the_agent_needs_a_human() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::NeedsHuman,
            Some("2 question(s)"),
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let waiting = Task {
            blocked: Some("2 question(s)".to_string()),
            ..detailed(
                after(
                    agent_started(in_worktree(Phase::Planning), Phase::Planning),
                    "needs-human",
                    Phase::Planning,
                    Phase::Planning,
                    Some("2 question(s)"),
                ),
                HistoryDetails::Waiting {
                    on: WaitingOn::Other,
                },
            )
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Planning,
                    AgentExit::Completed,
                    &waiting
                )],
                task: waiting.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
    }

    #[test]
    fn it_should_run_the_phase_again_if_its_gate_fails() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::failing(&["ci green"]));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            reports(tasks.clone(), Outcome::Done, None),
            advances_by_hand(tasks.clone(), advancer.clone()),
        ]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let failed_once = Task {
            failed_gates: 1,
            ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
        };
        let failed_twice = Task {
            failed_gates: 2,
            blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
            ..gate_failed(failed_once.clone(), Phase::Publishing)
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
                ],
                task: failed_twice.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
    }

    #[test]
    fn it_should_count_a_gate_the_agent_tried_by_hand_as_its_round() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::failing(&["ci green"]));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            advances_by_hand(tasks.clone(), advancer.clone()),
            advances_by_hand(tasks.clone(), advancer.clone()),
        ]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let failed_once = Task {
            failed_gates: 1,
            ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
        };
        let failed_twice = Task {
            failed_gates: 2,
            blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
            ..gate_failed(failed_once.clone(), Phase::Publishing)
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
                ],
                task: failed_twice.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
    }

    #[test]
    fn it_should_record_how_a_stalled_agent_exited() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Failed(
            Some(1),
        ))]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents, &declared());

        let _ = run(&runner);

        let stalls: Vec<_> = tasks.list().unwrap()[0]
            .history
            .iter()
            .filter(|entry| entry.event == "agent stalled")
            .map(|entry| entry.details)
            .collect();
        assert_eq!(
            stalls,
            vec![Some(HistoryDetails::AgentStalled {
                exit: StallExit::Failed
            })]
        );
    }

    #[test]
    fn it_should_record_a_timed_out_stall() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::TimedOut)]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents, &declared());

        let _ = run(&runner);

        let stalls: Vec<_> = tasks.list().unwrap()[0]
            .history
            .iter()
            .filter(|entry| entry.event == "agent stalled")
            .map(|entry| entry.details)
            .collect();
        assert_eq!(
            stalls,
            vec![Some(HistoryDetails::AgentStalled {
                exit: StallExit::TimedOut
            })]
        );
    }

    #[test]
    fn it_should_count_a_round_if_the_agent_reports_nothing() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            ends(AgentExit::TimedOut),
            ends(AgentExit::Failed(Some(1))),
        ]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let log = log(&dir, Phase::Publishing).display().to_string();
        let timed_out = format!(
            "the agent ran out of time and was stopped without reporting an outcome; its log \
             is {log}"
        );
        let failed = format!(
            "the agent exited with status 1 without reporting an outcome; its log is {log}"
        );
        let stalled_once = Task {
            failed_gates: 1,
            ..detailed(
                after(
                    agent_started(in_worktree(Phase::Publishing), Phase::Publishing),
                    "agent stalled",
                    Phase::Publishing,
                    Phase::Publishing,
                    Some(&timed_out),
                ),
                HistoryDetails::AgentStalled {
                    exit: StallExit::TimedOut,
                },
            )
        };
        let stalled_twice = Task {
            failed_gates: 2,
            blocked: Some(format!("round cap reached in publishing; {failed}")),
            ..detailed(
                after(
                    agent_started(stalled_once.clone(), Phase::Publishing),
                    "agent stalled",
                    Phase::Publishing,
                    Phase::Publishing,
                    Some(&failed),
                ),
                HistoryDetails::AgentStalled {
                    exit: StallExit::Failed,
                },
            )
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Publishing, AgentExit::TimedOut, &stalled_once),
                    phase_run(
                        &dir,
                        Phase::Publishing,
                        AgentExit::Failed(Some(1)),
                        &stalled_twice
                    ),
                ],
                task: stalled_twice.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
    }

    #[test]
    fn it_should_leave_the_task_as_it_was_if_the_agent_hit_the_usage_limit() {
        let dir = TestFactoryDir::new();
        let twice_failed = Task {
            failed_gates: 2,
            ..in_worktree(Phase::Planning)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&twice_failed));
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let limited = AgentExit::UsageLimited(Some(resets_at()));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(limited)]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let unchanged = agent_started(twice_failed, Phase::Planning);

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(&dir, Phase::Planning, limited, &unchanged)],
                task: unchanged.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![unchanged]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
    }

    #[test]
    fn it_should_log_that_the_agent_hit_the_usage_limit() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(
            AgentExit::UsageLimited(Some(resets_at())),
        )]));
        let runner = task_runner(&dir, tasks, advancer, agents, &declared());

        run(&runner).unwrap();

        assert_eq!(
            task_log_repository(&dir).list(&slug()).unwrap(),
            vec![TaskLogEntry {
                at: crate::test_support::now(),
                phase: Phase::Planning,
                event: TaskLogEvent::SessionEnded {
                    log: "20260101T000000Z-planning.jsonl".to_string(),
                    ended: "the agent hit the Claude usage limit, which resets at \
                            2026-12-04T19:30:00Z"
                        .to_string(),
                    seconds: 0,
                },
            }]
        );
    }

    #[test]
    fn it_should_end_the_run_if_the_agent_hit_the_usage_limit_after_reporting() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let reports_then_hits_the_limit: AgentScript = {
            let tasks = tasks.clone();
            Box::new(move |session| {
                outcome_reporter(&tasks, clock())
                    .report(&session.slug, Outcome::Done, None, None)
                    .unwrap();
                AgentExit::UsageLimited(None)
            })
        };
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_then_hits_the_limit]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let built = passed(
            in_worktree(Phase::Building),
            Phase::Building,
            Phase::Verification,
        );

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Building,
                    AgentExit::UsageLimited(None),
                    &built
                )],
                task: built.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![built]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
    }

    #[test]
    fn it_should_drop_the_comment_of_an_earlier_resume_if_the_agent_stalls_past_the_cap() {
        let dir = TestFactoryDir::new();
        let stalled_once = Task {
            failed_gates: 1,
            comment: Some("keep it small".to_string()),
            ..in_worktree(Phase::Publishing)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&stalled_once));
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Failed(
            Some(1),
        ))]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents, &declared());
        let log = log(&dir, Phase::Publishing).display().to_string();
        let failed = format!(
            "the agent exited with status 1 without reporting an outcome; its log is {log}"
        );
        let stalled_twice = Task {
            failed_gates: 2,
            comment: None,
            blocked: Some(format!("round cap reached in publishing; {failed}")),
            ..detailed(
                after(
                    agent_started(stalled_once, Phase::Publishing),
                    "agent stalled",
                    Phase::Publishing,
                    Phase::Publishing,
                    Some(&failed),
                ),
                HistoryDetails::AgentStalled {
                    exit: StallExit::Failed,
                },
            )
        };

        run(&runner).unwrap();

        assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
    }

    #[test]
    fn it_should_refuse_to_run_when_an_earlier_phase_has_no_playbook() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let config = FactoryConfig {
            planning: PhaseConfig::default(),
            ..declared()
        };
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &config);

        let response = run(&runner);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::ProjectNotReady,
                "project 'repository' is not ready: no playbook declared for planning; set \
                 `playbook` under [planning] in the config"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Publishing)]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_check_the_project_is_ready_before_a_revise_agent_a_watch_asked_for() {
        let dir = TestFactoryDir::new();
        let reviewing = Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            route: Some(Route {
                kind: RouteKind::Auto,
                reasons: vec![],
                set_by_person: true,
                basis: RouteBasis {
                    head: REVIEW_HEAD.to_string(),
                    reports: 0,
                    ..RouteBasis::default()
                },
            }),
            ..in_worktree(Phase::Review)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let reviews = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            PullRequestReview {
                comments: vec![comment("r12")],
                ..some_review()
            },
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let config = FactoryConfig {
            planning: PhaseConfig::default(),
            ..declared()
        };
        let runner = task_runner_watching(
            &dir,
            tasks.clone(),
            advancer,
            agents.clone(),
            &config,
            reviews,
        );

        let response = run(&runner);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::ProjectNotReady,
                "project 'repository' is not ready: no playbook declared for planning; set \
                 `playbook` under [planning] in the config"
            ))
        );
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_run_a_phase_with_set_playbooks() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::NeedsHuman,
            Some("1 question(s)"),
        )]));
        playbook_repository(
            &dir,
            &[
                playbook(&dir, "typescript/plan", Phase::Planning),
                playbook(&dir, "typescript/build", Phase::Building),
                playbook(&dir, "typescript/audit", Phase::Verification),
                playbook(&dir, "typescript/publish", Phase::Publishing),
            ],
        );
        let config = FactoryConfig {
            planning: PhaseConfig::with_playbook("typescript/plan"),
            building: PhaseConfig::with_playbook("typescript/build"),
            verification: PhaseConfig::with_playbook("typescript/audit"),
            publishing: PhaseConfig::with_playbook("typescript/publish"),
            ..declared()
        };
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &config);
        let waiting = Task {
            blocked: Some("1 question(s)".to_string()),
            ..detailed(
                after(
                    agent_started(in_worktree(Phase::Building), Phase::Building),
                    "needs-human",
                    Phase::Building,
                    Phase::Building,
                    Some("1 question(s)"),
                ),
                HistoryDetails::Waiting {
                    on: WaitingOn::Other,
                },
            )
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Building,
                    AgentExit::Completed,
                    &waiting
                )],
                task: waiting.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
    }

    #[test]
    fn it_should_log_a_session_to_its_own_file_when_one_started_in_the_same_second() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::NeedsHuman,
            Some("2 question(s)"),
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        std::fs::create_dir_all(dir.paths().agent_logs_dir(&slug())).unwrap();
        std::fs::write(log(&dir, Phase::Planning), "an earlier session\n").unwrap();

        let response = run(&runner).map(|run| run.phases[0].log.clone());

        let second = dir
            .paths()
            .agent_logs_dir(&slug())
            .join("20260101T000000Z-planning-2.jsonl");
        let (phase, worktree, task_dir, tools, timeout, _) = session(&dir, Phase::Planning);
        assert_eq!(response, Ok(Some(second.clone())));
        assert_eq!(
            started(&agents),
            vec![(phase, worktree, task_dir, tools, timeout, second)]
        );
    }

    #[test]
    fn it_should_act_on_a_report_nobody_acted_on_without_starting_an_agent() {
        let dir = TestFactoryDir::new();
        let reported = Task {
            worktree_path: Some(WORKTREE.to_string()),
            ..reported_in(Phase::Publishing, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&reported));
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let published = Task {
            phase: Phase::Review,
            reported: None,
            pull_request_url: Some(PULL_REQUEST.to_string()),
            ..after(reported, "done", Phase::Publishing, Phase::Review, None)
        };

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![PhaseRun {
                    phase: Phase::Publishing,
                    exit: None,
                    log: None,
                    task: published.clone(),
                }],
                task: published.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![published]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_run_nothing_if_the_next_move_is_not_an_agents() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::ReadyToBuild)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());

        let response = run(&runner);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![],
                task: in_worktree(Phase::ReadyToBuild),
            })
        );
        assert_eq!(
            tasks.list().unwrap(),
            vec![in_worktree(Phase::ReadyToBuild)]
        );
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_fail_to_run_a_task_an_agent_is_already_running() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let _running = TaskLocks::new(dir.paths())
            .try_acquire_run(&slug())
            .unwrap();

        let response = run(&runner);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::AlreadyRunning,
                "an agent is already running task 'add-due-dates'"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_fail_to_run_a_missing_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks, advancer, agents, &declared());

        assert_eq!(
            run(&runner),
            Err(ApiError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
        );
    }

    #[test]
    fn it_should_stop_between_two_phases_if_the_observer_says_not_to_go_on() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::Done,
            None,
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let built = passed(
            in_worktree(Phase::Building),
            Phase::Building,
            Phase::Verification,
        );

        let response = runner
            .run(&slug(), &OnePhaseObserver::default())
            .map_err(ApiError::from);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Building,
                    AgentExit::Completed,
                    &built
                )],
                task: built.clone(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![built]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
    }

    #[test]
    fn it_should_start_no_agent_if_the_observer_says_not_to_go_on() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());

        let response = runner
            .run(&slug(), &NoPhaseObserver)
            .map_err(ApiError::from);

        assert_eq!(
            response,
            Ok(TaskRun {
                phases: vec![],
                task: in_worktree(Phase::Building),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_say_the_run_is_accepted_before_any_agent_starts() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::Done,
            None,
        )]));
        let runner = task_runner(&dir, tasks, advancer, agents, &declared());
        let observer = RecordingObserver::default();

        runner.run(&slug(), &observer).unwrap();

        assert_eq!(
            observer.seen(),
            vec!["accepted", "agent started", "phase ended"]
        );
    }

    #[test]
    fn it_should_not_say_a_run_it_refuses_is_accepted() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::missing("no agent"));
        let runner = task_runner(&dir, tasks, advancer, agents, &declared());
        let observer = RecordingObserver::default();

        let response = runner.run(&slug(), &observer).map_err(ApiError::from);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::ProjectNotReady,
                "project 'repository' is not ready: no agent"
            ))
        );
        assert_eq!(observer.seen(), Vec::<&str>::new());
    }

    #[test]
    fn it_should_start_every_agent_with_the_shared_settings_without_phase_tables() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
        ]));
        let config = FactoryConfig {
            agent: AgentConfig {
                model: Some("opus".to_string()),
                ..AgentConfig::default()
            },
            ..declared()
        };
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &config);

        run(&runner).unwrap();

        let shared = settings(Some("opus"), None, 60, config.allowed_tools(), None);
        assert_eq!(
            settings_of(&agents),
            vec![
                (Phase::Building, shared.clone()),
                (Phase::Verification, shared.clone()),
                (Phase::Publishing, shared),
            ]
        );
    }

    #[test]
    fn it_should_start_each_phases_agent_with_its_own_settings() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
        ]));
        let config = FactoryConfig {
            building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
                model: Some("sonnet".to_string()),
                effort: Some("medium".to_string()),
                timeout_minutes: Some(90),
                mcp_servers: Some(vec![]),
                ..PhaseAgentConfig::default()
            }),
            agent: AgentConfig {
                model: Some("opus".to_string()),
                ..AgentConfig::default()
            },
            ..declared()
        };
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &config);

        run(&runner).unwrap();

        let shared = settings(Some("opus"), None, 60, config.allowed_tools(), None);
        assert_eq!(
            settings_of(&agents),
            vec![
                (
                    Phase::Building,
                    settings(
                        Some("sonnet"),
                        Some("medium"),
                        90,
                        config.allowed_tools(),
                        Some(vec![])
                    )
                ),
                (Phase::Verification, shared.clone()),
                (Phase::Publishing, shared),
            ]
        );
    }

    #[test]
    fn it_should_give_a_session_its_mcp_servers_in_the_order_written() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::Done,
            None,
        )]));
        let (a, b) = (mcp_server("a"), mcp_server("b"));
        let mcp_servers = Arc::new(FakeMcpServerRepository::with(vec![a.clone(), b.clone()]));
        let config = FactoryConfig {
            publishing: declared().publishing.with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["b".to_string(), "a".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            ..declared()
        };
        let configs = config_repository(&dir, &config);
        let readiness = ReadinessChecker::new(
            "repository".to_string(),
            dir.paths().root().to_path_buf(),
            configs.clone(),
            PlaybookFinder::new(configs.clone(), playbooks_for_every_phase(&dir)),
            agents.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(FakeProgramFinder::all()),
            mcp_servers.clone(),
        );
        let runner = task_runner_over(
            &dir,
            tasks,
            advancer,
            agents.clone(),
            mcp_servers,
            configs,
            readiness,
            Arc::new(FakePullRequestRepository::empty()),
        );

        run(&runner).unwrap();

        assert_eq!(
            agents
                .sessions()
                .into_iter()
                .map(|session| (session.phase, session.mcp_servers))
                .collect::<Vec<_>>(),
            vec![(Phase::Publishing, Some(vec![b, a]))]
        );
    }

    #[test]
    fn it_should_fail_to_start_a_session_whose_mcp_server_is_gone_naming_its_table() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let config = FactoryConfig {
            publishing: declared().publishing.with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["gone".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            ..declared()
        };
        let configs = config_repository(&dir, &config);
        let readiness = ReadinessChecker::new(
            "repository".to_string(),
            dir.paths().root().to_path_buf(),
            configs.clone(),
            PlaybookFinder::new(configs.clone(), playbooks_for_every_phase(&dir)),
            agents.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(FakeProgramFinder::all()),
            Arc::new(FakeMcpServerRepository::with(vec![mcp_server("gone")])),
        );
        let runner = task_runner_over(
            &dir,
            tasks.clone(),
            advancer,
            agents.clone(),
            Arc::new(FakeMcpServerRepository::empty()),
            configs,
            readiness,
            Arc::new(FakePullRequestRepository::empty()),
        );

        let response = run(&runner);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::Internal,
                "MCP server `gone` in `mcp_servers` under [publishing.agent] is not in Claude \
                 Code's MCP config; add it with `claude mcp add`, or remove it"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Publishing)]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_refuse_to_run_with_a_zero_timeout_in_a_phases_agent_table() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let config = FactoryConfig {
            verification: declared().verification.with_agent(PhaseAgentConfig {
                timeout_minutes: Some(0),
                ..PhaseAgentConfig::default()
            }),
            ..declared()
        };
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &config);

        let response = run(&runner);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::ProjectNotReady,
                "project 'repository' is not ready: `timeout_minutes` under \
                 [verification.agent] must be at least 1"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
        assert_eq!(started(&agents), vec![]);
    }

    /// Lets a run do one phase and no more.
    #[derive(Default)]
    struct OnePhaseObserver {
        asked: std::cell::Cell<bool>,
    }

    impl RunObserver for OnePhaseObserver {
        fn agent_started(&self, _slug: &TaskSlug, _phase: Phase, _log: &Path) {}
        fn phase_ended(&self, _run: &PhaseRun) {}
        fn goes_on(&self, _task: &Task) -> bool {
            !self.asked.replace(true)
        }
    }

    /// Lets a run start nothing.
    struct NoPhaseObserver;

    impl RunObserver for NoPhaseObserver {
        fn agent_started(&self, _slug: &TaskSlug, _phase: Phase, _log: &Path) {}
        fn phase_ended(&self, _run: &PhaseRun) {}
        fn goes_on(&self, _task: &Task) -> bool {
            false
        }
    }

    /// A machine where, once a session ran, the task is cancelled just as
    /// the run looks for its worktree for the next one, which the cancel
    /// detached.
    struct CancelledOnceASessionRan {
        agents: InMemoryAgentRunner,
        tasks: Arc<FileTaskRepository>,
    }

    impl AgentRunner for CancelledOnceASessionRan {
        fn check(&self) -> anyhow::Result<()> {
            self.agents.check()
        }
        fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
            self.agents.run(session)
        }
        fn finds_worktree(&self, session: &AgentSession) -> bool {
            if self.agents.sessions().is_empty() {
                return true;
            }
            let task = self.tasks.find(&session.slug).unwrap().unwrap();
            self.tasks
                .save(&task.cancel(clock().now()).unwrap())
                .unwrap();
            false
        }
    }

    /// Remembers what a run told it, in order.
    #[derive(Default)]
    struct RecordingObserver {
        seen: std::sync::Mutex<Vec<&'static str>>,
    }

    impl RecordingObserver {
        fn seen(&self) -> Vec<&'static str> {
            self.seen.lock().unwrap().clone()
        }
    }

    impl RunObserver for RecordingObserver {
        fn run_accepted(&self, _slug: &TaskSlug) {
            self.seen.lock().unwrap().push("accepted");
        }
        fn agent_started(&self, _slug: &TaskSlug, _phase: Phase, _log: &Path) {
            self.seen.lock().unwrap().push("agent started");
        }
        fn phase_ended(&self, _run: &PhaseRun) {
            self.seen.lock().unwrap().push("phase ended");
        }
    }

    /// Drives the task every test uses, with nobody following.
    fn run(runner: &TaskRunner) -> Result<TaskRun, ApiError> {
        runner.run(&slug(), &SilentObserver).map_err(ApiError::from)
    }

    /// Fills in the playbooks, access to pull requests, the locks and the
    /// clock, which no test observes.
    fn task_runner(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        advancer: TaskAdvancer,
        agents: Arc<InMemoryAgentRunner>,
        config: &FactoryConfig,
    ) -> TaskRunner {
        let reviews = Arc::new(FakePullRequestRepository::empty());
        task_runner_watching(dir, tasks, advancer, agents, config, reviews)
    }

    /// A runner whose watches read the task's pull request from `reviews`.
    fn task_runner_watching(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        advancer: TaskAdvancer,
        agents: Arc<InMemoryAgentRunner>,
        config: &FactoryConfig,
        reviews: Arc<FakePullRequestRepository>,
    ) -> TaskRunner {
        let configs = config_repository(dir, config);
        let playbooks = PlaybookFinder::new(
            configs.clone(),
            playbook_repository(
                dir,
                &[
                    playbook(dir, "openspec-plan", Phase::Planning),
                    playbook(dir, "rust-build", Phase::Building),
                    playbook(dir, "rust-audit", Phase::Verification),
                    playbook(dir, "pr-with-evidence", Phase::Publishing),
                    playbook(dir, "pr-revise", Phase::Revise),
                ],
            ),
        );
        let readiness = readiness_checker(
            dir,
            configs.clone(),
            playbooks,
            agents.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            FakeProgramFinder::all(),
        );
        task_runner_over(
            dir,
            tasks,
            advancer,
            agents,
            Arc::new(FakeMcpServerRepository::empty()),
            configs,
            readiness,
            reviews,
        )
    }

    /// A runner over the given readiness check and MCP servers, whose watches
    /// read the task's pull request from `reviews`.
    #[allow(clippy::too_many_arguments)]
    fn task_runner_over(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        advancer: TaskAdvancer,
        agents: Arc<InMemoryAgentRunner>,
        mcp_servers: Arc<FakeMcpServerRepository>,
        configs: Arc<
            crate::infrastructure::repositories::toml_config_repository::TomlConfigRepository,
        >,
        readiness: ReadinessChecker,
        reviews: Arc<FakePullRequestRepository>,
    ) -> TaskRunner {
        let comments: Arc<dyn CommentRepository> =
            Arc::new(FileCommentRepository::new(dir.paths()));
        let pull_requests: Arc<dyn PullRequestRepository> = reviews;
        let worktrees: Arc<dyn WorktreeRepository> = Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                .at_head(REVIEW_HEAD),
        );
        let watcher = PullRequestWatcher::new(
            tasks.clone(),
            configs.clone(),
            pull_requests.clone(),
            worktrees.clone(),
            comments.clone(),
            RouteDecider::new(
                configs.clone(),
                finding_repository(dir, &[]),
                comments.clone(),
                Arc::new(FakeCheckRunner::passing()),
            ),
            TaskCloser::new(
                tasks.clone(),
                configs.clone(),
                pull_requests,
                worktrees,
                clock(),
            ),
            Arc::new(TaskLocks::new(dir.paths())),
            clock(),
        );
        TaskRunner::new(
            tasks,
            configs,
            advancer,
            agents,
            mcp_servers,
            task_log_repository(dir),
            readiness,
            Arc::new(TaskLocks::new(dir.paths())),
            Arc::new(dir.paths()),
            Arc::new(ClaudeSessionLogRepository::new(dir.paths())),
            clock(),
            comments,
            watcher,
        )
    }

    /// An advancer over a task whose work is committed and whose pull
    /// request is open, so that only the declared checks decide a gate.
    fn task_advancer(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        check_runner: FakeCheckRunner,
    ) -> TaskAdvancer {
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            PullRequest {
                url: PULL_REQUEST.to_string(),
                state: PullRequestState::Open,
                head: FAKE_HEAD.to_string(),
            },
        ));
        let gate_checker = GateChecker::new(
            config_repository(dir, &declared()),
            pull_requests.clone(),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(check_runner),
            finding_repository(dir, &[]),
            question_repository(dir, &[]),
            Arc::new(FileCommentRepository::new(dir.paths())),
        );
        TaskAdvancer::new(
            tasks,
            gate_checker,
            pull_requests,
            task_log_repository(dir),
            clock(),
        )
    }

    /// A project with a playbook for every phase an agent works in.
    fn declared() -> FactoryConfig {
        FactoryConfig {
            planning: PhaseConfig::with_playbook("openspec-plan"),
            building: PhaseConfig::with_playbook("rust-build"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            publishing: PhaseConfig::with_playbook("pr-with-evidence")
                .with_check("ci green", "gh pr checks {task}"),
            revise: PhaseConfig::with_playbook("pr-revise"),
            ..some_config()
        }
    }

    fn in_worktree(phase: Phase) -> Task {
        Task {
            worktree_path: Some(WORKTREE.to_string()),
            ..task_in(phase)
        }
    }

    /// An agent that reports done and then advances the task by hand, which
    /// leaves the factory nothing to act on.
    fn advances_by_hand(tasks: Arc<FileTaskRepository>, advancer: TaskAdvancer) -> AgentScript {
        Box::new(move |session| {
            outcome_reporter(&tasks, clock())
                .report(&session.slug, Outcome::Done, None, None)
                .unwrap();
            advancer.advance(&session.slug).unwrap();
            AgentExit::Completed
        })
    }

    /// An agent that reports an outcome and leaves acting on it to the
    /// factory, as the phase skills tell it to.
    fn reports(
        tasks: Arc<FileTaskRepository>,
        outcome: Outcome,
        reason: Option<&'static str>,
    ) -> AgentScript {
        Box::new(move |session| {
            outcome_reporter(&tasks, clock())
                .report(&session.slug, outcome, reason.map(String::from), None)
                .unwrap();
            AgentExit::Completed
        })
    }

    /// A revise agent that records an outcome for every comment of its
    /// round and reports done with a low risk; meanwhile its pull request
    /// is merged on GitHub.
    fn revises(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        reviews: Arc<FakePullRequestRepository>,
    ) -> AgentScript {
        let comments = FileCommentRepository::new(dir.paths());
        Box::new(move |session| {
            for comment in comments.list(&session.slug).unwrap() {
                let answered = ReviewComment {
                    outcome: Some(CommentOutcome {
                        kind: CommentOutcomeKind::Done,
                        note: "renamed".to_string(),
                        finding: None,
                        question: None,
                        follow_up: None,
                        reply: None,
                        at: clock().now(),
                    }),
                    ..comment
                };
                comments.save(&session.slug, &answered).unwrap();
            }
            let risk = RiskReport {
                complexity: Complexity::Low,
                reason: "a rename".to_string(),
                deploy_steps: false,
                manual_rollback: false,
            };
            outcome_reporter(&tasks, clock())
                .report(&session.slug, Outcome::Done, None, Some(risk))
                .unwrap();
            let merged = PullRequestReview {
                pull_request: PullRequest {
                    state: PullRequestState::Merged,
                    ..some_review().pull_request
                },
                ..some_review()
            };
            reviews.change_review(&session.slug, merged);
            AgentExit::Completed
        })
    }

    /// A comment of alice on the pull request, waiting for an outcome.
    fn comment(id: &str) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: clock().now(),
            from_factory: false,
            round: None,
            outcome: None,
        }
    }

    /// The route the factory decides for a pull request in a project whose
    /// `auto_merge` is `never`, as the tests' is.
    fn never_merges_alone() -> Route {
        Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::AutoMergeNever],
            set_by_person: false,
            basis: RouteBasis {
                head: REVIEW_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }
    }

    /// The history events of `after` that `before` did not have.
    fn events_since(before: &Task, after: &Task) -> Vec<String> {
        after.history[before.history.len()..]
            .iter()
            .map(|entry| entry.event.clone())
            .collect()
    }

    /// An agent that ends without telling the factory anything.
    fn ends(exit: AgentExit) -> AgentScript {
        Box::new(move |_| exit)
    }

    /// When the usage limit of the tests resets.
    fn resets_at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    fn agent_started(task: Task, phase: Phase) -> Task {
        after(task, "agent started", phase, phase, None)
    }

    /// The task after an agent reported done in a phase and its gate passed.
    fn passed(task: Task, from: Phase, to: Phase) -> Task {
        let reported = after(agent_started(task, from), "reported done", from, from, None);
        Task {
            phase: to,
            ..after(reported, "done", from, to, None)
        }
    }

    /// The task after an agent reported done in a phase and its gate failed
    /// on the declared check.
    fn gate_failed(task: Task, phase: Phase) -> Task {
        let reported = after(
            agent_started(task, phase),
            "reported done",
            phase,
            phase,
            None,
        );
        after(reported, "gate failed", phase, phase, Some("ci green"))
    }

    fn log(dir: &TestFactoryDir, phase: Phase) -> PathBuf {
        dir.paths()
            .agent_logs_dir(&slug())
            .join(format!("20260101T000000Z-{phase}.jsonl"))
    }

    fn phase_run(dir: &TestFactoryDir, phase: Phase, exit: AgentExit, task: &Task) -> PhaseRun {
        PhaseRun {
            phase,
            exit: Some(exit),
            log: Some(log(dir, phase)),
            task: task.clone(),
        }
    }

    /// What identifies a session the factory started, without the text of
    /// its prompt.
    type Started = (Phase, PathBuf, PathBuf, Vec<String>, Duration, PathBuf);

    fn started(agents: &InMemoryAgentRunner) -> Vec<Started> {
        agents
            .sessions()
            .into_iter()
            .map(|session| {
                (
                    session.phase,
                    session.worktree,
                    session.task_dir,
                    session.allowed_tools,
                    session.timeout,
                    session.log,
                )
            })
            .collect()
    }

    /// A server Claude Code defines under `name`.
    fn mcp_server(name: &str) -> McpServer {
        McpServer {
            name: name.to_string(),
            definition: serde_json::json!({"command": "npx", "args": [name]}),
        }
    }

    /// The settings a session ran with: model, effort, timeout, allowed
    /// tools, tools and MCP servers.
    type Settings = (
        Option<String>,
        Option<String>,
        Duration,
        Vec<String>,
        Option<Vec<String>>,
        Option<Vec<McpServer>>,
    );

    fn settings_of(agents: &InMemoryAgentRunner) -> Vec<(Phase, Settings)> {
        agents
            .sessions()
            .into_iter()
            .map(|session| {
                (
                    session.phase,
                    (
                        session.model,
                        session.effort,
                        session.timeout,
                        session.allowed_tools,
                        session.tools,
                        session.mcp_servers,
                    ),
                )
            })
            .collect()
    }

    /// The settings of a session that sets no tools.
    fn settings(
        model: Option<&str>,
        effort: Option<&str>,
        minutes: u64,
        allowed_tools: Vec<String>,
        mcp_servers: Option<Vec<McpServer>>,
    ) -> Settings {
        (
            model.map(String::from),
            effort.map(String::from),
            Duration::from_secs(minutes * 60),
            allowed_tools,
            None,
            mcp_servers,
        )
    }

    fn session(dir: &TestFactoryDir, phase: Phase) -> Started {
        let allowed = [
            "Read",
            "Edit",
            "Write",
            "Glob",
            "Grep",
            "Bash(git *)",
            "Bash(gh *)",
            "Bash(factory *)",
            "Bash(openspec *)",
            "Bash(cargo *)",
        ];
        (
            phase,
            PathBuf::from(WORKTREE),
            dir.paths().task_dir(&slug()),
            allowed.map(String::from).to_vec(),
            Duration::from_secs(3600),
            log(dir, phase),
        )
    }
}
