use serde::{Deserialize, Serialize};

use super::outcome::Outcome;
use super::risk_report::RiskReport;

/// The outcome an agent reported for the current phase, waiting to be acted on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub outcome: Outcome,
    pub note: Option<String>,
    /// The pull request's risk, reported with `done` in publishing or revise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<RiskReport>,
}
