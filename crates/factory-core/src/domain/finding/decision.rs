use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// What a human decides about a finding, and what an agent recommends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    /// Change the code.
    Fix,
    /// Accept it as it is.
    Leave,
    /// The code is right and the plan is not: update the plan.
    Plan,
    /// The code is right and the plan is corrected in place, in verification.
    Amend,
}

impl Decision {
    pub const ALL: [Decision; 4] = [
        Decision::Fix,
        Decision::Leave,
        Decision::Plan,
        Decision::Amend,
    ];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown decision '{value}'; expected one of: {}",
                    Self::ALL.map(Decision::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Fix => "fix",
            Decision::Leave => "leave",
            Decision::Plan => "plan",
            Decision::Amend => "amend",
        }
    }
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_decision() {
        let parsed: Vec<Result<Decision, ValidationError>> = ["fix", "leave", "plan", "amend"]
            .into_iter()
            .map(Decision::parse)
            .collect();

        assert_eq!(
            parsed,
            vec![
                Ok(Decision::Fix),
                Ok(Decision::Leave),
                Ok(Decision::Plan),
                Ok(Decision::Amend)
            ]
        );
    }

    #[test]
    fn it_should_fail_if_decision_is_unknown() {
        assert_eq!(
            Decision::parse("Unknown"),
            Err(ValidationError(
                "unknown decision 'Unknown'; expected one of: fix, leave, plan, amend".to_string()
            ))
        );
    }
}
