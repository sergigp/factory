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
