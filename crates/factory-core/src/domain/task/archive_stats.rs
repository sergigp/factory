use chrono::{DateTime, Duration, Utc};

use super::ending::Ending;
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
        let since = start_of_today - Duration::days(STATS_DAYS - 1);
        let ended: Vec<(&Task, TaskUsage)> = tasks
            .iter()
            .filter(|task| task.ended_at().is_some_and(|at| at >= since))
            .map(|task| (task, task.usage.unwrap_or_default()))
            .collect();
        let by_phase = ended
            .iter()
            .fold(TaskUsage::default(), |sum, (_, usage)| sum.plus(usage));
        Self {
            tasks_merged: ended
                .iter()
                .filter(|(task, _)| task.ending() == Some(Ending::Merged))
                .count(),
            spent_micros: by_phase.cost_micros(),
            median_seconds: median(ended.iter().map(|(_, usage)| usage.seconds())),
            median_cost_micros: median(ended.iter().map(|(_, usage)| usage.cost_micros())),
            by_phase,
        }
    }
}

/// The middle value, or the mean of the two middle ones rounded down; None
/// of none.
fn median(values: impl Iterator<Item = u64>) -> Option<u64> {
    let mut sorted: Vec<u64> = values.collect();
    sorted.sort_unstable();
    let upper = *sorted.get(sorted.len() / 2)?;
    let lower = *sorted.get((sorted.len() - 1) / 2)?;
    Some((lower + upper) / 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::task::history_entry::HistoryEntry;
    use crate::domain::task::phase::Phase;
    use crate::test_support::{ended, now};

    #[test]
    fn it_should_keep_tasks_ended_in_the_last_30_days_only() {
        let start_of_today = now();
        let on_the_edge = ended("edge", Phase::Closed, "merged", 29);
        let a_second_before = ended("before", Phase::Closed, "merged", 29);
        let a_second_before = Task {
            history: a_second_before
                .history
                .into_iter()
                .map(|entry| HistoryEntry {
                    at: entry.at - Duration::seconds(1),
                    ..entry
                })
                .collect(),
            ..a_second_before
        };

        let stats = ArchiveStats::of(&[on_the_edge, a_second_before], start_of_today);

        assert_eq!(
            stats,
            ArchiveStats {
                tasks_merged: 1,
                spent_micros: 0,
                median_seconds: Some(0),
                median_cost_micros: Some(0),
                by_phase: TaskUsage::default(),
            }
        );
    }
}
