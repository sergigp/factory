use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_usage::TaskUsage;
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{config_repository, idle, now, some_config, some_task, task_repository};
use crate::views::task_view::{TaskListView, TaskView};

use super::support::*;

#[test]
fn it_should_add_a_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
        auto_build: false,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(some_task(), 1))))
    );
    assert_eq!(tasks.list().unwrap(), vec![numbered(some_task(), 1)]);
}

#[test]
fn it_should_add_a_task_that_builds_by_itself() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
        auto_build: true,
    };
    let expected = numbered(some_task(), 1).with_auto_build(true);

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            auto_build: true,
            ..TaskView::from(numbered(some_task(), 1))
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_add_a_task_that_waits_for_approval_by_default() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
        auto_build: false,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            auto_build: false,
            ..TaskView::from(numbered(some_task(), 1))
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![numbered(some_task(), 1)]);
}

#[test]
fn it_should_ask_for_a_slug_if_none_can_be_derived() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "123 !!!".to_string(),
        slug: None,
        auto_build: false,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "cannot derive a slug from '123 !!!'; pass --slug"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![]);
}

#[test]
fn it_should_number_the_first_task_of_a_project_one() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[]);

    let response = api(&dir).execute(&here(&dir), add_command());

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(new_one(), 1))))
    );
}

#[test]
fn it_should_number_a_new_task_after_the_highest() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[
            numbered(unnumbered_task("first", 1), 1),
            numbered(unnumbered_task("third", 3), 3),
        ],
    );

    let response = api(&dir).execute(&here(&dir), add_command());

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(new_one(), 4))))
    );
}

#[test]
fn it_should_number_unnumbered_tasks_before_adding_one() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[unnumbered_task("younger", 5), unnumbered_task("older", 1)],
    );

    let response = api(&dir).execute(&here(&dir), add_command());

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(new_one(), 3))))
    );
    assert_eq!(
        numbers_of(&tasks)[1..],
        [
            ("older".to_string(), Some(1)),
            ("younger".to_string(), Some(2))
        ]
    );
}

#[test]
fn it_should_number_unnumbered_tasks_by_creation_date() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[
            unnumbered_task("c-newest", 9),
            unnumbered_task("a-oldest", 1),
            unnumbered_task("b-middle", 5),
        ],
    );

    let response = api(&dir).execute(&here(&dir), Command::NumberTasks);

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![
            idle(numbered(unnumbered_task("a-oldest", 1), 1)),
            idle(numbered(unnumbered_task("b-middle", 5), 2)),
            idle(numbered(unnumbered_task("c-newest", 9), 3)),
        ])))
    );
    assert_eq!(
        numbers_of(&tasks),
        vec![
            ("a-oldest".to_string(), Some(1)),
            ("b-middle".to_string(), Some(2)),
            ("c-newest".to_string(), Some(3)),
        ]
    );
}

#[test]
fn it_should_number_unnumbered_tasks_after_the_highest_number() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[
            numbered(unnumbered_task("old", 1), 5),
            unnumbered_task("two", 2),
            unnumbered_task("three", 3),
        ],
    );

    api(&dir)
        .execute(&here(&dir), Command::NumberTasks)
        .unwrap();

    assert_eq!(
        numbers_of(&tasks),
        vec![
            ("old".to_string(), Some(5)),
            ("two".to_string(), Some(6)),
            ("three".to_string(), Some(7)),
        ]
    );
}

#[test]
fn it_should_keep_the_number_of_a_numbered_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let stored = [
        numbered(unnumbered_task("a", 1), 4),
        numbered(unnumbered_task("b", 2), 2),
    ];
    let tasks = task_repository(&dir, &stored);

    api(&dir)
        .execute(&here(&dir), Command::NumberTasks)
        .unwrap();

    assert_eq!(
        numbers_of(&tasks),
        vec![("a".to_string(), Some(4)), ("b".to_string(), Some(2))]
    );
}

#[test]
fn it_should_add_a_task_in_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &FactoryConfig::initial(dir.paths().root()));
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
        auto_build: false,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(some_task(), 1))))
    );
    assert_eq!(tasks.list().unwrap(), vec![numbered(some_task(), 1)]);
}

#[test]
fn it_should_start_a_new_task_with_zero_usage() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
        auto_build: false,
    };

    api(&dir).execute(&here(&dir), command).unwrap();

    assert_eq!(tasks.list().unwrap()[0].usage, Some(TaskUsage::default()));
}

fn unnumbered_task(slug: &str, minutes: i64) -> Task {
    Task {
        slug: TaskSlug::new(slug).unwrap(),
        created_at: now() + chrono::Duration::minutes(minutes),
        ..some_task()
    }
}

fn numbers_of(tasks: &FileTaskRepository) -> Vec<(String, Option<u32>)> {
    let mut found: Vec<(chrono::DateTime<chrono::Utc>, String, Option<u32>)> = tasks
        .list()
        .unwrap()
        .into_iter()
        .map(|task| {
            (
                task.created_at,
                task.slug.to_string(),
                task.number.map(|number| number.value()),
            )
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .map(|(_, slug, number)| (slug, number))
        .collect()
}

fn new_one() -> Task {
    Task {
        slug: TaskSlug::new("new-one").unwrap(),
        ..some_task()
    }
}

fn add_command() -> Command {
    Command::Add {
        description: "Add due dates".to_string(),
        slug: Some("new-one".to_string()),
        auto_build: false,
    }
}
