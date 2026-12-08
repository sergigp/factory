use serde::{Deserialize, Serialize};

use super::check_result::CheckResult;
use super::check_run::CheckRun;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiCheck {
    pub name: String,
    pub result: CheckResult,
}

impl CiCheck {
    /// The check with its result, as `CheckResult::of` reads it.
    pub fn of(check: &CheckRun) -> Self {
        Self {
            name: check.name.clone(),
            result: CheckResult::of(check),
        }
    }
}
