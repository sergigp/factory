use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::plan::Plan;
use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::plan_source::PlanSource;
use crate::domain::task::task::Task;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_committed_plan_repository::InMemoryCommittedPlanRepository;
use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, config_repository, ready_for_agents, slug, some_config, some_task, task_in,
    task_repository, without_playbooks,
};
use crate::views::plan_view::{PlanFileView, PlanSourceView, PlanView};
use crate::views::task_view::TaskView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_move_a_task_to_planning() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[some_task()]);
    let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            ..ports(&dir)
        },
    );
    let expected = Task {
        phase: Phase::Planning,
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..after(
            some_task(),
            "started",
            Phase::Backlog,
            Phase::Planning,
            None,
        )
    };

    let response = api.execute(&here(&dir), Command::Plan { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(worktrees.list(), vec![Worktree::for_task(&slug(), "main")]);
}

#[test]
fn it_should_refuse_to_plan_in_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Plan { task: task() });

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
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
    assert_eq!(worktrees.list(), vec![]);
}

#[test]
fn it_should_refuse_to_plan_a_task_not_in_backlog_before_checking_readiness() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

    let response = api(&dir).execute(&here(&dir), Command::Plan { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot plan a task in building"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
}

#[test]
fn it_should_send_a_plan_back_with_feedback() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
    let command = Command::Feedback {
        task: task(),
        text: "split the migration out".to_string(),
    };
    let expected = Task {
        phase: Phase::Planning,
        ..after(
            task_in(Phase::ReadyToBuild),
            "feedback",
            Phase::ReadyToBuild,
            Phase::Planning,
            Some("split the migration out"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_show_the_files_of_a_plan() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(plan.join("specs")).unwrap();
    std::fs::write(plan.join("proposal.md"), "# Why\n").unwrap();
    std::fs::write(plan.join("specs/due.md"), "# What\n").unwrap();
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

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![
                PlanFileView {
                    path: "proposal.md".to_string(),
                    content: "# Why\n".to_string(),
                },
                PlanFileView {
                    path: "specs/due.md".to_string(),
                    content: "# What\n".to_string(),
                },
            ],
            source: None,
        }))
    );
}

#[cfg(unix)]
#[test]
fn it_should_show_no_plan_files_if_the_plan_path_leaves_the_worktree() {
    let dir = TestFactoryDir::new();
    let outside = tempfile::tempdir().unwrap();
    let worktree = dir.paths().root().join("worktree");
    std::fs::create_dir_all(&worktree).unwrap();
    std::fs::create_dir_all(outside.path().join("changes/add-due-dates")).unwrap();
    std::fs::write(
        outside.path().join("changes/add-due-dates/secret"),
        "secret\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(outside.path(), worktree.join("openspec")).unwrap();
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

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![],
            source: None,
        }))
    );
}

#[test]
fn it_should_show_no_plan_files_if_the_task_has_no_worktree() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![],
            source: None,
        }))
    );
}

#[test]
fn it_should_show_the_archived_plan_in_the_worktree() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    let archive = worktree.join("openspec/changes/archive");
    for (folder, content) in [
        ("2026-11-01-add-due-dates", "# Old\n"),
        ("2026-12-07-add-due-dates", "# New\n"),
        ("2026-12-08-other-add-due-dates-not", "# Other\n"),
    ] {
        std::fs::create_dir_all(archive.join(folder)).unwrap();
        std::fs::write(archive.join(folder).join("proposal.md"), content).unwrap();
    }
    config_repository(&dir, &config_with_plan());
    task_repository(
        &dir,
        &[Task {
            worktree_path: Some(worktree.display().to_string()),
            ..task_in(Phase::Publishing)
        }],
    );

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![PlanFileView {
                path: "proposal.md".to_string(),
                content: "# New\n".to_string(),
            }],
            source: Some(PlanSourceView {
                folder: "openspec/changes/archive/2026-12-07-add-due-dates".to_string(),
                branch: None,
            }),
        }))
    );
}

#[test]
fn it_should_show_the_committed_plan_of_a_closed_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &config_with_plan());
    task_repository(&dir, &[task_in(Phase::Closed)]);
    let folder = "openspec/changes/archive/2026-12-07-add-due-dates".to_string();
    let committed = InMemoryCommittedPlanRepository::empty().with(
        &slug(),
        Plan {
            source: PlanSource::Folder {
                folder: folder.clone(),
                branch: Some("main".to_string()),
            },
            files: vec![PlanFile {
                path: "proposal.md".to_string(),
                content: "# Why\n".to_string(),
            }],
        },
    );
    let api = api_over(
        &dir,
        Ports {
            committed_plans: Arc::new(committed),
            ..ports(&dir)
        },
    );

    let response = api.query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![PlanFileView {
                path: "proposal.md".to_string(),
                content: "# Why\n".to_string(),
            }],
            source: Some(PlanSourceView {
                folder,
                branch: Some("main".to_string()),
            }),
        }))
    );
}

#[test]
fn it_should_show_no_plan_if_the_committed_read_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &config_with_plan());
    task_repository(&dir, &[task_in(Phase::Closed)]);
    let committed = Arc::new(InMemoryCommittedPlanRepository::failing().with(
        &slug(),
        Plan {
            source: PlanSource::Folder {
                folder: "openspec/changes/archive/2026-12-07-add-due-dates".to_string(),
                branch: Some("main".to_string()),
            },
            files: vec![PlanFile {
                path: "proposal.md".to_string(),
                content: "# Why\n".to_string(),
            }],
        },
    ));
    let api = api_over(
        &dir,
        Ports {
            committed_plans: committed.clone(),
            ..ports(&dir)
        },
    );

    let response = api.query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        (response, committed.asked()),
        (
            Ok(Reply::Plan(PlanView {
                slug: "add-due-dates".to_string(),
                files: vec![],
                source: None,
            })),
            vec![slug()]
        )
    );
}

#[test]
fn it_should_skip_the_committed_read_for_a_task_not_ended() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &config_with_plan());
    task_repository(&dir, &[some_task()]);
    let committed = Arc::new(InMemoryCommittedPlanRepository::empty());
    let api = api_over(
        &dir,
        Ports {
            committed_plans: committed.clone(),
            ..ports(&dir)
        },
    );

    let response = api.query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        (response, committed.asked()),
        (
            Ok(Reply::Plan(PlanView {
                slug: "add-due-dates".to_string(),
                files: vec![],
                source: None,
            })),
            vec![]
        )
    );
}

fn config_with_plan() -> FactoryConfig {
    FactoryConfig {
        planning: PhaseConfig {
            plan: Some("openspec/changes/{task}".to_string()),
            ..PhaseConfig::default()
        },
        ..some_config()
    }
}
