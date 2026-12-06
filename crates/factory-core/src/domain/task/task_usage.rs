use serde::{Deserialize, Serialize};

use super::phase::Phase;
use super::phase_usage::PhaseUsage;
use crate::domain::task_log::timeline::Timeline;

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
        Self::default()
    }

    /// Bucket by bucket.
    pub fn plus(self, other: &TaskUsage) -> Self {
        self
    }

    pub fn cost_micros(&self) -> u64 {
        0
    }

    pub fn seconds(&self) -> u64 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn spent(cost_micros: u64, seconds: u64) -> PhaseUsage {
        PhaseUsage {
            cost_micros,
            seconds,
        }
    }
}
