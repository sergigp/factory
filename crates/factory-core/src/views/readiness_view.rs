use serde::{Deserialize, Serialize};

use crate::domain::project::readiness::Readiness;

/// Whether a project can run tasks, and what it misses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadinessView {
    pub ready: bool,
    pub missing: Vec<String>,
}

impl From<Readiness> for ReadinessView {
    fn from(readiness: Readiness) -> Self {
        Self {
            ready: readiness.is_ready(),
            missing: readiness.missing().to_vec(),
        }
    }
}

impl ReadinessView {
    /// A project whose readiness could not be checked is not ready, with why.
    pub fn unknown(problem: &str) -> Self {
        Self {
            ready: false,
            missing: vec![format!("could not check readiness: {problem}")],
        }
    }
}
