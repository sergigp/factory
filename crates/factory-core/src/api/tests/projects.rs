use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::test_support::{idle, initialise_project, some_task, without_playbooks};
use crate::views::project_view::{ProjectListView, ProjectView};
use crate::views::task_view::TaskListView;

use super::support::*;

#[test]
fn it_should_list_every_project() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(&nowhere(home.path()), Query::Projects);

    assert_eq!(
        response,
        Ok(Reply::Projects(ProjectListView(vec![ProjectView {
            name: "todo-cli".to_string(),
            repository: "/code/todo-cli".to_string(),
            readiness: without_playbooks(),
        }])))
    );
}

#[test]
fn it_should_list_projects_with_their_readiness() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(&nowhere(home.path()), Query::Projects);

    assert_eq!(
        response.as_ref().map(ToString::to_string),
        Ok(format!(
            "todo-cli  /code/todo-cli\n  not ready:\n{}",
            without_playbooks()
                .missing
                .iter()
                .map(|item| format!("    - {item}\n"))
                .collect::<String>()
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Projects(ProjectListView(vec![ProjectView {
            name: "todo-cli".to_string(),
            repository: "/code/todo-cli".to_string(),
            readiness: without_playbooks(),
        }])))
    );
}

#[test]
fn it_should_act_on_the_project_named_from_any_directory() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    save(home.path(), "todo-cli", &[some_task()]);

    let response = outside(home.path()).query(
        &nowhere(home.path()).named("todo-cli"),
        Query::List { waiting: false },
    );

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![idle(some_task())])))
    );
}

#[test]
fn it_should_fail_if_the_project_named_is_unknown() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(
        &nowhere(home.path()).named("api"),
        Query::List { waiting: false },
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotFound,
            "project 'api' not found; `factory projects` lists the projects the factory is set up for"
        ))
    );
}

#[test]
fn it_should_fail_outside_a_repository_if_no_project_is_named() {
    let home = tempfile::tempdir().unwrap();

    let query = outside(home.path()).query(&nowhere(home.path()), Query::List { waiting: false });
    let command = outside(home.path()).execute(&nowhere(home.path()), Command::Init);

    let refusal = ApiError::new(
        ErrorCode::NotInRepository,
        format!(
            "not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository",
            home.path().display()
        ),
    );
    assert_eq!((query, command), (Err(refusal.clone()), Err(refusal)));
}
