use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use crate::infrastructure::shared::agent_supervisor::{InMemoryAgentSupervisor, SupervisedTask};
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    SLUG, after, config_repository, slug, some_config, some_task, task_in, task_repository,
};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_cancel_a_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let command = Command::Cancel {
        task: task(),
        force: false,
    };
    let expected = Task {
        phase: Phase::Cancelled,
        ..after(
            some_task(),
            "cancelled",
            Phase::Backlog,
            Phase::Cancelled,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_stop_the_agent_at_work_on_a_task_it_cancels() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(
        PROJECT,
        SLUG,
        "/logs/20260101T000000Z-planning.jsonl",
    ));
    let command = Command::Cancel {
        task: task(),
        force: false,
    };
    let expected = Task {
        phase: Phase::Cancelled,
        ..after(
            some_task(),
            "cancelled",
            Phase::Backlog,
            Phase::Cancelled,
            None,
        )
    };

    let response = (api(&dir).supervised_by(supervisor.clone())).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        (
            supervisor.sessions_at_work(),
            supervisor.halted(),
            supervisor.problems()
        ),
        (vec![], vec![], vec![])
    );
}

#[test]
fn it_should_record_a_problem_if_a_cancel_that_stopped_an_agent_is_refused() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let building = task_in(Phase::Building);
    let tasks = task_repository(&dir, std::slice::from_ref(&building));
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(
        PROJECT,
        SLUG,
        "/logs/20260101T000000Z-building.jsonl",
    ));
    let api = api_over(&dir, with_uncommitted_work(&dir)).supervised_by(supervisor.clone());
    let command = Command::Cancel {
        task: task(),
        force: false,
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Err(work_would_be_lost()));
    assert_eq!(tasks.list().unwrap(), vec![building]);
    assert_eq!(
        (supervisor.halted(), supervisor.problems()),
        (
            vec![],
            vec![(
                supervised_task(),
                format!(
                    "the agent was stopped for a cancel that was refused: {}",
                    work_would_be_lost().message
                )
            )]
        )
    );
}

#[test]
fn it_should_record_no_problem_if_a_refused_cancel_stopped_no_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let supervisor = Arc::new(InMemoryAgentSupervisor::default());
    let api = api_over(&dir, with_uncommitted_work(&dir)).supervised_by(supervisor.clone());
    let command = Command::Cancel {
        task: task(),
        force: false,
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Err(work_would_be_lost()));
    assert_eq!(
        (supervisor.halted(), supervisor.problems()),
        (vec![], vec![])
    );
}

#[test]
fn it_should_say_the_branch_a_cancel_kept() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let command = Command::Cancel {
        task: task(),
        force: false,
    };
    let expected = Task {
        phase: Phase::Cancelled,
        ..after(
            task_in(Phase::Building),
            "cancelled",
            Phase::Building,
            Phase::Cancelled,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            kept_branch: Some(SLUG.to_string()),
            worktree: None,
            branch: None,
            ..TaskView::from(expected)
        }))
    );
}

#[test]
fn it_should_keep_no_branch_if_cancelled_in_the_backlog() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let command = Command::Cancel {
        task: task(),
        force: false,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        TaskView::try_from(response.unwrap()).unwrap().kept_branch,
        None
    );
}

/// A factory whose task's worktree has 3 uncommitted files.
fn with_uncommitted_work(dir: &TestFactoryDir) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            3,
            0,
        )),
        ..ports(dir)
    }
}

fn work_would_be_lost() -> ApiError {
    ApiError::new(
        ErrorCode::WorkWouldBeLost,
        "the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass \
         --force",
    )
}

/// The task, as the supervisor of the project's agents names it.
fn supervised_task() -> SupervisedTask {
    SupervisedTask {
        project: PROJECT.to_string(),
        task: SLUG.to_string(),
    }
}
