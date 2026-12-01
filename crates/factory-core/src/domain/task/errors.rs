use super::outcome::Outcome;
use super::phase::Phase;
use super::task_slug::TaskSlug;
use crate::domain::finding::errors::FindingError;
use crate::domain::question::errors::QuestionError;

#[derive(Debug, thiserror::Error)]
pub enum TaskError {
    #[error("task '{0}' not found")]
    NotFound(TaskSlug),
    #[error("task '{0}' already exists")]
    AlreadyExists(TaskSlug),
    #[error("cannot {action} a task in {phase}")]
    IllegalMove { action: &'static str, phase: Phase },
    #[error("outcome '{outcome}' is not valid in {phase}")]
    InvalidOutcome { outcome: Outcome, phase: Phase },
    #[error("task is blocked: {0}")]
    Blocked(String),
    #[error("task is not blocked")]
    NotBlocked,
    #[error("no outcome reported in {0}; run `factory report` first")]
    NoOutcomeReported(Phase),
    #[error("a {0} report needs a reason; pass --reason")]
    MissingReason(Outcome),
    #[error(
        "the task's worktree has {0} uncommitted file(s) that would be lost; commit them or pass --force"
    )]
    WorkWouldBeLost(u32),
    #[error(
        "the pull request of '{0}' is not merged; merge it first, or drop the task with `factory cancel {0}`"
    )]
    PullRequestNotMerged(TaskSlug),
    #[error("no agent works in {0}: there is nothing to run")]
    NoAgentWorks(Phase),
    #[error("cannot run '{slug}': {problems}")]
    NotReadyToRun { slug: TaskSlug, problems: String },
    #[error("an agent is already running task '{0}'")]
    AlreadyRunning(TaskSlug),
    #[error("the factory is not initialised in this repository; run `factory init`")]
    NotInitialised,
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

/// What can go wrong when a human answers a task: its questions, the
/// findings they decide, or the task itself.
#[derive(Debug, thiserror::Error)]
pub enum AnswerError {
    #[error("{waiting} wait(s) for a decision: factory answer {slug} {decisions}")]
    DecisionsPending {
        slug: TaskSlug,
        waiting: String,
        decisions: String,
    },
    #[error(transparent)]
    Question(#[from] QuestionError),
    #[error(transparent)]
    Finding(#[from] FindingError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}
