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
    /// None when no flag is given; fails on a blank reason or flags without
    /// `--complexity`.
    pub fn from_flags(
        complexity: Option<String>,
        reason: Option<String>,
        deploy_steps: bool,
        manual_rollback: bool,
    ) -> Result<Option<Self>, ValidationError> {
        let Some(complexity) = complexity else {
            return match reason.is_some() || deploy_steps || manual_rollback {
                true => Err(ValidationError(
                    "--complexity-reason, --deploy-steps and --manual-rollback go with --complexity"
                        .to_string(),
                )),
                false => Ok(None),
            };
        };
        let complexity = Complexity::parse(&complexity)?;
        let reason = reason
            .map(|reason| reason.trim().to_string())
            .filter(|reason| !reason.is_empty())
            .ok_or_else(|| ValidationError("--complexity needs --complexity-reason".to_string()))?;
        Ok(Some(Self {
            complexity,
            reason,
            deploy_steps,
            manual_rollback,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(
        complexity: Option<&str>,
        reason: Option<&str>,
        deploy_steps: bool,
        manual_rollback: bool,
    ) -> Result<Option<RiskReport>, ValidationError> {
        RiskReport::from_flags(
            complexity.map(String::from),
            reason.map(String::from),
            deploy_steps,
            manual_rollback,
        )
    }

    #[test]
    fn it_should_report_a_risk_with_its_trimmed_reason_and_flags() {
        let reported = flags(Some("medium"), Some("  touches the scheduler "), true, true);

        assert_eq!(
            reported,
            Ok(Some(RiskReport {
                complexity: Complexity::Medium,
                reason: "touches the scheduler".to_string(),
                deploy_steps: true,
                manual_rollback: true,
            }))
        );
    }

    #[test]
    fn it_should_report_no_risk_if_no_flag_is_given() {
        assert_eq!(flags(None, None, false, false), Ok(None));
    }

    #[test]
    fn it_should_fail_if_a_flag_comes_without_complexity() {
        let reported = [
            flags(None, Some("a one-line fix"), false, false),
            flags(None, None, true, false),
            flags(None, None, false, true),
        ];

        assert_eq!(
            reported,
            [(); 3].map(|_| Err(ValidationError(
                "--complexity-reason, --deploy-steps and --manual-rollback go with --complexity"
                    .to_string()
            )))
        );
    }

    #[test]
    fn it_should_fail_if_complexity_has_no_reason() {
        let reported = [
            flags(Some("low"), None, false, false),
            flags(Some("low"), Some(""), false, false),
            flags(Some("low"), Some("   "), false, false),
        ];

        assert_eq!(
            reported,
            [(); 3].map(|_| Err(ValidationError(
                "--complexity needs --complexity-reason".to_string()
            )))
        );
    }

    #[test]
    fn it_should_fail_if_complexity_is_unknown() {
        let reported = flags(Some("huge"), Some("a big change"), false, false);

        assert_eq!(
            reported,
            Err(ValidationError(
                "unknown complexity 'huge'; expected one of: low, medium, high".to_string()
            ))
        );
    }
}
