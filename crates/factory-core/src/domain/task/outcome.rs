use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// The result a phase reports when it ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Done,
    PlanGap,
    NeedsHuman,
}

impl Outcome {
    pub const ALL: [Outcome; 3] = [Outcome::Done, Outcome::PlanGap, Outcome::NeedsHuman];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|outcome| outcome.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown outcome '{value}'; expected one of: {}",
                    Self::ALL.map(Outcome::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Done => "done",
            Outcome::PlanGap => "plan-gap",
            Outcome::NeedsHuman => "needs-human",
        }
    }

    /// Whether whoever acts on the outcome needs to be told why.
    pub fn requires_reason(self) -> bool {
        matches!(self, Outcome::PlanGap | Outcome::NeedsHuman)
    }

    /// Whether the factory must check the phase's gate before acting on it.
    pub fn requires_gate(self) -> bool {
        self == Outcome::Done
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_outcome() {
        let parsed: Vec<Result<Outcome, ValidationError>> = ["done", "plan-gap", "needs-human"]
            .into_iter()
            .map(Outcome::parse)
            .collect();

        assert_eq!(parsed, Outcome::ALL.map(Ok).to_vec());
    }

    #[test]
    fn it_should_fail_if_outcome_is_unknown() {
        assert_eq!(
            Outcome::parse("finished"),
            Err(ValidationError(
                "unknown outcome 'finished'; expected one of: done, plan-gap, needs-human"
                    .to_string()
            ))
        );
    }
}
