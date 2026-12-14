use std::sync::Arc;

use crate::api::command::{Command, RiskInput};
use crate::api::reply::Reply;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::next_mover::NextMover;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::report::Report;
use crate::domain::task::reported_risk::ReportedRisk;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::task::Task;
use crate::domain::task_log::logged_check::LoggedCheck;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_green_gate_repository::{
    FileGreenGateRepository, GreenGateRepository,
};
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::{
    FAKE_HEAD, InMemoryWorktreeRepository,
};
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, config_repository, finding, finding_repository, now, reported_in, slug, some_config,
    task_in, task_log_repository, task_repository,
};
use crate::views::advance_view::AdvanceView;
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_store_the_risk_reported_with_done_once_the_gate_passes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: String::new(),
    };
    let api = api_over(
        &dir,
        Ports {
            pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), open)),
            ..ports(&dir)
        },
    );
    let report = Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk: RiskInput {
            complexity: Some("medium".to_string()),
            complexity_reason: Some("touches the scheduler".to_string()),
            deploy_steps: true,
            manual_rollback: false,
        },
    };
    let risk = RiskReport {
        complexity: Complexity::Medium,
        reason: "touches the scheduler".to_string(),
        deploy_steps: true,
        manual_rollback: false,
    };
    let reported = after(
        task_in(Phase::Publishing),
        "reported done",
        Phase::Publishing,
        Phase::Publishing,
        None,
    );
    let expected = Task {
        phase: Phase::Review,
        reported_risks: vec![ReportedRisk {
            at: now(),
            phase: Phase::Publishing,
            risk,
        }],
        pull_request_url: Some("https://example.test/pr/1".to_string()),
        ..after(reported, "done", Phase::Publishing, Phase::Review, None)
    };

    api.execute(&here(&dir), report).unwrap();
    let response = api.execute(&here(&dir), Command::Advance { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Advance(AdvanceView {
            slug: "add-due-dates".to_string(),
            from: "publishing".to_string(),
            to: "review".to_string(),
            moved: true,
            blocked: None,
            waits_on: NextMover::PullRequest,
            checks: vec![
                check("questions answered", "no questions"),
                check("pull request open", "https://example.test/pr/1"),
            ],
            next_steps: vec!["factory route add-due-dates human".to_string()],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_pass_a_verification_round_that_commits_nothing_without_running_the_commands() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(
        &dir,
        Ports {
            worktrees: Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            checks: runner.clone(),
            ..ports(&dir)
        },
    );
    let advance = || {
        api.execute(&here(&dir), report_done(risk_input(None, None, false)))
            .unwrap();
        api.execute(&here(&dir), Command::Advance { task: task() })
            .unwrap()
    };

    advance();
    let Reply::Advance(verified) = advance() else {
        panic!("advance should reply");
    };
    let green = FileGreenGateRepository::new(dir.paths()).find(&slug());

    assert_eq!(verified.to, "publishing");
    assert_eq!(runner.runs(), 3);
    assert_eq!(
        verified.checks[3..],
        ["build", "test", "lint"]
            .map(|name| check(name, "skipped: 0a1b2c3 passed the building gate"))
    );
    assert_eq!(
        green.unwrap().map(|green| green.phase),
        Some(Phase::Building)
    );
    assert_eq!(tasks.list().unwrap()[0].phase, Phase::Publishing);
}

#[test]
fn it_should_log_why_a_verification_round_that_commits_nothing_skipped_the_commands() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let api = api_over(
        &dir,
        Ports {
            worktrees: Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            checks: Arc::new(FakeCheckRunner::passing()),
            ..ports(&dir)
        },
    );
    let advance = || {
        api.execute(&here(&dir), report_done(risk_input(None, None, false)))
            .unwrap();
        api.execute(&here(&dir), Command::Advance { task: task() })
            .unwrap();
    };

    advance();
    advance();
    let last_gate = task_log_repository(&dir)
        .list(&slug())
        .unwrap()
        .into_iter()
        .rev()
        .find_map(|entry| {
            let TaskLogEvent::Gate { passed, checks } = entry.event else {
                return None;
            };
            Some((entry.phase, passed, checks))
        })
        .map(|(phase, passed, checks)| (phase, passed, checks[3..].to_vec()));

    let skipped = |name: &str| LoggedCheck {
        name: name.to_string(),
        passed: true,
        detail: "skipped: 0a1b2c3 passed the building gate".to_string(),
    };
    assert_eq!(
        last_gate,
        Some((
            Phase::Verification,
            true,
            vec![skipped("build"), skipped("test"), skipped("lint")]
        ))
    );
}

#[test]
fn it_should_move_a_task_back_to_review_when_revise_is_done() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let earlier = ReportedRisk {
        at: now(),
        phase: Phase::Publishing,
        risk: RiskReport {
            complexity: Complexity::Low,
            reason: "a one-line fix".to_string(),
            deploy_steps: false,
            manual_rollback: false,
        },
    };
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        reported_risks: vec![earlier.clone()],
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&revising));
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));
    let risk = risk_input(Some("high"), Some("reworked the scheduler"), false);
    let high = RiskReport {
        complexity: Complexity::High,
        reason: "reworked the scheduler".to_string(),
        deploy_steps: false,
        manual_rollback: false,
    };
    let reported = after(
        revising,
        "reported done",
        Phase::Revise,
        Phase::Revise,
        None,
    );
    let expected = Task {
        phase: Phase::Review,
        reported_risks: vec![
            earlier,
            ReportedRisk {
                at: now(),
                phase: Phase::Revise,
                risk: high.clone(),
            },
        ],
        ..after(reported.clone(), "done", Phase::Revise, Phase::Review, None)
    };
    let answered = Task {
        reported: Some(Report {
            outcome: Outcome::Done,
            note: None,
            risk: Some(high),
        }),
        ..reported
    };

    let reporting = api.execute(&here(&dir), report_done(risk));
    let response = api.execute(&here(&dir), Command::Advance { task: task() });

    assert_eq!(reporting, Ok(Reply::Task(TaskView::from(answered))));
    assert_eq!(
        response,
        Ok(Reply::Advance(AdvanceView {
            slug: "add-due-dates".to_string(),
            from: "revise".to_string(),
            to: "review".to_string(),
            moved: true,
            blocked: None,
            waits_on: NextMover::PullRequest,
            checks: vec![
                check("questions answered", "no questions"),
                check("work pushed", "0a1b2c3 pushed"),
                check("comments answered", "no comments this round"),
                check("findings settled", "no findings"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                check("lint", "cargo clippy"),
            ],
            next_steps: vec!["factory route add-due-dates human".to_string()],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_move_to_publishing_once_the_amended_finding_is_fixed() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
    finding_repository(&dir, &[finding("F1", FindingStatus::Fixed)]);
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));
    let report = Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk: risk_input(None, None, false),
    };
    let reported = after(
        task_in(Phase::Verification),
        "reported done",
        Phase::Verification,
        Phase::Verification,
        None,
    );
    let expected = Task {
        phase: Phase::Publishing,
        ..after(
            reported,
            "done",
            Phase::Verification,
            Phase::Publishing,
            None,
        )
    };

    api.execute(&here(&dir), report).unwrap();
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();

    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_advance_a_task_whose_gate_passes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let expected = Task {
        phase: Phase::ReadyToBuild,
        ..after(
            task_in(Phase::Planning),
            "done",
            Phase::Planning,
            Phase::ReadyToBuild,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), Command::Advance { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Advance(AdvanceView {
            slug: "add-due-dates".to_string(),
            from: "planning".to_string(),
            to: "ready-to-build".to_string(),
            moved: true,
            blocked: None,
            waits_on: NextMover::Human,
            checks: vec![check("questions answered", "no questions")],
            next_steps: vec![
                "factory build add-due-dates".to_string(),
                "factory feedback add-due-dates \"<text>\"".to_string()
            ],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_build_a_planned_task_by_itself_if_it_builds_by_itself() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[
            reported_in(Phase::Planning, Outcome::Done, Some("the plan is ready"))
                .with_auto_build(true),
        ],
    );
    let expected = Task {
        phase: Phase::Building,
        ..after(
            task_in(Phase::Planning).with_auto_build(true),
            "auto build",
            Phase::Planning,
            Phase::Building,
            None,
        )
    };

    api(&dir)
        .execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();

    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_carry_the_revised_plan_into_building_if_it_builds_by_itself() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let built = after(
        task_in(Phase::Building).with_auto_build(true),
        "plan-gap",
        Phase::Building,
        Phase::Planning,
        Some("say what overdue means"),
    );
    let built = after(
        built,
        "approved",
        Phase::ReadyToBuild,
        Phase::Building,
        None,
    );
    let sent_back = after(
        built,
        "plan-gap",
        Phase::Building,
        Phase::Planning,
        Some("say what overdue means"),
    );
    let planned = Task {
        phase: Phase::Planning,
        reported: reported_in(Phase::Planning, Outcome::Done, None).reported,
        ..sent_back.clone()
    };
    let tasks = task_repository(&dir, &[planned]);
    let expected = Task {
        phase: Phase::Building,
        ..after(
            Task {
                phase: Phase::Planning,
                ..sent_back
            },
            "auto build",
            Phase::Planning,
            Phase::Building,
            Some("plan revised after: say what overdue means"),
        )
    };

    api(&dir)
        .execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();

    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_keep_a_task_that_builds_by_itself_in_planning_if_its_gate_fails() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::default().with_check("plan validates", "openspec validate"),
            ..some_config()
        },
    );
    let tasks = task_repository(
        &dir,
        &[reported_in(Phase::Planning, Outcome::Done, None).with_auto_build(true)],
    );

    let factory = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["plan validates"])),
            ..ports(&dir)
        },
    );

    factory
        .execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();

    let stored = tasks.list().unwrap().remove(0);
    assert_eq!((stored.phase, stored.failed_gates), (Phase::Planning, 1));
}

#[test]
fn it_should_wait_for_approval_if_the_task_does_not_build_by_itself() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let expected = Task {
        phase: Phase::ReadyToBuild,
        ..after(
            task_in(Phase::Planning),
            "done",
            Phase::Planning,
            Phase::ReadyToBuild,
            None,
        )
    };

    api(&dir)
        .execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();

    assert_eq!(tasks.list().unwrap(), vec![expected]);
}
