use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_title::TaskTitle;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{now, some_task, task_in, task_repository};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_edit_a_backlog_task() {
    let dir = TestFactoryDir::new();
    let titled = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..some_task()
    };
    let tasks = task_repository(&dir, &[titled]);
    let api = api_over(&dir, Ports::fake(an_hour_later(), dir.playbooks_dir()));
    let command = Command::Edit {
        task: task(),
        description: "  Add due dates and an overdue filter ".to_string(),
    };
    let later = now() + chrono::Duration::hours(1);
    let expected = Task {
        description: TaskDescription::new("Add due dates and an overdue filter").unwrap(),
        title: None,
        history: [
            some_task().history,
            vec![HistoryEntry {
                details: None,
                at: later,
                event: "edited".to_string(),
                from: Phase::Backlog,
                to: Phase::Backlog,
                note: None,
            }],
        ]
        .concat(),
        updated_at: later,
        ..some_task()
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_leave_the_task_as_it_was_if_the_description_is_the_same() {
    let dir = TestFactoryDir::new();
    let titled = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..some_task()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&titled));
    let api = api_over(&dir, Ports::fake(an_hour_later(), dir.playbooks_dir()));
    let command = Command::Edit {
        task: task(),
        description: "  Add due dates \n".to_string(),
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(titled.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![titled]);
}

#[test]
fn it_should_fail_to_edit_a_task_that_started_planning() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
    let command = Command::Edit {
        task: task(),
        description: "Add due dates and an overdue filter".to_string(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot edit a task in planning"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
}

#[test]
fn it_should_fail_to_edit_if_description_is_blank() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let command = Command::Edit {
        task: task(),
        description: "  ".to_string(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "task description must not be empty"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_edit_a_missing_task() {
    let dir = TestFactoryDir::new();
    let command = Command::Edit {
        task: task(),
        description: "Add due dates and an overdue filter".to_string(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
}
