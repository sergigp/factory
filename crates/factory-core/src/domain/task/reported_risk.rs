use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::phase::Phase;
use super::risk_report::RiskReport;

/// A risk an agent reported, kept per round once the gate passed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportedRisk {
    pub at: DateTime<Utc>,
    pub phase: Phase,
    pub risk: RiskReport,
}
