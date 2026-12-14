use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// Where a finding stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FindingStatus {
    /// The agent fixed it and committed the fix.
    Fixed,
    /// A human must choose between fixing it and leaving it.
    NeedsDecision,
    /// The plan is wrong, so the task goes back to planning.
    PlanGap,
    /// Recorded and not fixed: by the playbook's rules, or by a human's decision.
    Left,
    /// A human decided to fix it and the agent has not done it yet.
    ToFix,
    /// A human decided to amend the plan and the agent has not done it yet.
    ToAmend,
}

impl FindingStatus {
    pub const ALL: [FindingStatus; 6] = [
        FindingStatus::Fixed,
        FindingStatus::NeedsDecision,
        FindingStatus::PlanGap,
        FindingStatus::Left,
        FindingStatus::ToFix,
        FindingStatus::ToAmend,
    ];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown status '{value}'; expected one of: {}",
                    Self::ALL.map(FindingStatus::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            FindingStatus::Fixed => "fixed",
            FindingStatus::NeedsDecision => "needs-decision",
            FindingStatus::PlanGap => "plan-gap",
            FindingStatus::Left => "left",
            FindingStatus::ToFix => "to-fix",
            FindingStatus::ToAmend => "to-amend",
        }
    }

    /// Whether verification cannot end as done while a finding stands
    /// here. A plan gap is open too: it ends the phase as a plan gap, and
    /// stays open until a later round finds the plan closes it.
    pub fn is_open(self) -> bool {
        matches!(
            self,
            FindingStatus::NeedsDecision
                | FindingStatus::ToFix
                | FindingStatus::ToAmend
                | FindingStatus::PlanGap
        )
    }
}

impl fmt::Display for FindingStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_status() {
        let parsed: Vec<Result<FindingStatus, ValidationError>> = [
            "fixed",
            "needs-decision",
            "plan-gap",
            "left",
            "to-fix",
            "to-amend",
        ]
        .into_iter()
        .map(FindingStatus::parse)
        .collect();

        assert_eq!(
            parsed,
            vec![
                Ok(FindingStatus::Fixed),
                Ok(FindingStatus::NeedsDecision),
                Ok(FindingStatus::PlanGap),
                Ok(FindingStatus::Left),
                Ok(FindingStatus::ToFix),
                Ok(FindingStatus::ToAmend)
            ]
        );
    }

    #[test]
    fn it_should_fail_if_status_is_unknown() {
        assert_eq!(
            FindingStatus::parse("Unknown"),
            Err(ValidationError(
                "unknown status 'Unknown'; expected one of: fixed, needs-decision, plan-gap, left, to-fix, to-amend".to_string()
            ))
        );
    }
}
