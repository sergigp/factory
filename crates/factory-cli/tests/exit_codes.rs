//! Runs the real binary against a real `factory serve` over a factory in a
//! temp directory, to see what a script sees: the exit status, and what is
//! printed where. A gate that fails and an advance that leaves its task
//! where it was are failures for whoever asked. It lives in its own test
//! binary because it spawns processes.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use factory_core::domain::task::next_mover::NextMover;
use factory_core::domain::task::outcome::Outcome;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task::Task;
use factory_core::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
use factory_core::test_support::{reported_in, slug, task_in};
use factory_core::views::advance_view::AdvanceView;
use factory_core::views::gate_view::GateCheckView;

#[test]
fn it_should_exit_with_failure_if_the_gate_fails() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[factory.reported_planning()]);

    let output = factory.run(&server, &["gate", "add-due-dates"]);

    assert_eq!(
        printed(output),
        (
            Some(1),
            "add-due-dates  [planning]  gate fails\n\
             \x20 pass  questions answered\n\
             \x20 FAIL  plan exists\n\
             \x20       `echo no plan yet; exit 1` failed:\n\
             \x20       no plan yet\n"
                .to_string(),
            String::new()
        )
    );
}

#[test]
fn it_should_exit_with_success_if_the_phase_has_no_gate() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[task_in(Phase::Backlog)]);

    let output = factory.run(&server, &["gate", "add-due-dates"]);

    assert_eq!(
        printed(output),
        (
            Some(0),
            "add-due-dates  [backlog]  has no gate\n".to_string(),
            String::new()
        )
    );
}

#[test]
fn it_should_exit_with_failure_if_the_task_stays_where_it_was() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[factory.reported_planning()]);

    let output = factory.run(&server, &["advance", "add-due-dates"]);

    assert_eq!(
        printed(output),
        (
            Some(1),
            "add-due-dates  stays in [planning]: gate failed\n\
             \x20 pass  questions answered\n\
             \x20 FAIL  plan exists\n\
             \x20       `echo no plan yet; exit 1` failed:\n\
             \x20       no plan yet\n\
             \x20 next:         factory report add-due-dates done\n\
             \x20 next:         factory report add-due-dates needs-human --reason \"<why>\"\n"
                .to_string(),
            String::new()
        )
    );
}

#[test]
fn it_should_print_the_view_of_an_advance_that_did_not_move_as_json() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[factory.reported_planning()]);

    let output = factory.run(&server, &["advance", "add-due-dates", "--json"]);
    let (status, stdout, stderr) = printed(output);

    assert_eq!(
        (
            status,
            serde_json::from_str::<AdvanceView>(&stdout).unwrap(),
            stderr
        ),
        (
            Some(1),
            AdvanceView {
                slug: "add-due-dates".to_string(),
                from: "planning".to_string(),
                to: "planning".to_string(),
                moved: false,
                blocked: None,
                waits_on: NextMover::Agent,
                checks: vec![
                    GateCheckView {
                        name: "questions answered".to_string(),
                        passed: true,
                        detail: "no questions".to_string(),
                    },
                    GateCheckView {
                        name: "plan exists".to_string(),
                        passed: false,
                        detail: "`echo no plan yet; exit 1` failed:\nno plan yet".to_string(),
                    },
                ],
                next_steps: vec![
                    "factory report add-due-dates done".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
            },
            String::new()
        )
    );
}

#[test]
fn it_should_print_a_refusal_on_the_error_output() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[task_in(Phase::Backlog)]);

    let output = factory.run(&server, &["advance", "add-due-dates"]);

    assert_eq!(
        printed(output),
        (
            Some(1),
            String::new(),
            "error: no outcome reported in backlog; run `factory report` first\n".to_string()
        )
    );
}

#[test]
fn it_should_print_a_refusal_as_json_with_its_code() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[]);

    let output = factory.run(&server, &["status", "add-due-dates", "--json"]);

    assert_eq!(
        printed(output),
        (
            Some(1),
            "{\"error\":\"task 'add-due-dates' not found\",\"code\":\"not-found\"}\n".to_string(),
            String::new()
        )
    );
}

#[test]
fn it_should_fail_to_list_archived_with_all_as_a_usage_error() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();

    let outputs = [
        vec!["list", "--archived", "--all"],
        vec!["list", "--offset", "1"],
    ]
    .map(|args| printed(factory.run(&server, &args)));

    assert_eq!(
        outputs.map(|(code, stdout, stderr)| (code, stdout, stderr.starts_with("error: "))),
        [
            (Some(2), String::new(), true),
            (Some(2), String::new(), true)
        ]
    );
}

#[test]
fn it_should_fail_to_sort_a_list_that_is_not_archived_as_a_usage_error() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();

    let (code, stdout, stderr) = printed(factory.run(&server, &["list", "--sort", "cost"]));

    assert_eq!(
        (code, stdout, stderr.starts_with("error: ")),
        (Some(2), String::new(), true)
    );
}

#[test]
fn it_should_fail_without_a_task_off_a_terminal_as_a_usage_error() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();

    let (code, stdout, stderr) = printed(factory.run(&server, &["status"]));

    assert_eq!(
        (code, stdout, stderr.contains("<TASK>")),
        (Some(2), String::new(), true)
    );
}

#[test]
fn it_should_list_a_named_projects_tasks_with_all() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server, &[task_in(Phase::Backlog)]);

    let (code, stdout, stderr) = printed(factory.run(&server, &["list", "--all"]));

    assert_eq!(
        (code, stdout.contains("backlog"), stderr),
        (Some(0), true, String::new())
    );
}

#[test]
fn it_should_fail_to_list_questions_without_a_task_off_a_terminal_as_a_usage_error() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();

    let (code, stdout, stderr) = printed(factory.run(&server, &["question", "list", "--open"]));

    assert_eq!(
        (code, stdout, stderr.contains("<TASK>")),
        (Some(2), String::new(), true)
    );
}

/// The exit status, what was printed and what was printed as an error.
fn printed(output: Output) -> (Option<i32>, String, String) {
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// A factory in a temp directory, set up for one project named
/// `todo-cli`, whose planning gate fails until a plan exists.
struct Factory {
    root: PathBuf,
}

impl Factory {
    fn set_up(root: &Path) -> Self {
        let factory = Self {
            root: root.canonicalize().unwrap(),
        };
        std::fs::create_dir_all(factory.paths().root()).unwrap();
        std::fs::create_dir_all(factory.paths().home()).unwrap();
        std::fs::create_dir_all(factory.paths().worktree(&slug())).unwrap();
        std::fs::write(
            factory.paths().config_file(),
            format!(
                "repository = \"{}\"\nbase_branch = \"main\"\n\n[planning.checks]\n\
                 \"plan exists\" = \"echo no plan yet; exit 1\"\n\n[agent]\ncommand = \"false\"\n",
                factory.paths().root().display()
            ),
        )
        .unwrap();
        factory
    }

    /// A task in planning with a worktree, whose agent reported it done:
    /// the next move is to advance it.
    fn reported_planning(&self) -> Task {
        Task {
            worktree_path: Some(self.paths().worktree(&slug()).display().to_string()),
            ..reported_in(Phase::Planning, Outcome::Done, None)
        }
    }

    fn home(&self) -> PathBuf {
        self.root.join("home")
    }

    fn paths(&self) -> FactoryPaths {
        FactoryPaths::in_home(self.root.join("todo-cli"), self.home())
    }

    /// Starts the server and waits until it says where it listens.
    fn serve(&self) -> Served {
        let mut process = Command::new(env!("CARGO_BIN_EXE_factory"))
            .args(["serve", "--listen", "127.0.0.1:0"])
            .env("FACTORY_HOME", self.home())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut said = String::new();
        BufReader::new(process.stdout.take().unwrap())
            .read_line(&mut said)
            .unwrap();
        let address = said
            .trim()
            .strip_prefix("factory server listening on http://")
            .unwrap()
            .to_string();
        Served { process, address }
    }

    /// Pauses the scheduler, so no agent starts for what is seeded, then
    /// writes the tasks.
    fn seed(&self, server: &Served, tasks: &[Task]) {
        let paused = self.run(server, &["scheduler", "pause"]);
        assert!(paused.status.success(), "the scheduler was not paused");
        let repository = FileTaskRepository::new(self.paths());
        tasks.iter().for_each(|task| repository.save(task).unwrap());
    }

    /// Runs the command line on the project, from a directory that is no
    /// repository, as a client of `server`.
    fn run(&self, server: &Served, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_factory"))
            .args(["--project", "todo-cli"])
            .args(args)
            .current_dir(&self.root)
            .env("FACTORY_SERVER", &server.address)
            .env("HOME", &self.root)
            .output()
            .unwrap()
    }
}

struct Served {
    process: Child,
    address: String,
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
