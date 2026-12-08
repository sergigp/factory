use std::path::PathBuf;

/// Where a new session's log goes: the name the task's agent logs know it
/// by, and the file the agent's session writes everything it prints to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLogLocation {
    /// The log's file name: when the session started and its phase.
    pub name: String,
    pub path: PathBuf,
}
