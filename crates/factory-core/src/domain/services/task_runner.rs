use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::anyhow;

use super::phase_instructions::{PhaseInstructions, PhaseInstructionsApi};
use super::playbook_finder::{PlaybookFinder, PlaybookFinderApi};
use super::task_advancer::{TaskAdvancer, TaskAdvancerApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::agent_session::AgentSession;
use crate::domain::agent::phase_run::PhaseRun;
use crate::domain::agent::run_observer::RunObserver;
use crate::domain::agent::task_run::TaskRun;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::claude_agent_runner::AgentRunner;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::task_lock::TaskLocks;

const LOG_TIMESTAMP: &str = "%Y%m%dT%H%M%SZ";
const SECONDS_PER_MINUTE: u64 = 60;

pub struct TaskRunner {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    playbooks: PlaybookFinder,
    instructions: PhaseInstructions,
    advancer: TaskAdvancer,
    agents: Arc<dyn AgentRunner>,
    pull_requests: Arc<dyn PullRequestRepository>,
    locks: TaskLocks,
    paths: FactoryPaths,
    clock: Arc<dyn Clock>,
}

impl TaskRunner {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        playbooks: PlaybookFinder,
        advancer: TaskAdvancer,
        agents: Arc<dyn AgentRunner>,
        pull_requests: Arc<dyn PullRequestRepository>,
        locks: TaskLocks,
        paths: FactoryPaths,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            instructions: PhaseInstructions::new(TaskFinder::new(tasks.clone())),
            tasks,
            configs,
            playbooks,
            advancer,
            agents,
            pull_requests,
            locks,
            paths,
            clock,
        }
    }
}

pub trait TaskRunnerApi: Send + Sync {
    /// Drives a task for as long as the next move is an agent's: starts a
    /// fresh agent for the task's phase, waits for it, acts on what it
    /// reported, and goes on with the next phase. It stops, with nothing
    /// wrong, when the task waits on a human or has nothing left to do; a
    /// task that waits on nobody's agent is returned as it is.
    ///
    /// Nothing is started unless everything the rest of the way needs is
    /// there: the agent's command, access to pull requests, and a playbook
    /// for the task's phase and each one after it.
    ///
    /// The caller must not hold the task's lock: the agent's own commands
    /// take it.
    fn run(&self, slug: &TaskSlug, observer: &dyn RunObserver) -> Result<TaskRun, TaskError>;

    /// Drives every task whose next move is an agent's, the oldest first,
    /// one after another. A task another run already drives is left to it.
    fn run_waiting(&self, observer: &dyn RunObserver) -> Result<Vec<TaskRun>, TaskError>;
}

impl TaskRunnerApi for TaskRunner {
    fn run(&self, slug: &TaskSlug, observer: &dyn RunObserver) -> Result<TaskRun, TaskError> {
        let found = self.finder.find(slug)?;
        let _running = self
            .locks
            .try_acquire_run(slug)?
            .ok_or_else(|| TaskError::AlreadyRunning(slug.clone()))?;
        let mut task = found;
        let mut phases = vec![];
        if task.waits_on_agent() {
            self.ensure_ready(&task)?;
        }
        while task.waits_on_agent() {
            let run = self.run_phase(&task, observer)?;
            observer.phase_ended(&run);
            task = run.task.clone();
            phases.push(run);
        }
        Ok(TaskRun { phases, task })
    }

    fn run_waiting(&self, observer: &dyn RunObserver) -> Result<Vec<TaskRun>, TaskError> {
        self.finder
            .list()?
            .into_iter()
            .filter(Task::waits_on_agent)
            .filter_map(|task| match self.run(&task.slug, observer) {
                Err(TaskError::AlreadyRunning(_)) => None,
                run => Some(run),
            })
            .collect()
    }
}

impl TaskRunner {
    fn run_phase(&self, task: &Task, observer: &dyn RunObserver) -> Result<PhaseRun, TaskError> {
        let (slug, phase) = (&task.slug, task.phase);
        if task.reported.is_some() {
            return self.act_on_report(slug);
        }
        let session = self.session_for(task)?;
        let started = self.record_start(slug)?;
        observer.agent_started(slug, phase, &session.log);
        let exit = self.agents.run(&session)?;
        Ok(PhaseRun {
            phase,
            exit: Some(exit),
            task: self.settle(&started, exit, &session.log)?,
            log: Some(session.log),
        })
    }

    /// Everything that would stop the task somewhere on its way, found
    /// before any agent is paid for.
    fn ensure_ready(&self, task: &Task) -> Result<(), TaskError> {
        let problems: Vec<String> = [self.agents.check(), self.pull_requests.check()]
            .into_iter()
            .filter_map(Result::err)
            .map(|problem| format!("{problem:#}"))
            .chain(self.missing_playbooks(task.phase))
            .collect();
        if problems.is_empty() {
            return Ok(());
        }
        Err(TaskError::NotReadyToRun {
            slug: task.slug.clone(),
            problems: problems.join("; "),
        })
    }

    /// What is wrong with the playbook of the phase and of each one after
    /// it.
    fn missing_playbooks(&self, from: Phase) -> Vec<String> {
        Phase::ALL
            .into_iter()
            .skip_while(|phase| *phase != from)
            .filter_map(|phase| self.playbooks.find(phase).err())
            .map(|problem| format!("{:#}", anyhow::Error::from(problem)))
            .collect()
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

    fn session_for(&self, task: &Task) -> Result<AgentSession, TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = task
            .worktree_path
            .as_ref()
            .ok_or_else(|| anyhow!("task '{}' has no worktree to work in", task.slug))?;
        Ok(AgentSession {
            slug: task.slug.clone(),
            phase: task.phase,
            worktree: PathBuf::from(worktree),
            task_dir: self.paths.task_dir(&task.slug),
            prompt: self.instructions.find(&task.slug)?,
            allowed_tools: config.allowed_tools(),
            timeout: timeout(&config),
            log: self.log_for(task),
        })
    }

    fn log_for(&self, task: &Task) -> PathBuf {
        let at = self.clock.now().format(LOG_TIMESTAMP);
        self.paths
            .logs_dir(&task.slug)
            .join(format!("{at}-{}.jsonl", task.phase))
    }

    fn record_start(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let started = self.finder.find(slug)?.agent_started(self.clock.now());
        self.tasks.save(&started)?;
        Ok(started)
    }

    /// Acts on what the agent left on the task. The agent's word is only
    /// what it reported: how its session ended matters when it left nothing.
    fn settle(&self, started: &Task, exit: AgentExit, log: &Path) -> Result<Task, TaskError> {
        let slug = &started.slug;
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        if left(&task, started.phase) {
            Ok(task)
        } else if task.reported.is_some() {
            Ok(self.advancer.advance(slug)?.task)
        } else if task.history.len() > started.history.len() {
            Ok(task)
        } else {
            self.stall(task, exit, log)
        }
    }

    fn stall(&self, task: Task, exit: AgentExit, log: &Path) -> Result<Task, TaskError> {
        let reason = format!(
            "{exit} without reporting an outcome; its log is {}",
            log.display()
        );
        let stalled = task.stall(reason, self.clock.now());
        self.tasks.save(&stalled)?;
        Ok(stalled)
    }
}

/// Whether the task is no longer the phase's agent's to work on: it moved,
/// or it waits on a human.
fn left(task: &Task, phase: Phase) -> bool {
    task.phase != phase || task.blocked.is_some()
}

fn timeout(config: &FactoryConfig) -> Duration {
    Duration::from_secs(config.agent.timeout_minutes * SECONDS_PER_MINUTE)
}
