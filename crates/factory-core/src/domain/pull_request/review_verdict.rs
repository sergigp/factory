use super::checks_state::ChecksState;
use super::mergeability::Mergeability;
use super::pull_request_review::PullRequestReview;
use super::pull_request_state::PullRequestState;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::task::Task;

/// What a watch does with a task in review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewVerdict {
    Merged,
    Closed,
    Revise(Vec<ReviseReason>),
    /// Behind its base branch and nothing else: the factory rebases it.
    Behind,
    Ready {
        approved_by: Option<String>,
    },
    Waiting(ReviewWait),
}

impl ReviewVerdict {
    /// Pure: what the watch does with a task in review. `comments` are the
    /// stored ones, merged with the observed.
    pub fn of(
        task: &Task,
        review: &PullRequestReview,
        comments: &[ReviewComment],
    ) -> ReviewVerdict {
        match review.pull_request.state {
            PullRequestState::Merged => return ReviewVerdict::Merged,
            PullRequestState::Closed => return ReviewVerdict::Closed,
            PullRequestState::Open => {}
        }
        let reasons = revise_reasons(review, comments);
        if !reasons.is_empty() {
            return ReviewVerdict::Revise(reasons);
        }
        if review.behind_base > 0 {
            return ReviewVerdict::Behind;
        }
        if review.checks == ChecksState::Pending {
            return ReviewVerdict::Waiting(ReviewWait::Checks);
        }
        if review.mergeability == Mergeability::Unknown {
            return ReviewVerdict::Waiting(ReviewWait::Mergeability);
        }
        let human = task
            .route
            .as_ref()
            .is_none_or(|route| route.kind == RouteKind::Human);
        match (human, approver(task, review, comments)) {
            (false, _) => ReviewVerdict::Ready { approved_by: None },
            (true, Some(login)) => ReviewVerdict::Ready {
                approved_by: Some(login),
            },
            (true, None) => ReviewVerdict::Waiting(ReviewWait::Approval),
        }
    }
}

/// The reasons for a revise round, in order: rebase, ci, comments.
fn revise_reasons(review: &PullRequestReview, comments: &[ReviewComment]) -> Vec<ReviseReason> {
    let rebase = (review.mergeability == Mergeability::Conflicting).then_some(ReviseReason::Rebase);
    let ci = matches!(review.checks, ChecksState::Failed(_)).then_some(ReviseReason::Ci);
    let waiting = comments
        .iter()
        .any(ReviewComment::waits)
        .then_some(ReviseReason::Comments);
    [rebase, ci, waiting].into_iter().flatten().collect()
}

/// The login of a person who approved after the last push: a GitHub
/// approval of the head commit, or an `/approve` comment after the head
/// commit and after the task last entered review.
fn approver(task: &Task, review: &PullRequestReview, comments: &[ReviewComment]) -> Option<String> {
    let on_github = review
        .approvals
        .iter()
        .find(|approval| !approval.author.bot && approval.commit == review.pull_request.head)
        .map(|approval| approval.author.login.clone());
    let since = task
        .entered_review_at()
        .map_or(review.head_committed_at, |entered| {
            entered.max(review.head_committed_at)
        });
    let by_comment = || {
        comments
            .iter()
            .find(|comment| {
                comment.is_approval()
                    && !comment.from_factory
                    && !comment.author.bot
                    && comment.created_at > since
            })
            .map(|comment| comment.author.login.clone())
    };
    on_github.or_else(by_comment)
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;
    use crate::domain::task::history_entry::HistoryEntry;
    use crate::domain::task::phase::Phase;
    use crate::domain::task::route::{Route, RouteBasis};
    use crate::test_support::{now, some_review, task_in};

    #[test]
    fn it_should_order_revise_reasons_rebase_ci_comments() {
        let review = PullRequestReview {
            mergeability: Mergeability::Conflicting,
            checks: ChecksState::Failed(vec!["lint".to_string()]),
            ..some_review()
        };

        let verdict = ReviewVerdict::of(&task_in(Phase::Review), &review, &[comment(0)]);

        assert_eq!(
            verdict,
            ReviewVerdict::Revise(vec![
                ReviseReason::Rebase,
                ReviseReason::Ci,
                ReviseReason::Comments
            ])
        );
    }

    #[test]
    fn it_should_count_an_approve_comment_only_after_the_head_and_the_review_entry() {
        let entered = Task {
            route: Some(Route {
                kind: RouteKind::Human,
                reasons: vec![],
                set_by_person: true,
                basis: RouteBasis::default(),
            }),
            history: vec![HistoryEntry {
                at: now() + Duration::minutes(10),
                event: "done".to_string(),
                from: Phase::Revise,
                to: Phase::Review,
                note: None,
            }],
            ..task_in(Phase::Review)
        };
        let review = PullRequestReview {
            head_committed_at: now() + Duration::minutes(5),
            ..some_review()
        };
        let approve = |minutes| ReviewComment {
            body: "/approve".to_string(),
            ..comment(minutes)
        };

        let verdicts =
            [1, 7, 11].map(|minutes| ReviewVerdict::of(&entered, &review, &[approve(minutes)]));

        assert_eq!(
            verdicts,
            [
                ReviewVerdict::Waiting(ReviewWait::Approval),
                ReviewVerdict::Waiting(ReviewWait::Approval),
                ReviewVerdict::Ready {
                    approved_by: Some("alice".to_string())
                },
            ]
        );
    }

    #[test]
    fn it_should_count_an_approve_comment_only_after_the_task_last_moved_into_review() {
        let entered = Task {
            route: Some(Route {
                kind: RouteKind::Human,
                reasons: vec![],
                set_by_person: true,
                basis: RouteBasis::default(),
            }),
            history: vec![
                HistoryEntry {
                    at: now() + Duration::minutes(10),
                    event: "done".to_string(),
                    from: Phase::Revise,
                    to: Phase::Review,
                    note: None,
                },
                HistoryEntry {
                    at: now() + Duration::minutes(20),
                    event: "route human".to_string(),
                    from: Phase::Review,
                    to: Phase::Review,
                    note: None,
                },
            ],
            ..task_in(Phase::Review)
        };
        let approve = |minutes| ReviewComment {
            body: "/approve".to_string(),
            ..comment(minutes)
        };

        let verdicts = [10, 15]
            .map(|minutes| ReviewVerdict::of(&entered, &some_review(), &[approve(minutes)]));

        assert_eq!(
            verdicts,
            [
                ReviewVerdict::Waiting(ReviewWait::Approval),
                ReviewVerdict::Ready {
                    approved_by: Some("alice".to_string())
                },
            ]
        );
    }

    /// A comment of alice, `minutes` after the tasks were made.
    fn comment(minutes: i64) -> ReviewComment {
        ReviewComment {
            id: CommentId::new("c7").unwrap(),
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
