use chrono::{DateTime, Utc};

use super::review_decision_kind::ReviewDecisionKind;
use crate::domain::review_comment::comment_author::CommentAuthor;

/// A submitted GitHub review that approved or asked for changes to a commit
/// of a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDecision {
    pub author: CommentAuthor,
    pub kind: ReviewDecisionKind,
    pub commit: String,
    pub at: DateTime<Utc>,
}
