use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::api::Api;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::gate::green_gate::GreenGate;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_finding_repository::{
    FileFindingRepository, FindingRepository,
};
use crate::infrastructure::repositories::file_green_gate_repository::{
    FileGreenGateRepository, GreenGateRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::{
    FAKE_HEAD, InMemoryWorktreeRepository,
};
use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::infrastructure::shared::heavy_slots::{HeavySlotGuard, HeavySlotRepository, HeavySlots};
use crate::test_support::{
    config_repository, eventually, finding, finding_repository, now, slug, some_config, task_in,
    task_repository,
};
use crate::views::gate_view::{GateCheckView, GateView};
use crate::wiring::Ports;

use super::support::*;

/// How long a test waits for what must happen.
const LONG: Duration = Duration::from_secs(30);

#[test]
fn it_should_check_the_gate_without_moving_the_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);

    let response = api(&dir).query(&here(&dir), Query::Gate { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Gate(GateView {
            slug: "add-due-dates".to_string(),
            phase: "planning".to_string(),
            passed: true,
            checks: vec![check("questions answered", "no questions")],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
}

#[test]
fn it_should_pass_the_revise_gate_once_work_is_pushed_and_comments_answered() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    comments
        .insert(&slug(), &answered_comment("r12", 1))
        .unwrap();
    comments
        .insert(&slug(), &answered_comment("c7", 1))
        .unwrap();
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));

    let response = api.query(&here(&dir), Query::Gate { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Gate(GateView {
            slug: "add-due-dates".to_string(),
            phase: "revise".to_string(),
            passed: true,
            checks: vec![
                check("questions answered", "no questions"),
                check("work pushed", "0a1b2c3 pushed"),
                check("comments answered", "2 comment(s) answered"),
                check("findings settled", "no findings"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                check("lint", "cargo clippy"),
            ],
        }))
    );
}

#[test]
fn it_should_check_only_the_current_round_s_comments_in_the_revise_gate() {
    let checks = [true, false].map(comments_answered_in_round_four);

    assert_eq!(
        checks,
        [
            check("comments answered", "1 comment(s) answered"),
            failing("comments answered", "unanswered: c20"),
        ]
    );
}

#[test]
fn it_should_fail_work_pushed_if_the_head_is_not_on_the_pull_request() {
    let response = revise_gate("3f2a1c0d9e8f", &[]);

    assert_eq!(
        response,
        Ok(revise_gate_view(
            failing(
                "work pushed",
                "0a1b2c3 is not pushed: the pull request is at 3f2a1c0"
            ),
            check("comments answered", "no comments this round"),
        ))
    );
}

#[test]
fn it_should_fail_comments_answered_while_a_comment_of_the_round_waits() {
    let waiting = ReviewComment {
        outcome: None,
        ..answered_comment("c7", 1)
    };

    let response = revise_gate(FAKE_HEAD, &[answered_comment("r12", 1), waiting]);

    assert_eq!(
        response,
        Ok(revise_gate_view(
            check("work pushed", "0a1b2c3 pushed"),
            failing("comments answered", "unanswered: c7"),
        ))
    );
}

#[test]
fn it_should_fail_the_verification_gate_while_a_plan_waits_to_be_amended() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Verification)]);
    finding_repository(
        &dir,
        &[
            finding("F1", FindingStatus::Fixed),
            finding("F2", FindingStatus::ToAmend),
        ],
    );
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));

    let response = api.query(&here(&dir), Query::Gate { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Gate(GateView {
            slug: "add-due-dates".to_string(),
            phase: "verification".to_string(),
            passed: false,
            checks: vec![
                check("questions answered", "no questions"),
                check("work committed", "1 commit(s) ahead of main"),
                failing("findings settled", "open: F2 (to-amend)"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                check("lint", "cargo clippy"),
            ],
        }))
    );
}

#[test]
fn it_should_skip_the_commands_on_the_commit_of_the_last_green_gate() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    let first = gate_checks(&api, &dir);
    let second = gate_checks(&api, &dir);

    assert_eq!(first, building_checks(commands_run()));
    assert_eq!(second, building_checks(commands_skipped("building")));
    assert_eq!(runner.runs(), 3);
}

#[test]
fn it_should_run_the_commands_on_a_new_commit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    save_green(&dir, "3f2a1c0d9e8f");
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    let checks = gate_checks(&api, &dir);

    assert_eq!(checks, building_checks(commands_run()));
}

#[test]
fn it_should_run_the_commands_if_the_worktree_has_uncommitted_files() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    save_green(&dir, FAKE_HEAD);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 1, &runner));

    let checks = gate_checks(&api, &dir);

    assert!(!checks[1].passed, "{checks:?}");
    assert_eq!(checks[2..], commands_run());
}

#[test]
fn it_should_still_check_findings_on_the_green_commit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Verification)]);
    save_green(&dir, FAKE_HEAD);
    FileFindingRepository::new(dir.paths())
        .save(&slug(), &finding("F2", FindingStatus::NeedsDecision))
        .unwrap();
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    let checks = gate_checks(&api, &dir);

    assert_eq!(
        checks[2..],
        [
            vec![failing("findings settled", "open: F2 (needs-decision)")],
            commands_skipped("building"),
        ]
        .concat()
    );
}

#[test]
fn it_should_still_run_declared_checks_on_the_green_commit() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::default().with_check("all tasks ticked", "scripts/ticked"),
        ..some_config()
    };
    config_repository(&dir, &config);
    task_repository(&dir, &[task_in(Phase::Building)]);
    save_green(&dir, FAKE_HEAD);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    let checks = gate_checks(&api, &dir);

    assert_eq!(
        checks[2..],
        [
            vec![check("all tasks ticked", "scripts/ticked")],
            commands_skipped("building"),
        ]
        .concat()
    );
    assert_eq!(runner.runs(), 1);
}

#[test]
fn it_should_run_the_commands_if_the_task_has_no_green_gate() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    let checks = gate_checks(&api, &dir);

    assert_eq!(checks, building_checks(commands_run()));
}

#[test]
fn it_should_record_the_commit_of_a_passing_gate() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    gate_checks(&api, &dir);

    assert_eq!(
        green(&dir),
        Some(GreenGate {
            commit: FAKE_HEAD.to_string(),
            phase: Phase::Building,
            at: now(),
        })
    );
}

#[test]
fn it_should_keep_the_last_green_gate_if_the_gate_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    save_green(&dir, "3f2a1c0d9e8f");
    let runner = Arc::new(FakeCheckRunner::failing(&["test"]));
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    gate_checks(&api, &dir);

    assert_eq!(
        green(&dir).map(|green| green.commit),
        Some("3f2a1c0d9e8f".to_string())
    );
}

#[test]
fn it_should_record_no_green_gate_for_a_gate_without_commands() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));

    gate_checks(&api, &dir);

    assert_eq!(green(&dir), None);
}

fn green(dir: &TestFactoryDir) -> Option<GreenGate> {
    FileGreenGateRepository::new(dir.paths())
        .find(&slug())
        .unwrap()
}

#[test]
fn it_should_wait_for_a_slot_before_running_the_commands() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));
    let held = held_slot(&dir);

    let gate = {
        let (api, here) = (api.clone(), here(&dir));
        thread::spawn(move || api.query(&here, Query::Gate { task: task() }))
    };

    assert!(eventually(LONG, || queued(&api, &dir)));
    assert_eq!(runner.runs(), 0);
    drop(held);
    gate.join().unwrap().unwrap();
    assert_eq!(runner.runs(), 3);
    assert!(!queued(&api, &dir));
}

#[test]
fn it_should_not_wait_for_a_slot_if_the_commands_are_skipped() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    save_green(&dir, FAKE_HEAD);
    let runner = Arc::new(FakeCheckRunner::passing());
    let api = api_over(&dir, at_head(&dir, 0, &runner));
    let _held = held_slot(&dir);

    let checks = gate_checks(&api, &dir);

    assert_eq!(checks, building_checks(commands_skipped("building")));
}

/// The machine's only slot, held by another task.
fn held_slot(dir: &TestFactoryDir) -> HeavySlotGuard {
    HeavySlots::new(dir.paths(), dir.home(), 1)
        .acquire(&TaskSlug::new("other-task").unwrap())
        .unwrap()
}

fn queued(api: &Api, dir: &TestFactoryDir) -> bool {
    let Ok(Reply::Task(view)) = api.query(&here(dir), Query::Status { task: task() }) else {
        panic!("the status should reply");
    };
    view.queued_for_slot
}

/// A factory whose task's worktree is at `FAKE_HEAD`.
fn at_head(dir: &TestFactoryDir, uncommitted: u32, runner: &Arc<FakeCheckRunner>) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            uncommitted,
            1,
        )),
        checks: runner.clone(),
        ..ports(dir)
    }
}

fn save_green(dir: &TestFactoryDir, commit: &str) {
    let green = GreenGate {
        commit: commit.to_string(),
        phase: Phase::Building,
        at: now(),
    };
    FileGreenGateRepository::new(dir.paths())
        .save(&slug(), &green)
        .unwrap();
}

fn gate_checks(api: &Api, dir: &TestFactoryDir) -> Vec<GateCheckView> {
    let Ok(Reply::Gate(gate)) = api.query(&here(dir), Query::Gate { task: task() }) else {
        panic!("the gate should reply");
    };
    gate.checks
}

fn building_checks(commands: Vec<GateCheckView>) -> Vec<GateCheckView> {
    [
        vec![
            check("questions answered", "no questions"),
            check("work committed", "1 commit(s) ahead of main"),
        ],
        commands,
    ]
    .concat()
}

fn commands_run() -> Vec<GateCheckView> {
    vec![
        check("build", "cargo build"),
        check("test", "cargo test"),
        check("lint", "cargo clippy"),
    ]
}

fn commands_skipped(phase: &str) -> Vec<GateCheckView> {
    let detail = format!("skipped: 0a1b2c3 passed the {phase} gate");
    ["build", "test", "lint"]
        .map(|name| check(name, &detail))
        .to_vec()
}

/// The `comments answered` check of the gate of a task in revise round 4
/// that went through the review cap once (`revise_rounds` is 1), whose
/// comment `r12` was answered in round 1 and `c20` was handed to round 4
/// and is answered when `c20_answered`.
fn comments_answered_in_round_four(c20_answered: bool) -> GateCheckView {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 4,
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    comments
        .insert(&slug(), &answered_comment("r12", 1))
        .unwrap();
    let c20 = match c20_answered {
        true => answered_comment("c20", 4),
        false => ReviewComment {
            outcome: None,
            ..answered_comment("c20", 4)
        },
    };
    comments.insert(&slug(), &c20).unwrap();
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));

    let Ok(Reply::Gate(gate)) = api.query(&here(&dir), Query::Gate { task: task() }) else {
        panic!("the gate should reply");
    };
    gate.checks
        .into_iter()
        .find(|check| check.name == "comments answered")
        .expect("a comments answered check")
}

/// The revise gate of a task in its first round, with `round` its comments.
fn revise_gate(pull_request_head: &str, round: &[ReviewComment]) -> Result<Reply, ApiError> {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    round
        .iter()
        .for_each(|comment| comments.insert(&slug(), comment).unwrap());
    api_over(&dir, pushed(&dir, pull_request_head)).query(&here(&dir), Query::Gate { task: task() })
}

fn revise_gate_view(pushed: GateCheckView, answered: GateCheckView) -> Reply {
    Reply::Gate(GateView {
        slug: "add-due-dates".to_string(),
        phase: "revise".to_string(),
        passed: false,
        checks: vec![
            check("questions answered", "no questions"),
            pushed,
            answered,
            check("findings settled", "no findings"),
            check("build", "cargo build"),
            check("test", "cargo test"),
            check("lint", "cargo clippy"),
        ],
    })
}
