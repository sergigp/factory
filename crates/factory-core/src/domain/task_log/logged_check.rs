use serde::{Deserialize, Serialize};

use crate::domain::gate::gate_check::GateCheck;

/// One check of a gate round, with its detail as the gate gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

impl From<&GateCheck> for LoggedCheck {
    fn from(check: &GateCheck) -> Self {
        Self {
            name: check.name.clone(),
            passed: check.passed,
            detail: check.detail.clone(),
        }
    }
}
