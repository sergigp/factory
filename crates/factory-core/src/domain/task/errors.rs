use super::outcome::Outcome;
use super::phase::Phase;
use super::task_slug::TaskSlug;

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
    #[error("task is waiting on a human: {0}")]
    WaitingOnHuman(String),
    #[error("task is not waiting on a human")]
    NotWaitingOnHuman,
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
    #[error("an agent is already running task '{0}'")]
    AlreadyRunning(TaskSlug),
    #[error("the factory is not initialised in this repository; run `factory init`")]
    NotInitialised,
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}
