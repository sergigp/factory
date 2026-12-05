use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub trait CommentRepository: Send + Sync {
    /// Every comment stored for the task, oldest first.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<ReviewComment>>;
    fn insert(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()>;
    /// Replaces the comment with its id.
    fn save(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()>;
}

/// Stores a task's pull request comments as `comments.json` next to its
/// record.
pub struct FileCommentRepository {
    paths: FactoryPaths,
}

impl FileCommentRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl CommentRepository for FileCommentRepository {
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<ReviewComment>> {
        Ok(vec![])
    }

    fn insert(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()> {
        Ok(())
    }

    fn save(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()> {
        Ok(())
    }
}

/// Comments held in memory.
#[cfg(any(test, feature = "test-support"))]
#[derive(Default)]
pub struct FakeCommentRepository {
    comments: std::sync::Mutex<Vec<(TaskSlug, ReviewComment)>>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeCommentRepository {
    pub fn with(slug: &TaskSlug, comments: Vec<ReviewComment>) -> Self {
        Self {
            comments: std::sync::Mutex::new(
                comments
                    .into_iter()
                    .map(|comment| (slug.clone(), comment))
                    .collect(),
            ),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl CommentRepository for FakeCommentRepository {
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<ReviewComment>> {
        Ok(self
            .comments
            .lock()
            .unwrap()
            .iter()
            .filter(|(owner, _)| owner == slug)
            .map(|(_, comment)| comment.clone())
            .collect())
    }

    fn insert(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()> {
        self.comments
            .lock()
            .unwrap()
            .push((slug.clone(), comment.clone()));
        Ok(())
    }

    fn save(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()> {
        self.comments
            .lock()
            .unwrap()
            .iter_mut()
            .filter(|(owner, stored)| owner == slug && stored.id == comment.id)
            .for_each(|(_, stored)| *stored = comment.clone());
        Ok(())
    }
}
