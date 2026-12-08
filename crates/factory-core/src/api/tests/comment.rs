use std::sync::Arc;

use crate::api::command::{Command, CommentOutcomeInput};
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::question::question::Question;
use crate::domain::question::question_id::QuestionId;
use crate::domain::question::question_status::QuestionStatus;
use crate::domain::review_comment::comment_author::CommentAuthor;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::git_worktree_repository::FAKE_HEAD;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
use crate::test_support::{
    after, config_repository, finding, finding_repository, now, question, question_repository,
    slug, some_config, task_in, task_repository,
};
use crate::views::comment_view::{CommentListView, CommentView};
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_record_a_comment_outcome_and_post_its_reply() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&revising));
    let waiting = ReviewComment {
        outcome: None,
        ..answered_comment("r12", 1)
    };
    let comments = FileCommentRepository::new(dir.paths());
    comments.insert(&slug(), &waiting).unwrap();
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with(&slug(), open));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let command = Command::Comment {
        task: task(),
        comment: "r12".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "done".to_string(),
            note: "renamed".to_string(),
            reply: Some("Renamed in 3f2a1c0.".to_string()),
            finding: None,
            question: None,
        },
    };
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            reply: Some(CommentId::new("r901").unwrap()),
            ..answered_comment("r12", 1).outcome.unwrap()
        }),
        ..waiting
    };
    let reply = ReviewComment::posted_by_factory(
        CommentId::new("r901").unwrap(),
        CommentAuthor {
            login: "factory".to_string(),
            bot: true,
        },
        "Renamed in 3f2a1c0.".to_string(),
        now(),
    );

    let response = api.execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        pull_requests.replies(),
        vec![(
            CommentId::new("r12").unwrap(),
            "Renamed in 3f2a1c0.".to_string()
        )]
    );
    assert_eq!(comments.list(&slug()).unwrap(), vec![answered, reply]);
    assert_eq!(
        tasks.list().unwrap(),
        vec![after(
            revising,
            "comment r12 done",
            Phase::Revise,
            Phase::Revise,
            Some("renamed")
        )]
    );
}

#[test]
fn it_should_create_a_linked_backlog_task_for_a_follow_up() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "c7");
    let tasks = FileTaskRepository::new(dir.paths());
    let follow_up = TaskSlug::new("export-todos-as-csv").unwrap();
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::FollowUp,
            note: "Export todos as CSV".to_string(),
            finding: None,
            question: None,
            follow_up: Some(follow_up.clone()),
            reply: None,
            at: now(),
        }),
        ..waiting_comment("c7")
    };
    let child = Task {
        follow_up_of: Some(slug()),
        ..Task::create(
            follow_up.clone(),
            TaskDescription::new("Export todos as CSV").unwrap(),
            now(),
        )
        .with_number(TaskNumber::new(1).unwrap())
    };
    let parent = after(
        revising,
        "comment c7 follow-up",
        Phase::Revise,
        Phase::Revise,
        Some("Export todos as CSV (follow-up export-todos-as-csv)"),
    );

    let response = api(&dir).execute(
        &here(&dir),
        comment_command("c7", "follow-up", "Export todos as CSV"),
    );

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        (
            tasks.find(&slug()).unwrap(),
            tasks.find(&follow_up).unwrap()
        ),
        (Some(parent), Some(child))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![answered]
    );
}

#[test]
fn it_should_create_a_follow_up_only_once_no_other_task_is_being_created() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    let creating = TaskLocks::new(dir.paths()).acquire_creation().unwrap();
    let (sent, recorded) = std::sync::mpsc::channel();

    std::thread::scope(|scope| {
        let dir = &dir;
        scope.spawn(move || {
            let response = api(dir).execute(
                &here(dir),
                comment_command("c7", "follow-up", "Export todos as CSV"),
            );
            sent.send(response.is_ok()).unwrap();
        });
        let while_creating = recorded.recv_timeout(std::time::Duration::from_millis(300));
        drop(creating);

        assert_eq!(
            (while_creating.ok(), recorded.recv().ok()),
            (None, Some(true))
        );
    });
}

#[test]
fn it_should_create_the_follow_up_once_if_its_outcome_is_recorded_again() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    let tasks = FileTaskRepository::new(dir.paths());
    let api = api(&dir);
    let follow_up = TaskSlug::new("export-todos-as-csv").unwrap();

    let first = api.execute(
        &here(&dir),
        comment_command("c7", "follow-up", "Export todos as CSV"),
    );
    let again = api.execute(
        &here(&dir),
        comment_command("c7", "follow-up", "Export todos as CSV files"),
    );

    let follow_ups = |reply: Result<Reply, ApiError>| match reply {
        Ok(Reply::Comment(view)) => view.outcome.and_then(|outcome| outcome.follow_up),
        _ => None,
    };
    assert_eq!(
        (follow_ups(first), follow_ups(again)),
        (
            Some("export-todos-as-csv".to_string()),
            Some("export-todos-as-csv".to_string())
        )
    );
    assert_eq!(
        tasks
            .list()
            .unwrap()
            .into_iter()
            .map(|task| (task.slug, task.follow_up_of))
            .collect::<Vec<_>>(),
        vec![(slug(), None), (follow_up, Some(slug()))]
    );
}

#[test]
fn it_should_record_a_finding_outcome_naming_its_finding() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "r15");
    finding_repository(&dir, &[finding("F3", FindingStatus::Left)]);
    let command = Command::Comment {
        task: task(),
        comment: "r15".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "finding".to_string(),
            note: "behaviour change, left to a person".to_string(),
            reply: None,
            finding: Some("F3".to_string()),
            question: None,
        },
    };
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::Finding,
            note: "behaviour change, left to a person".to_string(),
            finding: Some(FindingId::new("F3").unwrap()),
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        }),
        ..waiting_comment("r15")
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![answered]
    );
}

#[test]
fn it_should_fail_to_record_a_question_outcome_without_its_question() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "c7");

    let response = api(&dir).execute(
        &here(&dir),
        comment_command("c7", "question", "which format?"),
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "a question outcome needs --question <id>"
        ))
    );
    assert_eq!(
        (
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (vec![revising], vec![waiting_comment("c7")])
    );
}

#[test]
fn it_should_list_the_comments_of_a_task_without_the_factory_s_replies() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    let comments = FileCommentRepository::new(dir.paths());
    let reply = ReviewComment::posted_by_factory(
        CommentId::new("r901").unwrap(),
        CommentAuthor {
            login: "factory".to_string(),
            bot: true,
        },
        "Renamed.".to_string(),
        now(),
    );
    comments
        .insert(&slug(), &answered_comment("r12", 1))
        .unwrap();
    comments.insert(&slug(), &reply).unwrap();

    let response = api(&dir).query(&here(&dir), Query::Comments { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Comments(CommentListView {
            slug: "add-due-dates".to_string(),
            waiting: 1,
            comments: vec![
                CommentView::from(waiting_comment("c7")),
                CommentView::from(answered_comment("r12", 1)),
            ],
        }))
    );
}

#[test]
fn it_should_record_a_question_outcome_naming_its_question() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    question_repository(
        &dir,
        &[Question {
            phase: Phase::Revise,
            ..question("Q1", QuestionStatus::Open)
        }],
    );
    let command = Command::Comment {
        task: task(),
        comment: "c7".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "question".to_string(),
            note: "asked which format".to_string(),
            reply: None,
            finding: None,
            question: Some("Q1".to_string()),
        },
    };
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::Question,
            note: "asked which format".to_string(),
            finding: None,
            question: Some(QuestionId::new("Q1").unwrap()),
            follow_up: None,
            reply: None,
            at: now(),
        }),
        ..waiting_comment("c7")
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![answered]
    );
}

#[test]
fn it_should_fail_to_record_a_finding_outcome_naming_an_unknown_finding() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "r15");
    finding_repository(&dir, &[finding("F3", FindingStatus::Left)]);
    let command = Command::Comment {
        task: task(),
        comment: "r15".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "finding".to_string(),
            note: "behaviour change, left to a person".to_string(),
            reply: None,
            finding: Some("F9".to_string()),
            question: None,
        },
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::FindingNotFound,
            "finding 'F9' not found"
        ))
    );
    assert_eq!(
        (
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (vec![revising], vec![waiting_comment("r15")])
    );
}

#[test]
fn it_should_fail_to_record_an_outcome_for_an_unknown_comment() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");

    let response = api(&dir).execute(&here(&dir), comment_command("r99", "done", "renamed"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::CommentNotFound,
            "comment 'r99' not found"
        ))
    );
}

#[test]
fn it_should_fail_to_record_a_comment_outcome_outside_revise() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Review)]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &waiting_comment("c7"))
        .unwrap();

    let response = api(&dir).execute(&here(&dir), comment_command("c7", "done", "renamed"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot comment a task in review"
        ))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![waiting_comment("c7")]
    );
}

#[test]
fn it_should_record_nothing_if_the_reply_cannot_be_posted() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "r12");
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let api = api_over(
        &dir,
        Ports {
            pull_requests: Arc::new(
                FakePullRequestRepository::with(&slug(), open).failing_reply("gh is down"),
            ),
            ..ports(&dir)
        },
    );
    let command = Command::Comment {
        task: task(),
        comment: "r12".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "done".to_string(),
            note: "renamed".to_string(),
            reply: Some("Renamed.".to_string()),
            finding: None,
            question: None,
        },
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(ErrorCode::Internal, "gh is down"))
    );
    assert_eq!(
        (
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (vec![revising], vec![waiting_comment("r12")])
    );
}

#[test]
fn it_should_post_no_reply_if_the_follow_up_cannot_be_named_after_the_note() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "r12");
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with(&slug(), open));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let command = Command::Comment {
        task: task(),
        comment: "r12".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "follow-up".to_string(),
            note: "123 !!!".to_string(),
            reply: Some("Left for later.".to_string()),
            finding: None,
            question: None,
        },
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(
        (
            response,
            pull_requests.replies(),
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (
            Err(ApiError::new(
                ErrorCode::InvalidInput,
                "cannot derive a slug from '123 !!!'; pass --slug"
            )),
            vec![],
            vec![revising],
            vec![waiting_comment("r12")]
        )
    );
}

#[test]
fn it_should_refuse_a_comment_outcome_with_a_blank_note() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "c7");

    let response = api(&dir).execute(&here(&dir), comment_command("c7", "done", "  "));

    assert_eq!(
        (
            response,
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (
            Err(ApiError::new(
                ErrorCode::InvalidInput,
                "a comment outcome needs a note that is not blank"
            )),
            vec![revising],
            vec![waiting_comment("c7")]
        )
    );
}

/// A task in its first revise round whose comment `id` waits for an
/// outcome.
fn revising_with_waiting(dir: &TestFactoryDir, id: &str) -> Task {
    config_repository(dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    task_repository(dir, std::slice::from_ref(&revising));
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &waiting_comment(id))
        .unwrap();
    revising
}

fn comment_command(id: &str, outcome: &str, note: &str) -> Command {
    Command::Comment {
        task: task(),
        comment: id.to_string(),
        outcome: CommentOutcomeInput {
            outcome: outcome.to_string(),
            note: note.to_string(),
            reply: None,
            finding: None,
            question: None,
        },
    }
}
