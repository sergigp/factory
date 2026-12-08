use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, config_repository, ready_for_agents, some_config, task_in, task_repository,
    without_playbooks,
};
use crate::views::task_view::TaskView;

use super::support::*;

#[test]
fn it_should_refuse_to_build_in_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);

    let response = api(&dir).execute(&here(&dir), Command::Build { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            format!(
                "project 'repository' is not ready: {}",
                without_playbooks().missing.join("; ")
            )
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::ReadyToBuild)]);
}

#[test]
fn it_should_start_the_build_of_an_approved_plan() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
    let expected = Task {
        phase: Phase::Building,
        ..after(
            task_in(Phase::ReadyToBuild),
            "approved",
            Phase::ReadyToBuild,
            Phase::Building,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), Command::Build { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_fail_to_change_a_task_if_slug_is_invalid() {
    let dir = TestFactoryDir::new();

    let response = api(&dir).execute(
        &here(&dir),
        Command::Build {
            task: "../etc".to_string(),
        },
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "task slug must be kebab-case, start with a letter and be at most 50 \
             characters: '../etc'"
        ))
    );
}
