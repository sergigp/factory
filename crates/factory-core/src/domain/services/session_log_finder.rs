use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::agent::claude_usage::ClaudeUsage;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_log::SessionLog;
use crate::infrastructure::repositories::claude_session_log_repository::SessionLogRepository;

pub struct SessionLogFinder {
    finder: TaskFinder,
    session_logs: Arc<dyn SessionLogRepository>,
}

impl SessionLogFinder {
    pub fn new(finder: TaskFinder, session_logs: Arc<dyn SessionLogRepository>) -> Self {
        Self {
            finder,
            session_logs,
        }
    }
}

pub trait SessionLogFinderApi: Send + Sync {
    /// The files in the task's agent logs, by name. Fails with `NotFound`
    /// if the task does not exist.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<SessionLog>, TaskError>;
    /// A log the task lists, with its content; `LogNotFound` for any other
    /// name. Only a name the task lists is read, so no other file of the
    /// task's folder, nor any outside it, can be asked for.
    fn read(&self, slug: &TaskSlug, name: &str) -> Result<(SessionLog, String), TaskError>;
    /// Claude's usage windows as the task's session log named `name` last
    /// said them; None if it says nothing. Fails if the log cannot be read.
    fn find_claude_usage(
        &self,
        slug: &TaskSlug,
        name: &str,
    ) -> Result<Option<ClaudeUsage>, TaskError>;
}

impl SessionLogFinderApi for SessionLogFinder {
    fn list(&self, slug: &TaskSlug) -> Result<Vec<SessionLog>, TaskError> {
        self.finder.find(slug)?;
        Ok(self.session_logs.list_logs(slug)?)
    }

    fn read(&self, slug: &TaskSlug, name: &str) -> Result<(SessionLog, String), TaskError> {
        let log = self
            .list(slug)?
            .into_iter()
            .find(|log| log.name == name)
            .ok_or_else(|| TaskError::LogNotFound {
                slug: slug.clone(),
                name: name.to_string(),
            })?;
        let content = self.session_logs.content(slug, &log)?;
        Ok((log, content))
    }

    fn find_claude_usage(
        &self,
        slug: &TaskSlug,
        name: &str,
    ) -> Result<Option<ClaudeUsage>, TaskError> {
        Ok(self.session_logs.find_claude_usage(slug, name)?)
    }
}
