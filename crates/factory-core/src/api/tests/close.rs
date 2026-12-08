use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{after, config_repository, slug, some_config, task_in, task_repository};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_close_a_task_in_review_whose_pull_request_is_merged() {
    let blocked_cleanup = Task {
        blocked: Some("the worktree has 1 uncommitted file(s)".to_string()),
        ..task_in(Phase::Merging)
    };
    let closings = [task_in(Phase::Review), blocked_cleanup].map(|closing| {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let tasks = task_repository(&dir, std::slice::from_ref(&closing));
        let merged = PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state: PullRequestState::Merged,
            head: String::new(),
        };
        let api = api_over(
            &dir,
            Ports {
                pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), merged)),
                ..ports(&dir)
            },
        );
        let expected = Task {
            phase: Phase::Closed,
            blocked: None,
            ..after(
                closing.clone(),
                "closed",
                closing.phase,
                Phase::Closed,
                None,
            )
        };

        let response = api.execute(&here(&dir), Command::Close { task: task() });

        (response, tasks.list().unwrap(), expected)
    });

    closings
        .into_iter()
        .for_each(|(response, stored, expected)| {
            assert_eq!(
                (response, stored),
                (
                    Ok(Reply::Task(TaskView::from(expected.clone()))),
                    vec![expected]
                )
            );
        });
}

#[test]
fn it_should_fail_to_close_if_the_branch_has_moved_past_the_pull_request() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
    let merged = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Merged,
        head: "3f2a1c0d9e8b".to_string(),
    };
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 2)
            .at_head("9e8d7c6b5a4f"),
    );
    let api = api_over(
        &dir,
        Ports {
            pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), merged)),
            worktrees: worktrees.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Close { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::WorkWouldBeLost,
            "the task's branch is at 9e8d7c6 but its pull request at 3f2a1c0: commits on it \
             would be lost; push or drop them, then close again",
        ))
    );
    assert_eq!(
        (
            tasks.list().unwrap(),
            worktrees.list(),
            worktrees.branches()
        ),
        (
            vec![task_in(Phase::Review)],
            vec![Worktree::for_task(&slug(), "main")],
            vec![slug()]
        )
    );
}
