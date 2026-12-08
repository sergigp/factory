use std::sync::mpsc::{self, Sender};
use std::thread;

use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::domain::services::task_finder::TaskFinderApi;
use factory_core::domain::services::task_runner::TaskRunnerApi;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::task_log::session_log_location::SessionLogLocation;
use factory_core::views::scheduler_view::QueuedTaskView;

use super::run_events::RunEvents;
use super::task_key::{key, nowhere};
use super::{Scheduler, TaskKey};

/// A run about to start.
pub(super) struct Starting {
    pub(super) key: TaskKey,
    pub(super) project: ProjectSelector,
    /// Asked for by name: it also refuses a task no agent can move.
    pub(super) requested: bool,
}

/// A task's place among the runs, given back when the run ends, also if it
/// panics.
struct Place<'a> {
    scheduler: &'a Scheduler,
    key: &'a TaskKey,
}

impl Scheduler {
    /// Whether a run may go on with its task's phase: not once the
    /// server is stopping, not while its task is cancelled, and not for a
    /// paused project or while the usage limit holds unless the task was
    /// asked for by name. A run told yes that starts an agent
    /// (`starts_agent`: the phase is not one whose report waits to be acted
    /// on) says so at once, and `pause`, `stop` and `halt` wait for that.
    pub(super) fn may_go_on(&self, key: &TaskKey, starts_agent: bool) -> bool {
        let now = self.now();
        let mut state = self.state();
        let paused = state.pauses.covers(&key.project) || state.pauses.waits_for_usage_limit(now);
        let stopping = state.stopping;
        let Some(run) = state.runs.iter_mut().find(|run| run.key == *key) else {
            return false;
        };
        let allowed = !stopping && !run.halted && (run.requested || !paused);
        run.starting = allowed && starts_agent;
        allowed
    }

    /// Starts the run of a task picked from the queue, whose place is
    /// taken, and waits for nothing. What is wrong with it is remembered
    /// by the run itself.
    pub(super) fn start_unattended(&self, starting: Starting) {
        if let Ok(slug) = TaskSlug::new(starting.key.task.clone()) {
            let (accepted, _) = mpsc::channel();
            self.spawn(starting, slug, accepted);
        } else {
            self.release(&starting.key);
        }
    }

    /// Starts a run whose place is taken and waits for its first word:
    /// that it holds the task and has what it needs, or why not.
    pub(super) fn start(&self, starting: Starting, slug: TaskSlug) -> Result<(), ApiError> {
        let (accepted, acceptance) = mpsc::channel();
        self.spawn(starting, slug, accepted);
        acceptance.recv().unwrap_or_else(|_| {
            Err(ApiError::new(
                ErrorCode::Internal,
                "the run ended without a word",
            ))
        })
    }

    /// Notes the log of the session that started for a task: the run is
    /// no longer about to start an agent, it did.
    pub(super) fn session_started(&self, key: &TaskKey, log: SessionLogLocation) {
        self.set_session(key, Some(log));
        self.inner.moved.notify_all();
    }

    /// Whether a session was at work on the task; it no longer is. The
    /// usage its log last said is kept.
    pub(super) fn session_ended(&self, key: &TaskKey) -> bool {
        let log = self.set_session(key, None);
        if let Some(log) = &log {
            self.note_claude_usage(&[(key.clone(), log.clone())]);
        }
        self.inner.moved.notify_all();
        log.is_some()
    }

    /// Runs the task on a thread of its own. Without a thread, the run
    /// ends here, with why.
    fn spawn(&self, starting: Starting, slug: TaskSlug, accepted: Sender<Result<(), ApiError>>) {
        let (scheduler, key) = (self.clone(), starting.key.clone());
        let unspawned = accepted.clone();
        let spawned = thread::Builder::new()
            .name(format!("agent {}/{}", key.project, key.task))
            .spawn(move || scheduler.drive(starting, slug, accepted));
        if let Err(error) = spawned {
            self.release(&key);
            let error =
                anyhow::Error::from(error).context("could not start a thread for the agent");
            let _ = unspawned.send(Err(error.into()));
        }
    }

    /// Drives the task to where its next move is not an agent's. The
    /// task's place is given back however the run ends, before whoever
    /// started it hears of a run that was refused: the place is free by
    /// then.
    fn drive(&self, starting: Starting, slug: TaskSlug, accepted: Sender<Result<(), ApiError>>) {
        let events = RunEvents::new(self, &starting.key, accepted);
        let ended = {
            let _place = Place {
                scheduler: self,
                key: &starting.key,
            };
            let ended = self.run_task(&starting, &slug, &events);
            if let Err(error) = &ended {
                let recorded = self.remember_problem(&starting, error);
                events.run_failed(recorded);
            }
            ended
        };
        events.run_ended(ended);
    }

    fn run_task(
        &self,
        starting: &Starting,
        slug: &TaskSlug,
        events: &RunEvents,
    ) -> Result<(), ApiError> {
        let services = self.inner.api.open(&starting.project)?;
        if starting.requested {
            services.finder.find(slug)?.ensure_runnable()?;
        }
        services.runner.run(slug, events)?;
        Ok(())
    }

    fn release(&self, key: &TaskKey) {
        self.state().runs.retain(|run| run.key != *key);
        self.inner.moved.notify_all();
        self.wake();
    }

    fn set_session(
        &self,
        key: &TaskKey,
        log: Option<SessionLogLocation>,
    ) -> Option<SessionLogLocation> {
        let mut state = self.state();
        let run = state.runs.iter_mut().find(|run| run.key == *key)?;
        run.starting = false;
        std::mem::replace(&mut run.log, log)
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.scheduler.release(self.key);
    }
}

impl Starting {
    /// The run of a task picked from the queue.
    pub(super) fn queued(queued: QueuedTaskView) -> Self {
        Self {
            project: nowhere().named(&queued.project),
            key: key(&queued.project, &queued.task),
            requested: false,
        }
    }
}
