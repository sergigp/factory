use std::cell::Cell;

use std::sync::mpsc::Sender;

use factory_core::api::error::ApiError;
use factory_core::domain::agent::agent_exit::AgentExit;
use factory_core::domain::agent::phase_run::PhaseRun;
use factory_core::domain::agent::run_observer::RunObserver;
use factory_core::domain::task::next_mover::NextMover;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::task_log::session_log_location::SessionLogLocation;

use super::{Scheduler, TaskKey};
use crate::events::EventKind;

/// Follows one run for the scheduler: gives whoever started it its first
/// word, publishes what the run does as events, and asks the scheduler
/// before each phase whether the run may go on.
pub struct RunEvents<'a> {
    scheduler: &'a Scheduler,
    key: &'a TaskKey,
    /// Where the first word goes; taken once it was given.
    accepted: Cell<Option<Sender<Result<(), ApiError>>>>,
    /// Whether the run held the task, which readers then saw run.
    held: Cell<bool>,
    /// Whether a watch of the run changed the task.
    watched: Cell<bool>,
}

impl<'a> RunEvents<'a> {
    pub fn new(
        scheduler: &'a Scheduler,
        key: &'a TaskKey,
        accepted: Sender<Result<(), ApiError>>,
    ) -> Self {
        Self {
            scheduler,
            key,
            accepted: Cell::new(Some(accepted)),
            held: Cell::new(false),
            watched: Cell::new(false),
        }
    }

    /// The run is over. If it never said it was accepted, how it ended is
    /// its first word. Whoever follows a run whose watch changed the task
    /// is told to look again: the task is nobody's now.
    pub fn run_ended(&self, ended: Result<(), ApiError>) {
        if ended.is_ok() && self.watched.get() {
            self.publish(EventKind::Changed);
        }
        self.answer(ended);
    }

    /// The run failed. A session it left at work ended with it, and
    /// whoever follows a run that held the task is told to look again: the
    /// task is nobody's now. That is also so of a run that failed getting
    /// ready (its preflight): a reading made meanwhile found the task run.
    /// Such a run that left the task a `problem` then says it failed; one
    /// refused before it held the task was answered with why, and says
    /// nothing.
    pub fn run_failed(&self, problem_recorded: bool) {
        if self.scheduler.session_ended(self.key) {
            self.publish(EventKind::AgentFinished);
        }
        if self.held.get() {
            self.publish(EventKind::Changed);
            if problem_recorded {
                self.publish(EventKind::RunFailed);
            }
        }
    }

    fn answer(&self, word: Result<(), ApiError>) {
        if let Some(accepted) = self.accepted.take() {
            // Nobody waits for the word of a run whose starter is gone.
            let _ = accepted.send(word);
        }
    }

    fn publish(&self, kind: EventKind) {
        self.scheduler.publish(self.key, kind);
    }
}

impl RunObserver for RunEvents<'_> {
    fn run_held(&self, _slug: &TaskSlug) {
        self.held.set(true);
    }

    fn run_accepted(&self, _slug: &TaskSlug) {
        self.scheduler.forget_problem(self.key);
        self.answer(Ok(()));
    }

    /// Starting an agent is recorded on the task, so the task changed.
    fn agent_started(&self, _slug: &TaskSlug, _phase: Phase, log: &SessionLogLocation) {
        self.scheduler.session_started(self.key, log.clone());
        self.publish(EventKind::Changed);
        self.publish(EventKind::AgentStarted);
    }

    /// The run watched the task's pull request: `changed` is published
    /// once the run is over.
    fn watched(&self, task: &Task) {
        self.watched.set(true);
        self.scheduler
            .publish_wait(self.key, task.next_mover() == NextMover::Human);
    }

    /// The task may be a human's now by the agent's own word, which the
    /// command it sent already said: the wait is said once. Also starts the
    /// usage limit wait when the phase's session hit the limit.
    fn phase_ended(&self, run: &PhaseRun) {
        if let Some(AgentExit::UsageLimited(resets_at)) = run.exit {
            self.scheduler.wait_for_usage_limit(resets_at);
        }
        if self.scheduler.session_ended(self.key) {
            self.publish(EventKind::AgentFinished);
        }
        self.publish(EventKind::Changed);
        self.scheduler
            .publish_wait(self.key, run.task.next_mover() == NextMover::Human);
    }

    /// Asked before each phase: the scheduler says no once it is paused
    /// for the project or stopping, and the run ends where it is.
    fn goes_on(&self, task: &Task) -> bool {
        self.scheduler.may_go_on(self.key, task.reported.is_none())
    }
}
