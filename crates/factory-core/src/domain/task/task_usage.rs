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
        self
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
