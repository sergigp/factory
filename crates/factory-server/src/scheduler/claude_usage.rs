use factory_core::domain::agent::claude_usage::ClaudeUsage;
use factory_core::domain::services::session_log_finder::SessionLogFinderApi;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::task_log::session_log_location::SessionLogLocation;
use factory_core::views::claude_usage_view::ClaudeUsageView;

use super::task_key::nowhere;
use super::{Scheduler, TaskKey};

impl Scheduler {
    /// Reads the end of each task's session log and keeps the last usage
    /// one says.
    pub(super) fn note_claude_usage(&self, logs: &[(TaskKey, SessionLogLocation)]) {
        let said = (logs.iter())
            .filter_map(|(key, log)| self.find_claude_usage(key, log))
            .next_back();
        let Some(said) = said else {
            return;
        };
        let mut state = self.state();
        let kept = state.claude_usage.map_or(said, |old| old.updated_by(said));
        if state.claude_usage == Some(kept) {
            return;
        }
        state.claude_usage = Some(kept);
        if let Err(error) = self.inner.usages.save(&kept) {
            eprintln!("factory server: could not save the Claude usage: {error:#}");
        }
    }

    /// The usage kept, also past a window's reset: the board says so.
    pub(super) fn claude_usage(&self) -> Option<ClaudeUsageView> {
        self.state().claude_usage.map(ClaudeUsageView::from)
    }

    /// What the task's session log says of Claude's usage; none if it
    /// says nothing or cannot be read.
    fn find_claude_usage(&self, key: &TaskKey, log: &SessionLogLocation) -> Option<ClaudeUsage> {
        let services = self.inner.api.open(&nowhere().named(&key.project)).ok()?;
        let slug = TaskSlug::new(key.task.clone()).ok()?;
        services
            .log_finder
            .find_claude_usage(&slug, &log.name)
            .ok()
            .flatten()
    }
}
