use std::sync::Arc;

use anyhow::anyhow;
use chrono::{DateTime, Utc};

use super::task_creator::{TaskCreator, TaskCreatorApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::finding::errors::FindingError;
use crate::domain::question::errors::QuestionError;
use crate::domain::review_comment::comment_author::CommentAuthor;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::comment_outcome_draft::CommentOutcomeDraft;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::review_comment::errors::CommentError;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::shared::clock::Clock;

/// Whom the replies the factory posts are stored as written by.
const FACTORY_LOGIN: &str = "factory";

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
        let task = self.finder.find(slug)?;
        ensure_revising(&task)?;
        let now = self.clock.now();
        self.ensure_points_at_something(slug, &draft)?;
        let comment = self
            .comments
            .list(slug)?
            .into_iter()
            .find(|comment| comment.id == draft.comment && !comment.from_factory)
            .ok_or_else(|| CommentError::NotFound(draft.comment.clone()))?;
        let reply = match &draft.reply {
            Some(text) => Some(self.post_reply(slug, &comment, text, now)?),
            None => None,
        };
        let created_before = comment
            .outcome
            .as_ref()
            .and_then(|outcome| outcome.follow_up.clone());
        let follow_up = match (draft.kind, created_before) {
            (CommentOutcomeKind::FollowUp, Some(created)) => Some(created),
            (CommentOutcomeKind::FollowUp, None) => Some(self.create_follow_up(slug, &draft.note)?),
            _ => None,
        };
        let outcome = CommentOutcome {
            kind: draft.kind,
            note: draft.note.clone(),
            finding: draft.finding,
            question: draft.question,
            follow_up: follow_up.clone(),
            reply,
            at: now,
        };
        let answered = comment.answered(outcome);
        self.comments.save(slug, &answered)?;
        let task = task.comment_answered(
            &draft.comment,
            draft.kind,
            draft.note,
            follow_up.as_ref(),
            now,
        );
        self.tasks.save(&task)?;
        Ok(answered)
    }
}

/// Only a revise agent at work answers comments.
fn ensure_revising(task: &Task) -> Result<(), TaskError> {
    if task.phase != Phase::Revise {
        return Err(TaskError::IllegalMove {
            action: "comment",
            phase: task.phase,
        });
    }
    match &task.blocked {
        Some(reason) => Err(TaskError::Blocked(reason.clone())),
        None => Ok(()),
    }
}

impl CommentRecorder {
    /// A question outcome names a question of the task, and a finding
    /// outcome a finding of it.
    fn ensure_points_at_something(
        &self,
        slug: &TaskSlug,
        draft: &CommentOutcomeDraft,
    ) -> Result<(), CommentError> {
        match draft.kind {
            CommentOutcomeKind::Question => {
                let id = draft
                    .question
                    .as_ref()
                    .ok_or(CommentError::MissingQuestion)?;
                match self
                    .questions
                    .list(slug)?
                    .iter()
                    .any(|question| &question.id == id)
                {
                    true => Ok(()),
                    false => Err(QuestionError::NotFound(id.clone()).into()),
                }
            }
            CommentOutcomeKind::Finding => {
                let id = draft.finding.as_ref().ok_or(CommentError::MissingFinding)?;
                match self
                    .findings
                    .list(slug)?
                    .iter()
                    .any(|finding| &finding.id == id)
                {
                    true => Ok(()),
                    false => Err(FindingError::NotFound(*id).into()),
                }
            }
            _ => Ok(()),
        }
    }

    /// A backlog task for what a comment asked beyond this task, named
    /// after the note, linked back to the task.
    fn create_follow_up(&self, parent: &TaskSlug, note: &str) -> Result<TaskSlug, CommentError> {
        let description = TaskDescription::new(note)?;
        let slug = self.free_slug(TaskSlug::from_description(&description)?)?;
        let created = self
            .creator
            .create(slug.clone(), description)?
            .as_follow_up_of(parent.clone());
        self.tasks.save(&created)?;
        Ok(slug)
    }

    /// The slug, or the first of `<slug>-2`, `<slug>-3`… no task has.
    fn free_slug(&self, slug: TaskSlug) -> Result<TaskSlug, CommentError> {
        let candidates =
            std::iter::once(slug.to_string()).chain((2..).map(|n| format!("{slug}-{n}")));
        for candidate in candidates {
            let candidate = TaskSlug::new(candidate)?;
            if self.tasks.find(&candidate)?.is_none() {
                return Ok(candidate);
            }
        }
        unreachable!("an endless sequence of slugs ends only on a free one")
    }

    /// Posts the reply in the comment's thread and remembers it as the
    /// factory's own, so it never waits for an outcome.
    fn post_reply(
        &self,
        slug: &TaskSlug,
        comment: &ReviewComment,
        text: &str,
        now: DateTime<Utc>,
    ) -> Result<CommentId, CommentError> {
        let pull_request = self
            .pull_requests
            .find(slug)?
            .ok_or_else(|| anyhow!("no pull request for branch '{slug}'"))?;
        let id = self.pull_requests.reply(&pull_request, comment, text)?;
        let posted = ReviewComment::posted_by_factory(
            id.clone(),
            CommentAuthor {
                login: FACTORY_LOGIN.to_string(),
                bot: true,
            },
            text.to_string(),
            now,
        );
        self.comments.insert(slug, &posted)?;
        Ok(id)
    }
}
