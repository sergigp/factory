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
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::claude_agent_runner::AgentRunner;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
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
        let mut task = found;
        let mut phases = vec![];
        while task.waits_on_agent() {
            let run = self.run_phase(&task, observer)?;
            observer.phase_ended(&run);
            task = run.task.clone();
            phases.push(run);
        }
        Ok(TaskRun { phases, task })
    }
}

impl TaskRunner {
    fn run_phase(&self, task: &Task, observer: &dyn RunObserver) -> Result<PhaseRun, TaskError> {
        let (slug, phase) = (&task.slug, task.phase);
        if let Err(problem) = self.playbooks.find(phase) {
            return self.stop_without_playbook(slug, format!("{:#}", anyhow::Error::from(problem)));
        }
        let session = self.session_for(task)?;
        let started = self.record_start(slug)?;
        observer.agent_started(phase, &session.log);
        let exit = self.agents.run(&session)?;
        Ok(PhaseRun {
            phase,
            exit: Some(exit),
            task: self.settle(&started, exit, &session.log)?,
            log: Some(session.log),
        })
    }

    /// A phase without a playbook cannot run: a human declares one.
    fn stop_without_playbook(
        &self,
        slug: &TaskSlug,
        problem: String,
    ) -> Result<PhaseRun, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        let phase = task.phase;
        let waiting = task.report(Outcome::NeedsHuman, Some(problem), self.clock.now())?;
        self.tasks.save(&waiting)?;
        Ok(PhaseRun {
            phase,
            exit: None,
            log: None,
            task: waiting,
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
    task.phase != phase || task.needs_human.is_some()
}

fn timeout(config: &FactoryConfig) -> Duration {
    Duration::from_secs(config.agent.timeout_minutes * SECONDS_PER_MINUTE)
}
