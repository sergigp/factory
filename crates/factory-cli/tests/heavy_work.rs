//! Runs the real `factory heavy` over a factory in a temp directory, with
//! the pool's size from its `server.toml`. It lives in its own test binary
//! because it spawns processes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
use factory_core::infrastructure::shared::heavy_slots::{HeavySlotRepository, HeavySlots};
use factory_core::test_support::{eventually, slug, task_in};

/// How long a test waits for what must happen.
const LONG: Duration = Duration::from_secs(30);

#[test]
fn it_should_run_the_command_holding_a_slot_and_free_it_afterwards() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path(), 1);
    let marker = factory.root.join("ran");

    let output = factory
        .heavy(&[&format!("touch {}", marker.display())])
        .output()
        .unwrap();

    assert_eq!(
        (printed(output), marker.exists(), factory.slot_is_free()),
        ((Some(0), String::new()), true, true)
    );
}

#[test]
fn it_should_wait_for_a_slot_held_by_another_task() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path(), 1);
    let marker = factory.root.join("ran");
    let held = factory
        .slots()
        .acquire(&TaskSlug::new("other-task").unwrap())
        .unwrap();
    let waiting = factory
        .heavy(&[&format!("touch {}", marker.display())])
        .spawn()
        .unwrap();

    assert!(eventually(LONG, || factory
        .slots()
        .is_queued(&slug())
        .unwrap()));
    assert!(!marker.exists());
    drop(held);
    let output = waiting.wait_with_output().unwrap();

    assert_eq!(
        (printed(output), marker.exists()),
        (
            (Some(0), "waiting for a heavy-work slot\n".to_string()),
            true
        )
    );
}

#[test]
fn it_should_run_as_many_commands_at_once_as_server_toml_gives_slots() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path(), 2);
    let second = factory.root.join("second");
    let holding = factory
        .heavy(&[&format!(
            "touch {}; i=0; while [ ! -e {} ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done",
            factory.root.join("first").display(),
            second.display()
        )])
        .spawn()
        .unwrap();
    assert!(eventually(LONG, || factory.root.join("first").exists()));

    let output = factory
        .heavy(&[&format!("touch {}; exit 3", second.display())])
        .output()
        .unwrap();
    let first = holding.wait_with_output().unwrap();

    assert_eq!(
        (printed(output), first.status.code()),
        ((Some(3), String::new()), Some(0))
    );
}

#[test]
fn it_should_exit_with_128_plus_the_signal_that_ended_the_command() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path(), 1);

    let output = factory.heavy(&["kill -TERM $$"]).output().unwrap();

    assert_eq!(printed(output), (Some(128 + 15), String::new()));
}

fn printed(output: Output) -> (Option<i32>, String) {
    (
        output.status.code(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// A factory in a temp directory with one project, `todo-cli`, whose task
/// is in verification, and `slots` heavy-work slots.
struct Factory {
    root: PathBuf,
}

impl Factory {
    fn set_up(root: &Path, slots: usize) -> Self {
        let factory = Self {
            root: root.canonicalize().unwrap(),
        };
        std::fs::create_dir_all(factory.paths().root()).unwrap();
        std::fs::create_dir_all(factory.paths().home()).unwrap();
        std::fs::write(
            factory.paths().config_file(),
            format!(
                "repository = \"{}\"\nbase_branch = \"main\"\n\n[agent]\ncommand = \"false\"\n",
                factory.paths().root().display()
            ),
        )
        .unwrap();
        std::fs::write(
            factory.home().join("server.toml"),
            format!("[server]\nheavy_slots = {slots}\n"),
        )
        .unwrap();
        FileTaskRepository::new(factory.paths())
            .save(&task_in(Phase::Verification))
            .unwrap();
        factory
    }

    fn home(&self) -> PathBuf {
        self.root.join("home")
    }

    fn paths(&self) -> FactoryPaths {
        FactoryPaths::in_home(self.root.join("todo-cli"), self.home())
    }

    /// The heavy-work pool `factory heavy` uses, with one slot.
    fn slots(&self) -> HeavySlots {
        HeavySlots::new(self.paths(), self.home(), 1)
    }

    fn slot_is_free(&self) -> bool {
        self.slots().try_acquire().unwrap().is_some()
    }

    /// `factory heavy` of the task, running `sh -c <script>`.
    fn heavy(&self, script: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_factory"));
        command
            .args(["--project", "todo-cli", "heavy", "add-due-dates", "--"])
            .args(["sh", "-c"])
            .args(script)
            .current_dir(&self.root)
            .env("FACTORY_HOME", self.home())
            .env("HOME", &self.root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
}
