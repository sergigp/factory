use std::sync::Arc;

use crate::api::command::Command;
use crate::api::reply::Reply;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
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
