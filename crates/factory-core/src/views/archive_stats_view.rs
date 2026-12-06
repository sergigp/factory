use std::fmt;

use serde::{Deserialize, Serialize};

use super::micro_dollars::{self, dollars_text};
use crate::domain::task::archive_stats::ArchiveStats;
use crate::domain::task::task_usage::TaskUsage;

/// What the tasks that ended in the last 30 days spent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveStatsView {
    pub tasks_merged: usize,
    #[serde(with = "micro_dollars")]
    pub spent_usd: u64,
    pub median_agent_seconds: Option<u64>,
    /// Dollars, or null.
    #[serde(with = "micro_dollars::option")]
    pub median_cost_usd: Option<u64>,
    pub cost_by_phase: CostByPhaseView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostByPhaseView {
    #[serde(with = "micro_dollars")]
    pub planning: u64,
    #[serde(with = "micro_dollars")]
    pub building: u64,
    #[serde(with = "micro_dollars")]
    pub verification: u64,
    #[serde(with = "micro_dollars")]
    pub publishing: u64,
    #[serde(with = "micro_dollars")]
    pub review: u64,
}

impl From<ArchiveStats> for ArchiveStatsView {
    fn from(stats: ArchiveStats) -> Self {
        Self {
            tasks_merged: stats.tasks_merged,
            spent_usd: stats.spent_micros,
            median_agent_seconds: stats.median_seconds,
            median_cost_usd: stats.median_cost_micros,
            cost_by_phase: stats.by_phase.into(),
        }
    }
}

impl From<TaskUsage> for CostByPhaseView {
    fn from(usage: TaskUsage) -> Self {
        Self {
            planning: usage.planning.cost_micros,
            building: usage.building.cost_micros,
            verification: usage.verification.cost_micros,
            publishing: usage.publishing.cost_micros,
            review: usage.review.cost_micros,
        }
    }
}

/// One `key: value` line per field, dollars as "$31.20".
impl fmt::Display for ArchiveStatsView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let none = || "-".to_string();
        let by_phase = &self.cost_by_phase;
        writeln!(f, "tasks_merged: {}", self.tasks_merged)?;
        writeln!(f, "spent: {}", dollars_text(self.spent_usd))?;
        writeln!(
            f,
            "median_agent_seconds: {}",
            self.median_agent_seconds
                .map_or_else(none, |seconds| seconds.to_string())
        )?;
        writeln!(
            f,
            "median_cost: {}",
            self.median_cost_usd.map_or_else(none, dollars_text)
        )?;
        writeln!(f, "planning: {}", dollars_text(by_phase.planning))?;
        writeln!(f, "building: {}", dollars_text(by_phase.building))?;
        writeln!(f, "verification: {}", dollars_text(by_phase.verification))?;
        writeln!(f, "publishing: {}", dollars_text(by_phase.publishing))?;
        writeln!(f, "review: {}", dollars_text(by_phase.review))
    }
}
