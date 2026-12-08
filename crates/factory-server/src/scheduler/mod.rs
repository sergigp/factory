//! The scheduler: starts an agent for every task that waits on one, a few
//! at a time, and for the task a `run` request names, at once. Each run is
//! `TaskRunner`, on a thread of its own, saying what it does as events.
//!
//! Everything that decides whether an agent starts is decided under one
//! lock, the state's: a place among the runs is taken there, and a run asks
//! there before each agent it starts. So once `pause` or `stop` answered,
//! no agent starts that was not already said to have started.

pub mod file_claude_usage_repository;
pub mod file_pause_repository;
mod halt;
pub mod pauses;
pub mod queue_order;
mod run_events;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, FixedOffset, SecondsFormat, Utc};
use factory_core::api::Api;
use factory_core::api::command::Command;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::domain::agent::claude_usage::ClaudeUsage;
use factory_core::domain::services::task_finder::TaskFinderApi;
use factory_core::domain::services::task_runner::TaskRunnerApi;
use factory_core::domain::shared::errors::{INTERNAL, SERVER_STOPPING};
use factory_core::domain::task::errors::TaskError;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::task::waiting_for::WaitingFor;
use factory_core::infrastructure::shared::agent_host::AgentHost;
use factory_core::infrastructure::shared::clock::Clock;
use factory_core::infrastructure::shared::text_files;
use factory_core::views::claude_usage_view::ClaudeUsageView;
use factory_core::views::config_view::ConfigView;
use factory_core::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use factory_core::views::readiness_view::ReadinessView;
use factory_core::views::scheduler_view::{QueuedTaskView, RunningTaskView, SchedulerView};
use factory_core::views::task_view::{TaskListView, TaskView};
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use crate::events::{Event, EventBus, EventKind};
use file_claude_usage_repository::ClaudeUsageRepository;
use file_pause_repository::PauseRepository;
pub use halt::Halt;
use pauses::Pauses;
use queue_order::QueueOrder;
use run_events::RunEvents;

const ALREADY_RUNNING: &str = "already-running";
const NOT_FOUND: &str = "not-found";
const PROJECT_NOT_READY: &str = "project-not-ready";
const STOPPING: &str = "the factory server is stopping: it starts no agent";

/// How long `pause` and `stop` wait, at most, for the runs that were
/// already allowed to start an agent to say they did. Such a run is asked
/// with its task in hand and only has the start to write down, so the wait
/// is over at once unless the disk is.
const STARTING_GRACE: Duration = Duration::from_secs(5);

/// How long a cancel waits, at most, for the session it stopped to end.
const HALT_GRACE: Duration = Duration::from_secs(10);

/// How much of the end of a session log is read for Claude's usage.
const CLAUDE_USAGE_TAIL_BYTES: u64 = 256 * 1024;

/// A task of a project, by their names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskKey {
    pub project: String,
    pub task: String,
}

/// A task the scheduler is driving.
struct Run {
    key: TaskKey,
    /// Asked for by name, and not picked from the queue: it is driven
    /// whatever the scheduler is paused for.
    requested: bool,
    /// Allowed to start an agent, which it has not said it started yet.
    starting: bool,
    /// The log of the agent's session at work, while there is one.
    log: Option<PathBuf>,
    /// Its task is being cancelled: it starts no further agent and its
    /// failure is no problem.
    halted: bool,
}

/// Why a task's last run did not start, or ended in an error.
struct Problem {
    /// When it was recorded, among the problems.
    recorded: u64,
    /// The task's last change when the run failed. The scheduler tries
    /// again once the task changes. Unknown if the task could not be read
    /// then: it is the one the next reading of the tasks finds.
    updated_at: Option<String>,
    message: String,
}

/// A run about to start.
struct Starting {
    key: TaskKey,
    project: ProjectSelector,
    /// Asked for by name: it also refuses a task no agent can move.
    requested: bool,
}

/// What became of a task of the queue a pass tried to start.
enum Admission {
    /// It has a place among the runs.
    Admitted,
    /// It is left for now: it has a run already, or its project is paused.
    Passed,
    /// There is no place left, or the scheduler is stopping.
    Full,
}

#[derive(Default)]
struct State {
    pauses: Pauses,
    runs: Vec<Run>,
    problems: HashMap<TaskKey, Problem>,
    /// How many problems were ever recorded.
    recorded: u64,
    /// Set once, when the server stops: no agent starts any more.
    stopping: bool,
    /// Why the tasks could not be read the last time, if they could not.
    unreadable: Option<String>,
    /// Each project's readiness as the last pass found it.
    readiness: HashMap<String, ReadinessView>,
    /// The tasks being cancelled: no run starts for them.
    halted: HashSet<TaskKey>,
    /// The usage the agents' logs last said.
    claude_usage: Option<ClaudeUsage>,
    /// When each task's pull request was last watched by this server.
    watched: HashMap<TaskKey, DateTime<Utc>>,
}

struct Inner {
    api: Api,
    events: EventBus,
    pauses: Arc<dyn PauseRepository>,
    usages: Arc<dyn ClaudeUsageRepository>,
    agents: AgentHost,
    clock: Arc<dyn Clock>,
    max_agents: usize,
    state: Mutex<State>,
    /// Told each time a run ends or says its agent started.
    moved: Condvar,
    /// Told when there may be something to start.
    wake: Notify,
}

#[derive(Clone)]
pub struct Scheduler {
    inner: Arc<Inner>,
}

impl Scheduler {
    /// A scheduler that is paused for whatever `pauses` remembers, and starts
    /// with the usage `usages` saved: an unreadable file is said on the error
    /// stream and read as none.
    pub fn new(
        api: Api,
        events: EventBus,
        pauses: Arc<dyn PauseRepository>,
        usages: Arc<dyn ClaudeUsageRepository>,
        agents: AgentHost,
        clock: Arc<dyn Clock>,
        max_agents: usize,
    ) -> anyhow::Result<Self> {
        let claude_usage = usages.find().unwrap_or_else(|error| {
            eprintln!("factory server: {error:#}");
            None
        });
        let state = State {
            pauses: pauses.find()?,
            claude_usage,
            ..State::default()
        };
        Ok(Self {
            inner: Arc::new(Inner {
                api,
                events,
                pauses,
                usages,
                agents,
                clock,
                max_agents,
                state: Mutex::new(state),
                moved: Condvar::new(),
                wake: Notify::new(),
            }),
        })
    }

    /// What the scheduler is paused for, the tasks it is driving and the
    /// ones that wait for an agent, the one waiting longest first. Fails
    /// if the tasks cannot be read.
    pub fn status(&self) -> Result<SchedulerView, ApiError> {
        let queue = self.queue()?;
        let logs: Vec<PathBuf> = (self.state().runs.iter())
            .filter_map(|run| run.log.clone())
            .collect();
        self.note_claude_usage(&logs);
        let claude_usage = self.claude_usage();
        let state = self.state();
        Ok(SchedulerView {
            max_agents: self.inner.max_agents,
            paused: state.pauses.all,
            paused_projects: state.pauses.projects.iter().cloned().collect(),
            usage_limit_resets_at: (state.pauses.usage_limit_wait(self.now()))
                .map(|at| at.to_rfc3339_opts(SecondsFormat::Secs, true)),
            claude_usage,
            running: state.runs.iter().map(RunningTaskView::from).collect(),
            queue,
        })
    }

    /// Stops starting agents for a project, or for every project when
    /// none is named. The agents at work finish their phase. Once this
    /// answers, no agent starts for what is paused: a run that was allowed
    /// to start one just before has said it did.
    pub fn pause(&self, project: Option<String>) -> Result<SchedulerView, ApiError> {
        if let Some(name) = &project {
            self.ensure_project(name)?;
        }
        self.change_pauses(|pauses| pauses.paused(project))?;
        self.wait_for_starts();
        self.status()
    }

    /// Starts agents again for a project, or for every project when none
    /// is named, and tries again the tasks whose last run failed.
    pub fn resume(&self, project: Option<String>) -> Result<SchedulerView, ApiError> {
        let paused = |name: &String| self.state().pauses.projects.contains(name);
        if let Some(name) = project.as_ref().filter(|name| !paused(name)) {
            self.ensure_project(name)?;
        }
        self.change_pauses(|pauses| pauses.resumed(project.as_deref()))?;
        self.forget_problems(project.as_deref());
        self.schedule();
        self.status()
    }

    /// Puts a queued task at `position` of the whole queue, or last, keeping that order;
    /// saved before it takes effect. Publishes `changed` for the task and answers with
    /// the status. `not-found` if the task is not in the queue.
    pub fn move_in_queue(&self, key: TaskKey, position: usize) -> Result<SchedulerView, ApiError> {
        let queue: Vec<TaskKey> = (self.queue()?.iter())
            .map(|queued| self::key(&queued.project, &queued.task))
            .collect();
        if !queue.contains(&key) {
            return Err(not_in_queue(&key));
        }
        let order = QueueOrder::moved(&queue, &key, position);
        self.change_pauses(|pauses| pauses.with_queue_order(order))?;
        self.publish(&key, EventKind::Changed);
        self.status()
    }

    /// Starts a task now, ahead of the queue, whatever the scheduler is
    /// paused for and however many agents are at work. Answers with the
    /// task once its run holds it and has everything it needs; refuses a
    /// task whose next move is not an agent's, one an agent already runs
    /// and one whose agent cannot be started.
    pub fn run(&self, project: &ProjectSelector, task: String) -> Result<TaskView, ApiError> {
        let slug = TaskSlug::new(task.clone())?;
        let starting = Starting {
            key: key(&self.inner.api.project_name(project)?, &task),
            project: project.clone(),
            requested: true,
        };
        self.reserve(&starting.key, &slug)?;
        self.start(starting, slug)?;
        self.inner
            .api
            .query(project, Query::Status { task })?
            .try_into()
    }

    /// One pass over the queue: starts a run for the tasks that wait for
    /// an agent, the one waiting longest first, while fewer than
    /// `max_agents` are at work. A paused project's tasks are passed over,
    /// so are the tasks of a project that is not ready, until it is, and so
    /// is a task whose last run failed, until it changes. The pass
    /// waits for no run: one that is refused gives its place back and asks
    /// for another pass.
    pub fn schedule(&self) {
        let queue = self.queue();
        self.note_unreadable(queue.as_ref().err());
        queue
            .unwrap_or_default()
            .into_iter()
            .filter(|queued| !queued.paused && queued.problem.is_none())
            .map(Starting::queued)
            .map_while(|starting| match self.admit(&starting.key) {
                Admission::Admitted => Some(Some(starting)),
                Admission::Passed => Some(None),
                Admission::Full => None,
            })
            .flatten()
            .for_each(|starting| self.start_unattended(starting));
    }

    /// One pass over the pull requests of the tasks in review and merging,
    /// blocked or not, that no run holds: each is watched at most once
    /// every `[review] poll_secs` of its project, one at a time, whatever
    /// the scheduler is paused for. A watch that sends a task to revise
    /// asks for another pass, so its agent starts.
    pub fn watch_pull_requests(&self) {
        let Ok(board) = self
            .inner
            .api
            .query(&nowhere(), Query::ListAll { waiting: false })
            .and_then(ProjectBoardListView::try_from)
        else {
            return;
        };
        for project in board.projects {
            let watched: Vec<TaskView> = (project.tasks.into_iter())
                .filter(|task| {
                    Phase::parse(&task.phase).is_some_and(Phase::watches_pull_request)
                        && !task.agent_running
                })
                .collect();
            if watched.is_empty() {
                continue;
            }
            let selector = nowhere().named(&project.name);
            let Some(poll) = self.poll_of(&selector) else {
                continue;
            };
            for task in watched {
                let key = key(&project.name, &task.slug);
                if self.due(&key, poll) {
                    self.watch(&selector, &key, &task);
                }
            }
        }
    }

    /// The task views of a reply, each with the problem the scheduler
    /// recorded for it and the name of the log of its session at work: the
    /// replies of a task, of a project's tasks and of every project's.
    /// `project` names the project of the first two.
    pub fn with_problems(&self, project: &str, reply: Reply) -> Reply {
        match reply {
            Reply::Task(task) => Reply::Task(self.with_problem(project, task)),
            Reply::Tasks(list) => Reply::Tasks(TaskListView {
                tasks: (list.tasks.into_iter())
                    .map(|task| self.with_problem(project, task))
                    .collect(),
                ..list
            }),
            Reply::Board(board) => Reply::Board(ProjectBoardListView {
                projects: (board.projects.into_iter())
                    .map(|board| self.board_with_problems(board))
                    .collect(),
                ..board
            }),
            other => other,
        }
    }

    /// Asks for a pass over the queue, soon.
    pub fn wake(&self) {
        self.inner.wake.notify_one();
    }

    /// Returns once a pass was asked for.
    pub async fn woken(&self) {
        self.inner.wake.notified().await;
    }

    /// The log of the agent's session at work on a task, if the scheduler
    /// is running one.
    pub fn session_log(&self, key: &TaskKey) -> Option<PathBuf> {
        let state = self.state();
        state
            .runs
            .iter()
            .find(|run| run.key == *key)
            .and_then(|run| run.log.clone())
    }

    /// Readies a task for its cancel: no run starts for it until the
    /// `Halt` is dropped, its run starts no further agent, and the session
    /// at work on it is stopped. Returns once that session ended, or after
    /// `HALT_GRACE`.
    pub fn halt(&self, key: &TaskKey) -> Halt {
        self.mark_halted(key);
        let stopped = self.stop_session_of(key);
        if stopped {
            self.wait_for_session_end(key);
        }
        Halt::new(self.clone(), key.clone(), stopped)
    }

    /// Stops every agent at work and starts no other, for good. Returns
    /// once every run ended, or after `grace`, with the tasks whose run
    /// had not: the ones it leaves behind.
    pub fn stop(&self, grace: Duration) -> Vec<TaskKey> {
        self.state().stopping = true;
        self.wait_for_starts();
        self.inner.agents.stop();
        self.wait_idle(grace);
        self.state()
            .runs
            .iter()
            .map(|run| run.key.clone())
            .collect()
    }

    /// Waits until no task is being driven, at most `limit`; `false` if
    /// some still are.
    pub fn wait_idle(&self, limit: Duration) -> bool {
        let (state, _) = self
            .inner
            .moved
            .wait_timeout_while(self.state(), limit, |state| !state.runs.is_empty())
            .unwrap_or_else(|held| held.into_inner());
        state.runs.is_empty()
    }
}

impl Scheduler {
    fn state(&self) -> MutexGuard<'_, State> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(|held| held.into_inner())
    }

    /// Every task that waits on an agent and that none is running, here or
    /// in another process, the one whose last change is oldest first, each
    /// with the problem of its last run if it is still as that run left it,
    /// or else why its project is not ready.
    ///
    /// The tasks are read without the state's lock, so a run can fail
    /// meanwhile: only the problems recorded before the reading are
    /// checked against it. A later one stands whatever was read.
    fn queue(&self) -> Result<Vec<QueuedTaskView>, ApiError> {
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

    fn board_with_problems(&self, board: ProjectBoardView) -> ProjectBoardView {
        let name = board.name.clone();
        ProjectBoardView {
            tasks: (board.tasks.into_iter())
                .map(|task| self.with_problem(&name, task))
                .collect(),
            ..board
        }
    }

    /// The task with the problem of its last run, if it is still as that
    /// run left it, or else, for a task that waits on an agent none runs,
    /// why its project is not ready, as the last pass found it.
    fn with_problem(&self, project: &str, task: TaskView) -> TaskView {
        let mut state = self.state();
        let recorded = (state.problems.get_mut(&key(project, &task.slug))).and_then(|problem| {
            problem
                .holds(&task.updated_at)
                .then(|| problem.message.clone())
        });
        let problem = recorded.or_else(|| {
            (state.readiness.get(project))
                .filter(|_| task.waits_on == WaitingFor::Agent.as_str() && !task.agent_running)
                .and_then(|readiness| not_ready_message(project, readiness))
        });
        let current_log = state
            .runs
            .iter()
            .find(|run| run.key == key(project, &task.slug))
            .and_then(|run| run.log.as_ref())
            .and_then(|log| log.file_name())
            .map(|name| name.to_string_lossy().into_owned());
        drop(state);
        TaskView {
            problem,
            current_log,
            ..task
        }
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

    /// Says on the error stream that the tasks cannot be read, once per
    /// reason, and that they can again: a scheduler that starts nothing
    /// must not be silent about it.
    fn note_unreadable(&self, failure: Option<&ApiError>) {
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

    fn ensure_project(&self, name: &str) -> Result<(), ApiError> {
        self.inner.api.open(&nowhere().named(name)).map(|_| ())
    }

    /// Saves the pauses before they take effect, so the scheduler is never
    /// paused for something a restart would forget.
    fn change_pauses(&self, change: impl FnOnce(Pauses) -> Pauses) -> Result<(), ApiError> {
        let mut state = self.state();
        let pauses = change(state.pauses.clone());
        self.inner.pauses.save(&pauses)?;
        state.pauses = pauses;
        Ok(())
    }

    /// Starts no agent from the queue until the usage limit resets. Saved like the
    /// pauses; a wait that cannot be saved still holds, said on the error stream.
    fn wait_for_usage_limit(&self, resets_at: Option<DateTime<Utc>>) {
        let mut state = self.state();
        let pauses = (state.pauses.clone()).waiting_for_usage_limit(resets_at, self.now());
        if let Err(error) = self.inner.pauses.save(&pauses) {
            eprintln!("factory server: could not save the usage limit wait: {error:#}");
        }
        state.pauses = pauses;
    }

    fn now(&self) -> DateTime<Utc> {
        self.inner.clock.now()
    }

    /// Reads the end of each log and keeps the last usage one says.
    fn note_claude_usage(&self, logs: &[PathBuf]) {
        let said = (logs.iter())
            .filter_map(|log| text_files::tail(log, CLAUDE_USAGE_TAIL_BYTES).ok())
            .filter_map(|tail| ClaudeUsage::from_log_tail(&tail))
            .next_back();
        let Some(said) = said else {
            return;
        };
        let mut state = self.state();
        let kept = state.claude_usage.map_or(said, |old| old.updated_by(said));
        if state.claude_usage == Some(kept) {
            return;
        }
        state.claude_usage = Some(kept);
        if let Err(error) = self.inner.usages.save(&kept) {
            eprintln!("factory server: could not save the Claude usage: {error:#}");
        }
    }

    /// The usage kept, also past a window's reset: the board says so.
    fn claude_usage(&self) -> Option<ClaudeUsageView> {
        self.state().claude_usage.map(ClaudeUsageView::from)
    }

    fn forget_problems(&self, project: Option<&str>) {
        self.state()
            .problems
            .retain(|task, _| project.is_some_and(|project| task.project != project));
    }

    /// Waits for every run that was allowed to start an agent to say it
    /// did, or to end.
    fn wait_for_starts(&self) {
        let starting = |state: &mut State| state.runs.iter().any(|run| run.starting);
        let _ = self
            .inner
            .moved
            .wait_timeout_while(self.state(), STARTING_GRACE, starting);
    }

    fn mark_halted(&self, key: &TaskKey) {
        let mut state = self.state();
        state.halted.insert(key.clone());
        if let Some(run) = state.run_mut(key) {
            run.halted = true;
        }
    }

    /// The task's cancel answered: runs may start for it again.
    fn let_go(&self, key: &TaskKey) {
        self.state().halted.remove(key);
        self.wake();
    }

    /// Stops the session at work on the task, once a run that was allowed
    /// to start one said it did. Says whether there was one to stop.
    fn stop_session_of(&self, key: &TaskKey) -> bool {
        let starting = |state: &mut State| state.run(key).is_some_and(|run| run.starting);
        let (state, _) = self
            .inner
            .moved
            .wait_timeout_while(self.state(), STARTING_GRACE, starting)
            .unwrap_or_else(|held| held.into_inner());
        let log = state.run(key).and_then(|run| run.log.clone());
        drop(state);
        log.inspect(|log| self.inner.agents.stop_session(log))
            .is_some()
    }

    /// Waits until no session is at work on the task, at most `HALT_GRACE`.
    fn wait_for_session_end(&self, key: &TaskKey) {
        let at_work = |state: &mut State| state.run(key).is_some_and(|run| run.log.is_some());
        let _ = self
            .inner
            .moved
            .wait_timeout_while(self.state(), HALT_GRACE, at_work);
    }

    /// Takes a place among the runs for a task of the queue, if the
    /// scheduler may start it now.
    fn admit(&self, key: &TaskKey) -> Admission {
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
    fn reserve(&self, key: &TaskKey, slug: &TaskSlug) -> Result<(), ApiError> {
        let mut state = self.state();
        if state.stopping {
            return Err(ApiError::new(SERVER_STOPPING, STOPPING));
        }
        if state.has_run(key) || state.halted.contains(key) {
            return Err(TaskError::AlreadyRunning(slug.clone()).into());
        }
        state.runs.push(Run::new(key, true));
        self.forget_place(&mut state, key);
        Ok(())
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

    /// Whether a run may go on with its task's phase: not once the
    /// server is stopping, not while its task is cancelled, and not for a
    /// paused project or while the usage limit holds unless the task was
    /// asked for by name. A run told yes that starts an agent
    /// (`starts_agent`: the phase is not one whose report waits to be acted
    /// on) says so at once, and `pause`, `stop` and `halt` wait for that.
    fn may_go_on(&self, key: &TaskKey, starts_agent: bool) -> bool {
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
    fn start_unattended(&self, starting: Starting) {
        if let Ok(slug) = TaskSlug::new(starting.key.task.clone()) {
            let (accepted, _) = mpsc::channel();
            self.spawn(starting, slug, accepted);
        } else {
            self.release(&starting.key);
        }
    }

    /// Starts a run whose place is taken and waits for its first word:
    /// that it holds the task and has what it needs, or why not.
    fn start(&self, starting: Starting, slug: TaskSlug) -> Result<(), ApiError> {
        let (accepted, acceptance) = mpsc::channel();
        self.spawn(starting, slug, accepted);
        acceptance
            .recv()
            .unwrap_or_else(|_| Err(ApiError::new(INTERNAL, "the run ended without a word")))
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

    /// A task another run holds has no problem, and neither has one whose
    /// agent was stopped with the server or for its cancel, nor one of a
    /// project that is not ready: its readiness says when it is started
    /// again. The task is read before the problem is recorded, so a reading
    /// of the tasks made after it finds the task as the run left it. Says
    /// whether a problem was recorded.
    fn remember_problem(&self, starting: &Starting, error: &ApiError) -> bool {
        let stopped = {
            let state = self.state();
            state.stopping || state.run(&starting.key).is_some_and(|run| run.halted)
        };
        if [ALREADY_RUNNING, PROJECT_NOT_READY].contains(&error.code.as_ref()) || stopped {
            return false;
        }
        self.record_problem(&starting.project, &starting.key, error.message.clone());
        true
    }

    /// Records `message` as the task's problem, with the task's
    /// `updated_at` as read now.
    fn record_problem(&self, project: &ProjectSelector, key: &TaskKey, message: String) {
        let status = Query::Status {
            task: key.task.clone(),
        };
        let updated_at = match self.inner.api.query(project, status) {
            Ok(reply) => TaskView::try_from(reply).ok().map(|task| task.updated_at),
            Err(_) => None,
        };
        let mut state = self.state();
        state.recorded += 1;
        let problem = Problem {
            recorded: state.recorded,
            updated_at,
            message,
        };
        state.problems.insert(key.clone(), problem);
    }

    fn forget_problem(&self, key: &TaskKey) {
        self.state().problems.remove(key);
    }

    /// How long a project's pull requests are left between two watches;
    /// None if its config cannot be read.
    fn poll_of(&self, project: &ProjectSelector) -> Option<chrono::Duration> {
        let config = self.inner.api.query(project, Query::Config).ok()?;
        let config = ConfigView::try_from(config).ok()?;
        Some(chrono::Duration::seconds(
            i64::try_from(config.poll_secs).unwrap_or(i64::MAX),
        ))
    }

    /// Whether a task's pull request is due for a watch, no run holding
    /// it; if it is, it counts as watched now.
    fn due(&self, key: &TaskKey, poll: chrono::Duration) -> bool {
        let now = self.now();
        let mut state = self.state();
        let due = !state.has_run(key)
            && !state.halted.contains(key)
            && (state.watched.get(key)).is_none_or(|last| now - *last >= poll);
        if due {
            state.watched.insert(key.clone(), now);
        }
        due
    }

    /// Watches a task's pull request and says what became of it: a
    /// failure is the task's problem, as a failed run's is.
    fn watch(&self, project: &ProjectSelector, key: &TaskKey, before: &TaskView) {
        let command = Command::Watch {
            task: key.task.clone(),
        };
        let watched = (self.inner.api.execute(project, command)).and_then(TaskView::try_from);
        match watched {
            Ok(task) => {
                self.forget_problem(key);
                // Waiting for approval moves no `updated_at`, but it hands
                // the task to a person.
                let unchanged = task.updated_at == before.updated_at
                    && task.phase == before.phase
                    && task.waits_on == before.waits_on
                    && task.pull_request_status == before.pull_request_status;
                if unchanged {
                    return;
                }
                self.publish(key, EventKind::Changed);
                self.publish_wait(key, task.waits_on == WaitingFor::Human.as_str());
                if task.waits_on == WaitingFor::Agent.as_str() {
                    self.wake();
                }
            }
            Err(error) => {
                self.record_problem(project, key, error.message);
                self.publish(key, EventKind::Changed);
            }
        }
    }

    /// Notes the log of the session that started for a task: the run is
    /// no longer about to start an agent, it did.
    fn session_started(&self, key: &TaskKey, log: PathBuf) {
        self.set_session(key, Some(log));
        self.inner.moved.notify_all();
    }

    /// Whether a session was at work on the task; it no longer is. The
    /// usage its log last said is kept.
    fn session_ended(&self, key: &TaskKey) -> bool {
        let log = self.set_session(key, None);
        if let Some(log) = &log {
            self.note_claude_usage(std::slice::from_ref(log));
        }
        self.inner.moved.notify_all();
        log.is_some()
    }

    fn set_session(&self, key: &TaskKey, log: Option<PathBuf>) -> Option<PathBuf> {
        let mut state = self.state();
        let run = state.runs.iter_mut().find(|run| run.key == *key)?;
        run.starting = false;
        std::mem::replace(&mut run.log, log)
    }

    fn publish(&self, key: &TaskKey, kind: EventKind) {
        self.inner.events.publish(Event {
            project: key.project.clone(),
            task: Some(key.task.clone()),
            kind,
        });
    }

    /// Says whether the task waits on a human after a phase of its run:
    /// `waits-on-human` if it does and nothing said so yet.
    fn publish_wait(&self, key: &TaskKey, on_human: bool) {
        let events = &self.inner.events;
        if on_human {
            events.publish_wait_on_human(&key.project, &key.task);
        } else {
            events.wait_on_human_ended(&key.project, &key.task);
        }
    }
}

/// A task's place among the runs, given back when the run ends, also if it
/// panics.
struct Place<'a> {
    scheduler: &'a Scheduler,
    key: &'a TaskKey,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.scheduler.release(self.key);
    }
}

impl State {
    fn has_run(&self, key: &TaskKey) -> bool {
        self.run(key).is_some()
    }

    fn run(&self, key: &TaskKey) -> Option<&Run> {
        self.runs.iter().find(|run| run.key == *key)
    }

    fn run_mut(&mut self, key: &TaskKey) -> Option<&mut Run> {
        self.runs.iter_mut().find(|run| run.key == *key)
    }
}

impl Run {
    fn new(key: &TaskKey, requested: bool) -> Self {
        Self {
            key: key.clone(),
            requested,
            starting: false,
            log: None,
            halted: false,
        }
    }
}

impl Starting {
    /// The run of a task picked from the queue.
    fn queued(queued: QueuedTaskView) -> Self {
        Self {
            project: nowhere().named(&queued.project),
            key: key(&queued.project, &queued.task),
            requested: false,
        }
    }
}

impl Problem {
    /// Whether the task, last changed at `updated_at`, is as the failed
    /// run left it. A problem that does not know how the run left the task
    /// takes it as it is read now, the first time.
    fn holds(&mut self, updated_at: &str) -> bool {
        let failed_at = self
            .updated_at
            .get_or_insert_with(|| updated_at.to_string());
        failed_at == updated_at
    }
}

impl From<&Run> for RunningTaskView {
    fn from(run: &Run) -> Self {
        Self {
            project: run.key.project.clone(),
            task: run.key.task.clone(),
            log: run
                .log
                .as_ref()
                .and_then(|log| log.file_name())
                .map(|name| name.to_string_lossy().into_owned()),
        }
    }
}

fn key(project: &str, task: &str) -> TaskKey {
    TaskKey {
        project: project.to_string(),
        task: task.to_string(),
    }
}

/// The selector of a caller that works in no directory: it names its
/// project, or asks about all of them.
fn nowhere() -> ProjectSelector {
    ProjectSelector::directory(PathBuf::new())
}

/// Why nothing starts in a project that is not ready, as a run would be
/// refused: `None` for a ready one.
fn not_ready_message(project: &str, readiness: &ReadinessView) -> Option<String> {
    (!readiness.ready).then(|| {
        TaskError::ProjectNotReady {
            project: project.to_string(),
            missing: readiness.missing.join("; "),
        }
        .to_string()
    })
}

/// The refusal of a move of a task the queue does not hold.
fn not_in_queue(key: &TaskKey) -> ApiError {
    ApiError::new(
        NOT_FOUND,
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
