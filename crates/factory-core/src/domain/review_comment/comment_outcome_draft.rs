use super::comment_id::CommentId;
use super::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::question::question_id::QuestionId;

/// The outcome a revise agent records for a comment, before the factory
/// checks it and posts its reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentOutcomeDraft {
    pub comment: CommentId,
    pub kind: CommentOutcomeKind,
    pub note: String,
    pub reply: Option<String>,
    pub finding: Option<FindingId>,
    pub question: Option<QuestionId>,
}
