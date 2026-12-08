use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::domain::pull_request::check_result::CheckResult;
use crate::domain::pull_request::ci_check::CiCheck;
use crate::domain::pull_request::mergeability::Mergeability;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::pull_request::review_state::ReviewState;
use crate::domain::pull_request::submitted_review::SubmittedReview;
use crate::domain::pull_request::submitted_review_state::SubmittedReviewState;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::next_mover::NextMover;
use crate::domain::task::phase::Phase;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::task::Task;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    REVIEW_HEAD, after, check_run, config_repository, now, slug, task_repository,
};
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_record_the_pull_request_status_a_watch_reads() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        review_wait: Some(ReviewWait::Checks),
        pull_request_status: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            checks: vec![
                check_run("lint", CheckResult::Passed),
                check_run("test", CheckResult::Pending),
            ],
            reviews: vec![approval("alice", false, REVIEW_HEAD)],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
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

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_changes_requested_if_a_reviewer_s_latest_decision_requests_them() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        review_wait: Some(ReviewWait::Approval),
        pull_request_status: None,
        ..human_reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    // The change request's summary, answered in an earlier round.
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered("v92"))
        .unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            reviews: vec![
                review(
                    "alice",
                    false,
                    SubmittedReviewState::Approved,
                    REVIEW_HEAD,
                    1,
                ),
                review(
                    "bob",
                    false,
                    SubmittedReviewState::ChangesRequested,
                    REVIEW_HEAD,
                    2,
                ),
            ],
            ..human_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        pull_request_status: Some(PullRequestStatus {
            review: ReviewState::ChangesRequested,
            ..open_status()
        }),
        ..waiting
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_the_pull_request_status_of_a_watch_that_changes_nothing_else() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let pending = Task {
        review_wait: Some(ReviewWait::Approval),
        pull_request_status: Some(PullRequestStatus {
            checks: vec![ci_check("test", CheckResult::Pending)],
            ..open_status()
        }),
        ..human_reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&pending));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            checks: vec![check_run("test", CheckResult::Passed)],
            ..human_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        pull_request_status: Some(PullRequestStatus {
            checks: vec![ci_check("test", CheckResult::Passed)],
            ..open_status()
        }),
        ..pending
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_leave_a_task_unchanged_while_ci_runs() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        review_wait: Some(ReviewWait::Checks),
        ..read_as(reviewing(), pr.clone())
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_send_a_task_to_revise_for_a_comment_waiting_for_an_outcome() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("r12", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![observed("r12", "alice").handed_to(1)])
    );
}

#[test]
fn it_should_send_a_task_to_revise_for_changes_requested() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let requested = ReviewPr {
        reviews: vec![SubmittedReview {
            body: "split this up".to_string(),
            ..review(
                "alice",
                false,
                SubmittedReviewState::ChangesRequested,
                REVIEW_HEAD,
                0,
            )
        }],
        ..auto_review()
    };
    let summary = ReviewComment {
        body: "split this up".to_string(),
        ..observed("v90", "alice")
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        requested.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(
        read_as(reviewing(), requested),
        "comments",
        vec![ReviseReason::Comments],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![summary.handed_to(1)])
    );
}

#[test]
fn it_should_send_a_task_to_revise_for_conflicts() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            mergeability: Mergeability::Conflicting,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "rebase", vec![ReviseReason::Rebase]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_send_a_task_to_revise_for_red_ci() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Failed)],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(
        read_as(reviewing(), pr.clone()),
        "ci",
        vec![ReviseReason::Ci],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_send_a_task_to_revise_once_for_several_reasons() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pr = ReviewPr {
        mergeability: Mergeability::Conflicting,
        checks: vec![check_run("lint", CheckResult::Failed)],
        comments: vec![posted("r12", "alice"), posted("c7", "bob")],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(
        read_as(reviewing(), pr.clone()),
        "rebase, ci, comments",
        vec![
            ReviseReason::Rebase,
            ReviseReason::Ci,
            ReviseReason::Comments,
        ],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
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
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        behind_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = after(
        read_as(reviewing(), behind_pr()),
        "rebased",
        Phase::Review,
        Phase::Review,
        Some("onto main"),
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            worktrees.rebased(),
            worktrees.pushed()
        ),
        (vec![expected], vec![slug()], vec![slug()])
    );
}

#[test]
fn it_should_send_a_task_to_revise_and_abort_its_rebase_if_it_conflicts() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        behind_pr().into(),
    ));
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
            .conflicting_rebase(&["src/todo.rs"]),
    );
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = revised(
        read_as(reviewing(), behind_pr()),
        "rebase",
        vec![ReviseReason::Rebase],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            worktrees.rebased(),
            worktrees.aborted(),
            worktrees.pushed()
        ),
        (vec![expected], vec![], vec![slug()], vec![])
    );
}

#[test]
fn it_should_send_a_task_to_revise_without_rebasing_if_its_worktree_has_uncommitted_files() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        behind_pr().into(),
    ));
    let worktrees = Arc::new(InMemoryWorktreeRepository::with(
        Worktree::for_task(&slug(), "main"),
        2,
        1,
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = revised(
        read_as(reviewing(), behind_pr()),
        "rebase",
        vec![ReviseReason::Rebase],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            worktrees.rebased(),
            worktrees.aborted(),
            worktrees.pushed()
        ),
        (vec![expected], vec![], vec![], vec![])
    );
}

#[test]
fn it_should_send_a_task_to_revise_if_its_push_is_refused_by_its_lease() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        behind_pr().into(),
    ));
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1).refusing_push(),
    );
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = revised(
        read_as(reviewing(), behind_pr()),
        "rebase",
        vec![ReviseReason::Rebase],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            worktrees.rebased(),
            worktrees.aborted(),
            worktrees.pushed()
        ),
        (vec![expected], vec![slug()], vec![], vec![])
    );
}

#[test]
fn it_should_fail_the_watch_if_the_base_of_a_behind_task_cannot_be_fetched() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        behind_pr().into(),
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: Arc::new(
                InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                    .failing_fetch("`git fetch origin main` failed: Could not resolve host"),
            ),
            pull_requests,
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Internal,
            "`git fetch origin main` failed: Could not resolve host"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![reviewing()]);
}

#[test]
fn it_should_not_wait_on_a_comment_with_an_outcome_or_a_factory_reply() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let comments = FileCommentRepository::new(dir.paths());
    let reply = ReviewComment {
        from_factory: true,
        ..observed("r14", "sergi")
    };
    comments.insert(&slug(), &answered("r12")).unwrap();
    comments.insert(&slug(), &reply).unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("r12", "alice"), posted("r14", "sergi")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(reviewing(), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![answered("r12"), reply])
    );
}

#[test]
fn it_should_wait_on_a_new_comment_in_an_answered_thread() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered("r12"))
        .unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("r12", "alice"), posted("r13", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (
            vec![expected],
            vec![answered("r12"), observed("r13", "alice").handed_to(1)]
        )
    );
}

#[test]
fn it_should_close_a_task_merged_outside_the_factory() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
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

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_close_a_task_whose_pull_request_was_closed_even_if_blocked() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let blocked = Task {
        blocked: Some("round cap reached in review".to_string()),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&blocked));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            state: PullRequestState::Closed,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        phase: Phase::Closed,
        blocked: None,
        worktree_path: None,
        ..after(
            read_as(
                blocked,
                ReviewPr {
                    state: PullRequestState::Closed,
                    ..auto_review()
                },
            ),
            "pull request closed",
            Phase::Review,
            Phase::Closed,
            None,
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_block_a_merged_task_whose_worktree_has_uncommitted_files() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        auto_review().into(),
    ));
    let worktrees = Arc::new(InMemoryWorktreeRepository::with(
        Worktree::for_task(&slug(), "main"),
        1,
        1,
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's worktree has 1 uncommitted file(s) that would be lost; commit or \
             delete them, then close again"
                .to_string(),
        ),
        ..ready(reviewing(), "route auto").with_pull_request_state(PullRequestState::Merged)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_block_a_merged_task_whose_branch_has_moved_past_the_pull_request() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        auto_review().into(),
    ));
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 2)
            .at_head("9e8d7c6b5a4f"),
    );
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's branch is at 9e8d7c6 but its pull request at 3f2a1c0: commits on \
             it would be lost; push or drop them, then close again"
                .to_string(),
        ),
        ..ready(reviewing(), "route auto").with_pull_request_state(PullRequestState::Merged)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_block_a_task_in_review_at_the_round_cap() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let thrice = Task {
        revise_rounds: 3,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&thrice));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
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

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            stored_comments(&dir),
            expected.next_mover()
        ),
        (
            vec![expected.clone()],
            vec![observed("c9", "bob")],
            NextMover::Human
        )
    );
}

#[test]
fn it_should_start_a_round_again_once_a_capped_task_is_answered() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let capped = Task {
        revise_rounds: 3,
        blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
        ..reviewing()
    };
    let answered = capped.answer(None, None, now()).unwrap();
    let tasks = task_repository(&dir, std::slice::from_ref(&answered));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(answered, "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), expected.revise_rounds),
        (vec![expected.clone()], 1)
    );
}

#[test]
fn it_should_stamp_comments_with_a_round_number_an_answer_does_not_reset() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let capped = Task {
        revise_rounds: 3,
        revise_round: 3,
        blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
        ..reviewing()
    };
    let answered_cap = capped.answer(None, None, now()).unwrap();
    let tasks = task_repository(&dir, std::slice::from_ref(&answered_cap));
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered("r12"))
        .unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("r12", "alice"), posted("c20", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(answered_cap, "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            (expected.revise_rounds, expected.revise_round),
            stored_comments(&dir)
        ),
        (
            vec![expected.clone()],
            (1, 4),
            vec![answered("r12"), observed("c20", "bob").handed_to(4)]
        )
    );
}

#[test]
fn it_should_fail_a_watch_if_gh_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_activity(&slug(), auto_review().into())
            .failing_lookup("gh pr view add-due-dates: HTTP 502: Bad Gateway"),
    );
    let api = api_over(&dir, watching(&dir, pull_requests));

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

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
fn it_should_hand_waiting_comments_to_the_task_s_next_round() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let once = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&once));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("r12", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(once, "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![observed("r12", "alice").handed_to(2)])
    );
}

#[test]
fn it_should_stop_waiting_for_checks_once_a_task_goes_to_revise() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        review_wait: Some(ReviewWait::Checks),
        ..reviewing()
    };
    let tasks = task_repository(&dir, &[waiting]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("r12", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_stop_waiting_for_checks_once_a_task_is_blocked_at_the_round_cap() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let thrice = Task {
        revise_rounds: 3,
        ..reviewing()
    };
    let waiting = Task {
        review_wait: Some(ReviewWait::Checks),
        ..thrice.clone()
    };
    let tasks = task_repository(&dir, &[waiting]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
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

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_close_a_task_in_merging_as_merged_if_its_pull_request_was_merged_meanwhile() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[ready(reviewing(), "route auto")]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let expected = merged(read_as(reviewing(), merged_pr()), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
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
    config_repository(&dir, &solo());
    let earlier = Task {
        updated_at: now() - chrono::Duration::hours(1),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = Arc::new(InMemoryWorktreeRepository::with(
        Worktree::for_task(&slug(), "main"),
        1,
        1,
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's worktree has 1 uncommitted file(s) that would be lost; commit or \
             delete them, then close again"
                .to_string(),
        ),
        updated_at: now(),
        ..read_as(earlier, merged_pr())
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_block_a_task_merged_outside_whose_branch_has_moved_past_the_pull_request() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let earlier = Task {
        updated_at: now() - chrono::Duration::hours(1),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 2)
            .at_head("9e8d7c6b5a4f"),
    );
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's branch is at 9e8d7c6 but its pull request at 3f2a1c0: commits on \
             it would be lost; push or drop them, then close again"
                .to_string(),
        ),
        updated_at: now(),
        ..read_as(earlier, merged_pr())
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_leave_a_task_outside_review_and_merging_unwatched() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let revising = Task {
        phase: Phase::Revise,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&revising));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(revising.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![revising], vec![slug()])
    );
}

fn ci_check(name: &str, result: CheckResult) -> CiCheck {
    CiCheck {
        name: name.to_string(),
        result,
    }
}

fn merged_pr() -> ReviewPr {
    ReviewPr {
        state: PullRequestState::Merged,
        ..auto_review()
    }
}

fn behind_pr() -> ReviewPr {
    ReviewPr {
        behind_base: 2,
        ..auto_review()
    }
}

fn stored_comments(dir: &TestFactoryDir) -> Vec<ReviewComment> {
    FileCommentRepository::new(dir.paths())
        .list(&slug())
        .unwrap()
}

/// The task moved to revise for its next round.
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
