//! The scheduler over a factory in a temp directory, with agents that are
//! scripts in this process. Each test asks for the passes over the queue
//! itself, so nothing here depends on when the server would make one.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use chrono::{DateTime, Duration as Ago, Utc};
use factory_core::api::Api;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::domain::agent::agent_exit::AgentExit;
use factory_core::domain::agent::agent_session::AgentSession;
use factory_core::domain::agent::session_at_work::SessionAtWork;
use factory_core::domain::pull_request::check_result::CheckResult;
use factory_core::domain::pull_request::checks_state::ChecksState;
use factory_core::domain::pull_request::ci_check::CiCheck;
use factory_core::domain::pull_request::pull_request::PullRequest;
use factory_core::domain::pull_request::pull_request_review::PullRequestReview;
use factory_core::domain::pull_request::pull_request_state::PullRequestState;
use factory_core::domain::pull_request::pull_request_status::PullRequestStatus;
use factory_core::domain::review_comment::comment_author::CommentAuthor;
use factory_core::domain::review_comment::comment_id::CommentId;
use factory_core::domain::review_comment::review_comment::ReviewComment;
use factory_core::domain::task::outcome::Outcome;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::review_wait::ReviewWait;
use factory_core::domain::task::route::Route;
use factory_core::domain::task::route_basis::RouteBasis;
use factory_core::domain::task::route_kind::RouteKind;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::domain::worktree::worktree::Worktree;
use factory_core::infrastructure::repositories::claude_agent_runner::AgentRunner;
use factory_core::infrastructure::repositories::claude_agent_runner::{
    AgentScript, InMemoryAgentRunner,
};
use factory_core::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use factory_core::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use factory_core::infrastructure::shared::agent_host::AgentHost;
use factory_core::infrastructure::shared::agent_supervisor::AgentSupervisor;
use factory_core::infrastructure::shared::clock::{FixedClock, MovingClock};
use factory_core::infrastructure::shared::factory_paths::{FactoryPaths, TestFactoryDir};
use factory_core::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
use factory_core::test_support::{
    REVIEW_HEAD, SLUG, clock, initialise_project, now, slug, some_review, task_in, with_playbooks,
    without_playbooks,
};
use factory_core::views::claude_usage_view::{ClaudeUsageView, UsageWindowView};
use factory_core::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use factory_core::views::scheduler_view::{QueuedTaskView, RunningTaskView, SchedulerView};
use factory_core::views::task_view::TaskView;
use factory_core::wiring::{Ports, TestWiring};
use tokio::sync::broadcast;

use super::file_claude_usage_repository::{ClaudeUsageRepository, FileClaudeUsageRepository};
use super::file_pause_repository::FilePauseRepository;
use super::scheduler_agent_supervisor::SchedulerAgentSupervisor;
use super::{Problem, Scheduler, key};
use crate::events::{Event, EventBus, EventKind};
use crate::test_support::{
    Hold, LONG, SlowToCheck, StoppableAgents, asks_a_human, in_worktree, project, report, started,
    waiting, works_until_stopped,
};
use factory_core::domain::shared::error_code::ErrorCode;

const PROJECT: &str = "repository";
const NOT_READY: &str = "yarrtube";
const PLANNING_LOG: &str = "20260101T000000Z-planning.jsonl";
/// When the usage limit of the tests resets: an hour after the scheduler's time.
const RESETS_AT: &str = "2026-12-04T19:30:00Z";

#[test]
fn it_should_start_an_agent_for_a_task_that_waits_on_one() {
    let dir = TestFactoryDir::new();
    let waiting_on_a_human = Task {
        slug: TaskSlug::new("json-output").unwrap(),
        ..task_in(Phase::ReadyToBuild)
    };
    let tasks = project(&dir, &[waiting(SLUG, 0), waiting_on_a_human]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, agents.clone(), 3);

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
    assert_eq!(
        blocked(&tasks),
        vec![
            (SLUG.to_string(), Some("a question".to_string())),
            ("json-output".to_string(), None)
        ]
    );
    assert_eq!(
        all(&mut heard),
        vec![
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::AgentStarted),
            event(SLUG, EventKind::AgentFinished),
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::WaitsOnHuman),
        ]
    );
}

#[test]
fn it_should_run_no_more_agents_at_once_than_max_agents() {
    let dir = TestFactoryDir::new();
    let tasks = project(
        &dir,
        &[
            waiting("a-newest", 1),
            waiting("b-oldest", 3),
            waiting("c-older", 2),
        ],
    );
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
        hold.then(asks_a_human(&tasks)),
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 2);

    scheduler.schedule();
    hold.wait_for(2);
    let full = scheduler.status();
    hold.release(2);
    let emptied = scheduler.wait_idle(LONG);
    scheduler.schedule();
    hold.wait_for(1);
    let last = scheduler.status();
    hold.release(1);

    assert_eq!(
        full,
        Ok(SchedulerView {
            running: vec![running("b-oldest"), running("c-older")],
            queue: vec![queued("a-newest", 1)],
            ..idle(2)
        })
    );
    assert!(emptied);
    assert_eq!(
        last,
        Ok(SchedulerView {
            running: vec![running("a-newest")],
            ..idle(2)
        })
    );
    assert!(scheduler.wait_idle(LONG));
    let mut ran = started(&agents);
    ran.sort();
    assert_eq!(ran, vec!["a-newest", "b-oldest", "c-older"]);
}

#[test]
fn it_should_start_nothing_while_it_is_paused() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    let paused = scheduler.pause(None);
    scheduler.schedule();

    let expected = SchedulerView {
        paused: true,
        queue: vec![QueuedTaskView {
            paused: true,
            ..queued(SLUG, 0)
        }],
        ..idle(3)
    };
    assert_eq!(paused, Ok(expected.clone()));
    assert_eq!(scheduler.status(), Ok(expected));
    assert_eq!(started(&agents), Vec::<String>::new());
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
}

#[test]
fn it_should_start_nothing_for_a_paused_project() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    let paused = scheduler.pause(Some(PROJECT.to_string()));
    scheduler.schedule();

    assert_eq!(
        paused,
        Ok(SchedulerView {
            paused_projects: vec![PROJECT.to_string()],
            queue: vec![QueuedTaskView {
                paused: true,
                ..queued(SLUG, 0)
            }],
            ..idle(3)
        })
    );
    assert_eq!(started(&agents), Vec::<String>::new());
}

#[test]
fn it_should_go_on_starting_agents_for_the_projects_that_are_not_paused() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    initialise_project(&dir.home(), "api", "/code/api");
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    scheduler.pause(Some("api".to_string())).unwrap();
    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_not_start_tasks_of_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let not_ready = not_ready_project(&dir, &[waiting("json-output", 1)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
    assert_eq!(not_ready.list().unwrap(), vec![waiting("json-output", 1)]);
}

#[test]
fn it_should_start_a_task_once_its_project_becomes_ready() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    let not_ready = Arc::new(not_ready_project(&dir, &[waiting("json-output", 0)]));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&not_ready)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    scheduler.schedule();
    let before = scheduler.wait_idle(LONG).then(|| started(&agents));
    declare_playbooks(&dir, NOT_READY);
    scheduler.schedule();

    assert_eq!(before, Some(vec![]));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec!["json-output"]);
}

#[test]
fn it_should_show_why_a_task_of_a_project_that_is_not_ready_waits() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    not_ready_project(&dir, &[waiting("json-output", 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);

    let status = scheduler.status();

    assert_eq!(
        status,
        Ok(SchedulerView {
            queue: vec![QueuedTaskView {
                project: NOT_READY.to_string(),
                problem: Some(format!(
                    "project 'yarrtube' is not ready: {}",
                    without_playbooks().missing.join("; ")
                )),
                ..queued("json-output", 0)
            }],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_give_a_task_of_a_project_not_ready_its_problem() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    not_ready_project(&dir, &[waiting("json-output", 0)]);
    let scheduler = scheduler_over(
        &dir,
        EventBus::new(),
        Arc::new(InMemoryAgentRunner::with(vec![])),
        3,
    );
    let view = TaskView::from(waiting("json-output", 0));

    scheduler.schedule();
    let task = scheduler.with_problems(NOT_READY, Reply::Task(view.clone()));
    let board = scheduler.with_problems(
        NOT_READY,
        Reply::Board(board_of_not_ready(vec![view.clone()])),
    );

    let not_ready = TaskView {
        problem: Some(format!(
            "project 'yarrtube' is not ready: {}",
            without_playbooks().missing.join("; ")
        )),
        ..view
    };
    assert_eq!(task, Reply::Task(not_ready.clone()));
    assert_eq!(board, Reply::Board(board_of_not_ready(vec![not_ready])));
}

#[test]
fn it_should_prefer_the_recorded_problem_over_not_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(
        &dir,
        &[Task {
            worktree_path: None,
            ..waiting("a-nowhere", 0)
        }],
    );
    let scheduler = scheduler_over(
        &dir,
        EventBus::new(),
        Arc::new(InMemoryAgentRunner::with(vec![])),
        3,
    );

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    initialise_project(
        &dir.home(),
        PROJECT,
        &dir.paths().root().display().to_string(),
    );
    scheduler.schedule();
    let view = TaskView::from(tasks.list().unwrap().remove(0));
    let task = scheduler.with_problems(PROJECT, Reply::Task(view.clone()));

    assert_eq!(
        task,
        Reply::Task(TaskView {
            problem: Some("task 'a-nowhere' has no worktree to work in".to_string()),
            ..view
        })
    );
}

#[test]
fn it_should_give_no_not_ready_problem_to_a_running_or_human_task() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    not_ready_project(&dir, &[]);
    let scheduler = scheduler_over(
        &dir,
        EventBus::new(),
        Arc::new(InMemoryAgentRunner::with(vec![])),
        3,
    );
    let running = TaskView {
        agent_running: true,
        ..TaskView::from(waiting("json-output", 0))
    };
    let human = TaskView::from(in_worktree("undo", Phase::ReadyToBuild, 0));

    scheduler.schedule();
    let board = scheduler.with_problems(
        NOT_READY,
        Reply::Board(board_of_not_ready(vec![running.clone(), human.clone()])),
    );

    assert_eq!(
        board,
        Reply::Board(board_of_not_ready(vec![running, human]))
    );
}

#[test]
fn it_should_record_no_problem_when_a_run_finds_its_project_not_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let gone = Arc::new(GoneAtCheck {
        agents: agents.clone(),
        checks: AtomicUsize::new(0),
        gone_at: 2,
    });
    let scheduler = scheduler_over(&dir, EventBus::new(), gone, 3);

    scheduler.schedule();
    let refused = scheduler.wait_idle(LONG).then(|| started(&agents));
    scheduler.schedule();

    assert_eq!(refused, Some(vec![]));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_skip_reporting_a_failed_run_if_the_project_is_not_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let gone = Arc::new(GoneAtCheck {
        agents: agents.clone(),
        checks: AtomicUsize::new(0),
        gone_at: 2,
    });
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, gone, 3);

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(all(&mut heard), vec![event(SLUG, EventKind::Changed)]);
}

#[test]
fn it_should_announce_a_change_of_readiness() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    not_ready_project(&dir, &[]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, Arc::new(InMemoryAgentRunner::with(vec![])), 3);

    scheduler.schedule();
    scheduler.schedule();
    let unchanged = all(&mut heard);
    declare_playbooks(&dir, NOT_READY);
    scheduler.schedule();
    scheduler.schedule();

    assert_eq!(unchanged, vec![]);
    assert_eq!(
        all(&mut heard),
        vec![Event {
            project: NOT_READY.to_string(),
            task: None,
            kind: EventKind::Changed,
        }]
    );
}

#[test]
fn it_should_start_agents_again_once_it_is_resumed() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    scheduler.pause(None).unwrap();
    scheduler.pause(Some(PROJECT.to_string())).unwrap();

    scheduler.resume(None).unwrap();
    hold.wait_for(1);
    let resumed = scheduler.status();
    hold.release(1);

    assert_eq!(
        resumed,
        Ok(SchedulerView {
            running: vec![running(SLUG)],
            ..idle(3)
        })
    );
    assert!(scheduler.wait_idle(LONG));
}

#[test]
fn it_should_stop_between_two_phases_once_the_project_is_paused() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[in_worktree(SLUG, Phase::Building, 0)]);
    let pausing: Arc<Mutex<Option<Scheduler>>> = Arc::default();
    let (paused_by, reporting) = (pausing.clone(), tasks.clone());
    let pauses_and_is_done: AgentScript = Box::new(move |session| {
        let scheduler = paused_by.lock().unwrap().clone().unwrap();
        scheduler.pause(None).unwrap();
        report(&reporting, &session.slug, Outcome::Done, None);
        AgentExit::Completed
    });
    let agents = Arc::new(InMemoryAgentRunner::with(vec![pauses_and_is_done]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    *pausing.lock().unwrap() = Some(scheduler.clone());

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            paused: true,
            queue: vec![QueuedTaskView {
                paused: true,
                ..queued(SLUG, 0)
            }],
            ..idle(3)
        })
    );
    assert_eq!(phases(&tasks), vec![Phase::Verification]);
}

#[test]
fn it_should_run_a_task_asked_for_ahead_of_the_queue_and_past_max_agents() {
    let dir = TestFactoryDir::new();
    let tasks = project(
        &dir,
        &[
            waiting("a-first", 3),
            waiting("b-second", 2),
            waiting("c-asked", 1),
        ],
    );
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);
    scheduler.schedule();

    let response = scheduler.run(&here(&dir), "c-asked".to_string());
    hold.wait_for(2);
    let busy = scheduler.status();
    hold.release(2);

    assert_eq!(
        response.map(|task| (task.slug, task.agent_running)),
        Ok(("c-asked".to_string(), true))
    );
    assert_eq!(
        busy,
        Ok(SchedulerView {
            running: vec![running("a-first"), running("c-asked")],
            queue: vec![queued("b-second", 2)],
            ..idle(1)
        })
    );
    assert!(scheduler.wait_idle(LONG));
}

#[test]
fn it_should_keep_a_task_waiting_while_a_run_asked_for_holds_the_only_place() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 3), waiting("c-asked", 1)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);

    scheduler.run(&here(&dir), "c-asked".to_string()).unwrap();
    hold.wait_for(1);
    scheduler.schedule();
    let held_back = scheduler.status();
    hold.release(1);
    let emptied = scheduler.wait_idle(LONG);
    scheduler.schedule();
    hold.wait_for(1);
    let after = scheduler.status();
    hold.release(1);

    assert_eq!(
        held_back,
        Ok(SchedulerView {
            running: vec![running("c-asked")],
            queue: vec![queued("a-first", 3)],
            ..idle(1)
        })
    );
    assert!(emptied);
    assert_eq!(
        after,
        Ok(SchedulerView {
            running: vec![running("a-first")],
            ..idle(1)
        })
    );
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec!["c-asked", "a-first"]);
}

#[test]
fn it_should_run_a_task_asked_for_while_it_is_paused() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    scheduler.pause(None).unwrap();

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert_eq!(response.map(|task| task.slug), Ok(SLUG.to_string()));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_skip_a_task_an_agent_already_runs() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    let _another_run = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap()
        .unwrap();

    scheduler.schedule();

    assert_eq!(scheduler.status(), Ok(idle(3)));
    assert_eq!(started(&agents), Vec::<String>::new());
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
}

#[test]
fn it_should_fail_to_run_a_task_an_agent_already_runs() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);
    scheduler.schedule();
    hold.wait_for(1);

    let response = scheduler.run(&here(&dir), SLUG.to_string());
    let still_running = scheduler.status();
    hold.release(1);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::AlreadyRunning,
            "an agent is already running task 'add-due-dates'"
        ))
    );
    assert_eq!(
        still_running,
        Ok(SchedulerView {
            running: vec![running(SLUG)],
            ..idle(3)
        })
    );
    assert!(scheduler.wait_idle(LONG));
}

#[test]
fn it_should_start_a_task_once_another_process_stops_running_it() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    let another_run = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap()
        .unwrap();

    let response = scheduler.run(&here(&dir), SLUG.to_string());
    drop(another_run);
    let after = scheduler.status();
    scheduler.schedule();

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::AlreadyRunning,
            "an agent is already running task 'add-due-dates'"
        ))
    );
    assert_eq!(
        after,
        Ok(SchedulerView {
            queue: vec![queued(SLUG, 0)],
            ..idle(3)
        })
    );
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_fail_to_run_a_task_whose_agent_cannot_be_started() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::missing(
        "the agent's command `claude` was not found",
    ));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            "project 'repository' is not ready: the agent's command `claude` was not found"
        ))
    );
}

/// The run held the task while it checked what its agent needs: a client
/// that read the task meanwhile saw an agent running it, and must hear
/// that none does.
#[test]
fn it_should_fail_to_run_a_task_in_a_phase_where_no_agent_works() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[task_in(Phase::ReadyToBuild)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NoAgentWorks,
            "no agent works in ready-to-build: there is nothing to run"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::ReadyToBuild)]);
    assert_eq!(started(&agents), Vec::<String>::new());
}

#[test]
fn it_should_fail_to_run_a_task_that_waits_for_an_answer() {
    let dir = TestFactoryDir::new();
    let asked = Task {
        blocked: Some("a question".to_string()),
        ..waiting(SLUG, 0)
    };
    project(&dir, &[asked]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Blocked,
            "task is blocked: a question"
        ))
    );
}

#[test]
fn it_should_skip_reporting_a_failed_run_if_the_run_never_held_its_task() {
    let dir = TestFactoryDir::new();
    let asked = Task {
        blocked: Some("a question".to_string()),
        ..waiting(SLUG, 0)
    };
    project(&dir, &[asked]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, Arc::new(InMemoryAgentRunner::with(vec![])), 3);

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Blocked,
            "task is blocked: a question"
        ))
    );
    assert_eq!(all(&mut heard), vec![]);
}

#[test]
fn it_should_fail_to_run_a_task_that_does_not_exist() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
    assert_eq!(scheduler.status(), Ok(idle(3)));
}

#[test]
fn it_should_leave_a_task_it_cannot_start_and_go_on_with_the_next() {
    let dir = TestFactoryDir::new();
    let tasks = project(
        &dir,
        &[
            Task {
                worktree_path: None,
                ..waiting("a-nowhere", 2)
            },
            waiting("b-next", 1),
        ],
    );
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, agents.clone(), 1);

    let emptied = [(); 3].map(|()| {
        scheduler.schedule();
        scheduler.wait_idle(LONG)
    });

    assert_eq!(emptied, [true, true, true]);
    assert_eq!(started(&agents), vec!["b-next"]);
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![QueuedTaskView {
                problem: Some("task 'a-nowhere' has no worktree to work in".to_string()),
                ..queued("a-nowhere", 2)
            }],
            ..idle(1)
        })
    );
    assert_eq!(
        all(&mut heard),
        vec![
            event("a-nowhere", EventKind::Changed),
            event("a-nowhere", EventKind::RunFailed),
            event("b-next", EventKind::Changed),
            event("b-next", EventKind::AgentStarted),
            event("b-next", EventKind::AgentFinished),
            event("b-next", EventKind::Changed),
            event("b-next", EventKind::WaitsOnHuman),
        ]
    );
}

#[test]
fn it_should_report_a_failed_run_after_the_task_changes() {
    let dir = TestFactoryDir::new();
    project(
        &dir,
        &[Task {
            worktree_path: None,
            ..waiting("a-nowhere", 0)
        }],
    );
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, Arc::new(InMemoryAgentRunner::with(vec![])), 3);

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        all(&mut heard),
        vec![
            event("a-nowhere", EventKind::Changed),
            event("a-nowhere", EventKind::RunFailed),
        ]
    );
}

#[test]
fn it_should_try_a_task_it_could_not_start_again_once_it_is_resumed() {
    let dir = TestFactoryDir::new();
    let nowhere = Task {
        worktree_path: None,
        ..waiting(SLUG, 0)
    };
    let tasks = project(&dir, &[nowhere]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    scheduler.schedule();
    let left = scheduler.wait_idle(LONG) && started(&agents).is_empty();
    tasks.save(&waiting(SLUG, 0)).unwrap();

    scheduler.resume(None).unwrap();

    assert!(left && scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_try_a_task_it_could_not_start_again_once_its_project_is_resumed() {
    let dir = TestFactoryDir::new();
    let nowhere = Task {
        worktree_path: None,
        ..waiting(SLUG, 0)
    };
    let tasks = project(&dir, &[nowhere]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    scheduler.schedule();
    let left = scheduler.wait_idle(LONG) && started(&agents).is_empty();
    tasks.save(&waiting(SLUG, 0)).unwrap();

    scheduler.resume(Some(PROJECT.to_string())).unwrap();

    assert!(left && scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_fail_to_resume_a_project_that_does_not_exist() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);

    let response = scheduler.resume(Some("api".to_string()));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotFound,
            "project 'api' not found; `factory projects` lists the projects the factory is set up for"
        ))
    );
}

#[test]
fn it_should_try_a_task_it_could_not_start_again_once_the_task_changes() {
    let dir = TestFactoryDir::new();
    let nowhere = Task {
        worktree_path: None,
        ..waiting(SLUG, 5)
    };
    let tasks = project(&dir, &[nowhere]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    scheduler.schedule();
    let left = scheduler.wait_idle(LONG) && scheduler.status().unwrap().queue[0].problem.is_some();
    tasks.save(&waiting(SLUG, 0)).unwrap();

    scheduler.schedule();

    assert!(left && scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_try_again_every_failing_task_that_changed() {
    let dir = TestFactoryDir::new();
    let nowhere = |slug, ago| Task {
        worktree_path: None,
        ..waiting(slug, ago)
    };
    let tasks = project(&dir, &[nowhere("a-first", 5), nowhere("b-second", 4)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        asks_a_human(&tasks),
        asks_a_human(&tasks),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    scheduler.schedule();
    let left = scheduler.wait_idle(LONG) && started(&agents).is_empty();
    tasks.save(&waiting("a-first", 2)).unwrap();
    tasks.save(&waiting("b-second", 1)).unwrap();

    scheduler.schedule();

    assert!(left && scheduler.wait_idle(LONG));
    let mut tried = started(&agents);
    tried.sort();
    assert_eq!(tried, vec!["a-first", "b-second"]);
}

#[test]
fn it_should_not_try_a_failing_task_again_because_other_tasks_changed() {
    let dir = TestFactoryDir::new();
    let failing = Task {
        worktree_path: None,
        ..waiting("a-nowhere", 3)
    };
    let tasks = project(&dir, &[failing, waiting("b-next", 2), waiting("c-last", 1)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        asks_a_human(&tasks),
        asks_a_human(&tasks),
    ]));
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, agents.clone(), 1);

    let emptied = [(); 4].map(|()| {
        scheduler.schedule();
        scheduler.wait_idle(LONG)
    });

    let tried: Vec<Event> = all(&mut heard)
        .into_iter()
        .filter(|event| event.task.as_deref() == Some("a-nowhere"))
        .collect();
    assert_eq!(emptied, [true, true, true, true]);
    assert_eq!(started(&agents), vec!["b-next", "c-last"]);
    assert_eq!(
        tried,
        vec![
            event("a-nowhere", EventKind::Changed),
            event("a-nowhere", EventKind::RunFailed),
        ]
    );
}

#[test]
fn it_should_take_a_task_as_it_is_first_read_if_its_failed_run_could_not_read_it() {
    let mut unread = Problem {
        recorded: 1,
        updated_at: None,
        message: "the disk is full".to_string(),
    };

    let holds = [
        "2026-01-01T00:00:00+00:00",
        "2026-01-01T00:00:00+00:00",
        "2026-01-02T00:00:00+00:00",
    ]
    .map(|updated_at| unread.holds(updated_at));

    assert_eq!(holds, [true, true, false]);
}

#[test]
fn it_should_start_no_agent_once_paused_for_a_run_that_was_still_getting_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let preflight = Hold::new();
    let slow = Arc::new(SlowToCheck {
        agents: agents.clone(),
        checking: preflight.pause(),
    });
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, slow, 3);

    scheduler.schedule();
    preflight.wait_for(1);
    let paused = scheduler.pause(None).map(|view| view.paused);
    preflight.release(1);

    assert_eq!(paused, Ok(true));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), Vec::<String>::new());
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
    assert_eq!(all(&mut heard), vec![]);
}

#[test]
fn it_should_go_on_scheduling_while_a_run_is_getting_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 2), waiting("b-second", 1)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        asks_a_human(&tasks),
        asks_a_human(&tasks),
    ]));
    let preflight = Hold::new();
    let slow = Arc::new(SlowToCheck {
        agents: agents.clone(),
        checking: preflight.pause(),
    });
    let scheduler = scheduler_over(&dir, EventBus::new(), slow, 3);

    scheduler.schedule();
    preflight.wait_for(2);
    let both = scheduler.resume(None);
    preflight.release(2);

    assert_eq!(
        both,
        Ok(SchedulerView {
            running: vec![
                RunningTaskView {
                    log: None,
                    ..running("a-first")
                },
                RunningTaskView {
                    log: None,
                    ..running("b-second")
                },
            ],
            ..idle(3)
        })
    );
    assert!(scheduler.wait_idle(LONG));
    let mut ran = started(&agents);
    ran.sort();
    assert_eq!(ran, vec!["a-first", "b-second"]);
}

#[test]
fn it_should_record_no_start_for_a_run_that_was_getting_ready_when_it_stopped() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let preflight = Hold::new();
    let slow = Arc::new(SlowToCheck {
        agents: agents.clone(),
        checking: preflight.pause(),
    });
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, slow, 3);

    scheduler.schedule();
    preflight.wait_for(1);
    let left = scheduler.stop(Duration::ZERO);
    preflight.release(1);

    assert_eq!(left, vec![key(PROJECT, SLUG)]);
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), Vec::<String>::new());
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
    assert_eq!(all(&mut heard), vec![]);
}

#[test]
fn it_should_fail_to_say_what_waits_if_the_tasks_cannot_be_read() {
    let dir = TestFactoryDir::new();
    std::fs::write(dir.home(), "not a folder").unwrap();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    scheduler.schedule();
    let response = scheduler.status().map_err(|error| error.code);

    assert_eq!(response, Err(ErrorCode::Internal));
    assert_eq!(started(&agents), Vec::<String>::new());
}

#[test]
fn it_should_stay_paused_after_a_restart() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    initialise_project(&dir.home(), "api", "/code/api");
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let before = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    before.pause(Some("api".to_string())).unwrap();
    before.pause(None).unwrap();
    drop(before);

    let restarted = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);
    restarted.schedule();

    assert_eq!(
        restarted.status(),
        Ok(SchedulerView {
            paused: true,
            paused_projects: vec!["api".to_string()],
            queue: vec![QueuedTaskView {
                paused: true,
                ..queued(SLUG, 0)
            }],
            ..idle(3)
        })
    );
    assert_eq!(started(&agents), Vec::<String>::new());
}

#[test]
fn it_should_fail_to_pause_a_project_that_does_not_exist() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);

    let response = scheduler.pause(Some("api".to_string()));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotFound,
            "project 'api' not found; `factory projects` lists the projects the factory is set up for"
        ))
    );
    assert_eq!(scheduler.status(), Ok(idle(3)));
}

#[test]
fn it_should_start_nothing_once_it_is_stopped() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    let left = scheduler.stop(LONG);
    scheduler.schedule();
    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert_eq!(left, vec![]);
    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ServerStopping,
            "the factory server is stopping: it starts no agent"
        ))
    );
    assert_eq!(started(&agents), Vec::<String>::new());
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
}

#[test]
fn it_should_start_no_agent_until_the_usage_limit_resets() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 3), waiting("b-second", 2)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hits_the_usage_limit(Some(at(RESETS_AT))),
        asks_a_human(&tasks),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);

    let emptied = [(); 2].map(|()| {
        scheduler.schedule();
        scheduler.wait_idle(LONG)
    });

    assert_eq!(emptied, [true, true]);
    assert_eq!(started(&agents), vec!["a-first"]);
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            usage_limit_resets_at: Some(RESETS_AT.to_string()),
            claude_usage: None,
            queue: vec![queued("b-second", 2), queued("a-first", 0)],
            ..idle(1)
        })
    );
}

#[test]
fn it_should_report_the_claude_usage_an_agent_at_work_printed() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.64)],
        hold.then(asks_a_human(&tasks)),
    )]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    hold.wait_for(1);
    let status = scheduler.status();
    hold.release(1);

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        status,
        Ok(SchedulerView {
            running: vec![running(SLUG)],
            claude_usage: Some(usage(64)),
            ..idle(1)
        })
    );
}

#[test]
fn it_should_report_the_latest_claude_usage_of_a_log() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.42), &usage_event(0.43)],
        hold.then(asks_a_human(&tasks)),
    )]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    hold.wait_for(1);
    let status = scheduler.status();
    hold.release(1);

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        status.map(|status| status.claude_usage),
        Ok(Some(usage(43)))
    );
}

#[test]
fn it_should_report_the_claude_usage_printed_well_before_the_end_of_a_log() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let later = format!(r#"{{"type":"assistant","text":"{}"}}"#, "a".repeat(4096));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.64), &later],
        asks_a_human(&tasks),
    )]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    let status = scheduler.status();

    assert_eq!(
        status,
        Ok(SchedulerView {
            claude_usage: Some(usage(64)),
            ..idle(1)
        })
    );
}

#[test]
fn it_should_keep_the_claude_usage_after_the_session_ends() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.64)],
        asks_a_human(&tasks),
    )]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    let status = scheduler.status();

    assert_eq!(
        status,
        Ok(SchedulerView {
            claude_usage: Some(usage(64)),
            ..idle(1)
        })
    );
}

#[test]
fn it_should_keep_the_claude_usage_past_its_reset() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.64)],
        asks_a_human(&tasks),
    )]));
    let scheduler = Scheduler::new(
        api(&dir, agents, opened()),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(FixedClock::new(at("2026-12-04T19:31:00Z"))),
        1,
    )
    .unwrap();

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    let status = scheduler.status();

    assert_eq!(
        status,
        Ok(SchedulerView {
            claude_usage: Some(usage(64)),
            ..idle(1)
        })
    );
}

#[test]
fn it_should_report_a_window_at_its_limit() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let limited = usage_event(1.0).replace(
        r#""utilization":1,"resetsAt":1796412600,"status":"allowed""#,
        r#""utilization":1,"resetsAt":1796412600,"status":"rejected""#,
    );
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&limited],
        asks_a_human(&tasks),
    )]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    let status = scheduler.status();

    assert_eq!(
        status.map(|status| status.claude_usage.and_then(|usage| usage.five_hour)),
        Ok(Some(UsageWindowView {
            percent: 100,
            resets_at: RESETS_AT.to_string(),
            status: "rejected".to_string(),
        }))
    );
}

#[test]
fn it_should_keep_a_window_a_later_reading_lacks() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 2), waiting("b-second", 1)]);
    let only_five_hour = r#"{"type":"rate_limit_event","rate_limit_info":{"unifiedWindows":{"five_hour":{"utilization":0.7,"resetsAt":1796412600,"status":"allowed"}}},"written_at":"2026-12-06T15:00:00.000Z"}"#;
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        prints(&[&usage_event(0.64)], asks_a_human(&tasks)),
        prints(&[only_five_hour], asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    let status = scheduler.status();

    let usage = status.unwrap().claude_usage.unwrap();
    assert_eq!(
        (
            usage.as_of,
            usage.five_hour.map(|window| window.percent),
            usage.seven_day.map(|window| window.percent)
        ),
        (Some("2026-12-06T15:00:00Z".to_string()), Some(70), Some(45))
    );
}

#[test]
fn it_should_save_the_claude_usage_it_reads() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.64)],
        asks_a_human(&tasks),
    )]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    scheduler.status().unwrap();

    let saved = FileClaudeUsageRepository::new(dir.home()).find().unwrap();
    assert_eq!(saved.map(ClaudeUsageView::from), Some(usage(64)));
}

#[test]
fn it_should_report_the_saved_claude_usage_after_a_restart() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![prints(
        &[&usage_event(0.64)],
        asks_a_human(&tasks),
    )]));
    let first = scheduler_over(&dir, EventBus::new(), agents, 1);
    first.schedule();
    assert!(first.wait_idle(LONG));
    first.status().unwrap();

    let restarted = scheduler_over(
        &dir,
        EventBus::new(),
        Arc::new(InMemoryAgentRunner::with(vec![])),
        1,
    );

    assert_eq!(
        restarted.status().map(|status| status.claude_usage),
        Ok(Some(usage(64)))
    );
}

#[test]
fn it_should_report_no_claude_usage_if_the_saved_file_is_unreadable() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    std::fs::create_dir_all(dir.home()).unwrap();
    std::fs::write(dir.home().join("claude-usage.json"), "{not json").unwrap();

    let restarted = scheduler_over(
        &dir,
        EventBus::new(),
        Arc::new(InMemoryAgentRunner::with(vec![])),
        1,
    );

    assert_eq!(
        restarted.status().map(|status| status.claude_usage),
        Ok(None)
    );
}

#[test]
fn it_should_keep_the_last_claude_usage_if_a_log_says_none() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 2), waiting("b-second", 1)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        prints(&[&usage_event(0.64)], asks_a_human(&tasks)),
        prints(
            &[r#"{"type":"assistant"}"#],
            hold.then(asks_a_human(&tasks)),
        ),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();
    assert!(scheduler.wait_idle(LONG));
    scheduler.schedule();
    hold.wait_for(1);
    let status = scheduler.status();
    hold.release(1);

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        status.map(|status| status.claude_usage),
        Ok(Some(usage(64)))
    );
}

#[test]
fn it_should_stop_the_session_of_a_task_it_halts() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let host = AgentHost::default();
    let (starts, started_agent) = mpsc::channel();
    let (agents, stoppable) = stoppable(&host, vec![works_until_stopped(&host, starts)]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = Scheduler::new(
        api(&dir, stoppable, opened()),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        host.clone(),
        Arc::new(FixedClock::new(scheduler_now())),
        3,
    )
    .unwrap();
    scheduler.schedule();
    started_agent.recv_timeout(LONG).unwrap();

    let halt = scheduler.halt(&key(PROJECT, SLUG));
    let at_work = scheduler.session_log(&key(PROJECT, SLUG));
    let idle_again = scheduler.wait_idle(LONG);
    let status = scheduler.status();
    drop(halt);

    assert_eq!(at_work, None);
    assert!(idle_again);
    assert!(host.stops_session(&agents.sessions()[0].log));
    assert_eq!(
        status,
        Ok(SchedulerView {
            queue: vec![queued(SLUG, 0)],
            ..idle(3)
        })
    );
    assert_eq!(
        all(&mut heard),
        vec![
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::AgentStarted),
            event(SLUG, EventKind::AgentFinished),
            event(SLUG, EventKind::Changed),
        ]
    );
}

#[test]
fn it_should_leave_the_other_runs_alone_when_it_halts_one() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 2), waiting("b-second", 1)]);
    let host = AgentHost::default();
    let (starts, started_agent) = mpsc::channel();
    let hold = Hold::new();
    let scripts = by_task(vec![
        ("a-first", works_until_stopped(&host, starts)),
        ("b-second", hold.then(asks_a_human(&tasks))),
    ]);
    let (agents, stoppable) = stoppable(&host, scripts);
    let scheduler = Scheduler::new(
        api(&dir, stoppable, opened()),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        host.clone(),
        Arc::new(FixedClock::new(scheduler_now())),
        3,
    )
    .unwrap();
    scheduler.schedule();
    started_agent.recv_timeout(LONG).unwrap();
    hold.wait_for(1);

    let halt = scheduler.halt(&key(PROJECT, "a-first"));
    let other = scheduler.session_log(&key(PROJECT, "b-second"));
    hold.release(1);
    let idle_again = scheduler.wait_idle(LONG);
    drop(halt);

    assert!(other.is_some_and(|log| !host.stops_session(&log)));
    assert!(idle_again);
    let mut tried = started(&agents);
    tried.sort();
    assert_eq!(tried, vec!["a-first", "b-second"]);
    assert_eq!(
        blocked(&tasks),
        vec![
            ("a-first".to_string(), None),
            ("b-second".to_string(), Some("a question".to_string()))
        ]
    );
}

#[test]
fn it_should_start_no_further_agent_for_a_task_halted_while_getting_ready() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let preflight = Hold::new();
    let slow = Arc::new(SlowToCheck {
        agents: agents.clone(),
        checking: preflight.pause(),
    });
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, slow, 3);
    scheduler.schedule();
    preflight.wait_for(1);

    let halt = scheduler.halt(&key(PROJECT, SLUG));
    preflight.release(1);
    let idle_again = scheduler.wait_idle(LONG);
    drop(halt);

    assert!(idle_again);
    assert_eq!(started(&agents), Vec::<String>::new());
    assert_eq!(tasks.list().unwrap(), vec![waiting(SLUG, 0)]);
    assert_eq!(all(&mut heard), vec![]);
}

#[test]
fn it_should_start_no_run_for_a_halted_task() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 3);

    let halt = scheduler.halt(&key(PROJECT, SLUG));
    scheduler.schedule();
    let response = scheduler.run(&here(&dir), SLUG.to_string());
    let halted = scheduler.wait_idle(LONG).then(|| started(&agents));
    drop(halt);
    scheduler.schedule();

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::AlreadyRunning,
            "an agent is already running task 'add-due-dates'"
        ))
    );
    assert_eq!(halted, Some(vec![]));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_not_start_again_a_task_whose_cancel_was_refused() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let host = AgentHost::default();
    let (starts, started_agent) = mpsc::channel();
    let (agents, stoppable) = stoppable(&host, vec![works_until_stopped(&host, starts)]);
    let scheduler = Scheduler::new(
        api(&dir, stoppable, opened()),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        host.clone(),
        Arc::new(FixedClock::new(scheduler_now())),
        3,
    )
    .unwrap();
    scheduler.schedule();
    started_agent.recv_timeout(LONG).unwrap();

    let supervisor = SchedulerAgentSupervisor::default();
    supervisor.supervise(scheduler.clone());
    let slug = TaskSlug::new(SLUG).unwrap();
    supervisor.halt(PROJECT, &slug).unwrap();
    let stopped = supervisor.find_stopped_session(PROJECT, &slug).unwrap();
    let problem = format!(
        "the agent was stopped for a cancel that was refused: {}",
        work_would_be_lost().message
    );
    supervisor.record_problem(PROJECT, &slug, &problem).unwrap();
    supervisor.release(PROJECT, &slug).unwrap();
    assert!(scheduler.wait_idle(LONG));
    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
    assert_eq!(
        stopped,
        Some(SessionAtWork {
            log: agents.sessions()[0].log.clone()
        })
    );
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![QueuedTaskView {
                problem: Some(problem),
                ..queued(SLUG, 0)
            }],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_wait_fifteen_minutes_if_the_usage_limit_gives_no_reset_time() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![hits_the_usage_limit(None)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        scheduler
            .status()
            .map(|status| status.usage_limit_resets_at),
        Ok(Some("2026-12-04T18:45:00Z".to_string()))
    );
}

#[test]
fn it_should_wait_fifteen_minutes_if_the_usage_limit_resets_now() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![hits_the_usage_limit(Some(
        scheduler_now(),
    ))]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        scheduler
            .status()
            .map(|status| status.usage_limit_resets_at),
        Ok(Some("2026-12-04T18:45:00Z".to_string()))
    );
}

#[test]
fn it_should_keep_waiting_for_the_usage_limit_after_a_restart() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 3), waiting("b-second", 2)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hits_the_usage_limit(Some(at(RESETS_AT))),
        asks_a_human(&tasks),
    ]));
    let before = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);
    before.schedule();
    assert!(before.wait_idle(LONG));
    drop(before);

    let restarted = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);
    restarted.schedule();

    assert!(restarted.wait_idle(LONG));
    assert_eq!(
        restarted
            .status()
            .map(|status| status.usage_limit_resets_at),
        Ok(Some(RESETS_AT.to_string()))
    );
    assert_eq!(started(&agents), vec!["a-first"]);
}

#[test]
fn it_should_start_agents_again_once_the_usage_limit_resets() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    save_usage_limit_wait(&dir, "2026-12-04T18:00:00Z");
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);

    let reset = scheduler
        .status()
        .map(|status| status.usage_limit_resets_at);
    scheduler.schedule();

    assert_eq!(reset, Ok(None));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_start_agents_again_at_the_moment_the_usage_limit_resets() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    save_usage_limit_wait(&dir, "2026-12-04T18:30:00Z");
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);

    let reset = scheduler
        .status()
        .map(|status| status.usage_limit_resets_at);
    scheduler.schedule();

    assert_eq!(reset, Ok(None));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_keep_waiting_if_the_usage_limit_wait_cannot_be_saved() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 3), waiting("b-second", 2)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hits_the_usage_limit(Some(at(RESETS_AT))),
        asks_a_human(&tasks),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);
    std::fs::create_dir_all(dir.home().join("scheduler.json")).unwrap();

    let emptied = [(); 2].map(|()| {
        scheduler.schedule();
        scheduler.wait_idle(LONG)
    });

    assert_eq!(emptied, [true, true]);
    assert_eq!(
        scheduler
            .status()
            .map(|status| status.usage_limit_resets_at),
        Ok(Some(RESETS_AT.to_string()))
    );
    assert_eq!(started(&agents), vec!["a-first"]);
}

#[test]
fn it_should_run_a_task_by_name_while_waiting_for_the_usage_limit() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    save_usage_limit_wait(&dir, RESETS_AT);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);

    let response = scheduler.run(&here(&dir), SLUG.to_string());
    hold.wait_for(1);
    hold.release(1);

    assert_eq!(
        response.map(|task| (task.slug, task.agent_running)),
        Ok((SLUG.to_string(), true))
    );
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
}

#[test]
fn it_should_stop_waiting_for_the_usage_limit_on_resume() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting(SLUG, 0)]);
    save_usage_limit_wait(&dir, RESETS_AT);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);

    let resumed = scheduler
        .resume(None)
        .map(|status| status.usage_limit_resets_at);

    assert_eq!(resumed, Ok(None));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec![SLUG]);
    assert_eq!(
        std::fs::read_to_string(dir.home().join("scheduler.json")).unwrap(),
        "{\n  \"paused\": false,\n  \"paused_projects\": []\n}\n"
    );
}

#[test]
fn it_should_not_start_the_next_phase_while_waiting_for_the_usage_limit() {
    let dir = TestFactoryDir::new();
    let tasks = project(
        &dir,
        &[
            in_worktree(SLUG, Phase::Building, 3),
            waiting("b-planning", 2),
        ],
    );
    let limited = Hold::new();
    let pause = Arc::new(limited.pause());
    let both_started = Arc::new(std::sync::Barrier::new(2));
    // Whichever session gets which script, both start, then `b-planning`'s
    // hits the limit while the building task's waits for the test, then
    // reports done; its gate passes.
    let by_task = || -> AgentScript {
        let (tasks, pause, both_started) = (tasks.clone(), pause.clone(), both_started.clone());
        Box::new(move |session| {
            both_started.wait();
            if session.slug.to_string() != SLUG {
                return AgentExit::UsageLimited(Some(at(RESETS_AT)));
            }
            pause();
            report(&tasks, &session.slug, Outcome::Done, None);
            AgentExit::Completed
        })
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![by_task(), by_task()]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 2);

    scheduler.schedule();
    limited.wait_for(1);
    let b_limited = waits_for_the_usage_limit(&scheduler);
    limited.release(1);

    assert!(b_limited);
    assert!(scheduler.wait_idle(LONG));
    let mut tried = started(&agents);
    tried.sort();
    assert_eq!(tried, vec![SLUG, "b-planning"]);
    assert_eq!(phases(&tasks), vec![Phase::Verification, Phase::Planning]);
    assert_eq!(
        scheduler.status().map(|status| status
            .queue
            .into_iter()
            .map(|queued| queued.task)
            .collect()),
        Ok(vec![SLUG.to_string(), "b-planning".to_string()])
    );
}

#[test]
fn it_should_find_no_stopped_session_if_a_halt_stopped_nothing() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting(SLUG, 0)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 0);
    let supervisor = SchedulerAgentSupervisor::default();
    supervisor.supervise(scheduler.clone());
    let slug = TaskSlug::new(SLUG).unwrap();

    supervisor.halt(PROJECT, &slug).unwrap();
    let stopped = supervisor.find_stopped_session(PROJECT, &slug);
    supervisor.release(PROJECT, &slug).unwrap();

    assert_eq!(stopped.unwrap(), None);
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![queued(SLUG, 0)],
            ..idle(0)
        })
    );
}

#[test]
fn it_should_move_a_task_to_a_place_in_the_queue() {
    let dir = TestFactoryDir::new();
    project(&dir, &three_waiting());
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 3);

    let moved = scheduler.move_in_queue(key(PROJECT, "c-third"), 1);

    assert_eq!(
        moved,
        Ok(SchedulerView {
            queue: vec![
                queued("a-first", 3),
                queued("c-third", 1),
                queued("b-second", 2)
            ],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_start_the_task_moved_first() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &three_waiting());
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents.clone(), 1);
    scheduler.move_in_queue(key(PROJECT, "c-third"), 0).unwrap();

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(started(&agents), vec!["c-third"]);
}

#[test]
fn it_should_put_a_task_moved_past_the_end_last() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting("a-first", 3), waiting("b-second", 2)]);
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 3);

    let moved = scheduler.move_in_queue(key(PROJECT, "a-first"), 9);

    assert_eq!(
        moved,
        Ok(SchedulerView {
            queue: vec![queued("b-second", 2), queued("a-first", 3)],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_move_a_paused_task() {
    let dir = TestFactoryDir::new();
    project(&dir, &three_waiting());
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 3);
    scheduler.pause(None).unwrap();

    let moved = scheduler.move_in_queue(key(PROJECT, "c-third"), 0);

    let paused = |queued: QueuedTaskView| QueuedTaskView {
        paused: true,
        ..queued
    };
    assert_eq!(
        moved,
        Ok(SchedulerView {
            paused: true,
            queue: vec![
                paused(queued("c-third", 1)),
                paused(queued("a-first", 3)),
                paused(queued("b-second", 2))
            ],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_put_tasks_that_join_later_after_the_moved_ones() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &three_waiting());
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 3);
    scheduler.move_in_queue(key(PROJECT, "c-third"), 0).unwrap();

    tasks.save(&waiting("d-old", 9)).unwrap();

    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("c-third", 1),
                queued("a-first", 3),
                queued("b-second", 2),
                queued("d-old", 9)
            ],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_announce_a_move_in_the_queue() {
    let dir = TestFactoryDir::new();
    project(&dir, &three_waiting());
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = scheduler_over(&dir, events, no_agents(), 3);

    scheduler.move_in_queue(key(PROJECT, "c-third"), 1).unwrap();

    assert_eq!(all(&mut heard), vec![event("c-third", EventKind::Changed)]);
}

#[test]
fn it_should_keep_the_queue_order_after_a_restart() {
    let dir = TestFactoryDir::new();
    project(&dir, &three_waiting());
    let before = scheduler_over(&dir, EventBus::new(), no_agents(), 3);
    before.move_in_queue(key(PROJECT, "c-third"), 0).unwrap();
    drop(before);

    let restarted = scheduler_over(&dir, EventBus::new(), no_agents(), 3);

    assert_eq!(
        restarted.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("c-third", 1),
                queued("a-first", 3),
                queued("b-second", 2)
            ],
            ..idle(3)
        })
    );
}

#[test]
fn it_should_forget_the_place_of_a_task_once_it_starts() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting("a-first", 3), nowhere("b-second", 2)]);
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 1);
    scheduler
        .move_in_queue(key(PROJECT, "b-second"), 0)
        .unwrap();

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("a-first", 3),
                with_no_worktree(queued("b-second", 2))
            ],
            ..idle(1)
        })
    );
}

#[test]
fn it_should_keep_the_places_of_the_other_tasks_once_one_starts() {
    let dir = TestFactoryDir::new();
    project(
        &dir,
        &[
            waiting("a-first", 3),
            nowhere("b-second", 2),
            waiting("c-third", 1),
        ],
    );
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 1);
    scheduler
        .move_in_queue(key(PROJECT, "b-second"), 0)
        .unwrap();

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("a-first", 3),
                queued("c-third", 1),
                with_no_worktree(queued("b-second", 2))
            ],
            ..idle(1)
        })
    );
}

#[test]
fn it_should_forget_the_place_of_a_task_run_by_name() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting("a-first", 3), nowhere("b-second", 2)]);
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 1);
    scheduler
        .move_in_queue(key(PROJECT, "b-second"), 0)
        .unwrap();

    let response = scheduler.run(&here(&dir), "b-second".to_string());

    assert_eq!(response.map(|task| task.slug), Ok("b-second".to_string()));
    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("a-first", 3),
                with_no_worktree(queued("b-second", 2))
            ],
            ..idle(1)
        })
    );
}

#[test]
fn it_should_forget_the_place_of_a_task_that_no_longer_waits_on_an_agent() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &three_waiting());
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 3);
    scheduler.move_in_queue(key(PROJECT, "c-third"), 0).unwrap();
    let asked = Task {
        blocked: Some("a question".to_string()),
        ..waiting("c-third", 1)
    };
    tasks.save(&asked).unwrap();

    scheduler.status().unwrap();

    assert_eq!(
        std::fs::read_to_string(dir.home().join("scheduler.json")).unwrap(),
        "{\n  \"paused\": false,\n  \"paused_projects\": [],\n  \"queue_order\": [\n    \
         {\n      \"project\": \"repository\",\n      \"task\": \"a-first\"\n    },\n    \
         {\n      \"project\": \"repository\",\n      \"task\": \"b-second\"\n    }\n  ]\n}\n"
    );
}

#[test]
fn it_should_forget_the_place_of_a_started_task_even_if_it_cannot_be_saved() {
    let dir = TestFactoryDir::new();
    project(&dir, &[waiting("a-first", 3), nowhere("b-second", 2)]);
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 1);
    scheduler
        .move_in_queue(key(PROJECT, "b-second"), 0)
        .unwrap();
    std::fs::remove_file(dir.home().join("scheduler.json")).unwrap();
    std::fs::create_dir_all(dir.home().join("scheduler.json")).unwrap();

    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("a-first", 3),
                with_no_worktree(queued("b-second", 2))
            ],
            ..idle(1)
        })
    );
}

#[test]
fn it_should_fail_to_move_a_task_that_is_not_in_the_queue() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[waiting("a-first", 3), waiting("b-second", 2)]);
    let hold = Hold::new();
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        hold.then(asks_a_human(&tasks)),
    ]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 1);
    scheduler.schedule();
    hold.wait_for(1);

    let response = scheduler.move_in_queue(key(PROJECT, "a-first"), 1);
    let after = scheduler.status();
    hold.release(1);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'a-first' of 'repository' is not in the queue"
        ))
    );
    assert_eq!(
        after,
        Ok(SchedulerView {
            running: vec![running("a-first")],
            queue: vec![queued("b-second", 2)],
            ..idle(1)
        })
    );
    assert!(scheduler.wait_idle(LONG));
}

#[test]
fn it_should_fail_to_move_a_task_if_the_order_cannot_be_saved() {
    let dir = TestFactoryDir::new();
    project(&dir, &three_waiting());
    let scheduler = scheduler_over(&dir, EventBus::new(), no_agents(), 3);
    std::fs::create_dir_all(dir.home().join("scheduler.json")).unwrap();

    let response = scheduler
        .move_in_queue(key(PROJECT, "c-third"), 0)
        .map_err(|error| error.code);

    assert_eq!(response, Err(ErrorCode::Internal));
    assert_eq!(
        scheduler.status(),
        Ok(SchedulerView {
            queue: vec![
                queued("a-first", 3),
                queued("b-second", 2),
                queued("c-third", 1)
            ],
            ..idle(3)
        })
    );
}

#[tokio::test]
async fn it_should_make_a_pass_only_once_one_is_asked_for() {
    let dir = TestFactoryDir::new();
    project(&dir, &[]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let scheduler = scheduler_over(&dir, EventBus::new(), agents, 3);
    let woken = |limit| tokio::time::timeout(limit, scheduler.woken());

    let unasked = woken(Duration::from_millis(50)).await.is_ok();
    scheduler.wake();
    let asked = woken(LONG).await.is_ok();

    assert_eq!((unasked, asked), (false, true));
}

#[test]
fn it_should_watch_a_task_in_review_when_its_watch_is_due() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[reviewing()]);
    let reviews = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ci_running(),
    ));
    let clock = Arc::new(MovingClock::new(scheduler_now()));
    let scheduler = Scheduler::new(
        api(&dir, no_agents(), reviews.clone()),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        clock.clone(),
        3,
    )
    .unwrap();
    scheduler.watch_pull_requests();
    reviews.change_review(&slug(), commented());
    clock.advance(Ago::seconds(61));

    scheduler.watch_pull_requests();

    assert_eq!(phases(&tasks), vec![Phase::Revise]);
}

#[test]
fn it_should_not_watch_a_task_watched_less_than_poll_secs_ago() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[reviewing()]);
    let reviews = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ci_running(),
    ));
    let clock = Arc::new(MovingClock::new(scheduler_now()));
    let scheduler = Scheduler::new(
        api(&dir, no_agents(), reviews.clone()),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        clock.clone(),
        3,
    )
    .unwrap();
    scheduler.watch_pull_requests();
    reviews.change_review(&slug(), commented());
    clock.advance(Ago::seconds(10));

    scheduler.watch_pull_requests();

    assert_eq!(phases(&tasks), vec![Phase::Review]);
}

#[test]
fn it_should_start_a_revise_agent_after_a_watch_sends_a_task_to_revise() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[reviewing()]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = Scheduler::new(
        api(
            &dir,
            agents.clone(),
            Arc::new(FakePullRequestRepository::with_review(&slug(), commented())),
        ),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    scheduler.watch_pull_requests();
    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        (started(&agents), phases(&tasks)),
        (vec![SLUG.to_string()], vec![Phase::Revise])
    );
    assert_eq!(
        all(&mut heard),
        vec![
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::AgentStarted),
            event(SLUG, EventKind::AgentFinished),
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::WaitsOnHuman),
        ]
    );
}

#[test]
fn it_should_record_a_failed_watch_as_the_task_s_problem() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[reviewing()]);
    let scheduler = Scheduler::new(
        api(
            &dir,
            no_agents(),
            Arc::new(
                FakePullRequestRepository::with_review(&slug(), commented())
                    .failing_lookup("gh: could not resolve host"),
            ),
        ),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    scheduler.watch_pull_requests();
    scheduler.schedule();

    let shown = (scheduler.inner.api)
        .query(&here(&dir), Query::Status { task: SLUG.into() })
        .map(|reply| scheduler.with_problems(PROJECT, reply))
        .and_then(TaskView::try_from)
        .map(|task| (task.phase, task.problem));
    assert_eq!(
        (shown, phases(&tasks)),
        (
            Ok((
                "review".to_string(),
                Some("gh: could not resolve host".to_string())
            )),
            vec![Phase::Review]
        )
    );
}

#[test]
fn it_should_watch_pull_requests_while_paused() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[reviewing()]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
    let scheduler = Scheduler::new(
        api(
            &dir,
            agents.clone(),
            Arc::new(FakePullRequestRepository::with_review(&slug(), commented())),
        ),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();
    scheduler.pause(None).unwrap();

    scheduler.watch_pull_requests();
    scheduler.schedule();

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        (started(&agents), phases(&tasks)),
        (Vec::<String>::new(), vec![Phase::Revise])
    );
}

#[test]
fn it_should_say_nothing_of_a_watch_that_changes_nothing() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[watched_while_ci_runs()]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = Scheduler::new(
        api(
            &dir,
            no_agents(),
            Arc::new(FakePullRequestRepository::with_review(
                &slug(),
                ci_running(),
            )),
        ),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    scheduler.watch_pull_requests();

    assert_eq!(
        (phases(&tasks), all(&mut heard)),
        (vec![Phase::Review], vec![])
    );
}

#[test]
fn it_should_say_a_watch_that_only_changes_the_pull_request_status() {
    let dir = TestFactoryDir::new();
    let tasks = project(&dir, &[watched_while_ci_runs()]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = Scheduler::new(
        api(
            &dir,
            no_agents(),
            Arc::new(FakePullRequestRepository::with_review(
                &slug(),
                PullRequestReview {
                    check_runs: vec![CiCheck {
                        name: "lint".to_string(),
                        result: CheckResult::Passed,
                    }],
                    ..ci_running()
                },
            )),
        ),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    scheduler.watch_pull_requests();

    assert_eq!(
        (phases(&tasks), all(&mut heard)),
        (
            vec![Phase::Review],
            vec![Event {
                project: "repository".to_string(),
                task: Some("add-due-dates".to_string()),
                kind: EventKind::Changed
            }]
        )
    );
}

#[test]
fn it_should_say_a_watch_that_only_leaves_the_task_waiting_for_approval() {
    let dir = TestFactoryDir::new();
    let human = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![],
            set_by_person: true,
            basis: RouteBasis {
                head: REVIEW_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }),
        waiting_for: Some(ReviewWait::Checks),
        ..reviewing()
    };
    project(&dir, &[human]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = Scheduler::new(
        api(
            &dir,
            no_agents(),
            Arc::new(FakePullRequestRepository::with_review(
                &slug(),
                some_review(),
            )),
        ),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    scheduler.watch_pull_requests();

    assert_eq!(
        all(&mut heard),
        vec![
            event(SLUG, EventKind::Changed),
            event(SLUG, EventKind::WaitsOnHuman),
        ]
    );
}

#[tokio::test]
async fn it_should_not_ask_for_a_pass_after_a_watch_that_leaves_the_task_to_a_person() {
    let dir = TestFactoryDir::new();
    let human = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![],
            set_by_person: true,
            basis: RouteBasis {
                head: REVIEW_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }),
        waiting_for: Some(ReviewWait::Checks),
        ..reviewing()
    };
    project(&dir, &[human]);
    let scheduler = Scheduler::new(
        api(
            &dir,
            no_agents(),
            Arc::new(FakePullRequestRepository::with_review(
                &slug(),
                some_review(),
            )),
        ),
        EventBus::new(),
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    scheduler.watch_pull_requests();

    let woken = tokio::time::timeout(Duration::from_millis(50), scheduler.woken()).await;
    assert!(woken.is_err());
}

#[test]
fn it_should_say_a_run_whose_watch_leaves_the_task_waiting_on_a_human() {
    let dir = TestFactoryDir::new();
    let human = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![],
            set_by_person: true,
            basis: RouteBasis {
                head: REVIEW_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }),
        ..reviewing()
    };
    project(&dir, &[human]);
    let events = EventBus::new();
    let mut heard = events.subscribe();
    let scheduler = Scheduler::new(
        api(
            &dir,
            no_agents(),
            Arc::new(FakePullRequestRepository::with_review(
                &slug(),
                some_review(),
            )),
        ),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(MovingClock::new(scheduler_now())),
        3,
    )
    .unwrap();

    let response = scheduler.run(&here(&dir), SLUG.to_string());

    assert!(scheduler.wait_idle(LONG));
    assert_eq!(
        (response.map(|task| task.slug), all_of(&mut heard, 2)),
        (
            Ok(SLUG.to_string()),
            vec![
                event(SLUG, EventKind::WaitsOnHuman),
                event(SLUG, EventKind::Changed),
            ]
        )
    );
}

/// The scheduler of the factory in `dir`, over whatever runs its agents,
/// which the default host starts, on a fixed clock. The work of the task
/// every test uses is committed and its pull request is open, so its gates
/// pass.
fn scheduler_over(
    dir: &TestFactoryDir,
    events: EventBus,
    agents: Arc<dyn AgentRunner>,
    max_agents: usize,
) -> Scheduler {
    Scheduler::new(
        api(dir, agents, opened()),
        events,
        Arc::new(FilePauseRepository::new(dir.home())),
        Arc::new(FileClaudeUsageRepository::new(dir.home())),
        AgentHost::default(),
        Arc::new(FixedClock::new(scheduler_now())),
        max_agents,
    )
    .unwrap()
}

/// The task every test uses, in review on an auto route decided on the
/// head of its pull request.
fn reviewing() -> Task {
    Task {
        pull_request_url: Some("https://example.test/pr/1".to_string()),
        route: Some(Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: true,
            basis: RouteBasis {
                head: REVIEW_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }),
        ..in_worktree(SLUG, Phase::Review, 0)
    }
}

/// The task in review as a watch of `ci_running` leaves it.
fn watched_while_ci_runs() -> Task {
    Task {
        pull_request_status: Some(PullRequestStatus::of(&ci_running())),
        ..reviewing()
    }
}

/// Its pull request while CI runs.
fn ci_running() -> PullRequestReview {
    PullRequestReview {
        checks: ChecksState::Pending,
        ..some_review()
    }
}

/// Its pull request with a comment of alice waiting for an outcome.
fn commented() -> PullRequestReview {
    PullRequestReview {
        comments: vec![ReviewComment {
            id: CommentId::new("r12").unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: now(),
            from_factory: false,
            round: None,
            outcome: None,
        }],
        ..some_review()
    }
}

/// The scheduler's time: an hour before the usage limit of the tests resets.
fn scheduler_now() -> DateTime<Utc> {
    at("2026-12-04T18:30:00Z")
}

/// A `scheduler.json` that says nothing is paused and the usage limit holds
/// until `resets_at`, as a server that stopped meanwhile left it.
fn save_usage_limit_wait(dir: &TestFactoryDir, resets_at: &str) {
    std::fs::create_dir_all(dir.home()).unwrap();
    std::fs::write(
        dir.home().join("scheduler.json"),
        format!(
            "{{\"paused\": false, \"paused_projects\": [], \"usage_limit_resets_at\": \"{resets_at}\"}}\n"
        ),
    )
    .unwrap();
}

/// `a-first`, `b-second` and `c-third`, waiting on an agent in this order.
fn three_waiting() -> [Task; 3] {
    [
        waiting("a-first", 3),
        waiting("b-second", 2),
        waiting("c-third", 1),
    ]
}

/// A task waiting on an agent whose run fails to start: it has no worktree.
fn nowhere(slug: &str, ago: i64) -> Task {
    Task {
        worktree_path: None,
        ..waiting(slug, ago)
    }
}

/// The entry of a task whose run failed to start for want of a worktree.
fn with_no_worktree(queued: QueuedTaskView) -> QueuedTaskView {
    QueuedTaskView {
        problem: Some(format!("task '{}' has no worktree to work in", queued.task)),
        ..queued
    }
}

fn no_agents() -> Arc<InMemoryAgentRunner> {
    Arc::new(InMemoryAgentRunner::with(vec![]))
}

/// Waits until the scheduler waits for the usage limit; `false` if it does
/// not within `LONG`.
fn waits_for_the_usage_limit(scheduler: &Scheduler) -> bool {
    let asked = std::time::Instant::now();
    while asked.elapsed() < LONG {
        if scheduler
            .status()
            .is_ok_and(|status| status.usage_limit_resets_at.is_some())
        {
            return true;
        }
        std::thread::yield_now();
    }
    false
}

/// An agent that writes `lines` to its session's log, then does what
/// `then` does.
fn prints(lines: &[&str], then: AgentScript) -> AgentScript {
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    Box::new(move |session| {
        std::fs::create_dir_all(session.log.parent().unwrap()).unwrap();
        let mut log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&session.log)
            .unwrap();
        std::io::Write::write_all(&mut log, text.as_bytes()).unwrap();
        then(session)
    })
}

/// The line Claude prints when its five-hour usage is `utilization`, which
/// resets at `RESETS_AT`, and its weekly usage 45%.
fn usage_event(utilization: f64) -> String {
    format!(
        r#"{{"type":"rate_limit_event","rate_limit_info":{{"status":"allowed","resetsAt":1796412600,"unifiedWindows":{{"five_hour":{{"utilization":{utilization},"resetsAt":1796412600,"status":"allowed"}},"seven_day":{{"utilization":0.45,"resetsAt":1796850000,"status":"allowed"}}}}}},"written_at":"2026-12-06T13:56:44.015Z"}}"#
    )
}

/// The usage at `percent`, which resets at `RESETS_AT`.
fn usage(percent: u32) -> ClaudeUsageView {
    ClaudeUsageView {
        as_of: Some("2026-12-06T13:56:44Z".to_string()),
        five_hour: Some(UsageWindowView {
            percent,
            resets_at: RESETS_AT.to_string(),
            status: "allowed".to_string(),
        }),
        seven_day: Some(UsageWindowView {
            percent: 45,
            resets_at: "2026-12-09T21:00:00Z".to_string(),
            status: "allowed".to_string(),
        }),
    }
}

/// An agent whose session hits Claude's usage limit, which resets then.
fn hits_the_usage_limit(resets_at: Option<DateTime<Utc>>) -> AgentScript {
    Box::new(move |_| AgentExit::UsageLimited(resets_at))
}

fn at(time: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(time)
        .unwrap()
        .with_timezone(&Utc)
}

/// Agents that run `scripts` and fail as the real runner does once `host`
/// stops their session.
fn stoppable(
    host: &AgentHost,
    scripts: Vec<AgentScript>,
) -> (Arc<InMemoryAgentRunner>, Arc<StoppableAgents>) {
    let agents = Arc::new(InMemoryAgentRunner::with(scripts));
    let stoppable = Arc::new(StoppableAgents {
        agents: agents.clone(),
        host: host.clone(),
    });
    (agents, stoppable)
}

/// The script of the task each session is for: every session takes its
/// task's.
fn by_task(scripts: Vec<(&str, AgentScript)>) -> Vec<AgentScript> {
    let count = scripts.len();
    let scripts: Arc<Mutex<Vec<(String, AgentScript)>>> = Arc::new(Mutex::new(
        (scripts.into_iter())
            .map(|(task, script)| (task.to_string(), script))
            .collect(),
    ));
    (0..count)
        .map(|_| {
            let scripts = scripts.clone();
            let script: AgentScript = Box::new(move |session| {
                let mine = {
                    let mut scripts = scripts.lock().unwrap();
                    let at = (scripts.iter())
                        .position(|(task, _)| *task == session.slug.to_string())
                        .unwrap();
                    scripts.remove(at).1
                };
                mine(session)
            });
            script
        })
        .collect()
}

fn work_would_be_lost() -> ApiError {
    ApiError::new(
        ErrorCode::WorkWouldBeLost,
        "the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force",
    )
}

/// The pull request of the task every test uses, open.
fn opened() -> Arc<FakePullRequestRepository> {
    let opened = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: String::new(),
    };
    Arc::new(FakePullRequestRepository::with(&slug(), opened))
}

fn api(
    dir: &TestFactoryDir,
    agents: Arc<dyn AgentRunner>,
    pull_requests: Arc<FakePullRequestRepository>,
) -> Api {
    let ports = Ports {
        agents,
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        pull_requests,
        ..Ports::fake(clock(), dir.playbooks_dir())
    };
    Api::over(Arc::new(TestWiring::new(
        dir.home(),
        dir.paths().root(),
        ports,
    )))
}

/// Agents whose command is missing at one check only: the `gone_at`th,
/// counted from 1.
struct GoneAtCheck {
    agents: Arc<InMemoryAgentRunner>,
    checks: AtomicUsize,
    gone_at: usize,
}

impl AgentRunner for GoneAtCheck {
    fn check(&self) -> anyhow::Result<()> {
        let check = self.checks.fetch_add(1, Ordering::SeqCst) + 1;
        if check == self.gone_at {
            anyhow::bail!("the agent's command `claude` was not found");
        }
        self.agents.check()
    }

    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        self.agents.run(session)
    }

    fn finds_worktree(&self, session: &AgentSession) -> bool {
        self.agents.finds_worktree(session)
    }
}

/// A project named `yarrtube`, set up by `init` and no further: it
/// declares no playbook, so it is not ready. With these tasks.
fn not_ready_project(dir: &TestFactoryDir, tasks: &[Task]) -> FileTaskRepository {
    initialise_project(&dir.home(), NOT_READY, "/code/yarrtube");
    let repository = FileTaskRepository::new(FactoryPaths::at(
        "/code/yarrtube",
        dir.home().join(NOT_READY),
    ));
    tasks.iter().for_each(|task| repository.save(task).unwrap());
    repository
}

/// Every project's board, with only `yarrtube`'s, which has these tasks.
fn board_of_not_ready(tasks: Vec<TaskView>) -> ProjectBoardListView {
    ProjectBoardListView {
        projects: vec![ProjectBoardView {
            name: NOT_READY.to_string(),
            repository: "/code/yarrtube".to_string(),
            readiness: without_playbooks(),
            tasks,
            error: None,
        }],
        waiting_only: false,
    }
}

/// Declares a playbook for every phase in the config of `project`, whose
/// files `project()` wrote.
fn declare_playbooks(dir: &TestFactoryDir, project: &str) {
    let paths = FactoryPaths::at("/code/yarrtube", dir.home().join(project));
    let configs = TomlConfigRepository::new(paths);
    let config = configs.find().unwrap().unwrap();
    configs.save(&with_playbooks(config)).unwrap();
}

/// A caller that works in the repository of `dir`.
fn here(dir: &TestFactoryDir) -> ProjectSelector {
    ProjectSelector::directory(dir.paths().root())
}

/// Every task with why it waits on a human, if it does for an answer.
fn blocked(tasks: &FileTaskRepository) -> Vec<(String, Option<String>)> {
    tasks
        .list()
        .unwrap()
        .into_iter()
        .map(|task| (task.slug.to_string(), task.blocked))
        .collect()
}

fn phases(tasks: &FileTaskRepository) -> Vec<Phase> {
    tasks
        .list()
        .unwrap()
        .into_iter()
        .map(|task| task.phase)
        .collect()
}

/// A scheduler that is not paused, with nothing at work and nothing
/// waiting.
fn idle(max_agents: usize) -> SchedulerView {
    SchedulerView {
        max_agents,
        paused: false,
        paused_projects: vec![],
        usage_limit_resets_at: None,
        claude_usage: None,
        running: vec![],
        queue: vec![],
    }
}

/// A task whose agent is at work in planning.
fn running(task: &str) -> RunningTaskView {
    RunningTaskView {
        project: PROJECT.to_string(),
        task: task.to_string(),
        log: Some(PLANNING_LOG.to_string()),
    }
}

fn queued(task: &str, ago: i64) -> QueuedTaskView {
    QueuedTaskView {
        project: PROJECT.to_string(),
        task: task.to_string(),
        waiting_since: (now() - Ago::seconds(ago)).to_rfc3339(),
        paused: false,
        problem: None,
    }
}

fn event(task: &str, kind: EventKind) -> Event {
    Event {
        project: PROJECT.to_string(),
        task: Some(task.to_string()),
        kind,
    }
}

/// Every event published so far.
/// The first `count` events `heard` gets, waiting for them: a run says it
/// ended after it gave its place back.
fn all_of(heard: &mut broadcast::Receiver<Event>, count: usize) -> Vec<Event> {
    let deadline = std::time::Instant::now() + LONG;
    let mut events = Vec::new();
    while events.len() < count && std::time::Instant::now() < deadline {
        match heard.try_recv() {
            Ok(event) => events.push(event),
            Err(_) => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    events
}

fn all(heard: &mut broadcast::Receiver<Event>) -> Vec<Event> {
    std::iter::from_fn(|| heard.try_recv().ok()).collect()
}
