use serde::{Deserialize, Serialize};

/// What the agent sessions of one phase spent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseUsage {
    pub cost_micros: u64,
    pub seconds: u64,
}
