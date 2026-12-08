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
use crate::domain::worktree::rebase_stopped::RebaseStopped;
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
        let Some(review) = self.pull_requests.find_review(slug, &config.review.bots)? else {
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
        if task.blocked.is_some() {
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
        let rebased = self
            .worktrees
            .rebase(&worktree)
            .and_then(|_| self.worktrees.push(&worktree));
        match rebased {
            Ok(()) => Ok(task.rebased(&config.base_branch, self.clock.now())),
            Err(stopped) if stopped.is::<RebaseStopped>() => {
                self.send_to_revise(task, vec![ReviseReason::Rebase], config)
            }
            Err(failed) => Err(failed.into()),
        }
    }

    /// Merges a task in merging, after checking again that it is ready.
    fn merge(&self, task: Task, config: &FactoryConfig) -> Result<Task, TaskError> {
        let now = self.clock.now();
        let Some(review) = self
            .pull_requests
            .find_review(&task.slug, &config.review.bots)?
        else {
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
            Ok(()) => self.cleaned_up(task, &review, config, |task| task.merged(method, now)),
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

#[cfg(test)]
mod tests {
    use crate::domain::shared::error_code::ErrorCode;
    use chrono::Duration;

    use super::*;
    use crate::api::error::ApiError;
    use crate::domain::config::auto_merge::AutoMerge;
    use crate::domain::config::human_path::HumanPath;
    use crate::domain::config::merging_config::MergingConfig;
    use crate::domain::config::review_config::ReviewConfig;
    use crate::domain::finding::finding::Finding;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::finding::finding_status::FindingStatus;
    use crate::domain::finding::severity::Severity;
    use crate::domain::pull_request::check_result::CheckResult;
    use crate::domain::pull_request::checks_state::ChecksState;
    use crate::domain::pull_request::ci_check::CiCheck;
    use crate::domain::pull_request::mergeability::Mergeability;
    use crate::domain::pull_request::review_decision::ReviewDecision;
    use crate::domain::pull_request::review_decision_kind::ReviewDecisionKind;
    use crate::domain::pull_request::review_state::ReviewState;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;
    use crate::domain::review_comment::comment_outcome::CommentOutcome;
    use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
    use crate::domain::task::complexity::Complexity;
    use crate::domain::task::review_wait::ReviewWait;
    use crate::domain::task::route::Route;
    use crate::domain::task::route_basis::RouteBasis;
    use crate::domain::task::route_reason::RouteReason;
    use crate::domain::task::waiting_for::WaitingFor;
    use crate::infrastructure::repositories::file_comment_repository::FileCommentRepository;
    use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::infrastructure::shared::task_lock::TaskLocks;
    use crate::test_support::{
        REVIEW_HEAD, after, clock, config_repository, finding, finding_repository, now,
        reported_risk, slug, some_config, some_review, task_in, task_repository,
    };

    #[test]
    fn it_should_record_the_pull_request_status_a_watch_reads() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            waiting_for: Some(ReviewWait::Checks),
            pull_request_status: None,
            ..reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                decisions: vec![approval("alice", false, REVIEW_HEAD)],
                check_runs: vec![
                    ci_check("lint", CheckResult::Passed),
                    ci_check("test", CheckResult::Pending),
                ],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = Task {
            pull_request_status: Some(PullRequestStatus {
                state: PullRequestState::Open,
                review: ReviewState::Approved,
                up_to_date: true,
                checks: vec![
                    ci_check("lint", CheckResult::Passed),
                    ci_check("test", CheckResult::Pending),
                ],
            }),
            ..waiting
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_record_changes_requested_if_a_reviewer_s_latest_decision_requests_them() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            waiting_for: Some(ReviewWait::Approval),
            pull_request_status: None,
            ..human_reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&waiting));
        let decisions = vec![
            decision("alice", false, ReviewDecisionKind::Approved, REVIEW_HEAD, 1),
            decision(
                "bob",
                false,
                ReviewDecisionKind::ChangesRequested,
                REVIEW_HEAD,
                2,
            ),
        ];
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                decisions: decisions.clone(),
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let later = [
            decisions,
            vec![decision(
                "bob",
                false,
                ReviewDecisionKind::Approved,
                REVIEW_HEAD,
                3,
            )],
        ]
        .concat();
        assert_eq!(
            (
                response
                    .unwrap()
                    .pull_request_status
                    .map(|status| status.review),
                ReviewState::of(&later)
            ),
            (Some(ReviewState::ChangesRequested), ReviewState::Approved)
        );
    }

    #[test]
    fn it_should_record_the_pull_request_status_of_a_watch_that_changes_nothing_else() {
        let dir = TestFactoryDir::new();
        let pending = Task {
            waiting_for: Some(ReviewWait::Approval),
            pull_request_status: Some(PullRequestStatus {
                checks: vec![ci_check("test", CheckResult::Pending)],
                ..open_status()
            }),
            ..human_reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&pending));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                check_runs: vec![ci_check("test", CheckResult::Passed)],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = Task {
            pull_request_status: Some(PullRequestStatus {
                checks: vec![ci_check("test", CheckResult::Passed)],
                ..open_status()
            }),
            ..pending
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_record_the_merged_status_of_a_task_merged_outside() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            merged_pr().into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = Task {
            phase: Phase::Closed,
            worktree_path: None,
            ..after(
                read_as(reviewing(), merged_pr()),
                "merged outside",
                Phase::Review,
                Phase::Closed,
                None,
            )
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_leave_a_task_unchanged_while_ci_runs() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests.clone(), worktree(), &[]);

        let expected = Task {
            waiting_for: Some(ReviewWait::Checks),
            ..reviewing()
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (tasks.list().unwrap(), pull_requests.labels()),
            (vec![expected], vec![])
        );
    }

    #[test]
    fn it_should_send_a_task_to_revise_for_a_comment_waiting_for_an_outcome() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("r12", "alice")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (tasks.list().unwrap(), stored_comments(&dir)),
            (vec![expected], vec![observed("r12", "alice").handed_to(1)])
        );
    }

    #[test]
    fn it_should_send_a_task_to_revise_for_changes_requested() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let summary = ReviewComment {
            body: "split this up".to_string(),
            ..observed("v31", "alice")
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![summary.clone()],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            (response, stored_comments(&dir)),
            (
                Ok(revised(
                    reviewing(),
                    "comments",
                    vec![ReviseReason::Comments]
                )),
                vec![summary.handed_to(1)]
            )
        );
    }

    #[test]
    fn it_should_send_a_task_to_revise_for_conflicts() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                mergeability: Mergeability::Conflicting,
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(revised(reviewing(), "rebase", vec![ReviseReason::Rebase]))
        );
    }

    #[test]
    fn it_should_send_a_task_to_revise_for_red_ci() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Failed(vec!["test".to_string()]),
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(revised(reviewing(), "ci", vec![ReviseReason::Ci]))
        );
    }

    #[test]
    fn it_should_send_a_task_to_revise_once_for_several_reasons() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                mergeability: Mergeability::Conflicting,
                checks: ChecksState::Failed(vec!["lint".to_string()]),
                comments: vec![observed("r12", "alice"), observed("c7", "bob")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = revised(
            reviewing(),
            "rebase, ci, comments",
            vec![
                ReviseReason::Rebase,
                ReviseReason::Ci,
                ReviseReason::Comments,
            ],
        );
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (tasks.list().unwrap(), stored_comments(&dir)),
            (
                vec![expected],
                vec![
                    observed("r12", "alice").handed_to(1),
                    observed("c7", "bob").handed_to(1)
                ]
            )
        );
    }

    #[test]
    fn it_should_rebase_and_push_a_task_that_is_only_behind() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                behind_base: 2,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = worktree();

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        assert_eq!(
            (response, worktrees.rebased(), worktrees.pushed()),
            (
                Ok(after(
                    read_as(reviewing(), behind_pr()),
                    "rebased",
                    Phase::Review,
                    Phase::Review,
                    Some("onto main")
                )),
                vec![slug()],
                vec![slug()]
            )
        );
    }

    #[test]
    fn it_should_send_a_task_to_revise_if_its_rebase_stops() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                behind_base: 2,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                .failing_rebase("CONFLICT (content): src/todo.rs"),
        );

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        assert_eq!(
            (response, worktrees.pushed()),
            (
                Ok(revised(
                    read_as(reviewing(), behind_pr()),
                    "rebase",
                    vec![ReviseReason::Rebase]
                )),
                vec![]
            )
        );
    }

    #[test]
    fn it_should_fail_the_watch_if_the_base_of_a_behind_task_cannot_be_fetched() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                behind_base: 2,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                .failing_fetch("`git fetch origin main` failed: Could not resolve host"),
        );

        let response = watch(&dir, pull_requests, worktrees, &[]);

        assert_eq!(
            (response, tasks.list().unwrap()),
            (
                Err(ApiError::new(
                    ErrorCode::Internal,
                    "`git fetch origin main` failed: Could not resolve host"
                )),
                vec![reviewing()]
            )
        );
    }

    #[test]
    fn it_should_not_wait_on_a_comment_with_an_outcome_or_a_factory_reply() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let comments = FileCommentRepository::new(dir.paths());
        let answered = answered("r12");
        let reply = ReviewComment {
            from_factory: true,
            ..observed("r14", "sergi")
        };
        comments.insert(&slug(), &answered).unwrap();
        comments.insert(&slug(), &reply).unwrap();
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("r12", "alice"), observed("r14", "sergi")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(response.map(|task| task.phase), Ok(Phase::Closed));
        assert_eq!(stored_comments(&dir), vec![answered, reply]);
    }

    #[test]
    fn it_should_wait_on_a_new_comment_in_an_answered_thread() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        FileCommentRepository::new(dir.paths())
            .insert(&slug(), &answered("r12"))
            .unwrap();
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("r12", "alice"), observed("r13", "alice")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            (response, stored_comments(&dir)),
            (
                Ok(revised(
                    reviewing(),
                    "comments",
                    vec![ReviseReason::Comments]
                )),
                vec![answered("r12"), observed("r13", "alice").handed_to(1)]
            )
        );
    }

    #[test]
    fn it_should_decide_the_route_when_it_first_sees_the_task() {
        let dir = TestFactoryDir::new();
        let unrouted = Task {
            route: None,
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&unrouted));
        let review: PullRequestReview = ReviewPr {
            checks: ChecksState::Pending,
            labels: vec![],
            ..auto_review()
        }
        .into();
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            review.clone(),
        ));

        let response = watch(&dir, pull_requests.clone(), worktree(), &[]);

        let expected = Task {
            waiting_for: Some(ReviewWait::Checks),
            route: Some(auto_route()),
            ..after(
                unrouted,
                "route auto",
                Phase::Review,
                Phase::Review,
                Some(""),
            )
        };
        assert_eq!(
            (response, pull_requests.labels()),
            (Ok(expected), vec![(review.pull_request, RouteKind::Auto)])
        );
    }

    #[test]
    fn it_should_decide_human_for_touched_human_paths_and_failing_human_checks() {
        let dir = TestFactoryDir::new();
        let unrouted = Task {
            route: None,
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&unrouted));
        let config = FactoryConfig {
            review: ReviewConfig {
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                files: vec!["migrations/0003_due.sql".to_string()],
                labels: vec!["route:auto".to_string()],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch_with(
            &dir,
            &config,
            pull_requests.clone(),
            worktree(),
            &["coverage"],
        );

        let reasons = vec![
            RouteReason::HumanPath {
                file: "migrations/0003_due.sql".to_string(),
                glob: "migrations/**".to_string(),
            },
            RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            },
        ];
        assert_eq!(
            response.map(|task| task.route.map(|route| (route.kind, route.reasons))),
            Ok(Some((RouteKind::Human, reasons)))
        );
        assert_eq!(
            pull_requests
                .labels()
                .into_iter()
                .map(|(_, kind)| kind)
                .collect::<Vec<_>>(),
            vec![RouteKind::Human]
        );
    }

    #[test]
    fn it_should_keep_a_human_route_human_when_a_rule_stops_applying() {
        let dir = TestFactoryDir::new();
        let checked = Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis {
                head: "an-older-head".to_string(),
                reports: 1,
                ..RouteBasis::default()
            },
        };
        let human = Task {
            route: Some(checked.clone()),
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&human));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                labels: vec!["route:human".to_string()],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response.map(|task| task.route),
            Ok(Some(Route {
                basis: basis(),
                ..checked
            }))
        );
    }

    #[test]
    fn it_should_decide_human_for_a_task_stored_as_published_without_complexity() {
        let dir = TestFactoryDir::new();
        let legacy = Task {
            route: None,
            reported_risks: vec![],
            ..reviewing()
        };
        task_repository(&dir, &[legacy]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response.map(|task| task.route.map(|route| (route.kind, route.reasons))),
            Ok(Some((RouteKind::Human, vec![RouteReason::NoComplexity])))
        );
    }

    #[test]
    fn it_should_merge_a_ready_task_on_an_auto_route() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let review: PullRequestReview = auto_review().into();
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            review.clone(),
        ));
        let worktrees = worktree();

        let response = watch(&dir, pull_requests.clone(), worktrees.clone(), &[]);

        let expected = merged(reviewing(), "route auto", "squash");
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (
                tasks.list().unwrap(),
                pull_requests.merges(),
                worktrees.branches()
            ),
            (
                vec![expected],
                vec![(review.pull_request, MergeMethod::Squash)],
                vec![]
            )
        );
    }

    #[test]
    fn it_should_merge_with_the_repository_s_method_if_none_is_set() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let config = FactoryConfig {
            merging: MergingConfig { method: None },
            ..solo()
        };
        let pull_requests = Arc::new(
            FakePullRequestRepository::with_review(&slug(), auto_review().into())
                .allowing(MergeMethod::Merge),
        );

        let response = watch_with(&dir, &config, pull_requests.clone(), worktree(), &[]);

        assert_eq!(
            (
                response,
                pull_requests
                    .merges()
                    .into_iter()
                    .map(|(_, method)| method)
                    .collect::<Vec<_>>()
            ),
            (
                Ok(merged(reviewing(), "route auto", "merge")),
                vec![MergeMethod::Merge]
            )
        );
    }

    #[test]
    fn it_should_wait_for_approval_on_a_human_route() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[human_reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            human_review().into(),
        ));

        let response = watch(&dir, pull_requests.clone(), worktree(), &[]);

        let expected = Task {
            waiting_for: Some(ReviewWait::Approval),
            ..human_reviewing()
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (
                tasks.list().unwrap(),
                expected.waits_on(),
                pull_requests.merges()
            ),
            (vec![expected.clone()], WaitingFor::Human, vec![])
        );
    }

    #[test]
    fn it_should_merge_a_human_route_approved_on_github_after_the_last_push() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[human_reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                decisions: vec![approval("alice", false, REVIEW_HEAD)],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(merged(
                read_as(human_reviewing(), approved_pr()),
                "route human, approved by alice",
                "squash"
            ))
        );
    }

    #[test]
    fn it_should_merge_a_human_route_approved_with_an_approve_comment() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[human_reviewing()]);
        let approve = ReviewComment {
            body: "/approve\nlooks good".to_string(),
            created_at: now() + Duration::minutes(5),
            ..observed("c40", "sergi")
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![approve],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(merged(
                human_reviewing(),
                "route human, approved by sergi",
                "squash"
            ))
        );
    }

    #[test]
    fn it_should_ignore_an_approval_before_the_last_push() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[human_reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                decisions: vec![approval("alice", false, "a1b2c3")],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response.map(|task| task.waiting_for),
            Ok(Some(ReviewWait::Approval))
        );
    }

    #[test]
    fn it_should_ignore_an_approval_from_a_bot() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[human_reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                decisions: vec![approval("ci-bot[bot]", true, REVIEW_HEAD)],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response.map(|task| task.waiting_for),
            Ok(Some(ReviewWait::Approval))
        );
    }

    #[test]
    fn it_should_block_a_task_in_review_if_the_merge_fails() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(
            FakePullRequestRepository::with_review(&slug(), auto_review().into())
                .failing_merge("Head branch was modified"),
        );

        let response = watch(&dir, pull_requests.clone(), worktree(), &[]);

        let merging = ready(reviewing(), "route auto");
        let expected = Task {
            blocked: Some("merge failed: Head branch was modified".to_string()),
            phase: Phase::Review,
            ..after(
                merging,
                "merge failed",
                Phase::Merging,
                Phase::Review,
                Some("Head branch was modified"),
            )
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (tasks.list().unwrap(), pull_requests.merges()),
            (
                vec![expected],
                vec![(
                    PullRequestReview::from(auto_review()).pull_request,
                    MergeMethod::Squash
                )]
            )
        );
    }

    #[test]
    fn it_should_postpone_the_merge_if_the_task_is_not_ready_any_more() {
        let dir = TestFactoryDir::new();
        let merging = ready(reviewing(), "route auto");
        task_repository(&dir, std::slice::from_ref(&merging));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("c9", "bob")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests.clone(), worktree(), &[]);

        assert_eq!(
            (response, pull_requests.merges()),
            (
                Ok(Task {
                    phase: Phase::Review,
                    ..after(
                        merging,
                        "merge postponed",
                        Phase::Merging,
                        Phase::Review,
                        Some("comments")
                    )
                }),
                vec![]
            )
        );
    }

    #[test]
    fn it_should_close_a_task_merged_outside_the_factory() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                state: PullRequestState::Merged,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = worktree();

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        assert_eq!(
            (response, worktrees.branches()),
            (
                Ok(Task {
                    phase: Phase::Closed,
                    worktree_path: None,
                    ..after(
                        read_as(reviewing(), merged_pr()),
                        "merged outside",
                        Phase::Review,
                        Phase::Closed,
                        None
                    )
                }),
                vec![]
            )
        );
    }

    #[test]
    fn it_should_close_a_task_whose_pull_request_was_closed_even_if_blocked() {
        let dir = TestFactoryDir::new();
        let blocked = Task {
            blocked: Some("round cap reached in review".to_string()),
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&blocked));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                state: PullRequestState::Closed,
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(Task {
                phase: Phase::Closed,
                blocked: None,
                worktree_path: None,
                ..after(
                    read_as(
                        blocked,
                        ReviewPr {
                            state: PullRequestState::Closed,
                            ..auto_review()
                        }
                    ),
                    "pull request closed",
                    Phase::Review,
                    Phase::Closed,
                    None
                )
            })
        );
    }

    #[test]
    fn it_should_block_a_merged_task_whose_worktree_has_uncommitted_files() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            auto_review().into(),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            1,
            1,
        ));

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        let merging = ready(reviewing(), "route auto");
        assert_eq!(
            (response, worktrees.branches()),
            (
                Ok(Task {
                    blocked: Some(
                        "the task's worktree has 1 uncommitted file(s) that would be lost; \
                         commit or delete them, then close again"
                            .to_string()
                    ),
                    ..merging
                }),
                vec![slug()]
            )
        );
    }

    #[test]
    fn it_should_block_a_task_in_review_at_the_round_cap() {
        let dir = TestFactoryDir::new();
        let thrice = Task {
            revise_rounds: 3,
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&thrice));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("c9", "bob")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = Task {
            blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
            ..after(
                thrice,
                "round cap reached",
                Phase::Review,
                Phase::Review,
                Some("comments"),
            )
        };
        assert_eq!(
            (response, stored_comments(&dir)),
            (Ok(expected.clone()), vec![observed("c9", "bob")])
        );
        assert_eq!(expected.waits_on(), WaitingFor::Human);
    }

    #[test]
    fn it_should_start_a_round_again_once_a_capped_task_is_answered() {
        let dir = TestFactoryDir::new();
        let capped = Task {
            revise_rounds: 3,
            blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
            ..reviewing()
        };
        let answered = capped.answer(None, None, now()).unwrap();
        task_repository(&dir, std::slice::from_ref(&answered));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("c9", "bob")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(answered.revise_rounds, 0);
        assert_eq!(
            response,
            Ok(revised(answered, "comments", vec![ReviseReason::Comments]))
        );
    }

    #[test]
    fn it_should_stamp_comments_with_a_round_number_an_answer_does_not_reset() {
        let dir = TestFactoryDir::new();
        let capped = Task {
            revise_rounds: 3,
            revise_round: 3,
            blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
            ..reviewing()
        };
        let answered_cap = capped.answer(None, None, now()).unwrap();
        task_repository(&dir, std::slice::from_ref(&answered_cap));
        let first = answered("r12");
        FileCommentRepository::new(dir.paths())
            .insert(&slug(), &first)
            .unwrap();
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("r12", "alice"), observed("c20", "bob")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response.map(|task| (task.phase, task.revise_rounds, task.revise_round)),
            Ok((Phase::Revise, 1, 4))
        );
        assert_eq!(
            stored_comments(&dir),
            vec![first, observed("c20", "bob").handed_to(4)]
        );
    }

    #[test]
    fn it_should_decide_the_route_again_after_a_finding_outcome_without_a_push() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        FileCommentRepository::new(dir.paths())
            .insert(&slug(), &answered_with_finding("r15", "F4"))
            .unwrap();
        let medium = Finding {
            severity: Severity::Medium,
            ..finding("F4", FindingStatus::Left)
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            auto_review().into(),
        ));

        let response = watch_found(
            &dir,
            &solo(),
            pull_requests.clone(),
            worktree(),
            Arc::new(FakeCheckRunner::passing()),
            &[medium],
        );

        let reasons = vec![RouteReason::RevisedFinding {
            finding: FindingId::new("F4").unwrap(),
            severity: Severity::Medium,
        }];
        assert_eq!(
            response.map(|task| (
                task.route.map(|route| (route.kind, route.reasons)),
                task.waiting_for,
                task.history.last().map(|entry| entry.event.clone()),
            )),
            Ok((
                Some((RouteKind::Human, reasons)),
                Some(ReviewWait::Approval),
                Some("route human".to_string())
            ))
        );
        assert_eq!(
            (pull_requests.merges(), pull_requests.labels()),
            (
                vec![],
                vec![(
                    PullRequestReview::from(auto_review()).pull_request,
                    RouteKind::Human
                )]
            )
        );
    }

    #[test]
    fn it_should_merge_an_auto_route_whose_revise_finding_is_low() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        FileCommentRepository::new(dir.paths())
            .insert(&slug(), &answered_with_finding("r15", "F4"))
            .unwrap();
        let low = Finding {
            severity: Severity::Low,
            ..finding("F4", FindingStatus::Left)
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            auto_review().into(),
        ));

        let response = watch_found(
            &dir,
            &solo(),
            pull_requests.clone(),
            worktree(),
            Arc::new(FakeCheckRunner::passing()),
            &[low],
        );

        assert_eq!(
            response.map(|task| (
                task.route.map(|route| (route.kind, route.reasons)),
                task.phase
            )),
            Ok((Some((RouteKind::Auto, vec![])), Phase::Closed))
        );
        assert_eq!(
            pull_requests.merges(),
            vec![(
                PullRequestReview::from(auto_review()).pull_request,
                MergeMethod::Squash
            )]
        );
    }

    #[test]
    fn it_should_decide_the_route_again_after_a_needs_decision_finding_without_a_push() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[reviewing()]);
        let decided = Finding {
            asked_human: true,
            ..finding("F5", FindingStatus::Fixed)
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            auto_review().into(),
        ));

        let response = watch_found(
            &dir,
            &solo(),
            pull_requests.clone(),
            worktree(),
            Arc::new(FakeCheckRunner::passing()),
            &[decided],
        );

        let reasons = vec![RouteReason::FindingDecided {
            finding: FindingId::new("F5").unwrap(),
        }];
        assert_eq!(
            response.map(|task| (
                task.route.map(|route| (route.kind, route.reasons)),
                task.phase
            )),
            Ok((Some((RouteKind::Human, reasons)), Phase::Review))
        );
        assert_eq!(pull_requests.merges(), vec![]);
    }

    #[test]
    fn it_should_not_run_human_checks_again_if_the_basis_is_unchanged() {
        let dir = TestFactoryDir::new();
        let unrouted = Task {
            route: None,
            ..reviewing()
        };
        task_repository(&dir, &[unrouted]);
        let config = FactoryConfig {
            review: ReviewConfig {
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                ..auto_review()
            }
            .into(),
        ));
        let checks = Arc::new(FakeCheckRunner::passing());

        let watches: Vec<_> = (0..2)
            .map(|_| {
                watch_found(
                    &dir,
                    &config,
                    pull_requests.clone(),
                    worktree(),
                    checks.clone(),
                    &[],
                )
                .map(|task| task.phase)
            })
            .collect();

        assert_eq!(watches, vec![Ok(Phase::Review), Ok(Phase::Review)]);
        assert_eq!(checks.runs(), 1);
    }

    #[test]
    fn it_should_decide_the_route_again_before_merging_a_new_head() {
        let dir = TestFactoryDir::new();
        let merging = ready(reviewing(), "route auto");
        task_repository(&dir, std::slice::from_ref(&merging));
        let config = FactoryConfig {
            review: ReviewConfig {
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                ..solo().review
            },
            ..solo()
        };
        let first: PullRequestReview = auto_review().into();
        let pushed = PullRequestReview {
            pull_request: crate::domain::pull_request::pull_request::PullRequest {
                head: "b4d5e6f".to_string(),
                ..first.pull_request.clone()
            },
            files: vec!["migrations/0003_due.sql".to_string()],
            ..first.clone()
        };
        let pull_requests = Arc::new(
            FakePullRequestRepository::with_review(&slug(), first)
                .changing_after_the_first_read(&slug(), pushed),
        );

        let response = watch_with(&dir, &config, pull_requests.clone(), worktree(), &[]);

        assert_eq!(
            response.map(|task| (
                task.phase,
                task.route.map(|route| route.kind),
                task.history.last().map(|entry| entry.event.clone()),
            )),
            Ok((
                Phase::Review,
                Some(RouteKind::Human),
                Some("merge postponed".to_string())
            ))
        );
        assert_eq!(pull_requests.merges(), vec![]);
    }

    #[test]
    fn it_should_wait_for_approval_while_a_change_request_on_the_head_stands() {
        let dir = TestFactoryDir::new();
        let human = Task {
            route: Some(Route {
                kind: RouteKind::Human,
                reasons: vec![RouteReason::ForcedByPerson { reason: None }],
                set_by_person: true,
                basis: basis(),
            }),
            ..reviewing()
        };
        task_repository(&dir, &[human]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                decisions: vec![
                    decision("alice", false, ReviewDecisionKind::Approved, REVIEW_HEAD, 1),
                    decision(
                        "alice",
                        false,
                        ReviewDecisionKind::ChangesRequested,
                        REVIEW_HEAD,
                        2,
                    ),
                ],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests.clone(), worktree(), &[]);

        assert_eq!(
            response.map(|task| (task.phase, task.waiting_for)),
            Ok((Phase::Review, Some(ReviewWait::Approval)))
        );
        assert_eq!(pull_requests.merges(), vec![]);
    }

    #[test]
    fn it_should_fail_a_watch_if_gh_fails() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reviewing()]);
        let pull_requests = Arc::new(
            FakePullRequestRepository::with_review(&slug(), auto_review().into())
                .failing_lookup("gh pr view add-due-dates: HTTP 502: Bad Gateway"),
        );

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Err(ApiError::new(
                ErrorCode::Internal,
                "gh pr view add-due-dates: HTTP 502: Bad Gateway"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![reviewing()]);
    }

    #[test]
    fn it_should_decide_human_only_for_the_human_checks_that_fail() {
        let dir = TestFactoryDir::new();
        let unrouted = Task {
            route: None,
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&unrouted));
        let config = FactoryConfig {
            review: ReviewConfig {
                human_checks: [
                    ("coverage".to_string(), "cargo llvm-cov".to_string()),
                    (
                        "migrations".to_string(),
                        "scripts/migrations-safe".to_string(),
                    ),
                ]
                .into_iter()
                .collect(),
                ..solo().review
            },
            ..solo()
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                ..auto_review()
            }
            .into(),
        ));

        let response = watch_with(&dir, &config, pull_requests, worktree(), &["coverage"]);

        assert_eq!(
            response.map(|task| task.route.map(|route| (route.kind, route.reasons))),
            Ok(Some((
                RouteKind::Human,
                vec![RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                }]
            )))
        );
    }

    #[test]
    fn it_should_record_a_human_route_whose_reasons_changed() {
        let dir = TestFactoryDir::new();
        let forced = Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson { reason: None }],
            set_by_person: true,
            basis: RouteBasis {
                head: "an-older-head".to_string(),
                reports: 1,
                ..RouteBasis::default()
            },
        };
        let human = Task {
            route: Some(forced.clone()),
            ..reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&human));
        let config = FactoryConfig {
            review: ReviewConfig {
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        };
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                labels: vec!["route:human".to_string()],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch_with(&dir, &config, pull_requests, worktree(), &["coverage"]);

        let expected = Task {
            route: Some(Route {
                reasons: vec![
                    RouteReason::ForcedByPerson { reason: None },
                    RouteReason::HumanCheckFailed {
                        check: "coverage".to_string(),
                    },
                ],
                basis: basis(),
                ..forced
            }),
            waiting_for: Some(ReviewWait::Checks),
            ..after(
                human,
                "route human",
                Phase::Review,
                Phase::Review,
                Some("forced by a person; human check 'coverage' failed"),
            )
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_record_no_history_if_the_route_is_decided_again_unchanged() {
        let dir = TestFactoryDir::new();
        let checked = Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis {
                head: "an-older-head".to_string(),
                reports: 1,
                ..RouteBasis::default()
            },
        };
        let human = Task {
            route: Some(checked.clone()),
            ..reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&human));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                checks: ChecksState::Pending,
                labels: vec!["route:human".to_string()],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = Task {
            route: Some(Route {
                basis: basis(),
                ..checked
            }),
            waiting_for: Some(ReviewWait::Checks),
            ..human
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_hand_waiting_comments_to_the_task_s_next_round() {
        let dir = TestFactoryDir::new();
        let once = Task {
            revise_rounds: 1,
            revise_round: 1,
            ..reviewing()
        };
        task_repository(&dir, std::slice::from_ref(&once));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("r12", "alice")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            (response, stored_comments(&dir)),
            (
                Ok(revised(once, "comments", vec![ReviseReason::Comments])),
                vec![ReviewComment {
                    round: Some(2),
                    ..observed("r12", "alice")
                }]
            )
        );
    }

    #[test]
    fn it_should_stop_waiting_for_checks_once_a_task_goes_to_revise() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            waiting_for: Some(ReviewWait::Checks),
            ..reviewing()
        };
        let tasks = task_repository(&dir, &[waiting]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("r12", "alice")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_stop_waiting_for_checks_once_a_task_is_blocked_at_the_round_cap() {
        let dir = TestFactoryDir::new();
        let thrice = Task {
            revise_rounds: 3,
            ..reviewing()
        };
        let waiting = Task {
            waiting_for: Some(ReviewWait::Checks),
            ..thrice.clone()
        };
        task_repository(&dir, &[waiting]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                comments: vec![observed("c9", "bob")],
                ..auto_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(Task {
                blocked: Some(
                    "round cap reached in review: 3 revise round(s); comments".to_string()
                ),
                ..after(
                    thrice,
                    "round cap reached",
                    Phase::Review,
                    Phase::Review,
                    Some("comments"),
                )
            })
        );
    }

    #[test]
    fn it_should_stop_waiting_for_approval_once_a_human_route_is_approved() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            waiting_for: Some(ReviewWait::Approval),
            ..human_reviewing()
        };
        task_repository(&dir, &[waiting]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                decisions: vec![approval("alice", false, REVIEW_HEAD)],
                ..human_review()
            }
            .into(),
        ));

        let response = watch(&dir, pull_requests, worktree(), &[]);

        assert_eq!(
            response,
            Ok(merged(
                read_as(human_reviewing(), approved_pr()),
                "route human, approved by alice",
                "squash"
            ))
        );
    }

    #[test]
    fn it_should_close_a_task_in_merging_as_merged_if_its_pull_request_was_merged_meanwhile() {
        let dir = TestFactoryDir::new();
        let merging = ready(reviewing(), "route auto");
        let tasks = task_repository(&dir, &[merging]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                state: PullRequestState::Merged,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = worktree();

        let response = watch(&dir, pull_requests.clone(), worktrees.clone(), &[]);

        let expected = merged(read_as(reviewing(), merged_pr()), "route auto", "squash");
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (
                tasks.list().unwrap(),
                pull_requests.merges(),
                worktrees.branches()
            ),
            (vec![expected], vec![], vec![])
        );
    }

    #[test]
    fn it_should_block_a_task_merged_outside_whose_worktree_has_uncommitted_files() {
        let dir = TestFactoryDir::new();
        let earlier = Task {
            updated_at: now() - Duration::hours(1),
            ..reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                state: PullRequestState::Merged,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            1,
            1,
        ));

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        let expected = Task {
            blocked: Some(
                "the task's worktree has 1 uncommitted file(s) that would be lost; commit or \
                 delete them, then close again"
                    .to_string(),
            ),
            updated_at: now(),
            ..read_as(earlier, merged_pr())
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (tasks.list().unwrap(), worktrees.branches()),
            (vec![expected], vec![slug()])
        );
    }

    #[test]
    fn it_should_block_a_task_merged_outside_whose_branch_has_moved_past_the_pull_request() {
        let dir = TestFactoryDir::new();
        let earlier = Task {
            updated_at: now() - Duration::hours(1),
            ..reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                state: PullRequestState::Merged,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 2)
                .at_head("9e8d7c6b5a4f"),
        );

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        let expected = Task {
            blocked: Some(
                "the task's branch is at 9e8d7c6 but its pull request at 3f2a1c0: commits on \
                 it would be lost; push or drop them, then close again"
                    .to_string(),
            ),
            updated_at: now(),
            ..read_as(earlier, merged_pr())
        };
        assert_eq!(response, Ok(expected.clone()));
        assert_eq!(
            (tasks.list().unwrap(), worktrees.branches()),
            (vec![expected], vec![slug()])
        );
    }

    #[test]
    fn it_should_leave_a_task_outside_review_and_merging_unwatched() {
        let dir = TestFactoryDir::new();
        let revising = Task {
            phase: Phase::Revise,
            ..reviewing()
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&revising));
        let pull_requests = Arc::new(FakePullRequestRepository::with_review(
            &slug(),
            ReviewPr {
                state: PullRequestState::Merged,
                ..auto_review()
            }
            .into(),
        ));
        let worktrees = worktree();

        let response = watch(&dir, pull_requests, worktrees.clone(), &[]);

        assert_eq!(response, Ok(revising.clone()));
        assert_eq!(
            (tasks.list().unwrap(), worktrees.branches()),
            (vec![revising], vec![slug()])
        );
    }

    /// What a test changes of the pull request every test reads.
    struct ReviewPr {
        state: PullRequestState,
        mergeability: Mergeability,
        behind_base: u32,
        checks: ChecksState,
        files: Vec<String>,
        labels: Vec<String>,
        decisions: Vec<ReviewDecision>,
        comments: Vec<ReviewComment>,
        check_runs: Vec<CiCheck>,
    }

    impl From<ReviewPr> for PullRequestReview {
        fn from(pr: ReviewPr) -> Self {
            let review = some_review();
            PullRequestReview {
                pull_request: crate::domain::pull_request::pull_request::PullRequest {
                    state: pr.state,
                    ..review.pull_request
                },
                mergeability: pr.mergeability,
                behind_base: pr.behind_base,
                checks: pr.checks,
                files: pr.files,
                labels: pr.labels,
                decisions: pr.decisions,
                comments: pr.comments,
                check_runs: pr.check_runs,
                ..review
            }
        }
    }

    /// An open, green, mergeable pull request, labelled `route:auto`.
    fn auto_review() -> ReviewPr {
        ReviewPr {
            state: PullRequestState::Open,
            mergeability: Mergeability::Mergeable,
            behind_base: 0,
            checks: ChecksState::Passed,
            files: vec!["src/todo.rs".to_string()],
            labels: vec!["route:auto".to_string()],
            decisions: vec![],
            comments: vec![],
            check_runs: vec![],
        }
    }

    fn human_review() -> ReviewPr {
        ReviewPr {
            labels: vec!["route:human".to_string()],
            ..auto_review()
        }
    }

    fn basis() -> RouteBasis {
        RouteBasis {
            head: REVIEW_HEAD.to_string(),
            reports: 1,
            ..RouteBasis::default()
        }
    }

    fn auto_route() -> Route {
        Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: false,
            basis: basis(),
        }
    }

    /// What a watch reads of `auto_review`: open, no decision, up to date, no
    /// check runs.
    fn open_status() -> PullRequestStatus {
        PullRequestStatus::of(&auto_review().into())
    }

    fn ci_check(name: &str, result: CheckResult) -> CiCheck {
        CiCheck {
            name: name.to_string(),
            result,
        }
    }

    /// The task as a watch that read `pr` leaves its status.
    fn read_as(task: Task, pr: ReviewPr) -> Task {
        Task {
            pull_request_status: Some(PullRequestStatus::of(&pr.into())),
            ..task
        }
    }

    fn merged_pr() -> ReviewPr {
        ReviewPr {
            state: PullRequestState::Merged,
            ..auto_review()
        }
    }

    fn approved_pr() -> ReviewPr {
        ReviewPr {
            decisions: vec![approval("alice", false, REVIEW_HEAD)],
            ..human_review()
        }
    }

    fn behind_pr() -> ReviewPr {
        ReviewPr {
            behind_base: 2,
            ..auto_review()
        }
    }

    /// A task in review, in its worktree, reported low, on route auto
    /// decided on the pull request every test reads.
    fn reviewing() -> Task {
        Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            reported_risks: vec![reported_risk(Complexity::Low)],
            route: Some(auto_route()),
            pull_request_status: Some(open_status()),
            ..task_in(Phase::Review)
        }
    }

    fn human_reviewing() -> Task {
        Task {
            route: Some(Route {
                kind: RouteKind::Human,
                reasons: vec![RouteReason::ForcedByPerson { reason: None }],
                set_by_person: true,
                basis: basis(),
            }),
            ..reviewing()
        }
    }

    /// A project whose pull requests merge alone, squashed.
    fn solo() -> FactoryConfig {
        FactoryConfig {
            review: ReviewConfig {
                auto_merge: AutoMerge::High,
                ..ReviewConfig::default()
            },
            merging: MergingConfig {
                method: Some(MergeMethod::Squash),
            },
            ..some_config()
        }
    }

    /// The task's clean worktree, its branch at the pull request's head.
    fn worktree() -> Arc<InMemoryWorktreeRepository> {
        Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                .at_head(REVIEW_HEAD),
        )
    }

    fn watch(
        dir: &TestFactoryDir,
        pull_requests: Arc<FakePullRequestRepository>,
        worktrees: Arc<InMemoryWorktreeRepository>,
        failing_checks: &[&str],
    ) -> Result<Task, ApiError> {
        watch_with(dir, &solo(), pull_requests, worktrees, failing_checks)
    }

    /// Watches the task every test uses, with the project's config, the
    /// task's findings as they are in `dir`, and human checks failing as
    /// named.
    fn watch_with(
        dir: &TestFactoryDir,
        config: &FactoryConfig,
        pull_requests: Arc<FakePullRequestRepository>,
        worktrees: Arc<InMemoryWorktreeRepository>,
        failing_checks: &[&str],
    ) -> Result<Task, ApiError> {
        watch_found(
            dir,
            config,
            pull_requests,
            worktrees,
            Arc::new(FakeCheckRunner::failing(failing_checks)),
            &[],
        )
    }

    /// Watches the task every test uses, with `findings` saved for it and
    /// `checks` as the human checks' runner.
    fn watch_found(
        dir: &TestFactoryDir,
        config: &FactoryConfig,
        pull_requests: Arc<FakePullRequestRepository>,
        worktrees: Arc<InMemoryWorktreeRepository>,
        checks: Arc<FakeCheckRunner>,
        findings: &[Finding],
    ) -> Result<Task, ApiError> {
        let tasks = Arc::new(
            crate::infrastructure::repositories::file_task_repository::FileTaskRepository::new(
                dir.paths(),
            ),
        );
        let configs = config_repository(dir, config);
        let comments: Arc<dyn CommentRepository> =
            Arc::new(FileCommentRepository::new(dir.paths()));
        let watcher = PullRequestWatcher::new(
            tasks.clone(),
            configs.clone(),
            pull_requests.clone(),
            worktrees.clone(),
            comments.clone(),
            RouteDecider::new(
                configs.clone(),
                finding_repository(dir, findings),
                comments,
                checks,
            ),
            TaskCloser::new(tasks.clone(), configs, pull_requests, worktrees, clock()),
            Arc::new(TaskLocks::new(dir.paths())),
            clock(),
        );
        watcher.watch(&slug()).map_err(ApiError::from)
    }

    fn stored_comments(dir: &TestFactoryDir) -> Vec<ReviewComment> {
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap()
    }

    /// A comment as a watch reads it: no outcome, round or reply.
    fn observed(id: &str, login: &str) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: login.to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: now(),
            from_factory: false,
            round: None,
            outcome: None,
        }
    }

    fn answered(id: &str) -> ReviewComment {
        observed(id, "alice").handed_to(1).answered(CommentOutcome {
            kind: CommentOutcomeKind::Done,
            note: "renamed".to_string(),
            finding: None,
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        })
    }

    /// A comment answered in round 1 as a finding.
    fn answered_with_finding(id: &str, finding: &str) -> ReviewComment {
        observed(id, "alice").handed_to(1).answered(CommentOutcome {
            kind: CommentOutcomeKind::Finding,
            note: "left to a person".to_string(),
            finding: Some(FindingId::new(finding).unwrap()),
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        })
    }

    fn approval(login: &str, bot: bool, commit: &str) -> ReviewDecision {
        decision(login, bot, ReviewDecisionKind::Approved, commit, 0)
    }

    /// A submitted review `minutes` after the tasks were made.
    fn decision(
        login: &str,
        bot: bool,
        kind: ReviewDecisionKind,
        commit: &str,
        minutes: i64,
    ) -> ReviewDecision {
        ReviewDecision {
            author: CommentAuthor {
                login: login.to_string(),
                bot,
            },
            kind,
            commit: commit.to_string(),
            at: now() + Duration::minutes(minutes),
        }
    }

    /// The task moved to revise for its first round.
    fn revised(task: Task, said: &str, reasons: Vec<ReviseReason>) -> Task {
        let rounds = task.revise_rounds + 1;
        let round = task.revise_round + 1;
        Task {
            phase: Phase::Revise,
            revise_rounds: rounds,
            revise_round: round,
            revise_reasons: reasons,
            note: Some(said.to_string()),
            ..after(task, "revise", Phase::Review, Phase::Revise, Some(said))
        }
    }

    /// The task moved to merging as ready.
    fn ready(task: Task, note: &str) -> Task {
        Task {
            phase: Phase::Merging,
            ..after(
                task,
                "ready to merge",
                Phase::Review,
                Phase::Merging,
                Some(note),
            )
        }
    }

    /// The task merged by the factory with `method`, its worktree gone.
    /// Merged by the factory: the task shows its pull request merged,
    /// whatever the watch read before merging.
    fn merged(task: Task, note: &str, method: &str) -> Task {
        Task {
            phase: Phase::Closed,
            worktree_path: None,
            ..after(
                ready(task, note).with_pull_request_state(PullRequestState::Merged),
                "merged",
                Phase::Merging,
                Phase::Closed,
                Some(method),
            )
        }
    }
}
