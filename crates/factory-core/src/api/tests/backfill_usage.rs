use crate::api::command::Command;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_usage::TaskUsage;
use crate::domain::task_log::session_start::SessionStart;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    config_repository, now, slug, some_config, some_task, task_log_repository, task_repository,
};

use super::support::*;

#[test]
fn it_should_backfill_usage_from_the_logs_of_a_task_stored_without_one() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[unrecorded()]);
    logged_session(
        &dir,
        "20260101T000000Z-planning.jsonl",
        &result_line(1.50),
        Some(300),
    );
    logged_session(
        &dir,
        "20260101T001000Z-planning.jsonl",
        &result_line(2.73),
        Some(420),
    );
    logged_session(
        &dir,
        "20260101T002000Z-revise.jsonl",
        &result_line(0.40),
        Some(60),
    );

    api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap();

    assert_eq!(
        tasks.list().unwrap(),
        vec![Task {
            usage: Some(TaskUsage {
                planning: spent(4_230_000, 720),
                review: spent(400_000, 60),
                ..TaskUsage::default()
            }),
            ..unrecorded()
        }]
    );
}

#[test]
fn it_should_backfill_a_session_without_a_result_or_an_end_at_nothing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[unrecorded()]);
    logged_session(&dir, "20260101T000000Z-building.jsonl", "{}\n", None);

    api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap();

    assert_eq!(tasks.list().unwrap()[0].usage, Some(TaskUsage::default()));
}

#[test]
fn it_should_leave_a_task_with_usage_as_it_is() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let recorded = Task {
        usage: Some(TaskUsage {
            building: spent(7, 8),
            ..TaskUsage::default()
        }),
        ..some_task()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&recorded));
    logged_session(
        &dir,
        "20260101T000000Z-planning.jsonl",
        &result_line(1.50),
        Some(300),
    );

    api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap();

    assert_eq!(tasks.list().unwrap(), vec![recorded]);
}

#[test]
fn it_should_fail_to_backfill_if_a_record_cannot_be_read_after_backfilling_the_others() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let broken = dir.paths().task_file(&TaskSlug::new("a-broken").unwrap());
    std::fs::create_dir_all(broken.parent().unwrap()).unwrap();
    std::fs::write(&broken, "{").unwrap();

    let error = api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap_err();

    assert!(
        error.message.starts_with("could not parse "),
        "{}",
        error.message
    );
    assert_eq!(tasks.list().unwrap()[0].usage, Some(TaskUsage::default()));
}

/// The agent log of a session of the task, and its end in the factory log
/// when it has one.
fn logged_session(dir: &TestFactoryDir, name: &str, content: &str, seconds: Option<u64>) {
    let logs = dir.paths().agent_logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
    if let Some(seconds) = seconds {
        let entry = TaskLogEntry {
            at: now(),
            phase: SessionStart::from_log_name(name).unwrap().phase,
            event: TaskLogEvent::SessionEnded {
                log: name.to_string(),
                ended: "the agent ended".to_string(),
                seconds,
            },
        };
        task_log_repository(dir).append(&slug(), &entry).unwrap();
    }
}
