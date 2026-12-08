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
    /// `newer`'s `as_of` and each window it has; this one's where it has none.
    pub fn updated_by(self, newer: ClaudeUsage) -> Self {
        Self {
            as_of: newer.as_of,
            five_hour: newer.five_hour.or(self.five_hour),
            seven_day: newer.seven_day.or(self.seven_day),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::agent::window_status::WindowStatus;

    #[test]
    fn it_should_keep_a_window_the_newer_reading_lacks() {
        let both = usage(40, 50);
        let newer = ClaudeUsage {
            as_of: Some(at("2026-12-06T15:00:00Z")),
            seven_day: None,
            ..usage(70, 90)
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

    fn usage(five_hour: u32, seven_day: u32) -> ClaudeUsage {
        ClaudeUsage {
            as_of: Some(at("2026-12-06T13:56:44.015Z")),
            five_hour: Some(window(five_hour, "2026-12-04T19:30:00Z")),
            seven_day: Some(window(seven_day, "2026-12-09T21:00:00Z")),
        }
    }

    fn window(percent: u32, resets_at: &str) -> UsageWindow {
        UsageWindow {
            percent,
            resets_at: at(resets_at),
            status: WindowStatus::Allowed,
        }
    }

    fn at(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&Utc)
    }
}
