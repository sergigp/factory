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
use crate::domain::shared::errors::ValidationError;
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
use crate::infrastructure::shared::task_lock::TaskLockRepository;

/// Whom the replies the factory posts are stored as written by.
const FACTORY_LOGIN: &str = "factory";

/// What a follow-up outcome does about its follow-up task.
enum FollowUpPlan {
    /// Keeps the task an earlier outcome of the comment created.
    Keep(TaskSlug),
    /// Creates a task with this free slug and description.
    Create(TaskSlug, TaskDescription),
}

pub struct CommentRecorder {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    comments: Arc<dyn CommentRepository>,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    creator: TaskCreator,
    locks: Arc<dyn TaskLockRepository>,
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
        locks: Arc<dyn TaskLockRepository>,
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
            locks,
            clock,
        }
    }
}

pub trait CommentRecorderApi: Send + Sync {
    /// Records what a revise agent did with a comment of the task's pull
    /// request: posts its reply, creates its follow-up task, and stores
    /// the outcome. Holds the creation lock, then the task's, in the order
    /// adding a task takes them, since a follow-up outcome creates a task.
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
        let _creation = self.locks.acquire_creation()?;
        let _lock = self.locks.acquire(slug)?;
        let task = self.find_revising_task(slug)?;
        let now = self.clock.now();
        self.ensure_valid_draft(slug, &draft)?;
        let comment = self.find_comment(slug, &draft.comment)?;
        // Everything that can refuse the outcome is checked before the
        // reply is posted: a posted reply cannot be taken back.
        let plan = self.plan_follow_up(&draft, &comment)?;
        let reply = self.post_reply_if_any(slug, &comment, draft.reply.as_deref(), now)?;
        let follow_up = self.carry_out_follow_up(slug, plan)?;
        let answered = self.save_outcome(slug, comment, &draft, follow_up.clone(), reply, now)?;
        self.save_task_answered(task, draft, follow_up.as_ref(), now)?;
        Ok(answered)
    }
}

impl CommentRecorder {
    /// The task, which only a revise agent at work answers comments of.
    fn find_revising_task(&self, slug: &TaskSlug) -> Result<Task, CommentError> {
        let task = self.finder.find(slug)?;
        task.ensure_phase(Phase::Revise, "comment")?;
        task.ensure_not_waiting()?;
        Ok(task)
    }

    /// The draft says what was done and points at what its kind needs.
    fn ensure_valid_draft(
        &self,
        slug: &TaskSlug,
        draft: &CommentOutcomeDraft,
    ) -> Result<(), CommentError> {
        ensure_noted(&draft.note)?;
        self.ensure_points_at_something(slug, draft)
    }

    /// The comment of the task's pull request, never one the factory posted.
    fn find_comment(&self, slug: &TaskSlug, id: &CommentId) -> Result<ReviewComment, CommentError> {
        self.comments
            .list(slug)?
            .into_iter()
            .find(|comment| &comment.id == id && !comment.from_factory)
            .ok_or_else(|| CommentError::NotFound(id.clone()))
    }

    /// What a follow-up outcome does about its task: keeps the one an
    /// earlier outcome created, or names a new one.
    fn plan_follow_up(
        &self,
        draft: &CommentOutcomeDraft,
        comment: &ReviewComment,
    ) -> Result<Option<FollowUpPlan>, CommentError> {
        let created_before = comment
            .outcome
            .as_ref()
            .and_then(|outcome| outcome.follow_up.clone());
        match (draft.kind, created_before) {
            (CommentOutcomeKind::FollowUp, Some(created)) => Ok(Some(FollowUpPlan::Keep(created))),
            (CommentOutcomeKind::FollowUp, None) => {
                let (slug, description) = self.follow_up_named(&draft.note)?;
                Ok(Some(FollowUpPlan::Create(slug, description)))
            }
            _ => Ok(None),
        }
    }

    /// The slug of the follow-up task, created now if it is new.
    fn carry_out_follow_up(
        &self,
        parent: &TaskSlug,
        plan: Option<FollowUpPlan>,
    ) -> Result<Option<TaskSlug>, CommentError> {
        match plan {
            Some(FollowUpPlan::Keep(created)) => Ok(Some(created)),
            Some(FollowUpPlan::Create(slug, description)) => {
                Ok(Some(self.create_follow_up(parent, slug, description)?))
            }
            None => Ok(None),
        }
    }

    /// Stores the outcome on the comment.
    fn save_outcome(
        &self,
        slug: &TaskSlug,
        comment: ReviewComment,
        draft: &CommentOutcomeDraft,
        follow_up: Option<TaskSlug>,
        reply: Option<CommentId>,
        now: DateTime<Utc>,
    ) -> Result<ReviewComment, CommentError> {
        let outcome = CommentOutcome {
            kind: draft.kind,
            note: draft.note.clone(),
            finding: draft.finding,
            question: draft.question,
            follow_up,
            reply,
            at: now,
        };
        let answered = comment.answered(outcome);
        self.comments.save(slug, &answered)?;
        Ok(answered)
    }

    /// Records on the task that the comment was answered.
    fn save_task_answered(
        &self,
        task: Task,
        draft: CommentOutcomeDraft,
        follow_up: Option<&TaskSlug>,
        now: DateTime<Utc>,
    ) -> Result<(), CommentError> {
        let task = task.comment_answered(&draft.comment, draft.kind, draft.note, follow_up, now);
        self.tasks.save(&task)?;
        Ok(())
    }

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
                    false => Err(QuestionError::NotFound(*id).into()),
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

    /// The free slug and the description of a follow-up of `note`.
    fn follow_up_named(&self, note: &str) -> Result<(TaskSlug, TaskDescription), CommentError> {
        let description = TaskDescription::new(note)?;
        let slug = self.free_slug(TaskSlug::from_description(&description)?)?;
        Ok((slug, description))
    }

    /// A backlog task for what a comment asked beyond this task, linked
    /// back to the task.
    fn create_follow_up(
        &self,
        parent: &TaskSlug,
        slug: TaskSlug,
        description: TaskDescription,
    ) -> Result<TaskSlug, CommentError> {
        let created = self
            .creator
            .create(slug.clone(), description, false)?
            .as_follow_up_of(parent.clone());
        self.tasks.save(&created)?;
        Ok(slug)
    }

    /// Posts the reply, when the draft has one.
    fn post_reply_if_any(
        &self,
        slug: &TaskSlug,
        comment: &ReviewComment,
        reply: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<Option<CommentId>, CommentError> {
        reply
            .map(|text| self.post_reply(slug, comment, text, now))
            .transpose()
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

/// Every outcome says in a line what was done.
fn ensure_noted(note: &str) -> Result<(), ValidationError> {
    match note.trim().is_empty() {
        true => Err(ValidationError(
            "a comment outcome needs a note that is not blank".to_string(),
        )),
        false => Ok(()),
    }
}
