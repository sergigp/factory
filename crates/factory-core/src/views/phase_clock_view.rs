use serde::{Deserialize, Serialize};

use crate::domain::task::phase_clock::PhaseClock;

/// How long a task has spent in its current phase while not blocked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseClockView {
    /// Whole seconds counted before `since`.
    pub seconds: u64,
    /// RFC 3339; null while the task is blocked.
    pub since: Option<String>,
}

impl From<PhaseClock> for PhaseClockView {
    fn from(clock: PhaseClock) -> Self {
        Self {
            seconds: clock.seconds,
            since: clock.since.map(|at| at.to_rfc3339()),
        }
    }
}
