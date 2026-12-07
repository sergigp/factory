use serde::{Deserialize, Serialize};

use crate::domain::finding::finding::Finding;
use crate::domain::question::question::Question;

/// What a task stopped for a human waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitingOn {
    Questions,
    Findings,
    Other,
}

impl WaitingOn {
    /// Open questions first, then findings awaiting a decision.
    pub fn of(questions: &[Question], findings: &[Finding]) -> Self {
        if questions.iter().any(Question::is_open) {
            WaitingOn::Questions
        } else if findings.iter().any(Finding::awaits_decision) {
            WaitingOn::Findings
        } else {
            WaitingOn::Other
        }
    }
}
