use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::MutexGuard;

use chrono::{DateTime, Utc};
use factory_core::domain::agent::claude_usage::ClaudeUsage;
use factory_core::views::readiness_view::ReadinessView;
use factory_core::views::scheduler_view::RunningTaskView;

use super::pauses::Pauses;
use super::problems::Problem;
use super::{Scheduler, TaskKey};

/// A task the scheduler is driving.
pub(super) struct Run {
    pub(super) key: TaskKey,
    /// Asked for by name, and not picked from the queue: it is driven
    /// whatever the scheduler is paused for.
    pub(super) requested: bool,
    /// Allowed to start an agent, which it has not said it started yet.
    pub(super) starting: bool,
    /// The log of the agent's session at work, while there is one.
    pub(super) log: Option<PathBuf>,
    /// Its task is being cancelled: it starts no further agent and its
    /// failure is no problem.
    pub(super) halted: bool,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) pauses: Pauses,
    pub(super) runs: Vec<Run>,
    pub(super) problems: HashMap<TaskKey, Problem>,
    /// How many problems were ever recorded.
    pub(super) recorded: u64,
    /// Set once, when the server stops: no agent starts any more.
    pub(super) stopping: bool,
    /// Why the tasks could not be read the last time, if they could not.
    pub(super) unreadable: Option<String>,
    /// Each project's readiness as the last pass found it.
    pub(super) readiness: HashMap<String, ReadinessView>,
    /// The tasks being cancelled: no run starts for them.
    pub(super) halted: HashSet<TaskKey>,
    /// The usage the agents' logs last said.
    pub(super) claude_usage: Option<ClaudeUsage>,
    /// When each task's pull request was last watched by this server.
    pub(super) watched: HashMap<TaskKey, DateTime<Utc>>,
}

impl Scheduler {
    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(|held| held.into_inner())
    }
}

impl State {
    pub(super) fn has_run(&self, key: &TaskKey) -> bool {
        self.run(key).is_some()
    }

    pub(super) fn run(&self, key: &TaskKey) -> Option<&Run> {
        self.runs.iter().find(|run| run.key == *key)
    }

    pub(super) fn run_mut(&mut self, key: &TaskKey) -> Option<&mut Run> {
        self.runs.iter_mut().find(|run| run.key == *key)
    }
}

impl Run {
    pub(super) fn new(key: &TaskKey, requested: bool) -> Self {
        Self {
            key: key.clone(),
            requested,
            starting: false,
            log: None,
            halted: false,
        }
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
