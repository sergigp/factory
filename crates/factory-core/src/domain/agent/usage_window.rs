use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::window_status::WindowStatus;

/// One of Claude's usage windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageWindow {
    /// `utilization` × 100, rounded.
    pub percent: u32,
    pub resets_at: DateTime<Utc>,
    pub status: WindowStatus,
}

impl UsageWindow {
    /// From a `unifiedWindows` entry holding `utilization` and `resetsAt`.
    pub(super) fn from_json(window: &serde_json::Value) -> Option<Self> {
        let utilization = window["utilization"].as_f64()?;
        let resets_at = DateTime::from_timestamp(window["resetsAt"].as_i64()?, 0)?;
        Some(Self {
            percent: (utilization * 100.0).round() as u32,
            resets_at,
            status: WindowStatus::parse(window["status"].as_str()),
        })
    }
}
