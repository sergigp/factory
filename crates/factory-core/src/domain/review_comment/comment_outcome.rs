use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::comment_id::CommentId;
use super::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::question::question_id::QuestionId;
use crate::domain::task::task_slug::TaskSlug;

/// What a revise agent recorded for a comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentOutcome {
    pub kind: CommentOutcomeKind,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finding: Option<FindingId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<QuestionId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up: Option<TaskSlug>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<CommentId>,
    pub at: DateTime<Utc>,
}
