use chrono::SecondsFormat;
use serde::{Deserialize, Serialize};

use crate::domain::agent::claude_usage::ClaudeUsage;

/// Claude's five-hour usage, as the agents' logs last said it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeUsageView {
    pub percent: u32,
    /// RFC 3339 UTC with `Z`.
    pub resets_at: String,
}

impl From<ClaudeUsage> for ClaudeUsageView {
    fn from(usage: ClaudeUsage) -> Self {
        Self {
            percent: usage.percent,
            resets_at: usage.resets_at.to_rfc3339_opts(SecondsFormat::Secs, true),
        }
    }
}
