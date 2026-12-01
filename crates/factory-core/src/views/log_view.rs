use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::task_slug::TaskSlug;

/// The log of one agent session, without its content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogSummaryView {
    /// The log's file name: when the session started and its phase.
    pub name: String,
    pub bytes: u64,
}

/// The logs of a task's agent sessions, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogListView {
    pub slug: String,
    pub logs: Vec<LogSummaryView>,
}

/// What one agent session printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogView {
    pub name: String,
    pub content: String,
}

impl LogListView {
    pub fn new(slug: &TaskSlug, logs: Vec<(String, u64)>) -> Self {
        Self {
            slug: slug.to_string(),
            logs: logs
                .into_iter()
                .map(|(name, bytes)| LogSummaryView { name, bytes })
                .collect(),
        }
    }
}

impl fmt::Display for LogListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.logs.is_empty() {
            return writeln!(f, "{}  no logs", self.slug);
        }
        self.logs
            .iter()
            .try_for_each(|log| writeln!(f, "{}  {} bytes", log.name, log.bytes))
    }
}

impl fmt::Display for LogView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.content)
    }
}
