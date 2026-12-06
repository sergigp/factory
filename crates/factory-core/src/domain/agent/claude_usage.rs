use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::usage_window::UsageWindow;

/// Claude's usage windows, as the last `rate_limit_event` read said them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeUsage {
    /// The event's `written_at`.
    pub as_of: Option<DateTime<Utc>>,
    pub five_hour: Option<UsageWindow>,
    pub seven_day: Option<UsageWindow>,
}

impl ClaudeUsage {
    /// From the last line of `tail` with `type` `rate_limit_event` and a
    /// `rate_limit_info.unifiedWindows` holding a `five_hour` or a
    /// `seven_day` window with `utilization` and `resetsAt`; lines that are
    /// not JSON (one cut short) are skipped.
    pub fn from_log_tail(tail: &str) -> Option<Self> {
        tail.lines().rev().find_map(Self::from_line)
    }

    /// `newer`'s `as_of` and each window it has; this one's where it has none.
    pub fn updated_by(self, newer: ClaudeUsage) -> Self {
        Self {
            as_of: newer.as_of,
            five_hour: newer.five_hour.or(self.five_hour),
            seven_day: newer.seven_day.or(self.seven_day),
        }
    }

    fn from_line(line: &str) -> Option<Self> {
        let line: serde_json::Value = serde_json::from_str(line).ok()?;
        if line["type"] != "rate_limit_event" {
            return None;
        }
        let windows = &line["rate_limit_info"]["unifiedWindows"];
        let five_hour = UsageWindow::from_json(&windows["five_hour"]);
        let seven_day = UsageWindow::from_json(&windows["seven_day"]);
        if five_hour.is_none() && seven_day.is_none() {
            return None;
        }
        let as_of = line["written_at"]
            .as_str()
            .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
            .map(|at| at.with_timezone(&Utc));
        Some(Self {
            as_of,
            five_hour,
            seven_day,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::agent::window_status::WindowStatus;

    #[test]
    fn it_should_read_both_windows_of_the_last_rate_limit_event() {
        let tail = [
            event(0.42, 0.1, "allowed"),
            event(0.645, 0.45, "allowed_warning"),
        ]
        .join("\n");

        let usage = ClaudeUsage::from_log_tail(&tail);

        assert_eq!(
            usage,
            Some(ClaudeUsage {
                as_of: Some(at("2026-12-06T13:56:44.015Z")),
                five_hour: Some(UsageWindow {
                    percent: 65,
                    resets_at: at("2026-12-04T19:30:00Z"),
                    status: WindowStatus::AllowedWarning,
                }),
                seven_day: Some(UsageWindow {
                    percent: 45,
                    resets_at: at("2026-12-09T21:00:00Z"),
                    status: WindowStatus::AllowedWarning,
                }),
            })
        );
    }

    #[test]
    fn it_should_read_the_written_at_as_the_reading_time() {
        let usage = ClaudeUsage::from_log_tail(&event(0.5, 0.5, "allowed")).unwrap();
        let without =
            event(0.5, 0.5, "allowed").replace(r#","written_at":"2026-12-06T13:56:44.015Z""#, "");

        assert_eq!(
            (
                usage.as_of,
                ClaudeUsage::from_log_tail(&without).unwrap().as_of
            ),
            (Some(at("2026-12-06T13:56:44.015Z")), None)
        );
    }

    #[test]
    fn it_should_read_an_unknown_status_as_allowed() {
        let usage = ClaudeUsage::from_log_tail(&event(0.5, 0.5, "something_new")).unwrap();

        assert_eq!(
            usage.five_hour.map(|window| window.status),
            Some(WindowStatus::Allowed)
        );
    }

    #[test]
    fn it_should_read_no_usage_without_any_window() {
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
        let tail = format!(
            "{}\n{}\n",
            &event(0.3, 0.3, "allowed")[40..],
            event(0.64, 0.2, "allowed")
        );

        let percent = ClaudeUsage::from_log_tail(&tail)
            .and_then(|usage| usage.five_hour)
            .map(|window| window.percent);

        assert_eq!(percent, Some(64));
    }

    #[test]
    fn it_should_keep_a_window_the_newer_reading_lacks() {
        let both = ClaudeUsage::from_log_tail(&event(0.4, 0.5, "allowed")).unwrap();
        let newer = ClaudeUsage {
            as_of: Some(at("2026-12-06T15:00:00Z")),
            seven_day: None,
            ..ClaudeUsage::from_log_tail(&event(0.7, 0.9, "allowed")).unwrap()
        };

        let kept = both.updated_by(newer);

        assert_eq!(
            (
                kept.as_of,
                kept.five_hour.map(|window| window.percent),
                kept.seven_day.map(|window| window.percent)
            ),
            (Some(at("2026-12-06T15:00:00Z")), Some(70), Some(50))
        );
    }

    fn event(five_hour: f64, seven_day: f64, status: &str) -> String {
        format!(
            r#"{{"type":"rate_limit_event","rate_limit_info":{{"status":"allowed","resetsAt":1796412600,"unifiedWindows":{{"five_hour":{{"utilization":{five_hour},"resetsAt":1796412600,"status":"{status}"}},"seven_day":{{"utilization":{seven_day},"resetsAt":1796850000,"status":"{status}"}}}}}},"written_at":"2026-12-06T13:56:44.015Z"}}"#
        )
    }

    fn at(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&Utc)
    }
}
