use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::task::Task;
use crate::domain::task::task_title::TaskTitle;
use crate::infrastructure::repositories::claude_app_agent::InMemoryAppAgent;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{some_task, task_repository};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_title_a_task() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let api = api_over(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );
    let expected = Task {
        title: Some(TaskTitle::new("Due dates for todos").unwrap()),
        ..some_task()
    };

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        agent
            .prompts()
            .iter()
            .map(|prompt| prompt.contains("Add due dates"))
            .collect::<Vec<bool>>(),
        vec![true]
    );
}

#[test]
fn it_should_skip_titling_if_the_task_has_a_title() {
    let dir = TestFactoryDir::new();
    let titled = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..some_task()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&titled));
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let api = api_over(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(titled.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![titled]);
    assert_eq!(agent.prompts(), Vec::<String>::new());
}

#[test]
fn it_should_fail_to_title_if_the_agent_fails() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let api = api_over(
        &dir,
        Ports {
            app_agent: Arc::new(InMemoryAppAgent::failing("not logged in")),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::TitleFailed,
            "no title could be made: not logged in"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_title_if_the_agent_answers_nothing() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let api = api_over(
        &dir,
        Ports {
            app_agent: Arc::new(InMemoryAppAgent::answering("\n  \n")),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::TitleFailed,
            "no title could be made: task title must not be empty"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_title_if_the_task_is_missing() {
    let dir = TestFactoryDir::new();
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let api = api_over(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
    assert_eq!(agent.prompts(), Vec::<String>::new());
}
