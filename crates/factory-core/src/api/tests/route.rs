use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::config::auto_merge::AutoMerge;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::human_path::HumanPath;
use crate::domain::config::review_config::ReviewConfig;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::phase::Phase;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::route_reason::RouteReason;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::FAKE_HEAD;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, config_repository, reported_risk, slug, some_config, some_review, task_in,
    task_repository,
};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_force_the_route_to_human() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with(&slug(), open.clone()));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let command = Command::Route {
        task: task(),
        route: "human".to_string(),
        reason: Some("touches billing".to_string()),
    };
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson {
                reason: Some("touches billing".to_string()),
            }],
            set_by_person: true,
            basis: RouteBasis {
                head: FAKE_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }),
        ..after(
            task_in(Phase::Review),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("forced by a person: touches billing"),
        )
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(pull_requests.labels(), vec![(open, RouteKind::Human)]);
}

#[test]
fn it_should_set_the_route_back_to_auto_if_no_rule_applies() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::High, &[]));
    let reviewing = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let command = route_command("auto");
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: true,
            basis: RouteBasis {
                head: String::new(),
                reports: 1,
                ..RouteBasis::default()
            },
        }),
        ..after(
            reviewing,
            "route auto",
            Phase::Review,
            Phase::Review,
            Some("set by a person"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_read_the_pull_request_with_the_project_s_bots_to_set_the_route_back_to_auto() {
    let dir = TestFactoryDir::new();
    let mut config = merging_alone(AutoMerge::High, &[]);
    config.review.bots = vec!["coderabbit".to_string()];
    config_repository(&dir, &config);
    let reviewing = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    task_repository(&dir, &[reviewing]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        some_review(),
    ));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    api.execute(&here(&dir), route_command("auto")).unwrap();

    assert_eq!(
        pull_requests.review_bots(),
        vec![vec!["coderabbit".to_string()]]
    );
}

#[test]
fn it_should_force_the_route_to_human_on_the_risks_reported_so_far() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let reviewing = Task {
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson { reason: None }],
            set_by_person: true,
            basis: RouteBasis {
                head: String::new(),
                reports: 1,
                ..RouteBasis::default()
            },
        }),
        ..after(
            reviewing,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("forced by a person"),
        )
    };

    let response = api(&dir).execute(&here(&dir), route_command("human"));

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_fail_to_set_the_route_to_auto_if_a_hard_rule_applies() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::High, &["migrations/**"]));
    let forced = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&forced));
    let review = PullRequestReview {
        files: vec![
            "migrations/0042_due_dates.sql".to_string(),
            "src/todo.rs".to_string(),
        ],
        ..some_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(&slug(), review));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), route_command("auto"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::HumanRouteRequired,
            "the route stays human: touches migrations/0042_due_dates.sql (migrations/**)"
        ))
    );
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (vec![forced], vec![])
    );
}

#[test]
fn it_should_fail_to_set_the_route_to_auto_above_the_project_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::Never, &[]));
    let forced = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&forced));

    let response = api(&dir).execute(&here(&dir), route_command("auto"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::HumanRouteRequired,
            "the route stays human: auto_merge is never"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![forced]);
}

#[test]
fn it_should_fail_to_set_the_route_to_auto_for_a_complexity_above_the_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::Low, &[]));
    let forced = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Medium)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&forced));

    let response = api(&dir).execute(&here(&dir), route_command("auto"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::HumanRouteRequired,
            "the route stays human: complexity medium is above auto_merge = low"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![forced]);
}

#[test]
fn it_should_keep_the_reasons_of_a_human_route_a_person_forces() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let checked = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis::default(),
        }),
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&checked));
    let command = Command::Route {
        task: task(),
        route: "human".to_string(),
        reason: Some("touches billing".to_string()),
    };
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![
                RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                },
                RouteReason::ForcedByPerson {
                    reason: Some("touches billing".to_string()),
                },
            ],
            set_by_person: true,
            basis: RouteBasis::default(),
        }),
        ..after(
            checked,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("human check 'coverage' failed; forced by a person: touches billing"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

/// A route a person forced to human, with no reason given.
fn forced_by_a_person() -> Route {
    Route {
        kind: RouteKind::Human,
        reasons: vec![RouteReason::ForcedByPerson { reason: None }],
        set_by_person: true,
        basis: RouteBasis::default(),
    }
}

/// A config whose pull requests merge alone up to `limit`, unless they
/// touch `human_paths`.
fn merging_alone(limit: AutoMerge, human_paths: &[&str]) -> FactoryConfig {
    FactoryConfig {
        review: ReviewConfig {
            auto_merge: limit,
            human_paths: human_paths
                .iter()
                .map(|glob| HumanPath::new(*glob).unwrap())
                .collect(),
            ..ReviewConfig::default()
        },
        ..some_config()
    }
}

fn route_command(route: &str) -> Command {
    Command::Route {
        task: task(),
        route: route.to_string(),
        reason: None,
    }
}
