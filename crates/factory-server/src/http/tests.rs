//! The API over HTTP: the server on a free port of this machine, over a
//! factory in a temp directory. The rules are tested through the command
//! line; these tests cover what the server adds: the routes, the statuses,
//! the plan, the logs and the events.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::sync::{Arc, OnceLock, mpsc};
use std::time::Duration;

use axum::extract::State;
use axum::response::IntoResponse;
use factory_core::api::Api;
use factory_core::api::error::ApiError;
use factory_core::domain::agent::agent_exit::AgentExit;
use factory_core::domain::agent::agent_session::AgentSession;
use factory_core::domain::attachment::attachment::Attachment;
use factory_core::domain::attachment::attachment_name::AttachmentName;
use factory_core::domain::attachment::image_bytes::ImageBytes;
use factory_core::domain::attachment::media_type::MediaType;
use factory_core::domain::config::factory_config::FactoryConfig;
use factory_core::domain::config::phase_config::PhaseConfig;
use factory_core::domain::task::next_mover::NextMover;
use factory_core::domain::task::outcome::Outcome;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::phase_usage::PhaseUsage;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_description::TaskDescription;
use factory_core::domain::task::task_number::TaskNumber;
use factory_core::domain::task::task_title::TaskTitle;
use factory_core::domain::task::task_usage::TaskUsage;
use factory_core::domain::worktree::worktree::Worktree;
use factory_core::infrastructure::repositories::claude_agent_runner::{
    AgentScript, InMemoryAgentRunner,
};
use factory_core::infrastructure::repositories::claude_app_agent::InMemoryAppAgent;
use factory_core::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use factory_core::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use factory_core::infrastructure::shared::agent_host::AgentHost;
use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
use factory_core::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
use factory_core::test_support::{
    SLUG, after, attachment_repository, clock, config_repository, ended, idle, initialise_project,
    now, ready_for_agents, reported_in, slug, some_config, some_task, task_in, task_repository,
    without_playbooks,
};
use factory_core::views::activity_view::{ActivityEntryView, ActivityView};
use factory_core::views::advance_view::AdvanceView;
use factory_core::views::archive_stats_view::{ArchiveStatsView, CostByPhaseView};
use factory_core::views::archive_view::{ArchiveCountsView, ArchiveView, ArchivedTaskView};
use factory_core::views::attachment_view::AttachmentView;
use factory_core::views::gate_view::{GateCheckView, GateView};
use factory_core::views::log_view::{LogListView, LogSummaryView, LogView};
use factory_core::views::plan_view::{PlanFileView, PlanView};
use factory_core::views::project_board_view::ProjectBoardListView;
use factory_core::views::project_view::{ProjectListView, ProjectView};
use factory_core::views::scheduler_view::{QueuedTaskView, SchedulerView};
use factory_core::views::task_view::{TaskListView, TaskView};
use factory_core::views::timeline_view::{TimelineEntryView, TimelineView};
use factory_core::wiring::{Ports, TestWiring};
use serde::de::DeserializeOwned;
use serde_json::json;
use tokio::time::Instant;
use tokio_stream::StreamExt;

use super::dto::VersionView;
use super::events;
use crate::events::{Event, EventBus, EventKind};
use crate::listen_addresses::ListenAddresses;
use crate::server::{self, RunningServer};
use crate::server_config::ServerConfig;
use crate::test_support::{
    Hold, LONG, StoppableAgents, asks_a_human, eventually, project, started, waiting,
    works_until_stopped,
};
use factory_core::domain::shared::error_code::ErrorCode;

#[test]
fn it_should_say_its_versions() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<VersionView>(&server, "/version", &[]);

    assert_eq!(
        response,
        (
            200,
            VersionView {
                version: env!("CARGO_PKG_VERSION").to_string(),
                api_version: 1,
            }
        )
    );
}

#[test]
fn it_should_create_the_factory_home_when_it_starts() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");

    let _server = serve(outside(&home));

    assert_eq!(
        (home.is_dir(), home.join("playbooks").exists()),
        (true, false)
    );
}

#[test]
fn it_should_add_a_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );

    assert_eq!(
        response,
        (
            200,
            TaskView {
                title_pending: true,
                auto_build: false,
                ..TaskView::from(first_task())
            }
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![first_task()]);
}

#[test]
fn it_should_add_a_task_that_builds_by_itself() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates", "auto_build": true }),
    );

    let expected = first_task().with_auto_build(true);
    assert_eq!(
        response,
        (
            200,
            TaskView {
                title_pending: true,
                ..TaskView::from(expected.clone())
            }
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_add_a_task_that_waits_for_approval_if_auto_build_is_absent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );

    assert_eq!(
        response,
        (
            200,
            TaskView {
                title_pending: true,
                auto_build: false,
                ..TaskView::from(first_task())
            }
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![first_task()]);
}

#[test]
fn it_should_fail_to_add_if_auto_build_is_not_a_boolean() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates", "auto_build": "yes" }),
    );

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "invalid body: invalid type: string \"yes\", expected a boolean at line 1 column 19"
            )
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![]);
}

#[test]
fn it_should_title_an_added_task_soon_after() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let mut events = listen(&server);

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );

    assert_eq!(
        response,
        (
            200,
            TaskView {
                title_pending: true,
                auto_build: false,
                ..TaskView::from(first_task())
            }
        )
    );
    assert_eq!(
        heard(&mut events, 2),
        vec![event(EventKind::Changed), event(EventKind::Changed)]
    );
    let titled = Task {
        title: Some(TaskTitle::new("Due dates for todos").unwrap()),
        ..first_task()
    };
    assert_eq!(tasks.list().unwrap(), vec![titled.clone()]);
    assert_eq!(
        get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir)),
        (
            200,
            TaskView {
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                ..TaskView::from(titled)
            }
        )
    );
}

#[test]
fn it_should_answer_an_add_with_the_title_pending() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        repository: Some(dir.paths().root().display().to_string()),
        ..some_config()
    };
    config_repository(&dir, &config);
    task_repository(&dir, &[]);
    let agent = Arc::new(InMemoryAppAgent::holding("Due dates for todos"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let pending = TaskView {
        title_pending: true,
        auto_build: false,
        ..TaskView::from(first_task())
    };

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );

    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));
    let list = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));
    let board = get::<ProjectBoardListView>(&server, "/tasks", &[]);
    agent.release();
    assert_eq!(response, (200, pending.clone()));
    assert_eq!(
        status,
        (
            200,
            TaskView {
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                ..pending
            }
        )
    );
    assert_eq!(
        list,
        (
            200,
            TaskListView {
                tasks: vec![TaskView {
                    title_pending: true,
                    auto_build: false,
                    ..TaskView::from(idle(first_task()))
                }],
                waiting_only: false,
            }
        )
    );
    assert_eq!(
        (board.1.projects.into_iter())
            .flat_map(|project| project.tasks)
            .map(|task| (task.slug, task.title, task.title_pending))
            .collect::<Vec<_>>(),
        vec![(SLUG.to_string(), None, true)]
    );
}

#[test]
fn it_should_clear_the_title_pending_once_the_title_is_stored() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let agent = Arc::new(InMemoryAppAgent::holding("Due dates for todos"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let titled = Task {
        title: Some(TaskTitle::new("Due dates for todos").unwrap()),
        ..first_task()
    };
    post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );

    agent.release();
    stored(tasks.as_ref(), std::slice::from_ref(&titled));

    assert_eq!(
        get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir)),
        (
            200,
            TaskView {
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                ..TaskView::from(titled)
            }
        )
    );
}

#[test]
fn it_should_clear_the_title_pending_and_publish_a_change_if_the_title_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let agent = Arc::new(InMemoryAppAgent::failing("not logged in"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let mut events = listen(&server);

    post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );

    assert_eq!(
        heard(&mut events, 2),
        vec![event(EventKind::Changed), event(EventKind::Changed)]
    );
    assert_eq!(
        get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir)),
        (
            200,
            TaskView {
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                ..TaskView::from(first_task())
            }
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![first_task()]);
}

#[test]
fn it_should_answer_an_edit_with_the_title_pending() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[titled(some_task())]);
    let agent = Arc::new(InMemoryAppAgent::holding("Due dates and overdue filter"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let edited = Task {
        description: TaskDescription::new("Add due dates and an overdue filter").unwrap(),
        ..after(some_task(), "edited", Phase::Backlog, Phase::Backlog, None)
    };

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/edit",
        &here(&dir),
        json!({ "description": "Add due dates and an overdue filter" }),
    );
    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));
    agent.release();

    assert_eq!(
        (response, status.1.title_pending),
        (
            (
                200,
                TaskView {
                    title_pending: true,
                    auto_build: false,
                    ..TaskView::from(edited)
                }
            ),
            true
        )
    );
}

#[test]
fn it_should_not_mark_the_title_pending_if_an_edit_keeps_the_title() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[titled(some_task())]);
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates and overdue filter"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let mut events = listen(&server);

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/edit",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );
    heard(&mut events, 1);
    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));

    assert_eq!(
        (response, status.1.title_pending, agent.prompts()),
        ((200, TaskView::from(titled(some_task()))), false, vec![])
    );
}

#[test]
fn it_should_title_an_edited_task_again() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[Task {
            title: Some(TaskTitle::new("Due dates").unwrap()),
            ..some_task()
        }],
    );
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates and overdue filter"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    let mut events = listen(&server);
    let edited = Task {
        description: TaskDescription::new("Add due dates and an overdue filter").unwrap(),
        ..after(some_task(), "edited", Phase::Backlog, Phase::Backlog, None)
    };

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/edit",
        &here(&dir),
        json!({ "description": "Add due dates and an overdue filter" }),
    );

    assert_eq!(
        response,
        (
            200,
            TaskView {
                title_pending: true,
                auto_build: false,
                ..TaskView::from(edited.clone())
            }
        )
    );
    assert_eq!(
        heard(&mut events, 2),
        vec![event(EventKind::Changed), event(EventKind::Changed)]
    );
    assert_eq!(
        tasks.list().unwrap(),
        vec![Task {
            title: Some(TaskTitle::new("Due dates and overdue filter").unwrap()),
            ..edited
        }]
    );
    assert_eq!(
        agent
            .prompts()
            .iter()
            .map(|prompt| prompt.contains("Add due dates and an overdue filter"))
            .collect::<Vec<bool>>(),
        vec![true]
    );
}

#[test]
fn it_should_keep_an_added_task_untitled_if_the_agent_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let agent = Arc::new(InMemoryAppAgent::failing("not logged in"));
    let server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks",
        &here(&dir),
        json!({ "description": "Add due dates" }),
    );
    asked(&agent, 1);

    assert_eq!(
        response,
        (
            200,
            TaskView {
                title_pending: true,
                auto_build: false,
                ..TaskView::from(first_task())
            }
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![first_task()]);
}

#[test]
fn it_should_title_the_open_untitled_tasks_when_it_starts() {
    let dir = TestFactoryDir::new();
    let repository = dir.paths().root().display().to_string();
    initialise_project(&dir.home(), "repository", &repository);
    let titled = Task {
        title: Some(TaskTitle::new("JSON output").unwrap()),
        ..named("json-output", task_in(Phase::Planning))
    };
    let closed = task_in(Phase::Closed);
    let cancelled = named("archive", task_in(Phase::Cancelled));
    let open = named("undo", some_task());
    let tasks = task_repository(
        &dir,
        &[
            closed.clone(),
            cancelled.clone(),
            titled.clone(),
            open.clone(),
        ],
    );
    let agent = Arc::new(InMemoryAppAgent::answering("Undo the last change"));
    let expected = vec![
        numbered(closed, 1),
        numbered(cancelled, 2),
        numbered(titled, 3),
        Task {
            title: Some(TaskTitle::new("Undo the last change").unwrap()),
            ..numbered(open, 4)
        },
    ];

    let _server = serve(api(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    ));
    stored(tasks.as_ref(), &expected);

    assert_eq!(
        agent
            .prompts()
            .iter()
            .map(|prompt| prompt.contains(&some_task().description.to_string()))
            .collect::<Vec<bool>>(),
        vec![true]
    );
    assert_eq!(tasks.list().unwrap(), expected);
}

#[test]
fn it_should_list_the_tasks_of_the_project_of_a_directory() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));

    assert_eq!(response, (200, TaskListView::all(vec![idle(some_task())])));
}

#[test]
fn it_should_list_the_tasks_of_a_project_by_its_name() {
    let dir = TestFactoryDir::new();
    let repository = dir.paths().root().display().to_string();
    initialise_project(&dir.home(), "repository", &repository);
    task_repository(&dir, &[titled(first_task())]);
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<TaskListView>(&server, "/projects/repository/tasks", &[]);

    assert_eq!(
        response,
        (200, TaskListView::all(vec![idle(titled(first_task()))]))
    );
}

#[test]
fn it_should_list_the_projects() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    let server = serve(outside(home.path()));

    let response = get::<ProjectListView>(&server, "/projects", &[]);

    assert_eq!(
        response,
        (
            200,
            ProjectListView(vec![ProjectView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
            }])
        )
    );
}

#[test]
fn it_should_fail_to_show_a_task_that_does_not_exist() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ApiError>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "task 'add-due-dates' not found")
        )
    );
}

#[test]
fn it_should_fail_to_report_an_unknown_outcome() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/report",
        &here(&dir),
        json!({ "outcome": "finished" }),
    );

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "unknown outcome 'finished'; expected one of: done, plan-gap, needs-human"
            )
        )
    );
}

#[test]
fn it_should_fail_if_the_body_cannot_be_read() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(&server, "/projects/-/tasks", &here(&dir), json!({}));

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "invalid body: missing field `description` at line 1 column 2"
            )
        )
    );
}

#[test]
fn it_should_fail_if_neither_project_nor_directory_is_given() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ApiError>(&server, "/projects/-/tasks", &[]);

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "name a project, or say where you work: /projects/-/… needs the `project` or the `directory` query parameter"
            )
        )
    );
}

#[test]
fn it_should_fail_to_build_a_task_in_the_backlog() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/build",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        response,
        (
            409,
            ApiError::new(ErrorCode::IllegalMove, "cannot build a task in backlog")
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_if_the_factory_home_cannot_be_read() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let server = serve(outside(&home));
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::write(&home, "not a directory").unwrap();

    let response = get::<ApiError>(&server, "/projects", &[]);

    assert_eq!(
        response,
        (
            500,
            ApiError::new(
                ErrorCode::Internal,
                format!(
                    "could not read {}: Not a directory (os error 20)",
                    home.display()
                )
            )
        )
    );
}

#[test]
fn it_should_fail_for_a_route_it_does_not_have() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ApiError>(&server, "/boards", &[]);

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "the API has no route /api/v1/boards")
        )
    );
}

#[test]
fn it_should_fail_for_a_route_of_another_version_of_the_api() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(at(&server, "GET", "/api/v2/version").call());

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "the API has no route /api/v2/version")
        )
    );
}

#[test]
fn it_should_fail_for_a_route_of_the_api_written_with_more_slashes() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(at(&server, "GET", "//api/v1/version").call());

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "the API has no route //api/v1/version")
        )
    );
}

#[test]
fn it_should_fail_for_a_page_asked_by_a_name_it_does_not_answer_to() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = raw::<ApiError>(&server, "GET / HTTP/1.1\r\nHost: elsewhere.example\r\n\r\n");

    assert_eq!(response, (403, name_not_allowed("elsewhere.example")));
}

#[test]
fn it_should_fail_to_write_outside_the_api() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(at(&server, "POST", "/tasks").call());

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "the API has no route /tasks")
        )
    );
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_serve_the_web_ui() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let pages = [page(&server, "/"), page(&server, "/tasks/add-due-dates")];

    let front_end = (
        200,
        "text/html; charset=utf-8".to_string(),
        "no-cache".to_string(),
        INDEX.to_string(),
    );
    assert_eq!(pages, [front_end.clone(), front_end]);
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_serve_the_web_ui_to_a_page_of_any_origin() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = at(&server, "GET", "/")
        .set("Origin", "https://elsewhere.example")
        .call()
        .unwrap();

    assert_eq!(
        (response.status(), response.into_string().unwrap()),
        (200, INDEX.to_string())
    );
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_answer_for_the_web_ui_without_its_body_if_only_asked_what_it_is() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = at(&server, "HEAD", "/").call().unwrap();

    assert_eq!(
        (
            response.status(),
            response.header("content-type").map(String::from),
            response.into_string().unwrap()
        ),
        (
            200,
            Some("text/html; charset=utf-8".to_string()),
            String::new()
        )
    );
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_fail_for_a_file_outside_the_assets_the_web_ui_does_not_have() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let responses = ["/favicon.ico", "/robots.txt", "/tasks/gone.js"]
        .map(|path| answer::<ApiError>(at(&server, "GET", path).call()));

    assert_eq!(
        responses,
        [
            (
                404,
                ApiError::new(ErrorCode::NotFound, "the API has no route /favicon.ico")
            ),
            (
                404,
                ApiError::new(ErrorCode::NotFound, "the API has no route /robots.txt")
            ),
            (
                404,
                ApiError::new(ErrorCode::NotFound, "the API has no route /tasks/gone.js")
            ),
        ]
    );
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_serve_the_files_of_the_web_ui() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));
    let script = INDEX
        .split('"')
        .find_map(|quoted| quoted.strip_prefix("./assets/"))
        .filter(|name| name.ends_with(".js"))
        .expect("the front end's page names its script");

    let (status, content_type, cache, body) = page(&server, &format!("/assets/{script}"));

    assert_eq!(
        (
            status,
            content_type.as_str(),
            cache.as_str(),
            body.is_empty()
        ),
        (
            200,
            "text/javascript; charset=utf-8",
            "public, max-age=31536000, immutable",
            false
        )
    );
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_fail_for_a_file_the_web_ui_does_not_have() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(at(&server, "GET", "/assets/gone.js").call());

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "the API has no route /assets/gone.js")
        )
    );
}

#[cfg(feature = "web-ui")]
#[test]
fn it_should_keep_the_api_next_to_the_web_ui() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<VersionView>(&server, "/version", &[]);

    assert_eq!(
        response,
        (
            200,
            VersionView {
                version: env!("CARGO_PKG_VERSION").to_string(),
                api_version: 1,
            }
        )
    );
}

#[cfg(not(feature = "web-ui"))]
#[test]
fn it_should_say_how_to_build_the_web_ui_if_it_has_none() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = page(&server, "/");

    assert_eq!(
        response,
        (
            200,
            "text/plain; charset=utf-8".to_string(),
            "no-cache".to_string(),
            "This factory server was built without the web UI. Its API is at /api/v1.\n\n\
             To serve the board here, build the front end and then the server with it:\n\n    \
             (cd apps/desktop && npm ci && npm run build)\n    \
             cargo build --release --locked -p factory-cli --features web-ui\n"
                .to_string()
        )
    );
}

#[cfg(not(feature = "web-ui"))]
#[test]
fn it_should_fail_for_a_page_if_it_has_no_web_ui() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(at(&server, "GET", "/tasks/add-due-dates").call());

    assert_eq!(
        response,
        (
            404,
            ApiError::new(
                ErrorCode::NotFound,
                "the API has no route /tasks/add-due-dates"
            )
        )
    );
}

#[test]
fn it_should_answer_a_failing_gate_with_its_view() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    config_repository(&dir, &some_config());
    let ports = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        checks: Arc::new(FakeCheckRunner::failing(&["lint"])),
        ..ports(&dir)
    };
    let server = serve(api(&dir, ports));

    let response = get::<GateView>(&server, "/projects/-/tasks/add-due-dates/gate", &here(&dir));

    assert_eq!(
        response,
        (
            200,
            GateView {
                slug: "add-due-dates".to_string(),
                phase: "building".to_string(),
                passed: false,
                checks: vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", false, "`cargo clippy` failed"),
                ],
            }
        )
    );
}

#[test]
fn it_should_answer_an_advance_that_did_not_move_the_task_with_its_view() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
    config_repository(&dir, &some_config());
    let ports = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        checks: Arc::new(FakeCheckRunner::failing(&["lint"])),
        ..ports(&dir)
    };
    let server = serve(api(&dir, ports));

    let response = post::<AdvanceView>(
        &server,
        "/projects/-/tasks/add-due-dates/advance",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        response,
        (
            200,
            AdvanceView {
                slug: "add-due-dates".to_string(),
                from: "building".to_string(),
                to: "building".to_string(),
                moved: false,
                blocked: None,
                waits_on: NextMover::Agent,
                checks: vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", false, "`cargo clippy` failed"),
                ],
                next_steps: vec![
                    "factory report add-due-dates done".to_string(),
                    "factory report add-due-dates plan-gap --reason \"<why>\"".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
            }
        )
    );
}

#[test]
fn it_should_fail_to_find_a_project_named_like_no_project() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));
    let query = [here(&dir), vec![("project", "-".to_string())]].concat();

    let response = get::<ApiError>(&server, "/projects/-/tasks", &query);

    assert_eq!(
        response,
        (
            404,
            ApiError::new(
                ErrorCode::ProjectNotFound,
                "project '-' not found; `factory projects` lists the projects the factory is set up for"
            )
        )
    );
}

#[test]
fn it_should_take_a_task_no_path_can_name_from_the_query() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));
    let query = [here(&dir), vec![("task", "..".to_string())]].concat();

    let response = get::<ApiError>(&server, "/projects/-/tasks/-", &query);

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "task slug must be kebab-case, start with a letter and be at most 50 characters: '..'"
            )
        )
    );
}

#[test]
fn it_should_fail_if_the_directory_is_not_absolute() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));
    let query = [("directory", "code/todo-cli".to_string())];

    let response = get::<ApiError>(&server, "/projects/-/tasks", &query);

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "`directory` must be an absolute path on the server's machine, not 'code/todo-cli'"
            )
        )
    );
}

#[test]
fn it_should_fail_to_initialise_a_repository_whose_path_is_not_absolute() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(&server, "/projects", &[], json!({ "repository": "." }));

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "`repository` must be an absolute path on the server's machine, not '.'"
            )
        )
    );
}

#[test]
fn it_should_fail_for_a_method_a_route_does_not_take() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(
        ureq::delete(&url(&server, "/projects"))
            .timeout(Duration::from_secs(10))
            .call(),
    );

    assert_eq!(
        response,
        (
            405,
            ApiError::new(
                ErrorCode::NotFound,
                "the API has no DELETE /api/v1/projects"
            )
        )
    );
}

#[test]
fn it_should_fail_if_a_name_in_the_path_is_not_text() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = raw(
        &server,
        "GET /api/v1/projects/-/tasks/%ff HTTP/1.1\r\nHost: localhost\r\n\r\n",
    );

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "invalid path: Invalid UTF-8 in `task`"
            )
        )
    );
}

#[test]
fn it_should_fail_if_the_body_is_too_large() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let one_byte_too_many = " ".repeat(2 * 1024 * 1024 + 1);

    let response = raw(
        &server,
        &format!(
            "POST /api/v1/projects HTTP/1.1\r\nHost: localhost\r\nContent-Type: \
             application/json\r\nContent-Length: {}\r\n\r\n{one_byte_too_many}",
            one_byte_too_many.len()
        ),
    );

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "invalid body: Failed to buffer the request body: length limit exceeded"
            )
        )
    );
}

#[test]
fn it_should_attach_an_image_sent_as_its_bytes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));
    let mut events = listen(&server);

    let response = upload::<AttachmentView>(
        &server,
        &dir,
        "screenshot.png",
        Some("image/png"),
        &image(4),
    );

    assert_eq!(response, (200, attached_view(&dir, "01-screenshot.png", 4)));
    assert_eq!(stored_image(&dir, "01-screenshot.png"), image(4));
    assert_eq!(next(&mut events, 1), vec![event(EventKind::Changed)]);
}

#[test]
fn it_should_detach_an_image_by_its_name() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    attachment_repository(&dir)
        .insert(
            &slug(),
            &Attachment {
                name: AttachmentName::numbered(1, "screenshot.png", MediaType::Png),
                bytes: 4,
            },
            &ImageBytes::new(image(4)).unwrap(),
        )
        .unwrap();
    let server = serve(api(&dir, ports(&dir)));
    let mut events = listen(&server);

    let response = remove_image(&server, &dir, "01-screenshot.png");

    assert_eq!(response, (200, attached_view(&dir, "01-screenshot.png", 4)));
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
    assert_eq!(next(&mut events, 1), vec![event(EventKind::Changed)]);
}

#[test]
fn it_should_fail_to_detach_past_the_backlog() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[Task {
            phase: Phase::Planning,
            ..some_task()
        }],
    );
    let server = serve(api(&dir, ports(&dir)));

    let response: (u16, ApiError) = remove_image(&server, &dir, "01-screenshot.png");

    assert_eq!(
        response,
        (
            409,
            ApiError::new(
                ErrorCode::IllegalMove,
                "cannot remove images from a task in planning"
            )
        )
    );
}

#[test]
fn it_should_attach_an_image_larger_than_a_json_body() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));
    let three_mib = 3 * 1024 * 1024;

    let response = upload::<AttachmentView>(
        &server,
        &dir,
        "big.png",
        Some("image/png"),
        &image(three_mib),
    );

    assert_eq!(
        response,
        (200, attached_view(&dir, "01-big.png", three_mib as u64))
    );
    assert_eq!(stored_image(&dir, "01-big.png"), image(three_mib));
}

#[test]
fn it_should_fail_to_attach_a_body_over_10_mib() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = upload::<ApiError>(
        &server,
        &dir,
        "huge.png",
        Some("image/png"),
        &image(10 * 1024 * 1024 + 1),
    );

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "invalid body: Failed to buffer the request body: length limit exceeded"
            )
        )
    );
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_fail_to_attach_a_body_without_a_media_type() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = upload::<ApiError>(&server, &dir, "screenshot.png", None, &image(4));

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "an image must be PNG, JPEG, GIF or WebP, not ''"
            )
        )
    );
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_serve_an_attachment_with_its_media_type() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));
    upload::<AttachmentView>(
        &server,
        &dir,
        "screenshot.png",
        Some("image/png"),
        &image(4),
    );

    let found = response_of(
        with(
            ureq::get(&url(
                &server,
                "/projects/-/tasks/add-due-dates/attachments/01-screenshot.png",
            )),
            &here(&dir),
        )
        .call(),
    );
    let (status, content_type) = (found.status(), found.content_type().to_string());
    let mut bytes = vec![];
    found.into_reader().read_to_end(&mut bytes).unwrap();
    let missing = get::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/attachments/09-nothing.png",
        &here(&dir),
    );

    assert_eq!(
        (status, content_type, bytes),
        (200, "image/png".to_string(), image(4))
    );
    assert_eq!(
        missing,
        (
            404,
            ApiError::new(
                ErrorCode::AttachmentNotFound,
                "attachment '09-nothing.png' not found for task 'add-due-dates'"
            )
        )
    );
}

#[test]
fn it_should_show_the_files_of_a_plan() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(&plan).unwrap();
    std::fs::write(plan.join("proposal.md"), "# Why\n").unwrap();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            ..some_config()
        },
    );
    task_repository(
        &dir,
        &[Task {
            worktree_path: Some(worktree.display().to_string()),
            ..task_in(Phase::Planning)
        }],
    );
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<PlanView>(&server, "/projects/-/tasks/add-due-dates/plan", &here(&dir));

    assert_eq!(
        response,
        (
            200,
            PlanView {
                slug: "add-due-dates".to_string(),
                files: vec![PlanFileView {
                    path: "proposal.md".to_string(),
                    content: "# Why\n".to_string(),
                }],
                source: None,
            }
        )
    );
}

#[test]
fn it_should_list_the_logs_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<LogListView>(&server, "/projects/-/tasks/add-due-dates/logs", &here(&dir));

    assert_eq!(
        response,
        (
            200,
            LogListView {
                slug: "add-due-dates".to_string(),
                logs: vec![LogSummaryView {
                    name: "20260101T000000Z-building.jsonl".to_string(),
                    bytes: 3,
                }],
            }
        )
    );
}

#[test]
fn it_should_show_a_log_by_its_name() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    let server = serve(api(&dir, ports(&dir)));
    let query = [
        here(&dir),
        vec![("name", "20260101T000000Z-building.jsonl".to_string())],
    ]
    .concat();

    let response = get::<LogView>(&server, "/projects/-/tasks/add-due-dates/logs", &query);

    assert_eq!(
        response,
        (
            200,
            LogView {
                name: "20260101T000000Z-building.jsonl".to_string(),
                content: "{}\n".to_string(),
            }
        )
    );
}

#[test]
fn it_should_fail_to_show_a_log_that_is_not_the_tasks() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let server = serve(api(&dir, ports(&dir)));
    let query = [here(&dir), vec![("name", "../task.json".to_string())]].concat();

    let response = get::<ApiError>(&server, "/projects/-/tasks/add-due-dates/logs", &query);

    assert_eq!(
        response,
        (
            404,
            ApiError::new(
                ErrorCode::LogNotFound,
                "log '../task.json' not found for task 'add-due-dates'"
            )
        )
    );
}

#[test]
fn it_should_answer_the_activity_with_task_numbers() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[first_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let (status, activity) = get::<ActivityView>(&server, "/projects/-/activity", &here(&dir));

    assert_eq!(
        (
            status,
            activity
                .entries
                .iter()
                .map(|entry| entry.number)
                .collect::<Vec<_>>()
        ),
        (200, vec![Some(1)])
    );
}

#[test]
fn it_should_answer_the_board_with_task_numbers() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[first_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let (status, tasks) = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));

    assert_eq!(
        (
            status,
            tasks
                .tasks
                .iter()
                .map(|task| task.number)
                .collect::<Vec<_>>()
        ),
        (200, vec![Some(1)])
    );
}

#[test]
fn it_should_answer_the_board_with_task_costs() {
    let dir = TestFactoryDir::new();
    let task = Task {
        usage: Some(TaskUsage {
            planning: PhaseUsage {
                cost_micros: 1_040_000,
                seconds: 60,
            },
            building: PhaseUsage {
                cost_micros: 8_360_000,
                seconds: 600,
            },
            ..TaskUsage::default()
        }),
        ..first_task()
    };
    task_repository(&dir, &[task]);
    let server = serve(api(&dir, ports(&dir)));

    let (status, tasks) = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));

    assert_eq!(
        (
            status,
            tasks
                .tasks
                .iter()
                .map(|task| task.cost_usd)
                .collect::<Vec<_>>()
        ),
        (200, vec![Some(9_400_000)])
    );
}

#[test]
fn it_should_answer_task_costs_in_dollars() {
    let dir = TestFactoryDir::new();
    let task = Task {
        usage: Some(TaskUsage {
            planning: PhaseUsage {
                cost_micros: 1_040_000,
                seconds: 60,
            },
            building: PhaseUsage {
                cost_micros: 8_360_000,
                seconds: 600,
            },
            ..TaskUsage::default()
        }),
        ..first_task()
    };
    task_repository(&dir, &[task]);
    let server = serve(api(&dir, ports(&dir)));

    let (status, tasks) = get::<serde_json::Value>(&server, "/projects/-/tasks", &here(&dir));

    assert_eq!(
        (status, tasks[0]["cost_usd"].clone()),
        (200, serde_json::json!(9.4))
    );
}

#[test]
fn it_should_answer_no_cost_for_a_task_without_usage() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[Task {
            usage: None,
            ..first_task()
        }],
    );
    let server = serve(api(&dir, ports(&dir)));

    let (status, tasks) = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));

    assert_eq!(
        (
            status,
            tasks
                .tasks
                .iter()
                .map(|task| task.cost_usd)
                .collect::<Vec<_>>()
        ),
        (200, vec![None])
    );
}

#[test]
fn it_should_answer_the_activity_of_a_project() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ActivityView>(
        &server,
        "/projects/-/activity",
        &[here(&dir), vec![("limit", "1".to_string())]].concat(),
    );

    assert_eq!(
        response,
        (
            200,
            ActivityView {
                entries: vec![ActivityEntryView {
                    task: "add-due-dates".to_string(),
                    number: None,
                    title: None,
                    entry: TimelineEntryView::History {
                        at: "2026-01-01T00:00:00+00:00".to_string(),
                        phase: "backlog".to_string(),
                        event: "created".to_string(),
                        from: "backlog".to_string(),
                        to: "backlog".to_string(),
                        note: None,
                        details: None,
                    },
                }],
            }
        )
    );
}

#[test]
fn it_should_fail_activity_if_limit_is_not_a_number() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let (status, error) = get::<ApiError>(
        &server,
        "/projects/-/activity",
        &[here(&dir), vec![("limit", "many".to_string())]].concat(),
    );

    assert_eq!(
        (
            status,
            error.code,
            error.message.starts_with("invalid query: ")
        ),
        (400, ErrorCode::InvalidInput, true)
    );
}

#[test]
fn it_should_answer_the_archive_of_a_project() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            ended("old-merge", Phase::Closed, "closed", 9),
            costing(
                "old-cancel",
                Phase::Cancelled,
                "cancelled",
                10,
                1_500_000,
                90,
            ),
            ended("older-cancel", Phase::Cancelled, "cancelled", 11),
        ],
    );
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ArchiveView>(
        &server,
        "/projects/-/archive",
        &[
            here(&dir),
            vec![
                ("outcome", "cancelled".to_string()),
                ("limit", "1".to_string()),
            ],
        ]
        .concat(),
    );

    assert_eq!(
        response,
        (
            200,
            ArchiveView {
                tasks: vec![ArchivedTaskView {
                    slug: "old-cancel".to_string(),
                    number: None,
                    title: None,
                    description: "Add due dates".to_string(),
                    outcome: "cancelled".to_string(),
                    pull_request_url: None,
                    closed_at: "2025-12-22T00:00:00+00:00".to_string(),
                    cost_usd: 1_500_000,
                    agent_seconds: 90,
                }],
                counts: ArchiveCountsView {
                    all: 3,
                    merged: 1,
                    closed: 0,
                    cancelled: 2
                },
                more: true,
                offset: 0,
                sort: String::new(),
            }
        )
    );
}

#[test]
fn it_should_pass_the_sort_to_the_archive() {
    let dir = TestFactoryDir::new();
    project(
        &dir,
        &[
            costing("quick", Phase::Closed, "closed", 9, 0, 60),
            costing("slow", Phase::Closed, "closed", 10, 0, 600),
        ],
    );
    let server = serve(api(&dir, ports(&dir)));

    let (status, archive) = get::<ArchiveView>(
        &server,
        "/projects/-/archive",
        &[here(&dir), vec![("sort", "longest".to_string())]].concat(),
    );

    assert_eq!(
        (
            status,
            archive
                .tasks
                .into_iter()
                .map(|task| task.slug)
                .collect::<Vec<_>>()
        ),
        (200, vec!["slow".to_string(), "quick".to_string()])
    );
}

#[test]
fn it_should_answer_the_archive_stats_of_a_project() {
    let dir = TestFactoryDir::new();
    project(
        &dir,
        &[costing("done", Phase::Closed, "closed", 2, 1_500_000, 90)],
    );
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ArchiveStatsView>(&server, "/projects/-/archive/stats", &here(&dir));

    assert_eq!(
        response,
        (
            200,
            ArchiveStatsView {
                tasks_merged: 1,
                spent_usd: 1_500_000,
                median_agent_seconds: Some(90),
                median_cost_usd: Some(1_500_000),
                cost_by_phase: CostByPhaseView {
                    planning: 0,
                    building: 1_500_000,
                    verification: 0,
                    publishing: 0,
                    review: 0,
                },
            }
        )
    );
}

#[test]
fn it_should_fail_archive_if_offset_is_not_a_number() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let (status, error) = get::<ApiError>(
        &server,
        "/projects/-/archive",
        &[here(&dir), vec![("offset", "next".to_string())]].concat(),
    );

    assert_eq!(
        (
            status,
            error.code,
            error.message.starts_with("invalid query: ")
        ),
        (400, ErrorCode::InvalidInput, true)
    );
}

#[test]
fn it_should_leave_archived_tasks_out_of_the_board() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            repository: Some(dir.paths().root().display().to_string()),
            ..some_config()
        },
    );
    task_repository(
        &dir,
        &[
            ended("old-cancel", Phase::Cancelled, "cancelled", 7),
            first_task(),
        ],
    );
    let server = serve(api(&dir, ports(&dir)));

    let (status, board) = get::<ProjectBoardListView>(&server, "/tasks", &[]);

    assert_eq!(
        (
            status,
            board.projects[0]
                .tasks
                .iter()
                .map(|task| task.slug.clone())
                .collect::<Vec<_>>()
        ),
        (200, vec!["add-due-dates".to_string()])
    );
}

#[test]
fn it_should_follow_the_last_lines_of_a_session_at_work() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let asks = asks_a_human(&tasks);
    let writes_the_rest = hold.then(Box::new(move |session: &AgentSession| {
        std::fs::write(&session.log.path, "one\ntwo\nthree\nfour\n").unwrap();
        asks(session)
    }));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![Box::new(move |session| {
        std::fs::create_dir_all(session.log.path.parent().unwrap()).unwrap();
        std::fs::write(&session.log.path, "one\ntwo\nthree\n").unwrap();
        writes_the_rest(session)
    })]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );
    hold.wait_for(1);

    let mut log = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[
            here(&dir),
            vec![("follow", "true".to_string()), ("tail", "2".to_string())],
        ]
        .concat(),
    );
    let first = lines(&mut log, 2);
    hold.release(1);
    let rest = lines(&mut log, 2);

    assert_eq!(
        (first, rest),
        (
            vec!["data: two".to_string(), "data: three".to_string()],
            vec!["data: four".to_string(), "event: end".to_string()]
        )
    );
}

#[test]
fn it_should_follow_the_last_lines_of_a_log_that_is_over() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260102T000000Z-building.jsonl", "one\ntwo\n");
    let server = serve(api(&dir, ports(&dir)));

    let mut log = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[
            here(&dir),
            vec![("follow", "true".to_string()), ("tail", "1".to_string())],
        ]
        .concat(),
    );

    assert_eq!(
        lines(&mut log, 2),
        vec!["data: two".to_string(), "event: end".to_string()]
    );
}

#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "the first read shows nowhere a test could poll for it"
)]
fn it_should_follow_only_new_lines_with_a_tail_of_zero() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let asks = asks_a_human(&tasks);
    let writes_the_rest = hold.then(Box::new(move |session: &AgentSession| {
        std::fs::write(&session.log.path, "one\ntwo\nthree\n").unwrap();
        asks(session)
    }));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![Box::new(move |session| {
        std::fs::create_dir_all(session.log.path.parent().unwrap()).unwrap();
        std::fs::write(&session.log.path, "one\ntwo\n").unwrap();
        writes_the_rest(session)
    })]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );
    hold.wait_for(1);

    let mut log = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[
            here(&dir),
            vec![("follow", "true".to_string()), ("tail", "0".to_string())],
        ]
        .concat(),
    );
    // The first read has been done once the stream answers its headers:
    // let it tick before the rest is written.
    // Kept fixed: that first read shows nowhere a test could poll for it.
    std::thread::sleep(Duration::from_millis(600));
    hold.release(1);

    assert_eq!(
        lines(&mut log, 2),
        vec!["data: three".to_string(), "event: end".to_string()]
    );
}

#[test]
fn it_should_carry_the_log_of_the_session_at_work_in_task_views() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![hold.then(Box::new(
        |session: &AgentSession| {
            std::fs::create_dir_all(session.log.path.parent().unwrap()).unwrap();
            std::fs::write(&session.log.path, "one\n").unwrap();
            AgentExit::Completed
        },
    ))]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );
    hold.wait_for(1);

    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));
    let list = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));
    let board = get::<ProjectBoardListView>(&server, "/tasks", &[]);
    hold.release(1);

    let named = agents.sessions()[0].log.name.clone();
    assert_eq!(
        (
            status.1.current_log,
            list.1.tasks[0].current_log.clone(),
            board.1.projects[0].tasks[0].current_log.clone()
        ),
        (Some(named.clone()), Some(named.clone()), Some(named))
    );
}

#[test]
fn it_should_carry_no_current_log_if_no_session_is_at_work() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260102T000000Z-building.jsonl", "one\n");
    let server = serve(api(&dir, ports(&dir)));

    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));

    assert_eq!(status.1.current_log, None);
}

#[test]
fn it_should_answer_the_timeline_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<TimelineView>(
        &server,
        "/projects/-/tasks/add-due-dates/timeline",
        &here(&dir),
    );

    assert_eq!(
        response,
        (
            200,
            TimelineView {
                slug: "add-due-dates".to_string(),
                entries: vec![TimelineEntryView::History {
                    at: "2026-01-01T00:00:00+00:00".to_string(),
                    phase: "backlog".to_string(),
                    event: "created".to_string(),
                    from: "backlog".to_string(),
                    to: "backlog".to_string(),
                    note: None,
                    details: None,
                }],
            }
        )
    );
}

#[test]
fn it_should_answer_the_timeline_with_the_usage_of_each_session() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    log_file(
        &dir,
        "20260101T000000Z-planning.jsonl",
        "{\"type\":\"result\",\"total_cost_usd\":1.04,\"usage\":{\"output_tokens\":9982,\
         \"cache_creation_input_tokens\":59690,\"cache_read_input_tokens\":1832900}}\n",
    );
    log_file(
        &dir,
        "20260101T000001Z-building.jsonl",
        "{\"type\":\"assistant\"}\n",
    );
    let server = serve(api(&dir, ports(&dir)));

    let (status, timeline) = get::<serde_json::Value>(
        &server,
        "/projects/-/tasks/add-due-dates/timeline",
        &here(&dir),
    );

    let session = |at: &str, phase: &str, log: &str, usage: serde_json::Value| {
        json!({
            "kind": "session",
            "at": at,
            "phase": phase,
            "log": log,
            "ended": null,
            "seconds": null,
            "outcome": null,
            "usage": usage,
        })
    };
    assert_eq!(
        (status, timeline["entries"].clone()),
        (
            200,
            json!([
                session(
                    "2026-01-01T00:00:00+00:00",
                    "planning",
                    "20260101T000000Z-planning.jsonl",
                    json!({"cost_usd": 1.04, "output_tokens": 9982, "cache_write_tokens": 59690}),
                ),
                {
                    "kind": "history",
                    "at": "2026-01-01T00:00:00+00:00",
                    "phase": "backlog",
                    "event": "created",
                    "from": "backlog",
                    "to": "backlog",
                    "note": null,
                    "details": null,
                },
                session(
                    "2026-01-01T00:00:01+00:00",
                    "building",
                    "20260101T000001Z-building.jsonl",
                    serde_json::Value::Null,
                ),
            ])
        )
    );
}

#[test]
fn it_should_refuse_the_timeline_of_a_missing_task() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/timeline",
        &here(&dir),
    );

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "task 'add-due-dates' not found")
        )
    );
}

#[test]
fn it_should_send_an_event_after_a_command() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
    let server = serve(api(&dir, ports(&dir)));
    let mut events = listen(&server);

    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/build",
        &here(&dir),
        json!({}),
    );

    assert_eq!(next(&mut events, 1), vec![event(EventKind::Changed)]);
}

#[test]
fn it_should_say_when_a_task_starts_waiting_on_a_human() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let server = serve(api(&dir, ports(&dir)));
    let mut events = listen(&server);
    let expected = Task {
        phase: Phase::ReadyToBuild,
        ..after(
            task_in(Phase::Planning),
            "done",
            Phase::Planning,
            Phase::ReadyToBuild,
            None,
        )
    };

    post::<AdvanceView>(
        &server,
        "/projects/-/tasks/add-due-dates/advance",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        next(&mut events, 2),
        vec![event(EventKind::Changed), event(EventKind::WaitsOnHuman)]
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_send_no_event_after_a_refusal() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task(), other_task()]);
    let server = serve(api(&dir, ports(&dir)));
    let mut events = listen(&server);

    post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/build",
        &here(&dir),
        json!({}),
    );
    post::<TaskView>(
        &server,
        "/projects/-/tasks/json-output/cancel",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        next(&mut events, 1),
        vec![Event {
            task: Some("json-output".to_string()),
            ..event(EventKind::Changed)
        }]
    );
}

#[test]
fn it_should_run_a_task_now() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[titled(waiting(SLUG, 0))]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
    ]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    let mut events = listen(&server);

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );
    hold.release(1);

    assert_eq!(
        (response.0, response.1.slug, response.1.agent_running),
        (200, SLUG.to_string(), true)
    );
    assert_eq!(
        next(&mut events, 5),
        vec![
            event(EventKind::Changed),
            event(EventKind::AgentStarted),
            event(EventKind::AgentFinished),
            event(EventKind::Changed),
            event(EventKind::WaitsOnHuman),
        ]
    );
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_stop_the_agent_at_work_on_a_task_it_cancels() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let (starts, started_agent) = mpsc::channel();
    let (server, agents, host) = serve_stoppable(&dir, ports(&dir), 0, starts);
    let mut events = listen(&server);
    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );
    started_agent.recv_timeout(LONG).unwrap();

    let response = post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/cancel",
        &here(&dir),
        json!({}),
    );

    assert_eq!((response.0, response.1.phase.as_str()), (200, "cancelled"));
    assert!(host.stops_session(&agents.sessions()[0].log.path));
    assert!(server.scheduler().wait_idle(LONG));
    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));
    assert_eq!(
        (
            status.1.phase.as_str(),
            status.1.agent_running,
            status.1.problem
        ),
        ("cancelled", false, None)
    );
    let history: Vec<String> = (tasks.list().unwrap().remove(0).history.into_iter())
        .map(|entry| entry.event)
        .collect();
    assert_eq!(history, vec!["created", "agent started", "cancelled"]);
    let mut heard = next(&mut events, 5);
    heard.sort_by_key(|event| format!("{:?}", event.kind));
    assert_eq!(
        heard,
        vec![
            event(EventKind::AgentFinished),
            event(EventKind::AgentStarted),
            event(EventKind::Changed),
            event(EventKind::Changed),
            event(EventKind::Changed),
        ]
    );
}

#[test]
fn it_should_record_a_problem_if_a_cancel_that_stopped_an_agent_is_refused() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let (starts, started_agent) = mpsc::channel();
    let uncommitted = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            3,
            0,
        )),
        ..ports(&dir)
    };
    let (server, agents, host) = serve_stoppable(&dir, uncommitted, 1, starts);
    started_agent.recv_timeout(LONG).unwrap();

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/cancel",
        &here(&dir),
        json!({}),
    );

    let refusal = "the task's worktree has 3 uncommitted file(s) that would be lost; commit \
                   them or pass --force";
    assert_eq!(
        response,
        (409, ApiError::new(ErrorCode::WorkWouldBeLost, refusal))
    );
    assert!(host.stops_session(&agents.sessions()[0].log.path));
    assert!(server.scheduler().wait_idle(LONG));
    server.scheduler().schedule();
    assert!(server.scheduler().wait_idle(LONG));
    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));
    assert_eq!(
        (
            status.1.phase.as_str(),
            status.1.agent_running,
            status.1.problem
        ),
        (
            "planning",
            false,
            Some(format!(
                "the agent was stopped for a cancel that was refused: {refusal}"
            ))
        )
    );
    assert_eq!(started(&agents), vec![SLUG]);
    assert_eq!(tasks.list().unwrap()[0].phase, Phase::Planning);
}

#[test]
fn it_should_tell_listeners_that_a_run_failed() {
    let dir = TestFactoryDir::new();
    project(
        &dir,
        &[titled(Task {
            worktree_path: None,
            ..waiting(SLUG, 0)
        })],
    );
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    let mut events = listen(&server);

    post::<serde_json::Value>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        next_data(&mut events, 2),
        vec![
            json!({"project": "repository", "task": SLUG, "kind": "changed"}),
            json!({"project": "repository", "task": SLUG, "kind": "run-failed"}),
        ]
    );
}

#[test]
fn it_should_say_once_each_time_an_agent_leaves_its_task_to_a_human() {
    let dir = TestFactoryDir::new();
    project(&dir, &[titled(waiting(SLUG, 0))]);
    let reports_to = Arc::new(OnceLock::new());
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        asks_a_human_through(&reports_to, &dir),
        asks_a_human_through(&reports_to, &dir),
    ]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    reports_to.set(server.addresses()[0]).unwrap();
    let mut events = listen(&server);
    let run = "/projects/-/tasks/add-due-dates/run";
    let answer = "/projects/-/tasks/add-due-dates/answer";

    post::<TaskView>(&server, run, &here(&dir), json!({}));
    let first_wait = next(&mut events, 6);
    post::<TaskView>(&server, answer, &here(&dir), json!({ "comment": "go on" }));
    post::<TaskView>(&server, run, &here(&dir), json!({}));
    let second_wait = next(&mut events, 7);
    post::<TaskView>(&server, answer, &here(&dir), json!({ "comment": "go on" }));
    let answered = next(&mut events, 1);

    let left_to_a_human = vec![
        event(EventKind::Changed),
        event(EventKind::AgentStarted),
        event(EventKind::Changed),
        event(EventKind::WaitsOnHuman),
        event(EventKind::AgentFinished),
        event(EventKind::Changed),
    ];
    assert_eq!(first_wait, left_to_a_human);
    assert_eq!(
        second_wait,
        [vec![event(EventKind::Changed)], left_to_a_human].concat()
    );
    assert_eq!(answered, vec![event(EventKind::Changed)]);
}

#[test]
fn it_should_fail_to_run_a_task_no_agent_works_on() {
    let dir = TestFactoryDir::new();
    project(&dir, &[task_in(Phase::ReadyToBuild)]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        response,
        (
            409,
            ApiError::new(
                ErrorCode::NoAgentWorks,
                "no agent works in ready-to-build: there is nothing to run"
            )
        )
    );
}

#[test]
fn it_should_fail_to_plan_if_project_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/plan",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        response,
        (
            409,
            ApiError::new(
                ErrorCode::ProjectNotReady,
                format!(
                    "project 'repository' is not ready: {}",
                    without_playbooks().missing.join("; ")
                )
            )
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_refuse_to_run_a_task_of_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));

    let response = post::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        response,
        (
            409,
            ApiError::new(
                ErrorCode::ProjectNotReady,
                format!(
                    "project 'repository' is not ready: {}",
                    without_playbooks().missing.join("; ")
                )
            )
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
    assert_eq!(started(&agents), Vec::<String>::new());
}

#[test]
fn it_should_start_an_agent_for_a_task_a_command_left_waiting_on_one() {
    let dir = TestFactoryDir::new();
    let approved = titled(Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(Phase::ReadyToBuild)
    });
    let tasks = project(&dir, &[approved]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let config = ServerConfig {
        max_agents: 1,
        ..ServerConfig::default()
    };
    let server = server::start(&anywhere, &config, |_| {
        api(
            &dir,
            Ports {
                agents: agents.clone(),
                ..ports(&dir)
            },
        )
    })
    .unwrap();
    let mut events = listen(&server);

    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/build",
        &here(&dir),
        json!({}),
    );

    assert_eq!(
        next(&mut events, 6),
        vec![
            event(EventKind::Changed),
            event(EventKind::Changed),
            event(EventKind::AgentStarted),
            event(EventKind::AgentFinished),
            event(EventKind::Changed),
            event(EventKind::WaitsOnHuman),
        ]
    );
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_start_the_agents_of_the_tasks_that_wait_when_it_starts() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
    ]));

    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let config = ServerConfig {
        max_agents: 1,
        ..ServerConfig::default()
    };
    let server = server::start(&anywhere, &config, |_| {
        api(
            &dir,
            Ports {
                agents: agents.clone(),
                ..ports(&dir)
            },
        )
    })
    .unwrap();

    hold.wait_for(1);
    hold.release(1);
    assert!(server.scheduler().wait_idle(LONG));
    assert_eq!(
        tasks
            .list()
            .unwrap()
            .into_iter()
            .map(|task| task.blocked)
            .collect::<Vec<_>>(),
        vec![Some("a question".to_string())]
    );
}

#[test]
fn it_should_carry_the_recorded_problem_in_task_views() {
    let dir = TestFactoryDir::new();
    let nowhere = Task {
        worktree_path: None,
        ..waiting(SLUG, 0)
    };
    project(&dir, &[nowhere]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let config = ServerConfig {
        max_agents: 1,
        ..ServerConfig::default()
    };
    let server = server::start(&anywhere, &config, |_| {
        api(
            &dir,
            Ports {
                agents: agents.clone(),
                ..ports(&dir)
            },
        )
    })
    .unwrap();
    server.scheduler().schedule();
    assert!(server.scheduler().wait_idle(LONG));
    let problem = Some("task 'add-due-dates' has no worktree to work in".to_string());

    let status = get::<TaskView>(&server, "/projects/-/tasks/add-due-dates", &here(&dir));
    let board = get::<ProjectBoardListView>(&server, "/tasks", &[]);

    let problems = (
        status.1.problem,
        (board.1.projects.into_iter())
            .flat_map(|project| project.tasks)
            .map(|task| task.problem)
            .collect::<Vec<_>>(),
    );
    assert_eq!(problems, (problem.clone(), vec![problem]));
}

#[test]
fn it_should_carry_the_recorded_problem_in_a_project_s_task_list() {
    let dir = TestFactoryDir::new();
    let nowhere = Task {
        worktree_path: None,
        ..waiting(SLUG, 0)
    };
    project(&dir, &[nowhere]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let config = ServerConfig {
        max_agents: 1,
        ..ServerConfig::default()
    };
    let server = server::start(&anywhere, &config, |_| {
        api(
            &dir,
            Ports {
                agents: agents.clone(),
                ..ports(&dir)
            },
        )
    })
    .unwrap();
    server.scheduler().schedule();
    assert!(server.scheduler().wait_idle(LONG));
    let problem = Some("task 'add-due-dates' has no worktree to work in".to_string());

    let list = get::<TaskListView>(&server, "/projects/-/tasks", &here(&dir));

    let problems = (list.1.tasks.into_iter())
        .map(|task| task.problem)
        .collect::<Vec<_>>();
    assert_eq!(problems, vec![problem]);
}

#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "waits for the absence of an untimed pass"
)]
fn it_should_start_a_task_another_process_released_on_the_next_timed_pass() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let (starts, started_for) = mpsc::channel();
    let asks = asks_a_human(&tasks);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![Box::new(move |session| {
        let _ = starts.send(session.slug.to_string());
        asks(session)
    })]));
    let another_run = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();
    let config = ServerConfig {
        max_agents: 1,
        pass_interval_secs: 1,
        ..ServerConfig::default()
    };
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let server = server::start(&anywhere, &config, |_| {
        api(
            &dir,
            Ports {
                agents: agents.clone(),
                ..ports(&dir)
            },
        )
    })
    .unwrap();
    // The passes the server makes as it starts are over well before this.
    // Kept fixed: it waits for no further untimed pass, an absence.
    std::thread::sleep(Duration::from_millis(300));

    drop(another_run);

    assert_eq!(started_for.recv_timeout(LONG), Ok(SLUG.to_string()));
    assert!(server.scheduler().wait_idle(LONG));
}

#[test]
fn it_should_pause_and_resume_the_scheduler() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));
    let running = SchedulerView {
        max_agents: 0,
        paused: false,
        paused_projects: vec![],
        usage_limit_resets_at: None,
        claude_usage: None,
        running: vec![],
        queue: vec![],
    };
    let paused = SchedulerView {
        paused_projects: vec!["repository".to_string()],
        ..running.clone()
    };

    let responses = [
        post::<SchedulerView>(
            &server,
            "/scheduler/pause",
            &[],
            json!({ "project": "repository" }),
        ),
        get::<SchedulerView>(&server, "/scheduler", &[]),
        post::<SchedulerView>(&server, "/scheduler/pause", &[], json!({})),
        post::<SchedulerView>(&server, "/scheduler/resume", &[], json!({})),
    ];

    assert_eq!(
        responses,
        [
            (200, paused.clone()),
            (200, paused.clone()),
            (
                200,
                SchedulerView {
                    paused: true,
                    ..paused
                }
            ),
            (200, running),
        ]
    );
}

#[test]
fn it_should_fail_to_pause_a_project_that_does_not_exist() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/scheduler/pause",
        &[],
        json!({ "project": "api" }),
    );

    assert_eq!(
        response,
        (
            404,
            ApiError::new(
                ErrorCode::ProjectNotFound,
                "project 'api' not found; `factory projects` lists the projects the factory is set up for"
            )
        )
    );
}

#[test]
fn it_should_move_a_task_in_the_queue() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting("a-first", 3), waiting("b-second", 2)]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<SchedulerView>(
        &server,
        "/scheduler/queue/move",
        &[],
        json!({ "project": "repository", "task": "b-second", "position": 0 }),
    );

    assert_eq!(
        response,
        (
            200,
            SchedulerView {
                max_agents: 0,
                paused: false,
                paused_projects: vec![],
                usage_limit_resets_at: None,
                claude_usage: None,
                running: vec![],
                queue: vec![queued("b-second", 2), queued("a-first", 3)],
            }
        )
    );
}

#[test]
fn it_should_fail_to_move_a_task_that_is_not_in_the_queue() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting("a-first", 3)]);
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/scheduler/queue/move",
        &[],
        json!({ "project": "repository", "task": "b-second", "position": 0 }),
    );

    assert_eq!(
        response,
        (
            404,
            ApiError::new(
                ErrorCode::NotFound,
                "task 'b-second' of 'repository' is not in the queue"
            )
        )
    );
}

#[test]
fn it_should_fail_to_move_to_a_negative_position() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = post::<ApiError>(
        &server,
        "/scheduler/queue/move",
        &[],
        json!({ "project": "repository", "task": "a-first", "position": -1 }),
    );

    assert_eq!(
        response,
        (
            400,
            ApiError::new(
                ErrorCode::InvalidInput,
                "invalid body: invalid value: integer `-1`, expected usize at line 1 column 14"
            )
        )
    );
}

#[tokio::test(start_paused = true)]
async fn it_should_send_a_keep_alive_after_15_seconds_of_silence() {
    let bus = EventBus::new();
    let response = events::stream(State(bus.clone())).await;
    let mut body = response.into_response().into_body().into_data_stream();
    let started = Instant::now();

    let first = body.next().await.unwrap().unwrap();

    assert_eq!(
        (first.as_ref(), started.elapsed() >= Duration::from_secs(15)),
        (&b"event: keep-alive\ndata: keep-alive\n\n"[..], true)
    );
}

#[test]
fn it_should_send_only_the_events_of_a_task_to_who_follows_it() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task(), other_task()]);
    let server = serve(api(&dir, ports(&dir)));
    let mut events = listen_to(
        &server,
        "/projects/-/tasks/add-due-dates/events",
        &here(&dir),
    );

    for task in ["json-output", SLUG] {
        post::<TaskView>(
            &server,
            &format!("/projects/-/tasks/{task}/cancel"),
            &here(&dir),
            json!({}),
        );
    }

    assert_eq!(next(&mut events, 1), vec![event(EventKind::Changed)]);
}

#[test]
fn it_should_fail_to_follow_the_events_of_a_project_it_does_not_know() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = follow(&server, "/projects/nope/tasks/add-due-dates/events", &[]);

    assert_eq!(
        response,
        (
            404,
            Ok(ApiError::new(
                ErrorCode::ProjectNotFound,
                "project 'nope' not found; `factory projects` lists the projects the factory is set up for"
            ))
        )
    );
}

#[test]
fn it_should_fail_to_follow_the_events_of_a_task_it_does_not_know() {
    let dir = TestFactoryDir::new();
    let repository = dir.paths().root().display().to_string();
    initialise_project(&dir.home(), "repository", &repository);
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = follow(&server, "/projects/repository/tasks/ghost/events", &[]);

    assert_eq!(
        response,
        (
            404,
            Ok(ApiError::new(ErrorCode::NotFound, "task 'ghost' not found"))
        )
    );
}

#[test]
fn it_should_fail_to_follow_the_events_of_a_task_the_directory_project_does_not_have() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);
    let server = serve(api(&dir, ports(&dir)));

    let response = follow(&server, "/projects/-/tasks/ghost/events", &here(&dir));

    assert_eq!(
        response,
        (
            404,
            Ok(ApiError::new(ErrorCode::NotFound, "task 'ghost' not found"))
        )
    );
}

#[test]
fn it_should_follow_the_log_of_a_session_at_work() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let asks = asks_a_human(&tasks);
    let writes_the_rest = hold.then(Box::new(move |session: &AgentSession| {
        std::fs::write(&session.log.path, "one\ntwo").unwrap();
        asks(session)
    }));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![Box::new(move |session| {
        std::fs::create_dir_all(session.log.path.parent().unwrap()).unwrap();
        std::fs::write(&session.log.path, "one\n").unwrap();
        writes_the_rest(session)
    })]));
    let server = serve(api(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports(&dir)
        },
    ));
    post::<TaskView>(
        &server,
        "/projects/-/tasks/add-due-dates/run",
        &here(&dir),
        json!({}),
    );
    hold.wait_for(1);

    let mut log = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[here(&dir), vec![("follow", "true".to_string())]].concat(),
    );
    let first = lines(&mut log, 1);
    hold.release(1);
    let rest = lines(&mut log, 2);

    assert_eq!(
        (first, rest),
        (
            vec!["data: one".to_string()],
            vec!["data: two".to_string(), "event: end".to_string()]
        )
    );
}

#[test]
fn it_should_follow_a_log_whose_session_is_over_to_its_end() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-planning.jsonl", "old\n");
    log_file(&dir, "20260102T000000Z-building.jsonl", "one\ntwo\n");
    let server = serve(api(&dir, ports(&dir)));

    let mut newest = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[here(&dir), vec![("follow", "true".to_string())]].concat(),
    );
    let mut named = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[
            here(&dir),
            vec![
                ("follow", "true".to_string()),
                ("name", "20260101T000000Z-planning.jsonl".to_string()),
            ],
        ]
        .concat(),
    );

    assert_eq!(
        (lines(&mut newest, 3), lines(&mut named, 2)),
        (
            vec![
                "data: one".to_string(),
                "data: two".to_string(),
                "event: end".to_string()
            ],
            vec!["data: old".to_string(), "event: end".to_string()]
        )
    );
}

/// A browser dispatches no event whose data is empty: the end of a log
/// must carry some.
#[test]
fn it_should_end_a_followed_log_with_an_end_event_a_browser_dispatches() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260102T000000Z-building.jsonl", "one\n");
    let server = serve(api(&dir, ports(&dir)));

    let mut log = stream(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[here(&dir), vec![("follow", "true".to_string())]].concat(),
    );
    let wire: Vec<String> = log
        .by_ref()
        .lines()
        .map(Result::unwrap)
        .skip_while(|line| line != "event: end")
        .take(2)
        .collect();

    assert_eq!(
        wire,
        vec!["event: end".to_string(), "data: end".to_string()]
    );
}

#[test]
fn it_should_fail_to_follow_the_log_of_a_task_that_has_none() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let server = serve(api(&dir, ports(&dir)));

    let response = get::<ApiError>(
        &server,
        "/projects/-/tasks/add-due-dates/logs",
        &[here(&dir), vec![("follow", "true".to_string())]].concat(),
    );

    assert_eq!(
        response,
        (
            404,
            ApiError::new(
                ErrorCode::LogNotFound,
                "task 'add-due-dates' has no log to follow"
            )
        )
    );
}

#[test]
fn it_should_let_the_desktop_app_read_its_answers() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = from_page(&server, "GET", "/version", "tauri://localhost");

    assert_eq!(response, (200, Some("tauri://localhost".to_string())));
}

#[test]
fn it_should_let_its_own_pages_read_its_answers() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));
    let own = format!("http://{}", server.addresses()[0]);

    let response = from_page(&server, "GET", "/version", &own);

    assert_eq!(response, (200, Some(own)));
}

#[test]
fn it_should_let_the_pages_of_a_configured_origin_read_its_answers() {
    let dir = TestFactoryDir::new();
    let config = ServerConfig {
        allowed_origins: vec!["https://lab.example.ts.net/".to_string()],
        ..starting_no_agent()
    };
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let server = server::start(&anywhere, &config, |_| api(&dir, ports(&dir))).unwrap();

    let response = from_page(&server, "GET", "/version", "https://lab.example.ts.net");

    assert_eq!(
        response,
        (200, Some("https://lab.example.ts.net".to_string()))
    );
}

#[test]
fn it_should_tell_a_page_it_allows_what_it_may_send() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = ureq::request("OPTIONS", &url(&server, "/projects/-/tasks"))
        .set("Origin", "http://localhost:1420")
        .set("Access-Control-Request-Method", "POST")
        .set("Access-Control-Request-Headers", "content-type")
        .timeout(Duration::from_secs(10))
        .call()
        .unwrap();

    assert_eq!(
        (
            response.status(),
            response.header("access-control-allow-origin"),
            response.header("access-control-allow-methods"),
            response.header("access-control-allow-headers"),
        ),
        (
            204,
            Some("http://localhost:1420"),
            Some("GET, POST, DELETE"),
            Some("content-type"),
        )
    );
}

#[test]
fn it_should_fail_to_serve_a_page_of_an_origin_it_does_not_allow() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));

    let request = with(ureq::post(&url(&server, "/projects/-/tasks")), &here(&dir))
        .set("Origin", "https://elsewhere.example");
    let response = answer::<ApiError>(request.send_json(json!({ "description": "Add due dates" })));

    assert_eq!(
        response,
        (
            403,
            ApiError::new(
                ErrorCode::OriginNotAllowed,
                "a page of 'https://elsewhere.example' may not call this server: to let it, add \
                 the origin to `allowed_origins` under `[server]` in the factory's `server.toml`"
            )
        )
    );
    assert_eq!(tasks.list().unwrap(), vec![]);
}

#[test]
fn it_should_fail_to_serve_a_page_of_an_origin_it_does_not_allow_a_route_the_api_does_not_have() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));
    let refused = ApiError::new(
        ErrorCode::OriginNotAllowed,
        "a page of 'https://elsewhere.example' may not call this server: to let it, add \
         the origin to `allowed_origins` under `[server]` in the factory's `server.toml`",
    );

    let responses: Vec<(u16, ApiError)> = ["/api/v1/bogus", "/api/v2/version", "//api/v1/version"]
        .into_iter()
        .map(|path| {
            answer(
                at(&server, "GET", path)
                    .set("Origin", "https://elsewhere.example")
                    .call(),
            )
        })
        .collect();

    assert_eq!(responses, vec![(403, refused); 3]);
}

#[test]
fn it_should_tell_a_page_it_allows_that_the_api_has_no_route() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = answer::<ApiError>(
        at(&server, "GET", "/api/v1/bogus")
            .set("Origin", "tauri://localhost")
            .call(),
    );

    assert_eq!(
        response,
        (
            404,
            ApiError::new(ErrorCode::NotFound, "the API has no route /api/v1/bogus")
        )
    );
}

#[test]
fn it_should_fail_to_tell_a_page_it_does_not_allow_what_it_may_send() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = ureq::request("OPTIONS", &url(&server, "/projects/-/tasks"))
        .set("Origin", "https://elsewhere.example")
        .set("Access-Control-Request-Method", "POST")
        .timeout(Duration::from_secs(10))
        .call();

    let (status, allowed) = match response {
        Err(ureq::Error::Status(status, response)) => (
            status,
            response
                .header("access-control-allow-origin")
                .map(String::from),
        ),
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!((status, allowed), (403, None));
}

#[test]
fn it_should_fail_to_serve_a_page_of_another_site_that_does_not_say_which() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let request = ureq::get(&url(&server, "/version")).set("Sec-Fetch-Site", "cross-site");
    let response = answer::<ApiError>(request.call());

    assert_eq!(
        response,
        (
            403,
            ApiError::new(
                ErrorCode::OriginNotAllowed,
                "a page of another site may not call this server"
            )
        )
    );
}

#[test]
fn it_should_serve_a_page_of_another_site_whose_origin_it_allows() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let request = ureq::get(&url(&server, "/version"))
        .set("Sec-Fetch-Site", "cross-site")
        .set("Origin", "tauri://localhost");
    let (status, _) = answer::<VersionView>(request.call());

    assert_eq!(status, 200);
}

#[test]
fn it_should_serve_what_a_browser_asks_for_the_server_s_own_pages() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let statuses: Vec<u16> = ["same-origin", "same-site", "none"]
        .into_iter()
        .map(|site| {
            let request = ureq::get(&url(&server, "/version")).set("Sec-Fetch-Site", site);
            answer::<VersionView>(request.call()).0
        })
        .collect();

    assert_eq!(statuses, vec![200, 200, 200]);
}

#[test]
fn it_should_fail_to_answer_to_a_name_it_was_not_given() {
    let dir = TestFactoryDir::new();
    let server = serve(api(&dir, ports(&dir)));

    let response = raw(
        &server,
        "GET /api/v1/version HTTP/1.1\r\nHost: elsewhere.example:7777\r\n\r\n",
    );

    assert_eq!(response, (403, name_not_allowed("elsewhere.example")));
}

#[test]
fn it_should_fail_to_serve_a_page_that_reached_it_by_a_name_of_its_own() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let server = serve(api(&dir, ports(&dir)));
    let body = r#"{"description":"Add due dates"}"#;

    let response = raw(
        &server,
        &format!(
            "POST /api/v1/projects/-/tasks?directory={} HTTP/1.1\r\nHost: \
             elsewhere.example:7777\r\nOrigin: http://elsewhere.example:7777\r\nSec-Fetch-Site: \
             same-origin\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            dir.paths().root().display(),
            body.len()
        ),
    );

    assert_eq!(response, (403, name_not_allowed("elsewhere.example")));
    assert_eq!(tasks.list().unwrap(), vec![]);
}

#[test]
fn it_should_answer_to_a_name_it_was_given() {
    let dir = TestFactoryDir::new();
    let config = ServerConfig {
        allowed_hosts: vec!["lab".to_string()],
        ..starting_no_agent()
    };
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let server = server::start(&anywhere, &config, |_| api(&dir, ports(&dir))).unwrap();

    let (status, _) = raw::<VersionView>(
        &server,
        "GET /api/v1/version HTTP/1.1\r\nHost: lab:7777\r\n\r\n",
    );

    assert_eq!(status, 200);
}

/// A task that ended `days` ago, whose building agents spent this.
fn costing(
    slug: &str,
    phase: Phase,
    event: &str,
    days: i64,
    cost_micros: u64,
    seconds: u64,
) -> Task {
    Task {
        usage: Some(TaskUsage {
            building: PhaseUsage {
                cost_micros,
                seconds,
            },
            ..TaskUsage::default()
        }),
        ..ended(slug, phase, event, days)
    }
}

/// The server on a free port of this machine, until the test ends. Its
/// scheduler starts no agent by itself: only what a test asks to run is.
fn serve(api: Api) -> RunningServer {
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    server::start(&anywhere, &starting_no_agent(), |_| api).unwrap()
}

/// The server, with a scheduler that starts `max_agents` agents at once,
/// whose one agent works until the server's host stops its session, saying
/// on `starts` that it started; with the agents' sessions and that host.
fn serve_stoppable(
    dir: &TestFactoryDir,
    ports: Ports,
    max_agents: usize,
    starts: mpsc::Sender<()>,
) -> (RunningServer, Arc<InMemoryAgentRunner>, AgentHost) {
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    let config = ServerConfig {
        max_agents,
        ..ServerConfig::default()
    };
    let mut hosted = None;
    let server = server::start(&anywhere, &config, |host| {
        let agents = Arc::new(InMemoryAgentRunner::with(vec![works_until_stopped(
            host, starts,
        )]));
        let stoppable = StoppableAgents {
            agents: agents.clone(),
            host: host.clone(),
        };
        hosted = Some((agents, host.clone()));
        api(
            dir,
            Ports {
                agents: Arc::new(stoppable),
                ..ports
            },
        )
    })
    .unwrap();
    let (agents, host) = hosted.unwrap();
    (server, agents, host)
}

/// The entry of a task of `repository` waiting in the queue, last changed
/// `ago` seconds ago.
fn queued(task: &str, ago: i64) -> QueuedTaskView {
    QueuedTaskView {
        project: "repository".to_string(),
        task: task.to_string(),
        waiting_since: (now() - chrono::Duration::seconds(ago)).to_rfc3339(),
        paused: false,
        problem: None,
    }
}

/// A server whose scheduler starts no agent by itself.
fn starting_no_agent() -> ServerConfig {
    ServerConfig {
        max_agents: 0,
        ..ServerConfig::default()
    }
}

fn name_not_allowed(name: &str) -> ApiError {
    ApiError::new(
        ErrorCode::HostNotAllowed,
        format!(
            "this server does not answer to the name '{name}': reach it by its IP address, or \
             add the name to `allowed_hosts` under `[server]` in the factory's `server.toml` on \
             the server's machine and start it again"
        ),
    )
}

/// Asks as a web page of `origin` would: the status, and the origin the
/// answer says may read it.
fn from_page(
    server: &RunningServer,
    method: &str,
    path: &str,
    origin: &str,
) -> (u16, Option<String>) {
    let request = ureq::request(method, &url(server, path))
        .set("Origin", origin)
        .timeout(Duration::from_secs(10));
    let response = response_of(request.call());
    (
        response.status(),
        response
            .header("access-control-allow-origin")
            .map(String::from),
    )
}

/// The factory of the repository in `dir`, over `ports`.
fn api(dir: &TestFactoryDir, ports: Ports) -> Api {
    Api::over(Arc::new(TestWiring::new(
        dir.home(),
        dir.paths().root(),
        ports,
    )))
}

/// A factory whose home is `home`, with no repository anywhere.
fn outside(home: &Path) -> Api {
    Api::over(Arc::new(TestWiring::new(
        home,
        home.join("no-repository"),
        Ports::fake(clock(), home.join("playbooks")),
    )))
}

/// Nothing outside the factory's files: no worktree, no pull request, and
/// every check passes.
fn ports(dir: &TestFactoryDir) -> Ports {
    Ports::fake(clock(), dir.playbooks_dir())
}

/// The query of a caller that works in the repository of `dir`.
fn here(dir: &TestFactoryDir) -> Vec<(&'static str, String)> {
    vec![("directory", dir.paths().root().display().to_string())]
}

fn get<T: DeserializeOwned>(
    server: &RunningServer,
    path: &str,
    query: &[(&'static str, String)],
) -> (u16, T) {
    answer(with(ureq::get(&url(server, path)), query).call())
}

fn post<T: DeserializeOwned>(
    server: &RunningServer,
    path: &str,
    query: &[(&'static str, String)],
    body: serde_json::Value,
) -> (u16, T) {
    answer(with(ureq::post(&url(server, path)), query).send_json(body))
}

/// Sends `content` to the task's upload route as its body, with its media
/// type when there is one; the status and the view or refusal answered.
fn upload<T: DeserializeOwned>(
    server: &RunningServer,
    dir: &TestFactoryDir,
    name: &str,
    media_type: Option<&str>,
    content: &[u8],
) -> (u16, T) {
    let request = with(
        ureq::post(&url(server, "/projects/-/tasks/add-due-dates/attachments")),
        &here(dir),
    )
    .query("name", name);
    answer(
        media_type
            .map_or(request.clone(), |media_type| {
                request.set("Content-Type", media_type)
            })
            .send_bytes(content),
    )
}

/// An image of `size` bytes.
fn image(size: usize) -> Vec<u8> {
    vec![0x89; size]
}

fn remove_image<T: DeserializeOwned>(
    server: &RunningServer,
    dir: &TestFactoryDir,
    name: &str,
) -> (u16, T) {
    let path = format!("/projects/-/tasks/add-due-dates/attachments/{name}");
    answer(with(ureq::delete(&url(server, &path)), &here(dir)).call())
}

fn attached_view(dir: &TestFactoryDir, name: &str, bytes: u64) -> AttachmentView {
    AttachmentView {
        name: name.to_string(),
        media_type: "image/png".to_string(),
        bytes,
        path: dir
            .paths()
            .attachments_dir(&slug())
            .join(name)
            .display()
            .to_string(),
    }
}

fn stored_image(dir: &TestFactoryDir, name: &str) -> Vec<u8> {
    std::fs::read(dir.paths().attachments_dir(&slug()).join(name)).unwrap()
}

fn url(server: &RunningServer, path: &str) -> String {
    format!("http://{}/api/v1{path}", server.addresses()[0])
}

/// A request to a path of the server, outside the API or in it.
fn at(server: &RunningServer, method: &str, path: &str) -> ureq::Request {
    ureq::request(method, &format!("http://{}{path}", server.addresses()[0]))
        .timeout(Duration::from_secs(10))
}

/// What a browser gets at a path: the status, the type, how long it may
/// be kept, and the body.
fn page(server: &RunningServer, path: &str) -> (u16, String, String, String) {
    let response = at(server, "GET", path).call().unwrap();
    let header = |name| response.header(name).unwrap_or_default().to_string();
    (
        response.status(),
        header("content-type"),
        header("cache-control"),
        response.into_string().unwrap(),
    )
}

/// The front end's page, as it was built.
#[cfg(feature = "web-ui")]
const INDEX: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../apps/desktop/dist/index.html"
));

fn with(request: ureq::Request, query: &[(&'static str, String)]) -> ureq::Request {
    query
        .iter()
        .fold(request, |request, (name, value)| request.query(name, value))
        .timeout(Duration::from_secs(10))
}

/// The response, whatever its status: only a request that got none fails.
fn response_of(result: Result<ureq::Response, ureq::Error>) -> ureq::Response {
    match result {
        Ok(response) | Err(ureq::Error::Status(_, response)) => response,
        Err(error) => panic!("no answer: {error}"),
    }
}

fn answer<T: DeserializeOwned>(result: Result<ureq::Response, ureq::Error>) -> (u16, T) {
    let response = response_of(result);
    (response.status(), response.into_json().unwrap())
}

/// Sends a request as it is written and reads the answer, for what no
/// client would send.
fn raw<T: DeserializeOwned>(server: &RunningServer, request: &str) -> (u16, T) {
    let mut stream = TcpStream::connect(server.addresses()[0]).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut reader = BufReader::new(stream);
    let head: Vec<String> = reader
        .by_ref()
        .lines()
        .map(Result::unwrap)
        .take_while(|line| !line.is_empty())
        .collect();
    let status = head[0].split(' ').nth(1).unwrap().parse().unwrap();
    let length = head
        .iter()
        .find_map(|line| {
            line.to_lowercase()
                .strip_prefix("content-length: ")
                .map(String::from)
        })
        .unwrap()
        .parse()
        .unwrap();
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

/// What a stream route answers: its refusal, or, when it streams, the
/// type of what it streams, without waiting for anything to be sent.
fn follow(
    server: &RunningServer,
    path: &str,
    query: &[(&'static str, String)],
) -> (u16, Result<ApiError, String>) {
    let response = response_of(with(ureq::get(&url(server, path)), query).call());
    match response.status() {
        200 => (200, Err(response.content_type().to_string())),
        status => (status, Ok(response.into_json().unwrap())),
    }
}

/// Listens to the events from now on.
fn listen(server: &RunningServer) -> BufReader<Box<dyn Read + Send + Sync>> {
    stream(server, "/events", &[])
}

/// Listens to the events a route sends from now on.
fn listen_to(
    server: &RunningServer,
    path: &str,
    query: &[(&'static str, String)],
) -> BufReader<Box<dyn Read + Send + Sync>> {
    stream(server, path, query)
}

/// What a route sends for as long as it has something to say.
fn stream(
    server: &RunningServer,
    path: &str,
    query: &[(&'static str, String)],
) -> BufReader<Box<dyn Read + Send + Sync>> {
    let response = with(ureq::get(&url(server, path)), query).call().unwrap();
    BufReader::new(response.into_reader())
}

/// The next `count` lines of a stream that say something: the data of an
/// event, or its name.
fn lines(stream: &mut BufReader<Box<dyn Read + Send + Sync>>, count: usize) -> Vec<String> {
    stream
        .lines()
        .map(Result::unwrap)
        .filter(|line| {
            line.starts_with("data: ") && line != "data: " || line.starts_with("event: ")
        })
        .take(count)
        .collect()
}

/// An agent that tells the server its task needs a human, as a real one
/// does with `factory report`, and ends.
fn asks_a_human_through(server: &Arc<OnceLock<SocketAddr>>, dir: &TestFactoryDir) -> AgentScript {
    let (server, caller) = (server.clone(), here(dir));
    Box::new(move |_| {
        let report = format!(
            "http://{}/api/v1/projects/-/tasks/add-due-dates/report",
            server.get().unwrap()
        );
        with(ureq::post(&report), &caller)
            .send_json(json!({ "outcome": "needs-human", "reason": "a question" }))
            .unwrap();
        AgentExit::Completed
    })
}

/// The next `count` events of the stream.
fn next(events: &mut BufReader<Box<dyn Read + Send + Sync>>, count: usize) -> Vec<Event> {
    next_data(events, count)
        .into_iter()
        .map(|data| serde_json::from_value(data).unwrap())
        .collect()
}

/// The next `count` events of the stream, or the ones sent before it stops
/// answering, for an event that may never come.
fn heard(events: &mut BufReader<Box<dyn Read + Send + Sync>>, count: usize) -> Vec<Event> {
    events
        .lines()
        .map_while(Result::ok)
        .filter(|line| line != "data: keep-alive")
        .filter_map(|line| line.strip_prefix("data: ").map(String::from))
        .take(count)
        .map(|data| serde_json::from_str(&data).unwrap())
        .collect()
}

/// Waits until the title agent was asked `count` prompts.
fn asked(agent: &InMemoryAppAgent, count: usize) {
    assert!(
        eventually(LONG, || agent.prompts().len() >= count),
        "the title agent was not asked"
    );
}

/// Waits until the repository holds the tasks given, or gives up and lets
/// the test's assertion say what it holds.
fn stored(tasks: &dyn TaskRepository, expected: &[Task]) {
    eventually(LONG, || tasks.list().unwrap() == expected);
}

fn numbered(task: Task, number: u32) -> Task {
    task.with_number(TaskNumber::new(number).unwrap())
}

/// The first task of a project, as `add` leaves it.
fn first_task() -> Task {
    numbered(some_task(), 1)
}

/// The task with a title, so the server does not title it when it starts:
/// a title that fails would say so with an event of its own.
fn titled(task: Task) -> Task {
    Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..task
    }
}

/// The task, under another slug.
fn named(slug: &str, task: Task) -> Task {
    Task {
        slug: factory_core::domain::task::task_slug::TaskSlug::new(slug).unwrap(),
        ..task
    }
}

/// The data of the next `count` events of the stream, as sent.
fn next_data(
    events: &mut BufReader<Box<dyn Read + Send + Sync>>,
    count: usize,
) -> Vec<serde_json::Value> {
    events
        .lines()
        .map(Result::unwrap)
        .filter(|line| line != "data: keep-alive")
        .filter_map(|line| line.strip_prefix("data: ").map(String::from))
        .take(count)
        .map(|data| serde_json::from_str(&data).unwrap())
        .collect()
}

fn event(kind: EventKind) -> Event {
    Event {
        project: "repository".to_string(),
        task: Some(SLUG.to_string()),
        kind,
    }
}

fn other_task() -> Task {
    Task {
        slug: factory_core::domain::task::task_slug::TaskSlug::new("json-output").unwrap(),
        ..some_task()
    }
}

fn check(name: &str, passed: bool, detail: &str) -> GateCheckView {
    GateCheckView {
        name: name.to_string(),
        passed,
        detail: detail.to_string(),
    }
}

fn log_file(dir: &TestFactoryDir, name: &str, content: &str) {
    let logs = dir.paths().agent_logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
}
