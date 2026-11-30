use super::question_id::QuestionId;
use super::question_status::QuestionStatus;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task_slug::TaskSlug;

#[derive(Debug, thiserror::Error)]
pub enum QuestionError {
    #[error("a task in {0} cannot ask a human: no agent works in that phase")]
    NotAskable(Phase),
    #[error("question '{0}' not found")]
    NotFound(QuestionId),
    #[error("{id} is {status}, so it cannot be answered again")]
    NotOpen {
        id: QuestionId,
        status: QuestionStatus,
    },
    #[error("a question with options needs at least two; with one there is nothing to choose")]
    SingleOption,
    #[error("a question can offer at most 26 options")]
    TooManyOptions,
    #[error("the recommendation must be one of the options' letters ({available}): '{given}'")]
    UnknownRecommendation { given: String, available: String },
    #[error("{waiting} wait(s) for a decision, not an answer: factory decide {slug} {decisions}")]
    DecisionsPending {
        slug: TaskSlug,
        waiting: String,
        decisions: String,
    },
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}
