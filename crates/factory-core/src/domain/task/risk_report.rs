use serde::{Deserialize, Serialize};

use super::complexity::Complexity;
use crate::domain::shared::errors::ValidationError;

/// The risk of a pull request, as an agent reports it with `done` in
/// publishing or revise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskReport {
    pub complexity: Complexity,
    pub reason: String,
    pub deploy_steps: bool,
    pub manual_rollback: bool,
}

impl RiskReport {
    /// Fails on a blank reason, which is kept trimmed.
    pub fn new(
        complexity: Complexity,
        reason: &str,
        deploy_steps: bool,
        manual_rollback: bool,
    ) -> Result<Self, ValidationError> {
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(ValidationError("a complexity needs a reason".to_string()));
        }
        Ok(Self {
            complexity,
            reason: reason.to_string(),
            deploy_steps,
            manual_rollback,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_report_a_risk_with_its_trimmed_reason() {
        let reported = RiskReport::new(Complexity::Medium, "  touches the scheduler ", true, true);

        assert_eq!(
            reported,
            Ok(RiskReport {
                complexity: Complexity::Medium,
                reason: "touches the scheduler".to_string(),
                deploy_steps: true,
                manual_rollback: true,
            })
        );
    }

    #[test]
    fn it_should_fail_if_the_reason_is_blank() {
        let reported =
            ["", "   "].map(|reason| RiskReport::new(Complexity::Low, reason, false, false));

        assert_eq!(
            reported,
            [(); 2].map(|_| Err(ValidationError("a complexity needs a reason".to_string())))
        );
    }
}
