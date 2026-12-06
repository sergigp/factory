use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::comment_author::CommentAuthor;
use super::comment_id::CommentId;
use super::comment_outcome::CommentOutcome;

/// The comment that approves a pull request on a human route.
pub const APPROVE: &str = "/approve";

/// A comment of a task's pull request, as the factory stores it: what
/// GitHub says, plus the round it was handed to and its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: CommentId,
    pub author: CommentAuthor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    pub body: String,
    pub created_at: DateTime<Utc>,
    /// A reply the factory posted itself.
    #[serde(default)]
    pub from_factory: bool,
    #[serde(default)]
    pub round: Option<u32>,
    #[serde(default)]
    pub outcome: Option<CommentOutcome>,
}

impl ReviewComment {
    pub fn posted_by_factory(
        id: CommentId,
        author: CommentAuthor,
        body: String,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            author,
            path: None,
            line: None,
            body,
            created_at,
            from_factory: true,
            round: None,
            outcome: None,
        }
    }

    /// Whether the comment waits for a revise agent's outcome.
    pub fn waits(&self) -> bool {
        !self.from_factory && self.outcome.is_none() && !self.is_approval()
    }

    /// Whether the comment's first line, trimmed, is `/approve`.
    pub fn is_approval(&self) -> bool {
        self.body.lines().next().map(str::trim) == Some(APPROVE)
    }

    pub fn handed_to(self, round: u32) -> Self {
        Self {
            round: Some(round),
            ..self
        }
    }

    pub fn answered(self, outcome: CommentOutcome) -> Self {
        Self {
            outcome: Some(outcome),
            ..self
        }
    }

    /// The observed comments not stored yet, in the order observed.
    pub fn unseen(stored: &[ReviewComment], observed: &[ReviewComment]) -> Vec<ReviewComment> {
        observed
            .iter()
            .filter(|comment| stored.iter().all(|known| known.id != comment.id))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::now;

    #[test]
    fn it_should_read_an_approve_command_from_the_first_line() {
        let bodies = [
            "/approve",
            "  /approve  \nlooks good",
            "looks good\n/approve",
            "/approved",
        ];

        let approvals = bodies.map(|body| comment(body).is_approval());

        assert_eq!(approvals, [true, true, false, false]);
    }

    fn comment(body: &str) -> ReviewComment {
        ReviewComment {
            id: CommentId::new("c7").unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: body.to_string(),
            created_at: now(),
            from_factory: false,
            round: None,
            outcome: None,
        }
    }
}
