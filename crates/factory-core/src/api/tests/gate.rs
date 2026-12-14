use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::FAKE_HEAD;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    config_repository, finding, finding_repository, slug, some_config, task_in, task_repository,
};
use crate::views::gate_view::{GateCheckView, GateView};

use super::support::*;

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
