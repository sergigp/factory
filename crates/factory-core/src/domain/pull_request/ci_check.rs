use serde::{Deserialize, Serialize};

use super::check_result::CheckResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiCheck {
    pub name: String,
    pub result: CheckResult,
}
