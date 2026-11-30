use serde::{Deserialize, Serialize};

use super::outcome::Outcome;

/// The outcome an agent reported for the current phase, waiting to be acted on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub outcome: Outcome,
    pub note: Option<String>,
}
