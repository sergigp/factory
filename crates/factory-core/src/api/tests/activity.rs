use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{now, some_task, task_in, task_log_repository, task_repository};
use crate::views::activity_view::{ActivityEntryView, ActivityView};
use crate::views::timeline_view::TimelineEntryView;

use super::support::*;

#[test]
fn it_should_list_the_activity_of_every_task_newest_first() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            titled(created_at("add-due-dates", 10), "Add due dates"),
            created_at("json-output", 11),
        ],
    );

    let response = api(&dir).query(&here(&dir), activity(None, None));

    assert_eq!(
        activity_of(response),
        [
            ("json-output", None, "2026-01-01T11:00:00+00:00"),
            (
                "add-due-dates",
                Some("Add due dates"),
                "2026-01-01T10:00:00+00:00"
            ),
        ]
        .map(|(task, title, at)| (
            task.to_string(),
            title.map(String::from),
            at.to_string()
        ))
    );
}

#[test]
fn it_should_merge_gates_and_failed_runs_into_the_activity() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            titled(created_at("add-due-dates", 10), "Add due dates"),
            created_at("json-output", 11),
        ],
    );
    let logs = task_log_repository(&dir);
    let log = |task: &str, hour: i64, event: TaskLogEvent| {
        logs.append(
            &TaskSlug::new(task).unwrap(),
            &TaskLogEntry {
                at: now() + chrono::Duration::hours(hour),
                phase: Phase::Backlog,
                event,
            },
        )
        .unwrap()
    };
    log(
        "add-due-dates",
        12,
        TaskLogEvent::RunFailed {
            message: "cannot run 'add-due-dates'".to_string(),
        },
    );
    log(
        "json-output",
        13,
        TaskLogEvent::Gate {
            passed: true,
            checks: vec![],
        },
    );

    let response = api(&dir).query(&here(&dir), activity(None, None));

    let entry = |task: &str, title: Option<&str>, entry: TimelineEntryView| ActivityEntryView {
        task: task.to_string(),
        number: None,
        title: title.map(String::from),
        entry,
    };
    let created = |at: &str| TimelineEntryView::History {
        at: at.to_string(),
        phase: "backlog".to_string(),
        event: "created".to_string(),
        from: "backlog".to_string(),
        to: "backlog".to_string(),
        note: None,
        details: None,
    };
    assert_eq!(
        response,
        Ok(Reply::Activity(ActivityView {
            entries: vec![
                entry(
                    "json-output",
                    None,
                    TimelineEntryView::Gate {
                        at: "2026-01-01T13:00:00+00:00".to_string(),
                        phase: "backlog".to_string(),
                        passed: true,
                        checks: vec![],
                    }
                ),
                entry(
                    "add-due-dates",
                    Some("Add due dates"),
                    TimelineEntryView::RunFailed {
                        at: "2026-01-01T12:00:00+00:00".to_string(),
                        phase: "backlog".to_string(),
                        message: "cannot run 'add-due-dates'".to_string(),
                    }
                ),
                entry("json-output", None, created("2026-01-01T11:00:00+00:00")),
                entry(
                    "add-due-dates",
                    Some("Add due dates"),
                    created("2026-01-01T10:00:00+00:00")
                ),
            ],
        }))
    );
}

#[test]
fn it_should_list_the_activity_older_than_before() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            created_at("add-due-dates", 10),
            created_at("json-output", 11),
        ],
    );

    let response = api(&dir).query(&here(&dir), activity(Some("2026-01-01T11:00:00Z"), None));

    assert_eq!(
        activity_of(response)
            .into_iter()
            .map(|(task, ..)| task)
            .collect::<Vec<_>>(),
        ["add-due-dates"]
    );
}

#[test]
fn it_should_list_at_most_limit_activity_entries() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            created_at("add-due-dates", 10),
            created_at("json-output", 11),
            created_at("fix-parser", 12),
        ],
    );

    let response = api(&dir).query(&here(&dir), activity(None, Some(2)));

    assert_eq!(
        activity_of(response)
            .into_iter()
            .map(|(task, ..)| task)
            .collect::<Vec<_>>(),
        ["fix-parser", "json-output"]
    );
}

#[test]
fn it_should_list_sessions_in_the_activity_without_usage() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), activity(None, None));

    let sessions: Vec<TimelineEntryView> = ActivityView::try_from(response.unwrap())
        .unwrap()
        .entries
        .into_iter()
        .map(|entry| entry.entry)
        .filter(|entry| matches!(entry, TimelineEntryView::Session { .. }))
        .collect();
    assert_eq!(sessions, vec![building_session(None)]);
}

#[test]
fn it_should_fail_activity_if_limit_is_out_of_range() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).query(&here(&dir), activity(None, Some(0)));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "limit must be between 1 and 200, not 0"
        ))
    );
}

#[test]
fn it_should_fail_activity_if_before_is_not_a_time() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).query(&here(&dir), activity(Some("yesterday"), None));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "before must be an RFC 3339 time, not 'yesterday'"
        ))
    );
}

fn activity(before: Option<&str>, limit: Option<u32>) -> Query {
    Query::Activity {
        before: before.map(String::from),
        limit,
    }
}

/// A task created at `hour` o'clock on the day every test starts.
fn created_at(slug: &str, hour: u32) -> Task {
    let at = now() + chrono::Duration::hours(hour as i64);
    Task::create(
        TaskSlug::new(slug).unwrap(),
        TaskDescription::new("A task").unwrap(),
        at,
    )
}

/// The task, title and time of each entry of an activity.
fn activity_of(reply: Result<Reply, ApiError>) -> Vec<(String, Option<String>, String)> {
    ActivityView::try_from(reply.unwrap())
        .unwrap()
        .entries
        .into_iter()
        .map(|entry| {
            let at = match entry.entry {
                TimelineEntryView::History { at, .. } => at,
                other => panic!("unexpected entry {other:?}"),
            };
            (entry.task, entry.title, at)
        })
        .collect()
}
