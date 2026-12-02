use std::fmt;

use serde::{Deserialize, Serialize};

/// Where a question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionStatus {
    /// Waiting for a human.
    Open,
    /// A human answered it.
    Answered,
    /// Left to the agent's recommendation when an earlier factory resumed
    /// a task without an answer. Never written any more; still read, so
    /// existing `questions.json` files keep loading.
    Defaulted,
}

impl QuestionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            QuestionStatus::Open => "open",
            QuestionStatus::Answered => "answered",
            QuestionStatus::Defaulted => "defaulted",
        }
    }
}

impl fmt::Display for QuestionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
