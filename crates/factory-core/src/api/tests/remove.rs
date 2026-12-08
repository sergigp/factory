use std::path::Path;

use crate::api::command::Command;
use crate::api::reply::Reply;
use crate::domain::task::phase::Phase;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{now, slug, task_in, task_log_repository, task_repository};
use crate::views::remove_view::RemoveView;

use super::support::*;

#[test]
fn it_should_remove_a_task_and_forget_its_lock() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Cancelled)]);

    let response = api(&dir).execute(&here(&dir), Command::Remove { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Removed(RemoveView {
            slug: "add-due-dates".to_string(),
            phase: "cancelled".to_string(),
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![]);
    assert_eq!(files_in(&dir.paths().tasks_dir()), Vec::<String>::new());
}

#[test]
fn it_should_remove_the_factory_log_with_the_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Cancelled)]);
    task_log_repository(&dir)
        .append(
            &slug(),
            &TaskLogEntry {
                at: now(),
                phase: Phase::Planning,
                event: TaskLogEvent::RunFailed {
                    message: "cannot run 'add-due-dates'".to_string(),
                },
            },
        )
        .unwrap();

    api(&dir)
        .execute(&here(&dir), Command::Remove { task: task() })
        .unwrap();

    assert!(!dir.paths().factory_log(&slug()).exists());
}

/// The names of the files directly in `dir`, without its folders.
fn files_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}
