use std::fmt;
use std::path::PathBuf;

use serde::Serialize;

use super::log_view::LogView;
use crate::domain::task_log::followed_log::FollowedLog;

/// The log of a task to follow: the file a session at work is still
/// writing, or a log whose session ended, with all it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FollowedLogView {
    Live { log: PathBuf },
    Ended(LogView),
}

impl From<FollowedLog> for FollowedLogView {
    fn from(followed: FollowedLog) -> Self {
        match followed {
            FollowedLog::Live { log } => Self::Live { log },
            FollowedLog::Ended { log, content } => Self::Ended(LogView {
                name: log.name,
                content,
            }),
        }
    }
}

impl fmt::Display for FollowedLogView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Live { log } => writeln!(f, "{}", log.display()),
            Self::Ended(log) => fmt::Display::fmt(log, f),
        }
    }
}
