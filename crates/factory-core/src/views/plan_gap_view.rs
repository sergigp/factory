use serde::{Deserialize, Serialize};

use crate::domain::task::plan_gap::PlanGap;

/// Where a plan gap sent a task back from, and the agent's reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanGapView {
    pub from: String,
    pub reason: Option<String>,
}

impl From<PlanGap> for PlanGapView {
    fn from(gap: PlanGap) -> Self {
        Self {
            from: gap.from.to_string(),
            reason: gap.reason,
        }
    }
}
