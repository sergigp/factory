use std::sync::Arc;

use crate::api::command::Command;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::gate::green_gate::GreenGate;
use crate::domain::pull_request::check_result::CheckResult;
use crate::domain::pull_request::ci_check::CiCheck;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::pull_request::review_state::ReviewState;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::route_reason::RouteReason;
use crate::domain::task::task::Task;
use crate::domain::worktree::branch_changes::BranchChanges;
use crate::domain::worktree::worktree::MISSING_WORKTREE;
use crate::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_green_gate_repository::{
    FileGreenGateRepository, GreenGateRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    SLUG, after, config_repository, now, playbook, playbook_repository, ready_for_agents,
    reported_in, reported_risk, slug, some_config, task_in, task_repository,
};
use crate::views::branch_changes_view::BranchChangesView;
use crate::views::green_gate_view::GreenGateView;
use crate::views::plan_gap_view::PlanGapView;
use crate::views::pull_request_status_view::{CiCheckView, PullRequestStatusView};
use crate::views::route_view::RouteView;
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_show_a_task() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build"),
        ..some_config()
    };
    config_repository(&dir, &config);
    let rust_build = playbook(&dir, "rust-build", Phase::Building);
    playbook_repository(&dir, std::slice::from_ref(&rust_build));
    task_repository(&dir, &[task_in(Phase::Building)]);

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook: Some(rust_build.path.display().to_string()),
            ..TaskView::from(task_in(Phase::Building))
        }))
    );
}

#[test]
fn it_should_list_the_report_commands_of_an_agent_phase_with_the_risk_flags_where_asked() {
    let building_dir = TestFactoryDir::new();
    config_repository(&building_dir, &some_config());
    task_repository(&building_dir, &[task_in(Phase::Building)]);
    let revise_dir = TestFactoryDir::new();
    config_repository(&revise_dir, &some_config());
    task_repository(&revise_dir, &[task_in(Phase::Revise)]);

    let responses = [&building_dir, &revise_dir].map(|dir| {
        api(dir)
            .query(&here(dir), Query::Status { task: task() })
            .map(|reply| match reply {
                Reply::Task(view) => view.next_steps,
                other => panic!("not a task: {other:?}"),
            })
    });

    assert_eq!(
        responses,
        [
            Ok(vec![
                "factory report add-due-dates done".to_string(),
                "factory report add-due-dates plan-gap --reason \"<why>\"".to_string(),
                "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
            ]),
            Ok(vec![
                "factory comment add-due-dates <comment-id> \
                 <done|question|follow-up|finding> --note \"<one line>\""
                    .to_string(),
                "factory report add-due-dates done --complexity <low|medium|high> \
                 --complexity-reason \"<why>\""
                    .to_string(),
                "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
            ]),
        ]
    );
}

#[test]
fn it_should_show_the_route_and_next_steps_of_a_task_in_review() {
    let human_dir = TestFactoryDir::new();
    config_repository(&human_dir, &some_config());
    let waiting_for_approval = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanPath {
                file: "migrations/0003_due.sql".to_string(),
                glob: "migrations/**".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis::default(),
        }),
        reported_risks: vec![reported_risk(Complexity::Medium)],
        revise_rounds: 1,
        revise_reasons: vec![ReviseReason::Comments],
        review_wait: Some(ReviewWait::Approval),
        ..task_in(Phase::Review)
    };
    task_repository(&human_dir, std::slice::from_ref(&waiting_for_approval));
    FileCommentRepository::new(human_dir.paths())
        .insert(
            &slug(),
            &ReviewComment {
                round: None,
                ..waiting_comment("c7")
            },
        )
        .unwrap();
    let auto_dir = TestFactoryDir::new();
    config_repository(&auto_dir, &some_config());
    let waiting_for_checks = Task {
        route: Some(Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: false,
            basis: RouteBasis::default(),
        }),
        reported_risks: vec![reported_risk(Complexity::Low)],
        review_wait: Some(ReviewWait::Checks),
        ..task_in(Phase::Review)
    };
    task_repository(&auto_dir, std::slice::from_ref(&waiting_for_checks));

    let responses = [&human_dir, &auto_dir]
        .map(|dir| api(dir).query(&here(dir), Query::Status { task: task() }));

    assert_eq!(
        responses,
        [
            Ok(Reply::Task(TaskView {
                task_dir: Some(human_dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                waits_on: "human".to_string(),
                next_steps: vec![
                    "factory approve add-due-dates".to_string(),
                    "factory route add-due-dates auto".to_string(),
                ],
                route: Some(RouteView {
                    kind: "human".to_string(),
                    reasons: vec!["touches migrations/0003_due.sql (migrations/**)".to_string()],
                    set_by_person: false,
                }),
                complexity: Some("medium".to_string()),
                revise_rounds: 1,
                review_round_cap: Some(3),
                revise_reasons: vec!["comments".to_string()],
                waiting_for: Some("approval".to_string()),
                comments_waiting: 1,
                ..TaskView::from(waiting_for_approval)
            })),
            Ok(Reply::Task(TaskView {
                task_dir: Some(auto_dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                waits_on: "pull-request".to_string(),
                next_steps: vec!["factory route add-due-dates human".to_string()],
                route: Some(RouteView {
                    kind: "auto".to_string(),
                    reasons: vec![],
                    set_by_person: false,
                }),
                complexity: Some("low".to_string()),
                revise_rounds: 0,
                review_round_cap: Some(3),
                revise_reasons: vec![],
                waiting_for: Some("checks".to_string()),
                comments_waiting: 0,
                ..TaskView::from(waiting_for_checks)
            })),
        ]
    );
}

#[test]
fn it_should_say_where_a_plan_gap_sent_the_task_back_from() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[reported_in(Phase::Building, Outcome::PlanGap, Some(GAP))],
    );
    let api = api(&dir);
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let stored = tasks.list().unwrap().remove(0);

    let response = api.query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook_problem: Some(NO_PLANNING_PLAYBOOK.to_string()),
            plan_gap: Some(PlanGapView {
                from: "building".to_string(),
                reason: Some(GAP.to_string()),
            }),
            ..TaskView::from(stored)
        }))
    );
}

#[test]
fn it_should_give_no_plan_gap_once_the_task_is_answered() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[reported_in(Phase::Building, Outcome::PlanGap, Some(GAP))],
    );
    let api = api(&dir);
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    api.execute(
        &here(&dir),
        Command::Answer {
            task: task(),
            answers: vec![],
            decisions: vec![],
            comment: Some("store dates as UTC".to_string()),
        },
    )
    .unwrap();
    let stored = tasks.list().unwrap().remove(0);

    let response = api.query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook_problem: Some(NO_PLANNING_PLAYBOOK.to_string()),
            plan_gap: None,
            ..TaskView::from(stored)
        }))
    );
}

#[test]
fn it_should_give_no_plan_gap_if_the_task_is_blocked_for_another_reason() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(
        &dir,
        &[Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..reported_in(Phase::Building, Outcome::PlanGap, Some(GAP))
        }],
    );
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![]).without_worktree()),
            ..ports(&dir)
        },
    );
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    api.execute(
        &here(&dir),
        Command::Answer {
            task: task(),
            answers: vec![],
            decisions: vec![],
            comment: None,
        },
    )
    .unwrap();
    run(&api, &dir).unwrap();
    let stored = tasks.list().unwrap().remove(0);

    let response = api.query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook: Some(
                playbook(&dir, "openspec-plan", Phase::Planning)
                    .path
                    .display()
                    .to_string()
            ),
            blocked: Some(MISSING_WORKTREE.to_string()),
            plan_gap: None,
            ..TaskView::from(stored)
        }))
    );
}

#[test]
fn it_should_show_what_a_task_s_branch_changes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[in_worktree(Phase::Building)]);
    let ports = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::empty().with_changes(
            &slug(),
            BranchChanges {
                files: 2,
                insertions: 4,
                deletions: 1,
            },
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        TaskView::try_from(response.unwrap()).unwrap().changes,
        Some(BranchChangesView {
            files: 2,
            insertions: 4,
            deletions: 1
        })
    );
}

#[test]
fn it_should_show_no_changes_for_a_task_without_a_worktree() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Backlog)]);
    let ports = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::empty().with_changes(
            &slug(),
            BranchChanges {
                files: 2,
                insertions: 4,
                deletions: 1,
            },
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(TaskView::try_from(response.unwrap()).unwrap().changes, None);
}

#[test]
fn it_should_show_the_pull_request_status_of_a_watched_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[Task {
            pull_request_status: Some(PullRequestStatus {
                state: PullRequestState::Open,
                review: ReviewState::ChangesRequested,
                up_to_date: false,
                checks: vec![
                    CiCheck {
                        name: "lint".to_string(),
                        result: CheckResult::Passed,
                    },
                    CiCheck {
                        name: "test".to_string(),
                        result: CheckResult::Pending,
                    },
                ],
            }),
            ..task_in(Phase::Review)
        }],
    );

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        TaskView::try_from(response.unwrap())
            .unwrap()
            .pull_request_status,
        Some(PullRequestStatusView {
            state: "open".to_string(),
            review: "changes-requested".to_string(),
            up_to_date: false,
            checks: vec![
                CiCheckView {
                    name: "lint".to_string(),
                    result: "passed".to_string()
                },
                CiCheckView {
                    name: "test".to_string(),
                    result: "pending".to_string()
                },
            ],
        })
    );
}

#[test]
fn it_should_show_the_branch_a_cancelled_task_kept() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[after(
            task_in(Phase::Cancelled),
            "cancelled",
            Phase::Building,
            Phase::Cancelled,
            None,
        )],
    );

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        TaskView::try_from(response.unwrap()).unwrap().kept_branch,
        Some(SLUG.to_string())
    );
}

#[test]
fn it_should_show_no_kept_branch_for_a_closed_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[after(
            task_in(Phase::Closed),
            "merged",
            Phase::Merging,
            Phase::Closed,
            None,
        )],
    );

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        TaskView::try_from(response.unwrap()).unwrap().kept_branch,
        None
    );
}

/// Why a task in planning has no playbook in a project with none.
const NO_PLANNING_PLAYBOOK: &str =
    "no playbook declared for planning; set `playbook` under [planning] in the config";

/// Why an agent sent a task back to planning.
const GAP: &str = "the plan never says how dates are stored";

#[test]
fn it_should_show_the_last_green_gate_in_the_status() {
    let with_gate = TestFactoryDir::new();
    let without = TestFactoryDir::new();
    [&with_gate, &without].iter().for_each(|dir| {
        config_repository(dir, &some_config());
        task_repository(dir, &[task_in(Phase::Verification)]);
    });
    FileGreenGateRepository::new(with_gate.paths())
        .save(
            &slug(),
            &GreenGate {
                commit: "3f2a1c0d9e8f".to_string(),
                phase: Phase::Building,
                at: now(),
            },
        )
        .unwrap();

    let shown = [&with_gate, &without].map(|dir| {
        match api(dir).query(&here(dir), Query::Status { task: task() }) {
            Ok(Reply::Task(view)) => view.green_gate,
            other => panic!("not a task: {other:?}"),
        }
    });

    assert_eq!(
        shown,
        [
            Some(GreenGateView {
                commit: "3f2a1c0d9e8f".to_string(),
                phase: "building".to_string(),
                at: AT.to_string(),
            }),
            None
        ]
    );
}
