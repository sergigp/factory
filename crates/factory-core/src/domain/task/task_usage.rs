use serde::{Deserialize, Serialize};

use super::phase::Phase;
use super::phase_usage::PhaseUsage;
use crate::domain::task_log::timeline::Timeline;
use crate::domain::task_log::timeline_entry::TimelineEntry;

/// What agents spent on a task, by the phase they worked in. Stored in
/// `task.json` as `usage`; every bucket defaults to zero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskUsage {
    pub planning: PhaseUsage,
    pub building: PhaseUsage,
    pub verification: PhaseUsage,
    pub publishing: PhaseUsage,
    pub review: PhaseUsage,
}

impl TaskUsage {
    /// One more session in `phase`'s bucket: revise counts as review;
    /// backlog, ready-to-build, merging, closed and cancelled add nothing.
    pub fn with_session(self, phase: Phase, cost_micros: u64, seconds: u64) -> Self {
        let session = PhaseUsage {
            cost_micros,
            seconds,
        };
        match phase {
            Phase::Planning => Self {
                planning: self.planning.plus(session),
                ..self
            },
            Phase::Building => Self {
                building: self.building.plus(session),
                ..self
            },
            Phase::Verification => Self {
                verification: self.verification.plus(session),
                ..self
            },
            Phase::Publishing => Self {
                publishing: self.publishing.plus(session),
                ..self
            },
            Phase::Review | Phase::Revise => Self {
                review: self.review.plus(session),
                ..self
            },
            Phase::Backlog
            | Phase::ReadyToBuild
            | Phase::Merging
            | Phase::Closed
            | Phase::Cancelled => self,
        }
    }

    /// Every session of the timeline: its usage's cost (none = 0) and its
    /// seconds (none = 0), in the phase its log's name says.
    pub fn from_timeline(timeline: &Timeline) -> Self {
        timeline
            .0
            .iter()
            .fold(Self::default(), |usage, entry| match entry {
                TimelineEntry::Session {
                    phase,
                    seconds,
                    usage: session,
                    ..
                } => usage.with_session(
                    *phase,
                    session.map_or(0, |session| session.cost_micros),
                    seconds.unwrap_or(0),
                ),
                TimelineEntry::History(_)
                | TimelineEntry::Gate { .. }
                | TimelineEntry::RunFailed { .. } => usage,
            })
    }

    /// Bucket by bucket.
    pub fn plus(self, other: &TaskUsage) -> Self {
        Self {
            planning: self.planning.plus(other.planning),
            building: self.building.plus(other.building),
            verification: self.verification.plus(other.verification),
            publishing: self.publishing.plus(other.publishing),
            review: self.review.plus(other.review),
        }
    }

    pub fn cost_micros(&self) -> u64 {
        self.total().cost_micros
    }

    pub fn seconds(&self) -> u64 {
        self.total().seconds
    }

    fn total(&self) -> PhaseUsage {
        [
            self.building,
            self.verification,
            self.publishing,
            self.review,
        ]
        .into_iter()
        .fold(self.planning, PhaseUsage::plus)
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;

    use super::*;
    use crate::domain::task_log::session_usage::SessionUsage;

    #[test]
    fn it_should_add_a_session_to_its_phase() {
        let usage = TaskUsage::default()
            .with_session(Phase::Planning, 10, 5)
            .with_session(Phase::Planning, 1, 2)
            .with_session(Phase::Building, 3, 4)
            .with_session(Phase::Verification, 5, 6)
            .with_session(Phase::Publishing, 7, 8)
            .with_session(Phase::Review, 9, 10);

        assert_eq!(
            usage,
            TaskUsage {
                planning: spent(11, 7),
                building: spent(3, 4),
                verification: spent(5, 6),
                publishing: spent(7, 8),
                review: spent(9, 10),
            }
        );
    }

    #[test]
    fn it_should_count_revise_as_review() {
        let usage = TaskUsage::default().with_session(Phase::Revise, 10, 5);

        assert_eq!(
            usage,
            TaskUsage {
                review: spent(10, 5),
                ..TaskUsage::default()
            }
        );
    }

    #[test]
    fn it_should_add_nothing_for_a_phase_without_agents() {
        let usage = [
            Phase::Backlog,
            Phase::ReadyToBuild,
            Phase::Merging,
            Phase::Closed,
            Phase::Cancelled,
        ]
        .into_iter()
        .fold(TaskUsage::default(), |usage, phase| {
            usage.with_session(phase, 10, 5)
        });

        assert_eq!(usage, TaskUsage::default());
    }

    #[test]
    fn it_should_sum_every_session_of_a_timeline() {
        let timeline = Timeline(vec![
            session(Phase::Planning, Some(10), Some(5)),
            session(Phase::Planning, None, Some(2)),
            session(Phase::Revise, Some(4), None),
        ]);

        assert_eq!(
            TaskUsage::from_timeline(&timeline),
            TaskUsage {
                planning: spent(10, 7),
                review: spent(4, 0),
                ..TaskUsage::default()
            }
        );
    }

    fn session(phase: Phase, cost_micros: Option<u64>, seconds: Option<u64>) -> TimelineEntry {
        TimelineEntry::Session {
            at: DateTime::UNIX_EPOCH,
            phase,
            log: "x.jsonl".to_string(),
            ended: None,
            seconds,
            outcome: None,
            usage: cost_micros.map(|cost_micros| SessionUsage {
                cost_micros,
                output_tokens: 0,
                cache_write_tokens: 0,
            }),
        }
    }

    fn spent(cost_micros: u64, seconds: u64) -> PhaseUsage {
        PhaseUsage {
            cost_micros,
            seconds,
        }
    }
}
