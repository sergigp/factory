use std::sync::Arc;

use super::gate_checker::short;
use super::route_decider::{RouteDecider, RouteDeciderApi};
use super::task_closer::{TaskCloser, TaskCloserApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::pull_request::review_verdict::ReviewVerdict;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct PullRequestWatcher {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    comments: Arc<dyn CommentRepository>,
    decider: RouteDecider,
    closer: TaskCloser,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl PullRequestWatcher {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        comments: Arc<dyn CommentRepository>,
        decider: RouteDecider,
        closer: TaskCloser,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            pull_requests,
            worktrees,
            comments,
            decider,
            closer,
            locks,
            clock,
        }
    }
}

pub trait PullRequestWatcherApi: Send + Sync {
    /// Reads the pull request of a task in review or merging and acts on
    /// it; returns the task as saved. Saves only what changed.
    fn watch(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl PullRequestWatcherApi for PullRequestWatcher {
    fn watch(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        if !task.phase.watches_pull_request() {
            return Ok(task);
        }
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let Some(review) = self.read_review(slug, &config)? else {
            return Ok(task);
        };
        self.store_unseen(slug, &review)?;
        let stamped = task
            .clone()
            .with_pull_request_status(PullRequestStatus::of(&review));
        let watched = self.act(stamped, &review, &config)?;
        if watched != task {
            self.tasks.save(&watched)?;
        }
        Ok(watched)
    }
}

impl PullRequestWatcher {
    /// What a watch reads of the task's pull request, the project's bots
    /// counted as bots; None when the task has none.
    fn read_review(
        &self,
        slug: &TaskSlug,
        config: &FactoryConfig,
    ) -> Result<Option<PullRequestReview>, TaskError> {
        Ok((self.pull_requests.find_activity(slug)?)
            .map(|activity| PullRequestReview::of(activity, &config.review.bots)))
    }

    /// What the watch does with the task, given its pull request.
    fn act(
        &self,
        task: Task,
        review: &PullRequestReview,
        config: &FactoryConfig,
    ) -> Result<Task, TaskError> {
        match review.pull_request.state {
            PullRequestState::Merged => return self.merged_elsewhere(task, review, config),
            PullRequestState::Closed => {
                let now = self.clock.now();
                return self.cleaned_up(task, review, config, |task| task.pull_request_closed(now));
            }
            PullRequestState::Open => {}
        }
        if task.is_blocked() {
            return Ok(task);
        }
        let task = self.routed(task, review)?;
        match task.phase {
            Phase::Merging => self.merge(task, config),
            _ => self.review(task, review, config),
        }
    }

    /// Acts on the verdict of a task in review.
    fn review(
        &self,
        task: Task,
        review: &PullRequestReview,
        config: &FactoryConfig,
    ) -> Result<Task, TaskError> {
        let comments = self.comments.list(&task.slug)?;
        match ReviewVerdict::of(&task, review, &comments) {
            ReviewVerdict::Revise(reasons) => self.send_to_revise(task, reasons, config),
            ReviewVerdict::Behind => self.bring_up_to_date(task, config),
            ReviewVerdict::Ready { approved_by } => {
                let ready = task.start_merging(ready_note(approved_by), self.clock.now())?;
                self.tasks.save(&ready)?;
                self.merge(ready, config)
            }
            ReviewVerdict::Waiting(wait) => Ok(task.await_review(Some(wait))),
            ReviewVerdict::Merged | ReviewVerdict::Closed => Ok(task),
        }
    }

    /// Stores the comments of the pull request the factory has not seen.
    fn store_unseen(&self, slug: &TaskSlug, review: &PullRequestReview) -> Result<(), TaskError> {
        let stored = self.comments.list(slug)?;
        ReviewComment::unseen(&stored, &review.comments)
            .iter()
            .try_for_each(|comment| self.comments.insert(slug, comment))?;
        Ok(())
    }

    /// The task with its route decided on this pull request, and the
    /// pull request labelled with it.
    fn routed(&self, task: Task, review: &PullRequestReview) -> Result<Task, TaskError> {
        let basis = self.decider.basis(&task, review)?;
        let routed = match &task.route {
            Some(route) if route.is_decided_on(&basis) => task,
            _ => {
                let route = self.decider.decide(&task, review)?;
                task.with_route(route, self.clock.now())
            }
        };
        if let Some(route) = &routed.route {
            self.label(review, route.kind)?;
        }
        Ok(routed)
    }

    fn label(&self, review: &PullRequestReview, kind: RouteKind) -> Result<(), TaskError> {
        let other = match kind {
            RouteKind::Auto => RouteKind::Human,
            RouteKind::Human => RouteKind::Auto,
        };
        let has = |kind: RouteKind| review.labels.iter().any(|label| label == kind.label());
        if !has(kind) || has(other) {
            self.pull_requests.label(&review.pull_request, kind)?;
        }
        Ok(())
    }

    /// Hands the waiting comments to the round, then moves the task to
    /// revise, or blocks it at the round cap.
    fn send_to_revise(
        &self,
        task: Task,
        reasons: Vec<ReviseReason>,
        config: &FactoryConfig,
    ) -> Result<Task, TaskError> {
        let max_rounds = config.review.max_rounds;
        if task.revise_rounds < max_rounds {
            let round = task.revise_round + 1;
            self.comments
                .list(&task.slug)?
                .into_iter()
                .filter(ReviewComment::waits)
                .try_for_each(|comment| {
                    self.comments.save(&task.slug, &comment.handed_to(round))
                })?;
        }
        Ok(task.send_to_revise(reasons, max_rounds, self.clock.now()))
    }

    /// Rebases the branch onto its base and pushes it; a rebase or a push
    /// that could not be done is a revise round's work, any other failure
    /// fails the watch.
    fn bring_up_to_date(&self, task: Task, config: &FactoryConfig) -> Result<Task, TaskError> {
        let worktree = Worktree::for_task(&task.slug, &config.base_branch);
        if self.rebase_stopped(&worktree)? || self.push_refused(&worktree)? {
            return self.send_to_revise(task, vec![ReviseReason::Rebase], config);
        }
        Ok(task.rebased(&config.base_branch, self.clock.now()))
    }

    /// Rebases the branch onto its fetched base; true if it could not:
    /// the worktree has uncommitted files, or the rebase stopped on a
    /// conflict, and was aborted.
    fn rebase_stopped(&self, worktree: &Worktree) -> Result<bool, TaskError> {
        if (self.worktrees.find(worktree)?).is_some_and(|state| !state.is_clean()) {
            return Ok(true);
        }
        self.worktrees.rebase(worktree)?;
        if self.worktrees.find_rebase_in_progress(worktree)?.is_none() {
            return Ok(false);
        }
        self.worktrees.abort_rebase(worktree)?;
        Ok(true)
    }

    /// Pushes the branch; true if `origin` refused it because the branch
    /// moved there since the worktree last saw it. Any other failed push
    /// fails with its own error.
    fn push_refused(&self, worktree: &Worktree) -> Result<bool, TaskError> {
        let Err(failed) = self.worktrees.push(worktree) else {
            return Ok(false);
        };
        match self.worktrees.find_remote_branch(worktree) {
            Ok(Some(branch)) if branch.has_moved() => Ok(true),
            _ => Err(failed.into()),
        }
    }

    /// Merges a task in merging, after checking again that it is ready.
    fn merge(&self, task: Task, config: &FactoryConfig) -> Result<Task, TaskError> {
        let now = self.clock.now();
        let Some(review) = self.read_review(&task.slug, config)? else {
            return Ok(task.postpone_merge("the pull request is gone".to_string(), now));
        };
        self.store_unseen(&task.slug, &review)?;
        let task = self.routed(task, &review)?;
        let comments = self.comments.list(&task.slug)?;
        match ReviewVerdict::of(&task, &review, &comments) {
            ReviewVerdict::Ready { .. } => {}
            not_ready => return Ok(task.postpone_merge(postponed_because(&not_ready), now)),
        }
        let method = self.merge_method(config)?;
        match self.pull_requests.merge(&review.pull_request, method) {
            Err(error) => Ok(task.fail_merge(format!("{error:#}"), now)),
            Ok(()) => {
                // Merged now, whatever the watch read before: a blocked
                // clean-up must not leave the task showing it open.
                let merged = task.with_pull_request_state(PullRequestState::Merged);
                self.cleaned_up(merged, &review, config, |task| task.merged(method, now))
            }
        }
    }

    /// A pull request merged by someone else: closed as merged outside, or
    /// as merged by the factory when it was merging it.
    fn merged_elsewhere(
        &self,
        task: Task,
        review: &PullRequestReview,
        config: &FactoryConfig,
    ) -> Result<Task, TaskError> {
        let now = self.clock.now();
        match task.phase {
            Phase::Merging => {
                let method = self.merge_method(config)?;
                self.cleaned_up(task, review, config, |task| task.merged(method, now))
            }
            _ => self.cleaned_up(task, review, config, |task| task.merged_outside(now)),
        }
    }

    /// Removes the worktree and branch, then closes the task as `close`
    /// says; work that would be lost blocks it instead: uncommitted files,
    /// or a branch not at the pull request's head, which may hold commits
    /// made after it.
    fn cleaned_up(
        &self,
        task: Task,
        review: &PullRequestReview,
        config: &FactoryConfig,
        close: impl FnOnce(Task) -> Task,
    ) -> Result<Task, TaskError> {
        let worktree = Worktree::for_task(&task.slug, &config.base_branch);
        let pull_request_head = &review.pull_request.head;
        match self.worktrees.find(&worktree)? {
            Some(state) if state.is_clean() && &state.head != pull_request_head => {
                let reason = format!(
                    "the task's branch is at {} but its pull request at {}: commits on it \
                     would be lost; push or drop them, then close again",
                    short(&state.head),
                    short(pull_request_head)
                );
                return Ok(task.block_cleanup(reason, self.clock.now()));
            }
            _ => {}
        }
        match self.closer.clean_up(&task) {
            Ok(()) => Ok(close(task)),
            Err(error @ TaskError::WorkWouldBeLost { .. }) => {
                Ok(task.block_cleanup(error.to_string(), self.clock.now()))
            }
            Err(error) => Err(error),
        }
    }

    /// The project's merge method, or the first the repository allows.
    fn merge_method(&self, config: &FactoryConfig) -> Result<MergeMethod, TaskError> {
        match config.merging.method {
            Some(method) => Ok(method),
            None => {
                let allowed = self.pull_requests.find_merge_methods()?;
                Ok(MergeMethod::preferred(&allowed).unwrap_or(MergeMethod::Squash))
            }
        }
    }
}

/// `route auto`, or `route human, approved by <login>`.
fn ready_note(approved_by: Option<String>) -> String {
    match approved_by {
        Some(login) => format!("route human, approved by {login}"),
        None => "route auto".to_string(),
    }
}

/// Why a task in merging is not ready any more.
fn postponed_because(verdict: &ReviewVerdict) -> String {
    match verdict {
        ReviewVerdict::Revise(reasons) => reasons
            .iter()
            .map(|reason| reason.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        ReviewVerdict::Behind => "behind its base branch".to_string(),
        ReviewVerdict::Waiting(wait) => format!("waiting for {}", wait.as_str()),
        ReviewVerdict::Merged => "merged".to_string(),
        ReviewVerdict::Closed => "closed".to_string(),
        ReviewVerdict::Ready { .. } => "ready".to_string(),
    }
}
