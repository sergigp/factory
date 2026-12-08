use chrono::{DateTime, Utc};

use super::account::Account;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::review_comment::ReviewComment;

/// An inline or conversation comment of a pull request, as GitHub
/// reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostedComment {
    /// `r<n>` inline, `c<n>` in the conversation.
    pub id: CommentId,
    pub author: Account,
    /// The file an inline comment is on.
    pub path: Option<String>,
    /// The line an inline comment is on, or was on before it was outdated.
    pub line: Option<u32>,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

impl PostedComment {
    /// The comment as a watch observes it: no outcome, round, nor factory
    /// mark yet.
    pub fn observed(&self, bots: &[String]) -> ReviewComment {
        ReviewComment {
            id: self.id.clone(),
            author: self.author.author(bots),
            path: self.path.clone(),
            line: self.line,
            body: self.body.clone(),
            created_at: self.created_at,
            from_factory: false,
            round: None,
            outcome: None,
        }
    }
}
