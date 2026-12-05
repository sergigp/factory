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
