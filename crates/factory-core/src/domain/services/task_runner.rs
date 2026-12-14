use std::path::PathBuf;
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
use crate::domain::task_log::session_log_location::SessionLogLocation;
use crate::domain::task_log::session_start::LOG_TIMESTAMP;
use crate::domain::task_log::session_usage::SessionUsage;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::claude_agent_runner::AgentRunner;
use crate::infrastructure::repositories::claude_mcp_server_repository::McpServerRepository;
use crate::infrastructure::repositories::claude_session_log_repository::SessionLogRepository;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_green_gate_repository::GreenGateRepository;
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
        green_gates: Arc<dyn GreenGateRepository>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            instructions: PhaseInstructions::new(
                TaskFinder::new(tasks.clone()),
                comments,
                green_gates,
            ),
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
            log: Some(session.log.path),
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
            task: self.advancer.advance_held(slug)?.task,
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
            log: self.log_for(task)?,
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

    fn log_for(&self, task: &Task) -> Result<SessionLogLocation, TaskError> {
        let at = self.clock.now().format(LOG_TIMESTAMP);
        Ok(self
            .session_logs
            .locate(&task.slug, &format!("{at}-{}", task.phase))?)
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
        log: &SessionLogLocation,
        exit: AgentExit,
        started_at: DateTime<Utc>,
    ) -> Result<u64, TaskError> {
        let now = self.clock.now();
        let seconds = u64::try_from((now - started_at).num_seconds()).unwrap_or(0);
        let entry = TaskLogEntry {
            at: now,
            phase: started.phase,
            event: TaskLogEvent::SessionEnded {
                log: log.name.clone(),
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
    fn record_usage(
        &self,
        started: &Task,
        log: &SessionLogLocation,
        seconds: u64,
    ) -> Result<(), TaskError> {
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
    fn settle(
        &self,
        started: &Task,
        exit: AgentExit,
        log: &SessionLogLocation,
    ) -> Result<Task, TaskError> {
        let slug = &started.slug;
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        if left(&task, started.phase) {
            Ok(task)
        } else if task.reported.is_some() {
            Ok(self.advancer.advance_held(slug)?.task)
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
    fn session_usage(&self, slug: &TaskSlug, log: &SessionLogLocation) -> Option<SessionUsage> {
        self.session_logs.find_usage(slug, &log.name).ok().flatten()
    }

    fn stall(
        &self,
        task: Task,
        exit: AgentExit,
        log: &SessionLogLocation,
    ) -> Result<Task, TaskError> {
        let reason = format!(
            "{exit} without reporting an outcome; its log is {}",
            log.path.display()
        );
        let stalled = task.stall(reason, StallExit::from(exit), self.clock.now());
        self.tasks.save(&stalled)?;
        Ok(stalled)
    }
}

/// Whether the task is no longer the phase's agent's to work on: it moved,
/// or it waits on a human.
fn left(task: &Task, phase: Phase) -> bool {
    task.phase != phase || task.is_blocked()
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
