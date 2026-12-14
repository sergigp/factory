use serde::{Deserialize, Serialize};

use crate::domain::gate::green_gate::GreenGate;

/// The last gate of a task that passed with its commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GreenGateView {
    pub commit: String,
    pub phase: String,
    pub at: String,
}

impl From<GreenGate> for GreenGateView {
    fn from(gate: GreenGate) -> Self {
        Self {
            commit: gate.commit,
            phase: gate.phase.to_string(),
            at: gate.at.to_rfc3339(),
        }
    }
}
