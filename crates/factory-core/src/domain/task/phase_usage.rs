use serde::{Deserialize, Serialize};

/// What the agent sessions of one phase spent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseUsage {
    pub cost_micros: u64,
    pub seconds: u64,
}

impl PhaseUsage {
    pub fn plus(self, other: PhaseUsage) -> Self {
        Self {
            cost_micros: self.cost_micros + other.cost_micros,
            seconds: self.seconds + other.seconds,
        }
    }
}
