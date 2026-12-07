use super::session_start::SessionStart;
use super::task_log_entry::TaskLogEntry;
use super::timeline_entry::TimelineEntry;
use crate::domain::task::history_entry::HistoryEntry;

/// What happened to a task and what the factory did with it, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline(pub Vec<TimelineEntry>);

impl Timeline {
    /// Oldest first, factory log before history on a tie; `agent started`
    /// dropped.
    pub fn merge(
        history: Vec<HistoryEntry>,
        log: Vec<TaskLogEntry>,
        sessions: Vec<SessionStart>,
    ) -> Self {
        let sessions = TimelineEntry::sessions(sessions, &history, &log);
        let history = history
            .into_iter()
            .filter(|entry| !entry.is_agent_start())
            .map(TimelineEntry::History);
        let mut entries: Vec<TimelineEntry> = sessions
            .into_iter()
            .chain(log.into_iter().filter_map(TimelineEntry::logged))
            .chain(history)
            .collect();
        entries.sort_by_key(TimelineEntry::at);
        Self(entries)
    }
}
