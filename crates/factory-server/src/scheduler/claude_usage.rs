use std::path::PathBuf;

use factory_core::infrastructure::repositories::claude_session_log_repository::find_claude_usage;
use factory_core::views::claude_usage_view::ClaudeUsageView;

use super::Scheduler;

impl Scheduler {
    /// Reads the end of each log and keeps the last usage one says.
    pub(super) fn note_claude_usage(&self, logs: &[PathBuf]) {
        let said = (logs.iter())
            .filter_map(|log| find_claude_usage(log).ok().flatten())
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
}
