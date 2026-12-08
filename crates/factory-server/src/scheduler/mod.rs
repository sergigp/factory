//! The scheduler: starts an agent for every task that waits on one, a few
//! at a time, and for the task a `run` request names, at once. Each run is
//! `TaskRunner`, on a thread of its own, saying what it does as events.
//!
//! Everything that decides whether an agent starts is decided under one
//! lock, the state's: a place among the runs is taken there, and a run asks
//! there before each agent it starts. So once `pause` or `stop` answered,
//! no agent starts that was not already said to have started.

mod claude_usage;
pub mod file_claude_usage_repository;
pub mod file_pause_repository;
mod halt;
mod halting;
pub mod pauses;
mod pausing;
mod problems;
mod publishing;
mod pull_request_watch;
mod queue;
pub mod queue_order;
mod run;
mod run_events;
pub mod scheduler_agent_supervisor;
mod state;
mod task_key;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use chrono::SecondsFormat;
use factory_core::api::Api;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::task_log::session_log_location::SessionLogLocation;
use factory_core::infrastructure::shared::agent_host::AgentHost;
use factory_core::infrastructure::shared::clock::Clock;
use factory_core::views::project_board_view::ProjectBoardListView;
use factory_core::views::scheduler_view::{RunningTaskView, SchedulerView};
use factory_core::views::task_view::{TaskListView, TaskView};
use tokio::sync::Notify;

use crate::events::{EventBus, EventKind};
use file_claude_usage_repository::ClaudeUsageRepository;
use file_pause_repository::PauseRepository;
pub use halt::Halt;
#[cfg(test)]
use problems::Problem;
use queue::{Admission, not_in_queue};
use queue_order::QueueOrder;
use run::Starting;
use state::State;
pub use task_key::TaskKey;
use task_key::{key, nowhere};

/// How long `pause` and `stop` wait, at most, for the runs that were
/// already allowed to start an agent to say they did. Such a run is asked
/// with its task in hand and only has the start to write down, so the wait
/// is over at once unless the disk is.
const STARTING_GRACE: Duration = Duration::from_secs(5);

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
        let logs: Vec<(TaskKey, SessionLogLocation)> = (self.state().runs.iter())
            .filter_map(|run| run.log.clone().map(|log| (run.key.clone(), log)))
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
            .and_then(|run| run.log.as_ref().map(|log| log.path.clone()))
    }

    /// Readies a task for its cancel: no run starts for it until the
    /// `Halt` is dropped, its run starts no further agent, and the session
    /// at work on it is stopped. Returns once that session ended, or after
    /// `HALT_GRACE`.
    pub fn halt(&self, key: &TaskKey) -> Halt {
        self.mark_halted(key);
        let stopped = self.stop_session_of(key);
        if stopped.is_some() {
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
