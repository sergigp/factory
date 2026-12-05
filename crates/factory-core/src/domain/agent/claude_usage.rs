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
        self.resets_at > now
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_read_the_five_hour_usage_of_the_last_rate_limit_event() {
        let tail = [usage_event(0.42), usage_event(0.645)].join("\n");

        let usage = ClaudeUsage::from_log_tail(&tail);

        assert_eq!(
            usage,
            Some(ClaudeUsage {
                percent: 65,
                resets_at: resets_at(),
            })
        );
    }

    #[test]
    fn it_should_read_no_usage_without_a_five_hour_window() {
        let tail = [
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1796412600,"rateLimitType":"five_hour"}}"#,
            r#"{"type":"assistant","message":{"content":[]}}"#,
            r#"{"type":"result","unifiedWindows":{"five_hour":{"utilization":0.5,"resetsAt":1796412600}}}"#,
        ]
        .join("\n");

        assert_eq!(ClaudeUsage::from_log_tail(&tail), None);
    }

    #[test]
    fn it_should_skip_a_line_cut_short() {
        let event = usage_event(0.64);
        let tail = format!("{}\n{event}\n", &usage_event(0.3)[40..]);

        assert_eq!(
            ClaudeUsage::from_log_tail(&tail),
            Some(ClaudeUsage {
                percent: 64,
                resets_at: resets_at(),
            })
        );
    }

    fn usage_event(utilization: f64) -> String {
        format!(
            r#"{{"type":"rate_limit_event","rate_limit_info":{{"status":"allowed","resetsAt":1796412600,"unifiedWindows":{{"five_hour":{{"utilization":{utilization},"resetsAt":1796412600,"status":"allowed"}}}}}}}}"#
        )
    }

    fn resets_at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }
}
