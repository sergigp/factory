use std::path::PathBuf;

use super::session_log::SessionLog;

/// The log of a task a follower reads: one a session is still writing, or
/// one whose session ended, with all it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowedLog {
    Live { log: PathBuf },
    Ended { log: SessionLog, content: String },
}
