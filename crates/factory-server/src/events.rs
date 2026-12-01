use std::fmt;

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
}

impl EventKind {
    /// The kind as events carry it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::WaitsOnHuman => "waits-on-human",
            Self::AgentStarted => "agent-started",
            Self::AgentFinished => "agent-finished",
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
}

impl EventBus {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            sender: broadcast::channel(BACKLOG).0,
        }
    }

    pub fn publish(&self, event: Event) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.sender.subscribe()
    }
}
