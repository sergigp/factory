use chrono::{DateTime, Utc};

/// Claude's five-hour usage, as the last `rate_limit_event` of a session log says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaudeUsage {
    /// `utilization` × 100, rounded.
    pub percent: u32,
    pub resets_at: DateTime<Utc>,
}

impl ClaudeUsage {
    /// From the last line of `tail` with `type` `rate_limit_event` and a
    /// `rate_limit_info.unifiedWindows.five_hour` holding `utilization` and
    /// `resetsAt`; lines that are not JSON (one cut short) are skipped.
    pub fn from_log_tail(tail: &str) -> Option<Self> {
        None
    }

    /// Whether it still says something at `now`: its reset is later.
    pub fn holds_at(&self, now: DateTime<Utc>) -> bool {
        false
    }
}
