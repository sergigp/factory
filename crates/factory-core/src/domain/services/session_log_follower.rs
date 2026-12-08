use std::sync::Arc;

use super::session_log_finder::{SessionLogFinder, SessionLogFinderApi};
use crate::domain::agent::session_at_work::SessionAtWork;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::followed_log::FollowedLog;
use crate::domain::task_log::session_log::SessionLog;
use crate::infrastructure::shared::agent_supervisor::AgentSupervisor;

pub struct SessionLogFollower {
    finder: SessionLogFinder,
    supervisor: Arc<dyn AgentSupervisor>,
    /// The name of the project whose tasks it follows, as the supervisor
    /// knows it.
    project: String,
}

impl SessionLogFollower {
    pub fn new(
        finder: SessionLogFinder,
        supervisor: Arc<dyn AgentSupervisor>,
        project: String,
    ) -> Self {
        Self {
            finder,
            supervisor,
            project,
        }
    }
}

pub trait SessionLogFollowerApi: Send + Sync {
    /// Which of the task's logs to follow: the one `name`d, or else the
    /// one of the session at work on it, or else the newest. The log of
    /// the session at work is followed live; any other is read whole, and
    /// only a log the task lists is. Fails with `NoLogToFollow` if none is
    /// named, none is at work and the task has none.
    fn follow(&self, slug: &TaskSlug, name: Option<String>) -> Result<FollowedLog, TaskError>;
}

impl SessionLogFollowerApi for SessionLogFollower {
    fn follow(&self, slug: &TaskSlug, name: Option<String>) -> Result<FollowedLog, TaskError> {
        let logs = SessionLog::in_session_order(self.finder.list(slug)?);
        let at_work = self.supervisor.find_session_at_work(&self.project, slug)?;
        let live_name = at_work.as_ref().and_then(log_name);
        let newest = logs.last().map(|log| log.name.clone());
        let name = (name.or_else(|| live_name.clone()).or(newest))
            .ok_or_else(|| TaskError::NoLogToFollow(slug.clone()))?;
        match at_work {
            Some(session) if live_name.as_deref() == Some(name.as_str()) => {
                Ok(FollowedLog::Live { log: session.log })
            }
            _ => self.ended(slug, &name),
        }
    }
}

impl SessionLogFollower {
    fn ended(&self, slug: &TaskSlug, name: &str) -> Result<FollowedLog, TaskError> {
        let (log, content) = self.finder.read(slug, name)?;
        Ok(FollowedLog::Ended { log, content })
    }
}

/// The file name of the session's log.
fn log_name(session: &SessionAtWork) -> Option<String> {
    let name = session.log.file_name()?;
    Some(name.to_string_lossy().into_owned())
}
