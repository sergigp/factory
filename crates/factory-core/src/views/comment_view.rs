use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::task_slug::TaskSlug;

/// One comment of a task's pull request, with its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentView {
    pub id: String,
    pub kind: String,
    pub author: String,
    pub bot: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    pub body: String,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<CommentOutcomeView>,
}

/// What a revise agent did with a comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentOutcomeView {
    pub kind: String,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finding: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<String>,
}

/// The comments of a task's pull request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentListView {
    pub slug: String,
    /// How many wait for an outcome.
    pub waiting: usize,
    pub comments: Vec<CommentView>,
}

impl CommentListView {
    pub fn new(slug: &TaskSlug, comments: Vec<ReviewComment>) -> Self {
        Self {
            slug: slug.to_string(),
            waiting: comments.iter().filter(|comment| comment.waits()).count(),
            comments: comments.into_iter().map(CommentView::from).collect(),
        }
    }
}

impl From<ReviewComment> for CommentView {
    fn from(comment: ReviewComment) -> Self {
        Self {
            id: comment.id.to_string(),
            kind: comment.id.kind().as_str().to_string(),
            author: comment.author.login,
            bot: comment.author.bot,
            path: comment.path,
            line: comment.line,
            body: comment.body,
            created_at: comment.created_at.to_rfc3339(),
            round: comment.round,
            outcome: comment.outcome.map(CommentOutcomeView::from),
        }
    }
}

impl From<CommentOutcome> for CommentOutcomeView {
    fn from(outcome: CommentOutcome) -> Self {
        Self {
            kind: outcome.kind.as_str().to_string(),
            note: outcome.note,
            finding: outcome.finding.map(|id| id.to_string()),
            question: outcome.question.map(|id| id.to_string()),
            follow_up: outcome.follow_up.map(|slug| slug.to_string()),
            reply: outcome.reply.map(|id| id.to_string()),
        }
    }
}

/// `<id>  <author>[ (bot)]  [<path>:<line>]  <outcome kind>: <note>` or
/// `waiting`, then the body indented.
impl fmt::Display for CommentView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bot = if self.bot { " (bot)" } else { "" };
        write!(f, "{}  {}{bot}  ", self.id, self.author)?;
        if let Some(path) = &self.path {
            match self.line {
                Some(line) => write!(f, "{path}:{line}  ")?,
                None => write!(f, "{path}  ")?,
            }
        }
        match &self.outcome {
            Some(outcome) => writeln!(f, "{}: {}", outcome.kind, outcome.note)?,
            None => writeln!(f, "waiting")?,
        }
        self.body
            .lines()
            .try_for_each(|line| writeln!(f, "  {line}"))
    }
}

impl fmt::Display for CommentListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.comments
            .iter()
            .try_for_each(|comment| fmt::Display::fmt(comment, f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;
    use crate::test_support::now;

    #[test]
    fn it_should_name_the_kind_of_each_comment() {
        let kinds = ["r12", "c7", "v31"].map(|id| CommentView::from(comment(id)).kind);

        assert_eq!(
            kinds,
            ["inline", "conversation", "review"].map(String::from)
        );
    }

    fn comment(id: &str) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: now(),
            from_factory: false,
            round: None,
            outcome: None,
        }
    }
}
