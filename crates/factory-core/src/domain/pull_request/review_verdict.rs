use chrono::{DateTime, Utc};

use super::checks_state::ChecksState;
use super::mergeability::Mergeability;
use super::pull_request_review::PullRequestReview;
use super::pull_request_state::PullRequestState;
use super::review_decision_kind::ReviewDecisionKind;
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

/// The login of the person whose approval of the head commit stands, when
/// nobody's change request of the head commit does.
///
/// Each person's standing verdict is their latest submitted review
/// (`APPROVED` or `CHANGES_REQUESTED`) or their latest valid `/approve`
/// comment (after the head commit and after the task last entered
/// review), whichever is later. Bots count for nothing.
fn approver(task: &Task, review: &PullRequestReview, comments: &[ReviewComment]) -> Option<String> {
    let head = &review.pull_request.head;
    let since = task
        .entered_review_at()
        .map_or(review.head_committed_at, |entered| {
            entered.max(review.head_committed_at)
        });
    let reviews = review
        .decisions
        .iter()
        .filter(|decision| !decision.author.bot)
        .map(|decision| Standing {
            login: &decision.author.login,
            kind: decision.kind,
            commit: &decision.commit,
            at: decision.at,
        });
    let approvals = comments
        .iter()
        .filter(|comment| {
            comment.is_approval()
                && !comment.from_factory
                && !comment.author.bot
                && comment.created_at > since
        })
        .map(|comment| Standing {
            login: &comment.author.login,
            kind: ReviewDecisionKind::Approved,
            commit: head,
            at: comment.created_at,
        });
    let standing =
        reviews
            .chain(approvals)
            .fold(Vec::new(), |mut standing: Vec<Standing>, verdict| {
                match standing
                    .iter_mut()
                    .find(|other| other.login == verdict.login)
                {
                    Some(other) if verdict.at >= other.at => *other = verdict,
                    Some(_) => {}
                    None => standing.push(verdict),
                }
                standing
            });
    let on_head = || standing.iter().filter(|verdict| verdict.commit == head);
    if on_head().any(|verdict| verdict.kind == ReviewDecisionKind::ChangesRequested) {
        return None;
    }
    on_head()
        .filter(|verdict| verdict.kind == ReviewDecisionKind::Approved)
        .min_by_key(|verdict| verdict.at)
        .map(|verdict| verdict.login.to_string())
}

/// A person's latest verdict of the pull request.
struct Standing<'a> {
    login: &'a str,
    kind: ReviewDecisionKind,
    commit: &'a str,
    at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::domain::pull_request::review_decision::ReviewDecision;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;
    use crate::domain::task::history_entry::HistoryEntry;
    use crate::domain::task::phase::Phase;
    use crate::domain::task::route::Route;
    use crate::domain::task::route_basis::RouteBasis;
    use crate::test_support::{now, some_activity, task_in};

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
                details: None,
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
                    details: None,
                    at: now() + Duration::minutes(10),
                    event: "done".to_string(),
                    from: Phase::Revise,
                    to: Phase::Review,
                    note: None,
                },
                HistoryEntry {
                    details: None,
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

    #[test]
    fn it_should_count_only_each_person_s_latest_decision() {
        let human = human_task();
        let review = |decisions: Vec<ReviewDecision>| PullRequestReview {
            decisions,
            ..some_review()
        };
        let approve_then_change = review(vec![
            decision("alice", ReviewDecisionKind::Approved, 1),
            decision("alice", ReviewDecisionKind::ChangesRequested, 2),
        ]);
        let change_then_approve = review(vec![
            decision("alice", ReviewDecisionKind::ChangesRequested, 1),
            decision("alice", ReviewDecisionKind::Approved, 2),
        ]);
        let lifted_by_comment = review(vec![
            decision("alice", ReviewDecisionKind::Approved, 1),
            decision("alice", ReviewDecisionKind::ChangesRequested, 2),
        ]);
        let approve = ReviewComment {
            body: "/approve".to_string(),
            ..comment(3)
        };

        let verdicts = [
            ReviewVerdict::of(&human, &approve_then_change, &[]),
            ReviewVerdict::of(&human, &change_then_approve, &[]),
            ReviewVerdict::of(&human, &lifted_by_comment, &[approve]),
        ];

        let ready = ReviewVerdict::Ready {
            approved_by: Some("alice".to_string()),
        };
        assert_eq!(
            verdicts,
            [
                ReviewVerdict::Waiting(ReviewWait::Approval),
                ready.clone(),
                ready,
            ]
        );
    }

    #[test]
    fn it_should_not_count_an_approval_while_another_person_s_change_request_stands() {
        let review = PullRequestReview {
            decisions: vec![
                decision("alice", ReviewDecisionKind::Approved, 1),
                decision("bob", ReviewDecisionKind::ChangesRequested, 2),
            ],
            ..some_review()
        };
        let bob_approves = PullRequestReview {
            decisions: [
                review.decisions.clone(),
                vec![decision("bob", ReviewDecisionKind::Approved, 3)],
            ]
            .concat(),
            ..review.clone()
        };

        let verdicts =
            [&review, &bob_approves].map(|review| ReviewVerdict::of(&human_task(), review, &[]));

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

    #[test]
    fn it_should_ignore_a_bot_s_change_request_for_approval() {
        let review = PullRequestReview {
            decisions: vec![
                decision("alice", ReviewDecisionKind::Approved, 1),
                ReviewDecision {
                    author: CommentAuthor {
                        login: "ci-bot[bot]".to_string(),
                        bot: true,
                    },
                    ..decision("x", ReviewDecisionKind::ChangesRequested, 2)
                },
            ],
            ..some_review()
        };

        let verdict = ReviewVerdict::of(&human_task(), &review, &[]);

        assert_eq!(
            verdict,
            ReviewVerdict::Ready {
                approved_by: Some("alice".to_string())
            }
        );
    }

    /// A task in review on a route a person made human.
    fn human_task() -> Task {
        Task {
            route: Some(Route {
                kind: RouteKind::Human,
                reasons: vec![],
                set_by_person: true,
                basis: RouteBasis::default(),
            }),
            ..task_in(Phase::Review)
        }
    }

    /// A review of the head commit by `login`, `minutes` after the tasks
    /// were made.
    fn decision(login: &str, kind: ReviewDecisionKind, minutes: i64) -> ReviewDecision {
        ReviewDecision {
            author: CommentAuthor {
                login: login.to_string(),
                bot: false,
            },
            kind,
            commit: some_review().pull_request.head,
            at: now() + Duration::minutes(minutes),
        }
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

    /// What a watch reads of `some_activity`.
    fn some_review() -> PullRequestReview {
        PullRequestReview::of(some_activity(), &[])
    }
}
