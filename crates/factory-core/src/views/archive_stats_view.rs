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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_print_one_line_per_field_with_dollars() {
        let view = ArchiveStatsView {
            median_agent_seconds: Some(754),
            median_cost_usd: Some(1_250_000),
            ..stats_view()
        };

        assert_eq!(
            view.to_string(),
            "tasks_merged: 7\n\
             spent: $31.20\n\
             median_agent_seconds: 754\n\
             median_cost: $1.25\n\
             planning: $2.00\n\
             building: $20.50\n\
             verification: $0.70\n\
             publishing: $3.00\n\
             review: $5.00\n"
        );
    }

    #[test]
    fn it_should_print_a_dash_for_each_median_if_no_task_ended() {
        let view = ArchiveStatsView {
            median_agent_seconds: None,
            median_cost_usd: None,
            ..stats_view()
        };

        assert_eq!(
            view.to_string(),
            "tasks_merged: 7\n\
             spent: $31.20\n\
             median_agent_seconds: -\n\
             median_cost: -\n\
             planning: $2.00\n\
             building: $20.50\n\
             verification: $0.70\n\
             publishing: $3.00\n\
             review: $5.00\n"
        );
    }

    fn stats_view() -> ArchiveStatsView {
        ArchiveStatsView {
            tasks_merged: 7,
            spent_usd: 31_200_000,
            median_agent_seconds: Some(60),
            median_cost_usd: Some(1_000_000),
            cost_by_phase: CostByPhaseView {
                planning: 2_000_000,
                building: 20_500_000,
                verification: 700_000,
                publishing: 3_000_000,
                review: 5_000_000,
            },
        }
    }
}
