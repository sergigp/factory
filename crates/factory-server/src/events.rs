use std::collections::HashSet;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

/// How many events a slow listener may fall behind before it loses the
/// oldest ones.
const BACKLOG: usize = 256;

/// Something that happened to a task, or to a project when `task` is
/// absent, sent to every listener of `GET /events`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub project: String,
    pub task: Option<String>,
    pub kind: EventKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EventKind {
    /// A command, or a move of the server's own while it drives the task,
    /// changed the task or the project.
    Changed,
    /// The task's next move became a human's.
    WaitsOnHuman,
    /// The server started an agent's session for the task's phase.
    AgentStarted,
    /// That session ended, however it did.
    AgentFinished,
    /// A run from the queue did not start or failed, and the task got a
    /// problem.
    RunFailed,
}

impl EventKind {
    /// The kind as events carry it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::WaitsOnHuman => "waits-on-human",
            Self::AgentStarted => "agent-started",
            Self::AgentFinished => "agent-finished",
            Self::RunFailed => "run-failed",
        }
    }
}

impl fmt::Display for EventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Carries every event to whoever listens. An event nobody listens to is
/// dropped: listeners ask the API for the state when they connect.
#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<Event>,
    /// The tasks, by project and slug, whose wait on a human was said.
    waiting: Arc<Mutex<HashSet<(String, String)>>>,
}

impl EventBus {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            sender: broadcast::channel(BACKLOG).0,
            waiting: Arc::default(),
        }
    }

    pub fn publish(&self, event: Event) {
        let _ = self.sender.send(event);
    }

    /// Says the task's next move became a human's: `waits-on-human`, once
    /// for each time it becomes so, however many say it. The command that
    /// left the task to a human and the run that then found it so both
    /// do, when an agent blocks its own task.
    pub fn publish_wait_on_human(&self, project: &str, task: &str) {
        let first_said = self.waiting().insert(key(project, task));
        if first_said {
            self.publish(Event {
                project: project.to_string(),
                task: Some(task.to_string()),
                kind: EventKind::WaitsOnHuman,
            });
        }
    }

    /// The task's next move is not a human's: the next time it becomes
    /// one is said again.
    pub fn wait_on_human_ended(&self, project: &str, task: &str) {
        self.waiting().remove(&key(project, task));
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.sender.subscribe()
    }

    fn waiting(&self) -> std::sync::MutexGuard<'_, HashSet<(String, String)>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn key(project: &str, task: &str) -> (String, String) {
    (project.to_string(), task.to_string())
}
