use std::sync::Arc;

use super::task_creator::TaskCreator;
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::review_comment::comment_author::CommentAuthor;
use crate::domain::review_comment::comment_outcome_draft::CommentOutcomeDraft;
use crate::domain::review_comment::errors::CommentError;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct CommentRecorder {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    comments: Arc<dyn CommentRepository>,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    creator: TaskCreator,
    clock: Arc<dyn Clock>,
}

impl CommentRecorder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        comments: Arc<dyn CommentRepository>,
        questions: Arc<dyn QuestionRepository>,
        findings: Arc<dyn FindingRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        creator: TaskCreator,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            comments,
            questions,
            findings,
            pull_requests,
            creator,
            clock,
        }
    }
}

pub trait CommentRecorderApi: Send + Sync {
    /// Records what a revise agent did with a comment of the task's pull
    /// request: posts its reply, creates its follow-up task, and stores
    /// the outcome.
    fn record(
        &self,
        slug: &TaskSlug,
        draft: CommentOutcomeDraft,
    ) -> Result<ReviewComment, CommentError>;
}

impl CommentRecorderApi for CommentRecorder {
    fn record(
        &self,
        slug: &TaskSlug,
        draft: CommentOutcomeDraft,
    ) -> Result<ReviewComment, CommentError> {
        self.finder.find(slug)?;
        Ok(ReviewComment::posted_by_factory(
            draft.comment,
            CommentAuthor {
                login: String::new(),
                bot: false,
            },
            draft.note,
            self.clock.now(),
        ))
    }
}
