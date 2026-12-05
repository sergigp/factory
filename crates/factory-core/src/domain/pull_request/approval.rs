use chrono::{DateTime, Utc};

use crate::domain::review_comment::comment_author::CommentAuthor;

/// A GitHub review that approved a commit of a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub author: CommentAuthor,
    pub commit: String,
    pub at: DateTime<Utc>,
}
