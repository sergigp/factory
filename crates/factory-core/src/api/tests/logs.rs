use std::sync::Arc;

use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::infrastructure::shared::agent_supervisor::InMemoryAgentSupervisor;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{SLUG, slug, task_in, task_repository};
use crate::views::followed_log_view::FollowedLogView;
use crate::views::log_view::{LogListView, LogSummaryView, LogView};

use super::support::*;

#[test]
fn it_should_list_the_logs_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-planning.jsonl", "{}\n{}\n");

    let response = api(&dir).query(&here(&dir), Query::Logs { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Logs(LogListView {
            slug: "add-due-dates".to_string(),
            logs: vec![
                LogSummaryView {
                    name: "20260101T000000Z-planning.jsonl".to_string(),
                    bytes: 6,
                },
                LogSummaryView {
                    name: "20260101T000100Z-building.jsonl".to_string(),
                    bytes: 3,
                },
            ],
        }))
    );
}

#[test]
fn it_should_list_logs_in_the_order_their_sessions_started() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building-10.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building-2.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Logs { task: task() });

    let summary = |name: &str| LogSummaryView {
        name: name.to_string(),
        bytes: 3,
    };
    assert_eq!(
        response,
        Ok(Reply::Logs(LogListView {
            slug: "add-due-dates".to_string(),
            logs: vec![
                summary("20260101T000000Z-building.jsonl"),
                summary("20260101T000000Z-building-2.jsonl"),
                summary("20260101T000000Z-building-10.jsonl"),
            ],
        }))
    );
}

#[test]
fn it_should_show_a_log() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000100Z-building.jsonl",
        "{\"type\":\"result\"}\n",
    );
    let query = Query::Log {
        task: task(),
        name: "20260101T000100Z-building.jsonl".to_string(),
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::Log(LogView {
            name: "20260101T000100Z-building.jsonl".to_string(),
            content: "{\"type\":\"result\"}\n".to_string(),
        }))
    );
}

#[test]
fn it_should_fail_to_show_a_log_that_is_not_the_tasks() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let query = Query::Log {
        task: task(),
        name: "../task.json".to_string(),
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::LogNotFound,
            "log '../task.json' not found for task 'add-due-dates'"
        ))
    );
}

#[test]
fn it_should_follow_the_log_of_the_session_at_work() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-planning.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    let live = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000000Z-planning.jsonl");
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(PROJECT, SLUG, &live));
    let query = Query::FollowedLog {
        task: task(),
        name: None,
    };

    let response = api(&dir)
        .supervised_by(supervisor)
        .query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::FollowedLog(FollowedLogView::Live { log: live }))
    );
}

#[test]
fn it_should_follow_the_newest_log_if_no_session_is_at_work() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building-10.jsonl", "{\"n\":10}\n");
    log_file(&dir, "20260101T000000Z-building-2.jsonl", "{\"n\":2}\n");
    let query = Query::FollowedLog {
        task: task(),
        name: None,
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::FollowedLog(FollowedLogView::Ended(LogView {
            name: "20260101T000000Z-building-10.jsonl".to_string(),
            content: "{\"n\":10}\n".to_string(),
        })))
    );
}

#[test]
fn it_should_follow_the_log_named_whole_if_its_session_ended() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-planning.jsonl", "{}\n");
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n{}\n");
    let live = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000100Z-building.jsonl");
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(PROJECT, SLUG, live));
    let query = Query::FollowedLog {
        task: task(),
        name: Some("20260101T000000Z-planning.jsonl".to_string()),
    };

    let response = api(&dir)
        .supervised_by(supervisor)
        .query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::FollowedLog(FollowedLogView::Ended(LogView {
            name: "20260101T000000Z-planning.jsonl".to_string(),
            content: "{}\n".to_string(),
        })))
    );
}

#[test]
fn it_should_fail_to_follow_a_log_that_is_not_the_tasks() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let query = Query::FollowedLog {
        task: task(),
        name: Some("../task.json".to_string()),
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::LogNotFound,
            "log '../task.json' not found for task 'add-due-dates'"
        ))
    );
}

#[test]
fn it_should_fail_to_follow_a_log_if_the_task_has_none() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let query = Query::FollowedLog {
        task: task(),
        name: None,
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::LogNotFound,
            "task 'add-due-dates' has no log to follow"
        ))
    );
}

#[test]
fn it_should_list_session_logs_from_the_agents_folder_only() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n");
    file_in_logs(&dir, "20260101T000000Z-planning.jsonl", "{}\n");
    file_in_logs(&dir, "factory.jsonl", "{}\n");
    let api = api(&dir);

    let logs = api.query(&here(&dir), Query::Logs { task: task() });
    let factory_log = api.query(
        &here(&dir),
        Query::Log {
            task: task(),
            name: "factory.jsonl".to_string(),
        },
    );

    assert_eq!(
        (logs, factory_log),
        (
            Ok(Reply::Logs(LogListView {
                slug: "add-due-dates".to_string(),
                logs: vec![LogSummaryView {
                    name: "20260101T000100Z-building.jsonl".to_string(),
                    bytes: 3,
                }],
            })),
            Err(ApiError::new(
                ErrorCode::LogNotFound,
                "log 'factory.jsonl' not found for task 'add-due-dates'"
            ))
        )
    );
}

/// A file directly in the task's logs folder, where no session logs.
fn file_in_logs(dir: &TestFactoryDir, name: &str, content: &str) {
    let logs = dir.paths().logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
}
