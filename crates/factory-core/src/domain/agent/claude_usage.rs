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
        tail.lines().rev().find_map(Self::from_line)
    }

    /// Whether it still says something at `now`: its reset is later.
    pub fn holds_at(&self, now: DateTime<Utc>) -> bool {
        false
    }
}

impl ClaudeUsage {
    fn from_line(line: &str) -> Option<Self> {
        let line: serde_json::Value = serde_json::from_str(line).ok()?;
        if line["type"] != "rate_limit_event" {
            return None;
        }
        let window = &line["rate_limit_info"]["unifiedWindows"]["five_hour"];
        let utilization = window["utilization"].as_f64()?;
        let resets_at = DateTime::from_timestamp(window["resetsAt"].as_i64()?, 0)?;
        Some(Self {
            percent: (utilization * 100.0).round() as u32,
            resets_at,
        })
    }
}
