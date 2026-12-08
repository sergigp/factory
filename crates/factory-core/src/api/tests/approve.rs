use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    config_repository, slug, some_activity, some_config, task_in, task_repository,
};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_post_an_approve_comment() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let reviewing = task_in(Phase::Review);
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        some_activity(),
    ));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Approve { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(reviewing.clone()))));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.comments()),
        (vec![reviewing], vec!["/approve".to_string()])
    );
}

#[test]
fn it_should_fail_to_approve_a_task_outside_review() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Revise)]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        some_activity(),
    ));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Approve { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot approve a task in revise"
        ))
    );
    assert_eq!(pull_requests.comments(), Vec::<String>::new());
}
