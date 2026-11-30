//! Tells the front end when a task changed on disk, whoever changed it: the
//! command line, an agent or the app itself.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use notify::{RecursiveMode, Watcher};
use tauri::{AppHandle, Emitter};

use factory_core::domain::services::project_finder::ProjectFinderApi;
use factory_core::wiring;

/// The event the front end listens to. It carries nothing: the front end
/// asks for the board again.
pub const BOARD_CHANGED: &str = "board-changed";

/// Changes arriving within this time become one event.
const QUIET: Duration = Duration::from_millis(150);
/// How often new projects are looked for.
const RESCAN: Duration = Duration::from_secs(3);

/// Watches every project's tasks folder for the life of the app. Only those
/// folders are watched: a project's worktrees sit next to them and change
/// constantly while agents build.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        watch(task_folders, RESCAN, || app.emit(BOARD_CHANGED, ()).is_ok());
    });
}

/// Every project's tasks folder that exists now.
fn task_folders() -> Vec<PathBuf> {
    wiring::project_finder()
        .list()
        .unwrap_or_default()
        .iter()
        .map(|project| wiring::project_paths(project).tasks_dir())
        .filter(|folder| folder.is_dir())
        .collect()
}

/// Calls `on_change` when something changes in the folders, or a new
/// folder appears, until `on_change` returns false. Folders are looked for
/// again every `rescan`.
fn watch(folders: impl Fn() -> Vec<PathBuf>, rescan: Duration, on_change: impl Fn() -> bool) {
    let (changes, received) = mpsc::channel();
    let Ok(mut watcher) = notify::recommended_watcher(changes) else {
        return;
    };
    let mut watched: HashSet<PathBuf> = HashSet::new();

    loop {
        let added = watch_new_folders(&mut watcher, &mut watched, folders());
        let changed = match received.recv_timeout(rescan) {
            Ok(_) => {
                while received.recv_timeout(QUIET).is_ok() {}
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        if (added || changed) && !on_change() {
            return;
        }
    }
}

/// Starts watching the folders that appeared since the last look. Returns
/// whether there were any, which means a project or its first task is new.
fn watch_new_folders(
    watcher: &mut impl Watcher,
    watched: &mut HashSet<PathBuf>,
    folders: Vec<PathBuf>,
) -> bool {
    let new: Vec<PathBuf> = folders
        .into_iter()
        .filter(|folder| !watched.contains(folder))
        .filter(|folder| watcher.watch(folder, RecursiveMode::Recursive).is_ok())
        .collect();
    let any = !new.is_empty();
    watched.extend(new);
    any
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc::Sender;

    use super::*;

    const SOON: Duration = Duration::from_secs(5);

    /// Runs the watcher on a thread and reports each change on a channel.
    fn watching(folders: impl Fn() -> Vec<PathBuf> + Send + 'static) -> mpsc::Receiver<()> {
        let (seen, changes): (Sender<()>, _) = mpsc::channel();
        thread::spawn(move || {
            watch(folders, Duration::from_millis(100), || {
                seen.send(()).is_ok()
            });
        });
        changes
    }

    #[test]
    fn it_should_tell_when_a_task_file_changes() {
        let home = tempfile::tempdir().unwrap();
        let tasks = home.path().join("todo-cli/tasks");
        fs::create_dir_all(tasks.join("add-due-dates")).unwrap();
        let folder = tasks.clone();
        let changes = watching(move || vec![folder.clone()]);
        // The folder being new is itself a change.
        assert_eq!(changes.recv_timeout(SOON), Ok(()));

        fs::write(tasks.join("add-due-dates/task.json"), "{}").unwrap();

        assert_eq!(changes.recv_timeout(SOON), Ok(()));
    }

    #[test]
    fn it_should_tell_when_a_project_gets_its_first_task() {
        let home = tempfile::tempdir().unwrap();
        let tasks = home.path().join("todo-cli/tasks");
        let folder = tasks.clone();
        let changes = watching(move || {
            if folder.is_dir() {
                vec![folder.clone()]
            } else {
                vec![]
            }
        });

        fs::create_dir_all(&tasks).unwrap();

        assert_eq!(changes.recv_timeout(SOON), Ok(()));
    }

    #[test]
    fn it_should_stay_quiet_if_nothing_changes() {
        let home = tempfile::tempdir().unwrap();
        let tasks = home.path().join("todo-cli/tasks");
        fs::create_dir_all(&tasks).unwrap();
        let folder = tasks.clone();
        let changes = watching(move || vec![folder.clone()]);
        assert_eq!(changes.recv_timeout(SOON), Ok(()));

        assert_eq!(
            changes.recv_timeout(Duration::from_millis(600)),
            Err(RecvTimeoutError::Timeout)
        );
    }
}
