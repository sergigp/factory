use std::collections::HashMap;

use chrono::{DateTime, FixedOffset};
use factory_core::api::error::ApiError;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::domain::task::errors::TaskError;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::task::waiting_for::WaitingFor;
use factory_core::views::project_board_view::ProjectBoardListView;
use factory_core::views::readiness_view::ReadinessView;
use factory_core::views::scheduler_view::QueuedTaskView;

use super::problems::not_ready_message;
use super::queue_order::QueueOrder;
use super::state::{Run, State};
use super::task_key::{key, nowhere};
use super::{Scheduler, TaskKey};
use crate::events::{Event, EventKind};

const STOPPING: &str = "the factory server is stopping: it starts no agent";

/// What became of a task of the queue a pass tried to start.
pub(super) enum Admission {
    /// It has a place among the runs.
    Admitted,
    /// It is left for now: it has a run already, or its project is paused.
    Passed,
    /// There is no place left, or the scheduler is stopping.
    Full,
}

impl Scheduler {
    /// Every task that waits on an agent and that none is running, here or
    /// in another process, the one whose last change is oldest first, each
    /// with the problem of its last run if it is still as that run left it,
    /// or else why its project is not ready.
    ///
    /// The tasks are read without the state's lock, so a run can fail
    /// meanwhile: only the problems recorded before the reading are
    /// checked against it. A later one stands whatever was read.
    pub(super) fn queue(&self) -> Result<Vec<QueuedTaskView>, ApiError> {
        let read_after = self.state().recorded;
        let board: ProjectBoardListView = self
            .inner
            .api
            .query(&nowhere(), Query::ListAll { waiting: false })?
            .try_into()?;
        self.note_readiness(&board);
        let not_ready: HashMap<String, ReadinessView> = board
            .projects
            .iter()
            .filter(|project| !project.readiness.ready)
            .map(|project| (project.name.clone(), project.readiness.clone()))
            .collect();
        let watched: Vec<(TaskKey, String)> = (board.projects.iter())
            .flat_map(|project| {
                (project.tasks.iter())
                    .filter(|task| {
                        Phase::parse(&task.phase).is_some_and(Phase::watches_pull_request)
                    })
                    .map(|task| (key(&project.name, &task.slug), task.updated_at.clone()))
            })
            .collect();
        let mut waiting: Vec<(TaskKey, String)> = board
            .projects
            .into_iter()
            .flat_map(|project| {
                let name = project.name;
                project
                    .tasks
                    .into_iter()
                    .filter(|task| {
                        task.waits_on == WaitingFor::Agent.as_str() && !task.agent_running
                    })
                    .map(move |task| (key(&name, &task.slug), task.updated_at))
            })
            .collect();
        waiting.sort_by(|(a, a_since), (b, b_since)| {
            (moment(a_since), &a.project, &a.task).cmp(&(moment(b_since), &b.project, &b.task))
        });
        let mut state = self.state();
        state.problems.retain(|task, problem| {
            let read = (waiting.iter().chain(&watched)).find(|(waits, _)| waits == task);
            problem.recorded > read_after || read.is_some_and(|(_, since)| problem.holds(since))
        });
        let queued: Vec<TaskKey> = (waiting.iter())
            .map(|(task, _)| task.clone())
            .filter(|task| !state.has_run(task))
            .collect();
        self.keep_places(&mut state, &queued);
        Ok((state.pauses.queue_order.arrange(waiting))
            .into_iter()
            .filter(|(task, _)| !state.runs.iter().any(|run| run.key == *task))
            .map(|(task, since)| QueuedTaskView {
                paused: state.pauses.covers(&task.project),
                problem: (state.problems.get(&task))
                    .map(|problem| problem.message.clone())
                    .or_else(|| {
                        (not_ready.get(&task.project))
                            .and_then(|readiness| not_ready_message(&task.project, readiness))
                    }),
                project: task.project,
                task: task.task,
                waiting_since: since,
            })
            .collect())
    }

    /// Says on the error stream that the tasks cannot be read, once per
    /// reason, and that they can again: a scheduler that starts nothing
    /// must not be silent about it.
    pub(super) fn note_unreadable(&self, failure: Option<&ApiError>) {
        let reason = failure.map(|error| error.message.clone());
        let mut state = self.state();
        if state.unreadable == reason {
            return;
        }
        match &reason {
            Some(reason) => eprintln!(
                "factory server: the scheduler starts no agent: it cannot read the tasks: {reason}"
            ),
            None => eprintln!("factory server: the scheduler can read the tasks again"),
        }
        state.unreadable = reason;
    }

    /// Takes a place among the runs for a task of the queue, if the
    /// scheduler may start it now.
    pub(super) fn admit(&self, key: &TaskKey) -> Admission {
        let mut state = self.state();
        if state.stopping
            || state.runs.len() >= self.inner.max_agents
            || state.pauses.waits_for_usage_limit(self.now())
        {
            Admission::Full
        } else if state.pauses.covers(&key.project)
            || state.has_run(key)
            || state.halted.contains(key)
        {
            Admission::Passed
        } else {
            state.runs.push(Run::new(key, false));
            self.forget_place(&mut state, key);
            Admission::Admitted
        }
    }

    /// Takes a place among the runs for a task asked for by name, unless
    /// it has one or the server is stopping.
    pub(super) fn reserve(&self, key: &TaskKey, slug: &TaskSlug) -> Result<(), ApiError> {
        let mut state = self.state();
        if state.stopping {
            return Err(ApiError::new(ErrorCode::ServerStopping, STOPPING));
        }
        if state.has_run(key) || state.halted.contains(key) {
            return Err(TaskError::AlreadyRunning(slug.clone()).into());
        }
        state.runs.push(Run::new(key, true));
        self.forget_place(&mut state, key);
        Ok(())
    }

    /// Remembers each project's readiness, and says when it changed since
    /// the last pass: `changed` for the project. A project seen for the
    /// first time changed nothing.
    fn note_readiness(&self, board: &ProjectBoardListView) {
        let changed: Vec<String> = {
            let mut state = self.state();
            let mut changed = Vec::new();
            for project in &board.projects {
                match state.readiness.get_mut(&project.name) {
                    Some(last) if *last != project.readiness => {
                        *last = project.readiness.clone();
                        changed.push(project.name.clone());
                    }
                    Some(_) => {}
                    None => {
                        state
                            .readiness
                            .insert(project.name.clone(), project.readiness.clone());
                    }
                }
            }
            changed
        };
        changed.into_iter().for_each(|project| {
            self.inner.events.publish(Event {
                project,
                task: None,
                kind: EventKind::Changed,
            })
        });
    }

    /// Keeps only the places of `queued`; saves when that changed, saying on stderr if it
    /// cannot. Called from `queue()` under the state's lock.
    fn keep_places(&self, state: &mut State, queued: &[TaskKey]) {
        let order = state.pauses.queue_order.clone().kept(queued);
        self.change_places(state, order);
    }

    /// Forgets the place of a task a run takes; saved like `keep_places`. Called from
    /// `admit` and `reserve`.
    fn forget_place(&self, state: &mut State, key: &TaskKey) {
        let order = state.pauses.queue_order.clone().without(key);
        self.change_places(state, order);
    }

    /// Takes `order` as the queue order, saved when it changed; one that cannot be
    /// saved still holds, said on the error stream.
    fn change_places(&self, state: &mut State, order: QueueOrder) {
        if order == state.pauses.queue_order {
            return;
        }
        let pauses = state.pauses.clone().with_queue_order(order);
        if let Err(error) = self.inner.pauses.save(&pauses) {
            eprintln!("factory server: could not save the queue order: {error:#}");
        }
        state.pauses = pauses;
    }
}

/// The refusal of a move of a task the queue does not hold.
pub(super) fn not_in_queue(key: &TaskKey) -> ApiError {
    ApiError::new(
        ErrorCode::NotFound,
        format!(
            "task '{}' of '{}' is not in the queue",
            key.task, key.project
        ),
    )
}

/// When a task last changed. One that does not say sorts first.
fn moment(updated_at: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(updated_at).ok()
}
