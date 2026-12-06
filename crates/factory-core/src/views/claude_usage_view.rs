use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::agent::claude_usage::ClaudeUsage;
use crate::domain::agent::usage_window::UsageWindow;

/// Claude's usage windows, as the agents' logs last said them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeUsageView {
    /// RFC 3339 UTC with `Z`, whole seconds.
    pub as_of: Option<String>,
    pub five_hour: Option<UsageWindowView>,
    pub seven_day: Option<UsageWindowView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageWindowView {
    pub percent: u32,
    /// RFC 3339 UTC with `Z`.
    pub resets_at: String,
    /// allowed, allowed_warning or rejected.
    pub status: String,
}

fn rfc3339(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

impl From<UsageWindow> for UsageWindowView {
    fn from(window: UsageWindow) -> Self {
        Self {
            percent: window.percent,
            resets_at: rfc3339(window.resets_at),
            status: window.status.as_str().to_string(),
        }
    }
}

impl From<ClaudeUsage> for ClaudeUsageView {
    fn from(usage: ClaudeUsage) -> Self {
        Self {
            as_of: usage.as_of.map(rfc3339),
            five_hour: usage.five_hour.map(UsageWindowView::from),
            seven_day: usage.seven_day.map(UsageWindowView::from),
        }
    }
}
