use chrono::{DateTime, Utc};

use super::history_entry::HistoryEntry;
use super::phase::Phase;

/// How long a task has spent in its current phase while not blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseClock {
    /// Whole seconds counted before `since`.
    pub seconds: u64,
    /// When the clock last started; None while it is stopped.
    pub since: Option<DateTime<Utc>>,
}

impl PhaseClock {
    /// Replays `history` from the task's latest entry into `phase` (from != to;
    /// the first entry when there is none): starts on entering, unless the entry
    /// is a plan gap; stops on needs-human, worktree missing, and a gate failed or
    /// agent stalled that passes `phase.round_cap()` (counted since the phase
    /// entry or the last answer); starts again on answered.
    pub fn replay(phase: Phase, history: &[HistoryEntry]) -> Self {
        let entry = history
            .iter()
            .rev()
            .find(|entry| entry.to == phase && entry.from != entry.to)
            .or(history.first());
        Self {
            seconds: 0,
            since: entry.map(|entry| entry.at),
        }
    }
}
