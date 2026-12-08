use serde::{Deserialize, Serialize};

use crate::domain::finding::finding::Finding;
use crate::domain::question::question::Question;

/// What a task stopped for a human waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HumanWait {
    Questions,
    Findings,
    Other,
}

impl HumanWait {
    /// Open questions first, then findings awaiting a decision.
    pub fn of(questions: &[Question], findings: &[Finding]) -> Self {
        if questions.iter().any(Question::is_open) {
            HumanWait::Questions
        } else if findings.iter().any(Finding::awaits_decision) {
            HumanWait::Findings
        } else {
            HumanWait::Other
        }
    }
}
