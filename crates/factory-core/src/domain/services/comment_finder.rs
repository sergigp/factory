use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct CommentFinder {
    finder: TaskFinder,
    comments: Arc<dyn CommentRepository>,
}

impl CommentFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, comments: Arc<dyn CommentRepository>) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            comments,
        }
    }
}

pub trait CommentFinderApi: Send + Sync {
    /// The comments of the task's pull request, without the factory's own
    /// replies, oldest first.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<ReviewComment>, TaskError>;
}

impl CommentFinderApi for CommentFinder {
    fn list(&self, slug: &TaskSlug) -> Result<Vec<ReviewComment>, TaskError> {
        self.finder.find(slug)?;
        Ok(self
            .comments
            .list(slug)?
            .into_iter()
            .filter(|comment| !comment.from_factory)
            .collect())
    }
}
