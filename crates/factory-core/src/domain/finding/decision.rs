use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// What a human decides about a finding, and what an agent recommends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    Fix,
    Leave,
}

impl Decision {
    pub const ALL: [Decision; 2] = [Decision::Fix, Decision::Leave];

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
        let parsed: Vec<Result<Decision, ValidationError>> =
            ["fix", "leave"].into_iter().map(Decision::parse).collect();

        assert_eq!(parsed, vec![Ok(Decision::Fix), Ok(Decision::Leave)]);
    }

    #[test]
    fn it_should_fail_if_decision_is_unknown() {
        assert_eq!(
            Decision::parse("Unknown"),
            Err(ValidationError(
                "unknown decision 'Unknown'; expected one of: fix, leave".to_string()
            ))
        );
    }
}
