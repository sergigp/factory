use std::fmt;

use serde::{Deserialize, Serialize};

/// What the agent of the task's current phase is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstructionsView {
    pub instructions: String,
}

impl fmt::Display for InstructionsView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.instructions.trim_end())
    }
}
