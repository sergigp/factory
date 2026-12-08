use std::sync::Arc;

use crate::api::command::Command;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::human_path::HumanPath;
use crate::domain::config::merging_config::MergingConfig;
use crate::domain::config::review_config::ReviewConfig;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::finding::severity::Severity;
use crate::domain::pull_request::check_result::CheckResult;
use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::posted_comment::PostedComment;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_activity::PullRequestActivity;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::pull_request::review_state::ReviewState;
use crate::domain::pull_request::submitted_review_state::SubmittedReviewState;
use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::phase::Phase;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::route_reason::RouteReason;
use crate::domain::task::task::Task;
use crate::domain::task::waiting_for::WaitingFor;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    REVIEW_HEAD, after, check_run, config_repository, finding, finding_repository, now, slug,
    task_repository,
};
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_decide_the_route_when_it_first_sees_the_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        labels: vec![],
        ..auto_review()
    };
    let review: PullRequestActivity = pr.clone().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        review.clone(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(decided_auto()),
        ..after(
            read_as(unrouted, pr),
            "route auto",
            Phase::Review,
            Phase::Review,
            Some(""),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (vec![expected], vec![(review.pull_request, RouteKind::Auto)])
    );
}

#[test]
fn it_should_decide_human_for_touched_human_paths_and_failing_human_checks() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        files: vec!["migrations/0003_due.sql".to_string()],
        ..auto_review()
    };
    let review: PullRequestActivity = pr.clone().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        review.clone(),
    ));
    let api = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["coverage"])),
            ..watching(&dir, pull_requests.clone())
        },
    );
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![
                RouteReason::HumanPath {
                    file: "migrations/0003_due.sql".to_string(),
                    glob: "migrations/**".to_string(),
                },
                RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                },
            ],
            set_by_person: false,
            basis: basis(),
        }),
        ..after(
            read_as(unrouted, pr),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("touches migrations/0003_due.sql (migrations/**); human check 'coverage' failed"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (
            vec![expected],
            vec![(review.pull_request, RouteKind::Human)]
        )
    );
}

#[test]
fn it_should_decide_human_for_a_task_stored_as_published_without_complexity() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let legacy = Task {
        route: None,
        reported_risks: vec![],
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&legacy));
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::NoComplexity],
            set_by_person: false,
            basis: RouteBasis {
                reports: 0,
                ..basis()
            },
        }),
        ..after(
            read_as(legacy, pr.clone()),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("no complexity reported"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_merge_a_ready_task_on_an_auto_route() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let review: PullRequestActivity = auto_review().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        review.clone(),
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
    let expected = merged(reviewing(), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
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
    config_repository(
        &dir,
        &FactoryConfig {
            merging: MergingConfig { method: None },
            ..solo()
        },
    );
    let tasks = task_repository(&dir, &[reviewing()]);
    let review: PullRequestActivity = auto_review().into();
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_activity(&slug(), review.clone())
            .allowing(MergeMethod::Merge),
    );
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = merged(reviewing(), "route auto", "merge");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Merge)]
        )
    );
}

#[test]
fn it_should_wait_for_approval_on_a_human_route() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        human_review().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..human_reviewing()
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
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
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        approved_pr().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(
        read_as(human_reviewing(), approved_pr()),
        "route human, approved by alice",
        "squash",
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_merge_a_human_route_approved_with_an_approve_comment() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let approve = PostedComment {
        body: "/approve\nlooks good".to_string(),
        created_at: now() + chrono::Duration::minutes(5),
        ..posted("c40", "sergi")
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![approve],
            ..human_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(
        human_reviewing(),
        "route human, approved by sergi",
        "squash",
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_ignore_an_approval_before_the_last_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let outdated = ReviewPr {
        reviews: vec![approval("alice", false, "a1b2c3")],
        ..human_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        outdated.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..read_as(human_reviewing(), outdated)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_ignore_an_approval_from_a_bot() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let by_a_bot = ReviewPr {
        reviews: vec![approval("ci-bot[bot]", true, REVIEW_HEAD)],
        ..human_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        by_a_bot.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..read_as(human_reviewing(), by_a_bot)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_ignore_an_approval_from_a_bot_the_project_lists() {
    let dir = TestFactoryDir::new();
    let mut config = solo();
    config.review.bots = vec!["coderabbit".to_string()];
    config_repository(&dir, &config);
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let by_a_listed_bot = ReviewPr {
        reviews: vec![approval("coderabbit", false, REVIEW_HEAD)],
        ..human_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        by_a_listed_bot.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..read_as(human_reviewing(), by_a_listed_bot)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_block_a_task_in_review_if_the_merge_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let review: PullRequestActivity = auto_review().into();
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_activity(&slug(), review.clone())
            .failing_merge("Head branch was modified"),
    );
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        blocked: Some("merge failed: Head branch was modified".to_string()),
        phase: Phase::Review,
        ..after(
            ready(reviewing(), "route auto"),
            "merge failed",
            Phase::Merging,
            Phase::Review,
            Some("Head branch was modified"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Squash)]
        )
    );
}

#[test]
fn it_should_postpone_the_merge_if_the_task_is_not_ready_any_more() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let merging = ready(reviewing(), "route auto");
    let tasks = task_repository(&dir, std::slice::from_ref(&merging));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        ReviewPr {
            comments: vec![posted("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        phase: Phase::Review,
        ..after(
            merging,
            "merge postponed",
            Phase::Merging,
            Phase::Review,
            Some("comments"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_decide_the_route_again_after_a_finding_outcome_without_a_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered_with_finding("r15", "F4"))
        .unwrap();
    finding_repository(
        &dir,
        &[Finding {
            severity: Severity::Medium,
            ..finding("F4", FindingStatus::Left)
        }],
    );
    let review: PullRequestActivity = auto_review().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        review.clone(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::RevisedFinding {
                finding: FindingId::new("F4").unwrap(),
                severity: Severity::Medium,
            }],
            set_by_person: false,
            basis: RouteBasis {
                revised_findings: vec![(FindingId::new("F4").unwrap(), Severity::Medium)],
                ..basis()
            },
        }),
        ..after(
            reviewing(),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("revise finding F4 is medium"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            pull_requests.merges(),
            pull_requests.labels()
        ),
        (
            vec![expected],
            vec![],
            vec![(review.pull_request, RouteKind::Human)]
        )
    );
}

#[test]
fn it_should_merge_an_auto_route_whose_revise_finding_is_low() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered_with_finding("r15", "F4"))
        .unwrap();
    finding_repository(
        &dir,
        &[Finding {
            severity: Severity::Low,
            ..finding("F4", FindingStatus::Left)
        }],
    );
    let review: PullRequestActivity = auto_review().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        review.clone(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = merged(reviewing(), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Squash)]
        )
    );
}

#[test]
fn it_should_decide_the_route_again_after_a_needs_decision_finding_without_a_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    finding_repository(
        &dir,
        &[Finding {
            asked_human: true,
            ..finding("F5", FindingStatus::Fixed)
        }],
    );
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        auto_review().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::FindingDecided {
                finding: FindingId::new("F5").unwrap(),
            }],
            set_by_person: false,
            basis: RouteBasis {
                decided_findings: vec![FindingId::new("F5").unwrap()],
                ..basis()
            },
        }),
        ..after(
            reviewing(),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("finding F5 needed a decision"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_not_run_human_checks_again_if_the_basis_is_unchanged() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let checks = Arc::new(FakeCheckRunner::passing());
    let api = api_over(
        &dir,
        Ports {
            checks: checks.clone(),
            ..watching(&dir, pull_requests)
        },
    );
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(decided_auto()),
        ..after(
            read_as(unrouted, pr.clone()),
            "route auto",
            Phase::Review,
            Phase::Review,
            Some(""),
        )
    };

    let watches: Vec<_> = (0..2)
        .map(|_| api.execute(&here(&dir), Command::Watch { task: task() }))
        .collect();

    assert_eq!(
        watches,
        vec![replied(expected.clone()), replied(expected.clone())]
    );
    assert_eq!((tasks.list().unwrap(), checks.runs()), (vec![expected], 1));
}

#[test]
fn it_should_decide_the_route_again_before_merging_a_new_head() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                ..solo().review
            },
            ..solo()
        },
    );
    let merging = ready(reviewing(), "route auto");
    let tasks = task_repository(&dir, std::slice::from_ref(&merging));
    let first: PullRequestActivity = auto_review().into();
    let pushed = PullRequestActivity {
        pull_request: PullRequest {
            head: "b4d5e6f".to_string(),
            ..first.pull_request.clone()
        },
        files: vec!["migrations/0003_due.sql".to_string()],
        ..first.clone()
    };
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_activity(&slug(), first)
            .changing_after_the_first_read(&slug(), pushed),
    );
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let rerouted = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanPath {
                file: "migrations/0003_due.sql".to_string(),
                glob: "migrations/**".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis {
                head: "b4d5e6f".to_string(),
                ..basis()
            },
        }),
        ..after(
            merging,
            "route human",
            Phase::Merging,
            Phase::Merging,
            Some("touches migrations/0003_due.sql (migrations/**)"),
        )
    };
    let expected = Task {
        phase: Phase::Review,
        ..after(
            rerouted,
            "merge postponed",
            Phase::Merging,
            Phase::Review,
            Some("waiting for approval"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_wait_for_approval_while_a_change_request_on_the_head_stands() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    // The change request's summary, answered in an earlier round.
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered("v92"))
        .unwrap();
    let requested = ReviewPr {
        reviews: vec![
            review(
                "alice",
                false,
                SubmittedReviewState::Approved,
                REVIEW_HEAD,
                1,
            ),
            review(
                "alice",
                false,
                SubmittedReviewState::ChangesRequested,
                REVIEW_HEAD,
                2,
            ),
        ],
        ..human_review()
    };
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        pull_request_status: Some(PullRequestStatus {
            review: ReviewState::ChangesRequested,
            ..open_status()
        }),
        ..human_reviewing()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        requested.into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_decide_human_only_for_the_human_checks_that_fail() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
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
        },
    );
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["coverage"])),
            ..watching(&dir, pull_requests)
        },
    );
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
            set_by_person: false,
            basis: basis(),
        }),
        ..after(
            read_as(unrouted, pr.clone()),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("human check 'coverage' failed"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_a_human_route_whose_reasons_changed() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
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
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        labels: vec!["route:human".to_string()],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["coverage"])),
            ..watching(&dir, pull_requests)
        },
    );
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
            read_as(human, pr.clone()),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("forced by a person; human check 'coverage' failed"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_keep_a_human_route_human_without_history_when_a_rule_stops_applying() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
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
    let pr = ReviewPr {
        checks: vec![check_run("test", CheckResult::Pending)],
        labels: vec!["route:human".to_string()],
        ..auto_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        pr.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        route: Some(Route {
            basis: basis(),
            ..checked
        }),
        waiting_for: Some(ReviewWait::Checks),
        ..read_as(human, pr.clone())
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_stop_waiting_for_approval_once_a_human_route_is_approved() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..human_reviewing()
    };
    let tasks = task_repository(&dir, &[waiting]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        approved_pr().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(
        read_as(human_reviewing(), approved_pr()),
        "route human, approved by alice",
        "squash",
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

fn approved_pr() -> ReviewPr {
    ReviewPr {
        reviews: vec![approval("alice", false, REVIEW_HEAD)],
        ..human_review()
    }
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
