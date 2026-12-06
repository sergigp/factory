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

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;
    use crate::domain::review_comment::comment_outcome::CommentOutcome;
    use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{now, slug};

    #[test]
    fn it_should_store_comments_and_read_them_back_oldest_first() {
        let dir = TestFactoryDir::new();
        let repository = FileCommentRepository::new(dir.paths());
        let (older, newer) = (comment("r12", 0), comment("c7", 5));
        repository.insert(&slug(), &older).unwrap();
        repository.insert(&slug(), &newer).unwrap();
        let answered = ReviewComment {
            round: Some(1),
            outcome: Some(CommentOutcome {
                kind: CommentOutcomeKind::Done,
                note: "renamed".to_string(),
                finding: None,
                question: None,
                follow_up: None,
                reply: Some(CommentId::new("r13").unwrap()),
                at: now(),
            }),
            ..older
        };

        repository.save(&slug(), &answered).unwrap();

        assert_eq!(repository.list(&slug()).unwrap(), vec![answered, newer]);
    }

    #[test]
    fn it_should_read_no_comments_for_a_task_without_the_file() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap(),
            vec![]
        );
    }

    fn comment(id: &str, minutes: i64) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: now() + Duration::minutes(minutes),
            from_factory: false,
            round: None,
            outcome: None,
        }
    }
}
