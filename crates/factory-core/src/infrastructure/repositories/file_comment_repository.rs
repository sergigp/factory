use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::json_file;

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
        Ok(json_file::read(&self.paths.comments_file(slug))?.unwrap_or_default())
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

impl FileCommentRepository {
    fn write(&self, slug: &TaskSlug, comments: &[ReviewComment]) -> anyhow::Result<()> {
        json_file::write_atomically(&self.paths.comments_file(slug), comments, "comments")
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
