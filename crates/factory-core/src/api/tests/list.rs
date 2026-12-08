use std::path::Path;

use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_summary::TaskSummary;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
use crate::test_support::{
    config_repository, idle, initialise_project, now, slug, some_config, some_task, task_in,
    task_repository, without_playbooks,
};
use crate::views::phase_clock_view::PhaseClockView;
use crate::views::plan_progress_view::PlanProgressView;
use crate::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use crate::views::task_view::{TaskListView, TaskView};

use super::support::*;

#[test]
fn it_should_list_the_tasks_of_the_project() {
    let dir = TestFactoryDir::new();
    let blocked = Task {
        blocked: Some("which format?".to_string()),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&blocked));

    let all = api(&dir).query(&here(&dir), Query::List { waiting: false });
    let waiting = api(&dir).query(&here(&dir), Query::List { waiting: true });

    assert_eq!(
        (all, waiting),
        (
            Ok(Reply::Tasks(TaskListView::all(vec![idle(blocked.clone())]))),
            Ok(Reply::Tasks(TaskListView::waiting(vec![idle(blocked)])))
        )
    );
}

#[test]
fn it_should_list_the_tasks_of_every_project() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    save(home.path(), "todo-cli", &[some_task()]);

    let response =
        outside(home.path()).query(&nowhere(home.path()), Query::ListAll { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Board(ProjectBoardListView {
            projects: vec![ProjectBoardView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
                tasks: vec![TaskView::from(some_task())],
                error: None,
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_list_every_project_with_its_readiness() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response =
        outside(home.path()).query(&nowhere(home.path()), Query::ListAll { waiting: false });

    assert_eq!(
        response.as_ref().map(ToString::to_string),
        Ok(format!(
            "todo-cli  (/code/todo-cli)\n\
             not ready: {}\n\
             no tasks; add one with `factory add \"<description>\"`\n",
            without_playbooks().missing.join("; ")
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Board(ProjectBoardListView {
            projects: vec![ProjectBoardView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
                tasks: vec![],
                error: None,
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_fail_to_list_every_project_if_a_project_is_named() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(
        &nowhere(home.path()).named("todo-cli"),
        Query::ListAll { waiting: false },
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "--all lists every project; it cannot be combined with --project"
        ))
    );
}

#[test]
fn it_should_give_the_start_of_the_session_at_work() {
    let dir = TestFactoryDir::new();
    let working = Task {
        history: [
            some_task().history,
            vec![agent_started_at(60), agent_started_at(3600)],
        ]
        .concat(),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&working));
    let _running = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![TaskSummary {
            agent_running: true,
            agent_started_at: Some(now() + chrono::Duration::seconds(3600)),
            ..idle(working)
        }])))
    );
}

#[test]
fn it_should_give_no_start_when_no_agent_runs() {
    let dir = TestFactoryDir::new();
    let worked_on = Task {
        history: [some_task().history, vec![agent_started_at(60)]].concat(),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&worked_on));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![idle(worked_on)])))
    );
}

#[test]
fn it_should_give_the_time_in_the_phase_of_a_task_at_work() {
    let dir = TestFactoryDir::new();
    let working = Task {
        history: [
            some_task().history,
            vec![
                happened_at(60, "started", Phase::Backlog, Phase::Planning),
                happened_at(120, "agent started", Phase::Planning, Phase::Planning),
            ],
        ]
        .concat(),
        ..task_in(Phase::Planning)
    };
    task_repository(&dir, std::slice::from_ref(&working));
    let _running = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView {
            tasks: vec![TaskView {
                phase_clock: Some(PhaseClockView {
                    seconds: 0,
                    since: Some("2026-01-01T00:01:00+00:00".to_string()),
                }),
                ..TaskView::from(TaskSummary {
                    agent_running: true,
                    agent_started_at: Some(now() + chrono::Duration::seconds(120)),
                    ..idle(working)
                })
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_count_only_the_current_phase() {
    let dir = TestFactoryDir::new();
    let approved = Task {
        history: [
            some_task().history,
            vec![
                happened_at(0, "started", Phase::Backlog, Phase::Planning),
                happened_at(3600, "done", Phase::Planning, Phase::ReadyToBuild),
                happened_at(7200, "approved", Phase::ReadyToBuild, Phase::Building),
            ],
        ]
        .concat(),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&approved));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(0, Some("2026-01-01T02:00:00+00:00"))),
            ..TaskView::from(approved)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_while_the_task_waits_on_a_human() {
    let dir = TestFactoryDir::new();
    let waiting = waiting_on_a_human();
    task_repository(&dir, std::slice::from_ref(&waiting));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(600, None)),
            ..TaskView::from(waiting)
        })
    );
}

#[test]
fn it_should_start_the_phase_clock_again_once_a_human_answers() {
    let dir = TestFactoryDir::new();
    let answered = Task {
        blocked: None,
        history: [
            waiting_on_a_human().history,
            vec![happened_at(
                3600,
                "answered",
                Phase::Planning,
                Phase::Planning,
            )],
        ]
        .concat(),
        ..waiting_on_a_human()
    };
    task_repository(&dir, std::slice::from_ref(&answered));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(600, Some("2026-01-01T01:00:00+00:00"))),
            ..TaskView::from(answered)
        })
    );
}

#[test]
fn it_should_keep_the_phase_clock_running_while_the_gate_fails_under_the_cap() {
    let dir = TestFactoryDir::new();
    let failing = Task {
        failed_gates: 1,
        history: building_with(vec![happened_at(
            60,
            "gate failed",
            Phase::Building,
            Phase::Building,
        )]),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&failing));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(0, Some("2026-01-01T00:00:00+00:00"))),
            ..TaskView::from(failing)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_when_the_round_cap_is_passed() {
    let dir = TestFactoryDir::new();
    let capped = Task {
        failed_gates: 3,
        blocked: Some("round cap reached in building; gate failed: test".to_string()),
        history: building_with(
            [60, 120, 180]
                .map(|at| happened_at(at, "gate failed", Phase::Building, Phase::Building))
                .to_vec(),
        ),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&capped));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(180, None)),
            ..TaskView::from(capped)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_when_the_worktree_is_lost() {
    let dir = TestFactoryDir::new();
    let lost = Task {
        blocked: Some("the task's worktree is missing".to_string()),
        history: building_with(vec![happened_at(
            300,
            "worktree missing",
            Phase::Building,
            Phase::Building,
        )]),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&lost));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(300, None)),
            ..TaskView::from(lost)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_when_stalled_agents_pass_the_round_cap() {
    let dir = TestFactoryDir::new();
    let capped = Task {
        failed_gates: 3,
        blocked: Some("round cap reached in building; the agent left no report".to_string()),
        history: building_with(
            [60, 120, 180]
                .map(|at| happened_at(at, "agent stalled", Phase::Building, Phase::Building))
                .to_vec(),
        ),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&capped));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(180, None)),
            ..TaskView::from(capped)
        })
    );
}

#[test]
fn it_should_count_the_rounds_again_once_a_human_answers() {
    let dir = TestFactoryDir::new();
    let resumed = Task {
        failed_gates: 1,
        history: building_with(
            [60, 120, 180]
                .map(|at| happened_at(at, "gate failed", Phase::Building, Phase::Building))
                .into_iter()
                .chain([
                    happened_at(600, "answered", Phase::Building, Phase::Building),
                    happened_at(660, "gate failed", Phase::Building, Phase::Building),
                ])
                .collect(),
        ),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&resumed));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(180, Some("2026-01-01T00:10:00+00:00"))),
            ..TaskView::from(resumed)
        })
    );
}

#[test]
fn it_should_start_the_phase_clock_stopped_after_a_plan_gap() {
    let dir = TestFactoryDir::new();
    let replanning = Task {
        history: building_with(vec![
            happened_at(60, "plan-gap", Phase::Building, Phase::Planning),
            happened_at(120, "answered", Phase::Planning, Phase::Planning),
        ]),
        ..task_in(Phase::Planning)
    };
    task_repository(&dir, std::slice::from_ref(&replanning));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(0, Some("2026-01-01T00:02:00+00:00"))),
            ..TaskView::from(replanning)
        })
    );
}

#[test]
fn it_should_give_no_phase_clock_outside_the_phases_an_agent_works_in() {
    let dir = TestFactoryDir::new();
    let planned = task_in(Phase::ReadyToBuild);
    task_repository(&dir, std::slice::from_ref(&planned));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: None,
            ..TaskView::from(planned)
        })
    );
}

#[test]
fn it_should_show_the_build_progress_of_a_building_task() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    write_task_list(&worktree, TASK_LIST_2_OF_5);
    config_repository(&dir, &with_plan_folder());
    let building = in_its_worktree(&worktree, Phase::Building);
    task_repository(&dir, std::slice::from_ref(&building));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            plan_progress: Some(PlanProgressView { done: 2, total: 5 }),
            ..TaskView::from(idle(building))
        })
    );
}

#[test]
fn it_should_show_the_build_progress_on_the_board() {
    let home = tempfile::tempdir().unwrap();
    let worktree = home.path().join("worktree");
    write_task_list(&worktree, TASK_LIST_2_OF_5);
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    declare_plan_folder(&home.path().join("todo-cli"));
    let building = in_its_worktree(&worktree, Phase::Building);
    save(home.path(), "todo-cli", std::slice::from_ref(&building));

    let response =
        outside(home.path()).query(&nowhere(home.path()), Query::ListAll { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Board(ProjectBoardListView {
            projects: vec![ProjectBoardView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
                tasks: vec![TaskView {
                    plan_progress: Some(PlanProgressView { done: 2, total: 5 }),
                    ..TaskView::from(idle(building))
                }],
                error: None,
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_show_no_build_progress_if_the_task_is_not_building() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    write_task_list(&worktree, TASK_LIST_2_OF_5);
    config_repository(&dir, &with_plan_folder());
    let approved = in_its_worktree(&worktree, Phase::ReadyToBuild);
    task_repository(&dir, std::slice::from_ref(&approved));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(response, listed(TaskView::from(idle(approved))));
}

#[test]
fn it_should_show_no_build_progress_if_the_plan_has_no_task_list() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(&plan).unwrap();
    std::fs::write(plan.join("proposal.md"), "- [x] not a task list\n").unwrap();
    config_repository(&dir, &with_plan_folder());
    let building = in_its_worktree(&worktree, Phase::Building);
    task_repository(&dir, std::slice::from_ref(&building));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(response, listed(TaskView::from(idle(building))));
}

#[cfg(unix)]
#[test]
fn it_should_show_no_build_progress_if_the_task_list_leaves_the_worktree() {
    let dir = TestFactoryDir::new();
    let outside = tempfile::tempdir().unwrap();
    let worktree = dir.paths().root().join("worktree");
    std::fs::create_dir_all(&worktree).unwrap();
    write_task_list(outside.path(), TASK_LIST_2_OF_5);
    std::os::unix::fs::symlink(outside.path().join("openspec"), worktree.join("openspec")).unwrap();
    config_repository(&dir, &with_plan_folder());
    let building = in_its_worktree(&worktree, Phase::Building);
    task_repository(&dir, std::slice::from_ref(&building));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(response, listed(TaskView::from(idle(building))));
}

/// A task list of 5 tasks, 2 of them done.
const TASK_LIST_2_OF_5: &str = "## Walking skeleton\n\n\
                                - [x] Create the types\n\n\
                                ## Behaviour\n\n\
                                - [x] Add a due date\n\
                                - [ ] Show the due date\n\
                                - [ ] Sort by due date\n\
                                - [ ] Fail on a bad date\n";

/// A history entry, `seconds` after the tasks were made, recording that an
/// agent started on the task in building.
fn agent_started_at(seconds: i64) -> HistoryEntry {
    HistoryEntry {
        details: None,
        at: now() + chrono::Duration::seconds(seconds),
        event: "agent started".to_string(),
        from: Phase::Building,
        to: Phase::Building,
        note: None,
    }
}

/// A planning task, entered as the tasks were made, whose agent stopped
/// for a human 10 minutes later.
fn waiting_on_a_human() -> Task {
    Task {
        blocked: Some("which format?".to_string()),
        history: [
            some_task().history,
            vec![
                happened_at(0, "started", Phase::Backlog, Phase::Planning),
                happened_at(600, "needs-human", Phase::Planning, Phase::Planning),
            ],
        ]
        .concat(),
        ..task_in(Phase::Planning)
    }
}

/// The history of a task approved into building as the tasks were made,
/// followed by `entries`.
fn building_with(entries: Vec<HistoryEntry>) -> Vec<HistoryEntry> {
    [
        some_task().history,
        vec![happened_at(
            0,
            "approved",
            Phase::ReadyToBuild,
            Phase::Building,
        )],
        entries,
    ]
    .concat()
}

/// A config whose plans go in `openspec/changes/<task>`.
fn with_plan_folder() -> FactoryConfig {
    FactoryConfig {
        planning: PhaseConfig {
            plan: Some("openspec/changes/{task}".to_string()),
            ..PhaseConfig::default()
        },
        ..some_config()
    }
}

/// Adds to the config of the project whose home is `project_home` that its
/// plans go in `openspec/changes/<task>`.
fn declare_plan_folder(project_home: &Path) {
    let config = project_home.join("config.toml");
    let declared = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        config,
        format!("{declared}[planning]\nplan = \"openspec/changes/{{task}}\"\n"),
    )
    .unwrap();
}

/// Writes `content` as the `tasks.md` of the task's plan in `worktree`.
fn write_task_list(worktree: &Path, content: &str) {
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(&plan).unwrap();
    std::fs::write(plan.join("tasks.md"), content).unwrap();
}

fn in_its_worktree(worktree: &Path, phase: Phase) -> Task {
    Task {
        worktree_path: Some(worktree.display().to_string()),
        ..task_in(phase)
    }
}

fn phase_clock(seconds: u64, since: Option<&str>) -> PhaseClockView {
    PhaseClockView {
        seconds,
        since: since.map(String::from),
    }
}

/// A history entry, `seconds` after the tasks were made, recording `event`
/// moving the task from `from` to `to`.
fn happened_at(seconds: i64, event: &str, from: Phase, to: Phase) -> HistoryEntry {
    HistoryEntry {
        details: None,
        at: now() + chrono::Duration::seconds(seconds),
        event: event.to_string(),
        from,
        to,
        note: None,
    }
}
