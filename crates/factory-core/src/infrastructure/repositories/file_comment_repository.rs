use std::fs;
use std::path::PathBuf;

use anyhow::Context;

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

    fn file(&self, slug: &TaskSlug) -> PathBuf {
        self.paths.task_dir(slug).join("comments.json")
    }

    /// Writes to a temporary file and renames it, so a reader watching the
    /// file never sees it half written.
    fn write(&self, slug: &TaskSlug, comments: &[ReviewComment]) -> anyhow::Result<()> {
        let dir = self.paths.task_dir(slug);
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let path = self.file(slug);
        let temporary = path.with_extension("json.tmp");
        let content =
            serde_json::to_string_pretty(comments).context("could not serialise comments")?;
        fs::write(&temporary, content)
            .with_context(|| format!("could not write {}", temporary.display()))?;
        fs::rename(&temporary, &path)
            .with_context(|| format!("could not replace {}", path.display()))
    }
}

impl CommentRepository for FileCommentRepository {
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<ReviewComment>> {
        let path = self.file(slug);
        if !path.exists() {
            return Ok(vec![]);
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("could not read {}", path.display()))?;
        serde_json::from_str(&content)
            .with_context(|| format!("could not parse {}", path.display()))
    }

    fn insert(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()> {
        let comments = [self.list(slug)?, vec![comment.clone()]].concat();
        self.write(slug, &comments)
    }

    fn save(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()> {
        let comments: Vec<ReviewComment> = self
            .list(slug)?
            .into_iter()
            .map(|stored| match stored.id == comment.id {
                true => comment.clone(),
                false => stored,
            })
            .collect();
        self.write(slug, &comments)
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
