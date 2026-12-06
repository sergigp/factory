use chrono::{DateTime, Utc};

use super::task::Task;
use super::task_usage::TaskUsage;

/// Days the stats look back, today included.
pub const STATS_DAYS: i64 = 30;

/// What the tasks that ended in the last 30 days spent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArchiveStats {
    pub tasks_merged: usize,
    pub spent_micros: u64,
    pub median_seconds: Option<u64>,
    pub median_cost_micros: Option<u64>,
    pub by_phase: TaskUsage,
}

impl ArchiveStats {
    /// Tasks ended at or after `start_of_today` - 29 days; medians over
    /// all of them, the mean of the middle two on an even count (rounded
    /// down), None with none.
    pub fn of(tasks: &[Task], start_of_today: DateTime<Utc>) -> Self {
        Self::default()
    }
}
