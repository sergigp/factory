use crate::api::query::Query;
use crate::domain::gate::green_gate::GreenGate;
use crate::domain::review_comment::comment_author::CommentAuthor;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::phase::Phase;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_green_gate_repository::{
    FileGreenGateRepository, GreenGateRepository,
};
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{now, slug, task_in, task_repository};
use crate::views::instructions_view::InstructionsView;

use super::support::*;

#[test]
fn it_should_give_only_the_new_round_s_comments_after_a_capped_task_is_answered() {
    let dir = TestFactoryDir::new();
    let revising = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        revise_rounds: 1,
        revise_round: 4,
        revise_reasons: vec![ReviseReason::Comments],
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    let new_comment = ReviewComment {
        body: "add a test".to_string(),
        round: Some(4),
        ..waiting_comment("c20")
    };
    [answered_comment("r12", 1), new_comment]
        .iter()
        .for_each(|comment| comments.insert(&slug(), comment).unwrap());

    let response = api(&dir).query(&here(&dir), Query::Instructions { task: task() });

    let said = response
        .and_then(InstructionsView::try_from)
        .map(|view| view.instructions);
    assert_eq!(
        said.as_ref().map(|text| (
            text.contains("Revise round 4: comments"),
            text.contains("c20 · "),
            text.contains("r12 · "),
        )),
        Ok((true, true, false))
    );
}

#[test]
fn it_should_show_the_instructions_of_the_phase() {
    let dir = TestFactoryDir::new();
    let building = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, &[building]);

    let response = api(&dir).query(&here(&dir), Query::Instructions { task: task() });

    assert_eq!(
        response
            .and_then(InstructionsView::try_from)
            .map(|view| view
                .instructions
                .lines()
                .skip(2)
                .take(4)
                .collect::<Vec<_>>()
                .join("\n")),
        Ok(
            "Task: add-due-dates\nWorktree: /worktrees/add-due-dates\n\n# Factory: building"
                .to_string()
        )
    );
}

#[test]
fn it_should_tell_verification_to_amend_the_plan_for_a_to_amend_finding() {
    let text = instructions_of(Phase::Verification);

    assert_eq!(
        [
            "to-amend",
            "Decided in verification",
            "factory finding fixed",
            "Never edit the plan"
        ]
        .map(|words| text.contains(words)),
        [true, true, true, false]
    );
}

#[test]
fn it_should_let_building_correct_the_plan_as_the_playbook_says() {
    let text = instructions_of(Phase::Building);

    assert_eq!(
        [
            "Decided while building",
            "Never rewrite the plan to fit the code"
        ]
        .map(|words| text.contains(words)),
        [true, false]
    );
}

#[test]
fn it_should_give_the_revise_round_s_reasons_and_comments_in_the_instructions() {
    let dir = TestFactoryDir::new();
    let revising = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        revise_rounds: 2,
        revise_round: 2,
        revise_reasons: vec![ReviseReason::Ci, ReviseReason::Comments],
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    let of_this_round = ReviewComment {
        author: CommentAuthor {
            login: "alice".to_string(),
            bot: false,
        },
        path: Some("src/todo.rs".to_string()),
        line: Some(42),
        body: "rename this".to_string(),
        ..waiting_comment("r12")
    };
    let factory_reply = ReviewComment {
        from_factory: true,
        round: Some(2),
        ..answered_comment("r13", 2)
    };
    [
        answered_comment("c7", 1),
        ReviewComment {
            round: Some(2),
            ..of_this_round
        },
        factory_reply,
    ]
    .iter()
    .for_each(|comment| comments.insert(&slug(), comment).unwrap());

    let response = api(&dir).query(&here(&dir), Query::Instructions { task: task() });

    assert_eq!(
        response
            .and_then(InstructionsView::try_from)
            .map(|view| view
                .instructions
                .lines()
                .skip(2)
                .take(9)
                .collect::<Vec<_>>()
                .join("\n")),
        Ok([
            "Task: add-due-dates",
            "Worktree: /worktrees/add-due-dates",
            "",
            "Revise round 2: ci, comments",
            "",
            "r12 · alice (person) · src/todo.rs:42",
            "rename this",
            "",
            "# Factory: revise",
        ]
        .join("\n"))
    );
}

fn instructions_of(phase: Phase) -> String {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(phase)]);
    api(&dir)
        .query(&here(&dir), Query::Instructions { task: task() })
        .and_then(InstructionsView::try_from)
        .map(|view| view.instructions)
        .unwrap()
}

#[test]
fn it_should_name_the_green_gate_in_the_verification_brief() {
    let brief = brief_of(Phase::Verification, true);

    assert_eq!(
        brief,
        "Task: add-due-dates\nWorktree: /worktrees/add-due-dates\nGreen gate: 3f2a1c0d9e8f (building)"
    );
}

#[test]
fn it_should_leave_the_brief_alone_without_a_green_gate() {
    let brief = brief_of(Phase::Verification, false);

    assert_eq!(
        brief,
        "Task: add-due-dates\nWorktree: /worktrees/add-due-dates\n"
    );
}

#[test]
fn it_should_name_no_green_gate_outside_verification() {
    let brief = brief_of(Phase::Building, true);

    assert_eq!(
        brief,
        "Task: add-due-dates\nWorktree: /worktrees/add-due-dates\n"
    );
}

#[test]
fn it_should_tell_the_verification_agent_to_run_heavy_commands_through_factory_heavy() {
    let instructions = instructions_of(Phase::Verification);

    assert!(
        instructions.contains("factory heavy <task> -- <command>"),
        "{instructions}"
    );
}

/// The lines of the brief from the task's to the blank line before the
/// prompt.
fn brief_of(phase: Phase, green: bool) -> String {
    let instructions = instructions_in_worktree(phase, green);
    let from_task = &instructions[instructions.find("Task: ").expect("a task line")..];
    let end = from_task.find("\n\n").expect("a blank line");
    let lines = &from_task[..end];
    match lines.contains("Green gate") {
        true => lines.to_string(),
        false => format!("{lines}\n"),
    }
}

fn instructions_in_worktree(phase: Phase, green: bool) -> String {
    let dir = TestFactoryDir::new();
    let stored = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(phase)
    };
    task_repository(&dir, &[stored]);
    if green {
        FileGreenGateRepository::new(dir.paths())
            .save(
                &slug(),
                &GreenGate {
                    commit: "3f2a1c0d9e8f".to_string(),
                    phase: Phase::Building,
                    at: now(),
                },
            )
            .unwrap();
    }
    api(&dir)
        .query(&here(&dir), Query::Instructions { task: task() })
        .and_then(InstructionsView::try_from)
        .map(|view| view.instructions)
        .unwrap()
}
