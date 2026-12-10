//! Runs the real binary against a real `factory serve` the way a person
//! on a phone uses it: tasks by number, short texts, nothing but what
//! the person needs. It lives in its own test binary because it spawns
//! processes.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use factory_core::domain::question::question_status::QuestionStatus;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_number::TaskNumber;
use factory_core::infrastructure::repositories::file_question_repository::{
    FileQuestionRepository, QuestionRepository,
};
use factory_core::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
use factory_core::test_support::{question, slug, task_in};

#[test]
fn it_should_list_show_status_and_answer_a_task_by_number() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server);

    let list = printed(factory.run(&server, &["list"]));
    let show = printed(factory.run(&server, &["show", "#1", "request"]));
    let status = printed(factory.run(&server, &["status", "1"]));
    let answer = printed(factory.run(&server, &["answer", "1", "Q1=a"]));

    // The task was made on the fixed date of the tests, so its age is long.
    let (code, rows, stderr) = list;
    assert_eq!((code, stderr), (Some(0), String::new()));
    assert!(
        rows.starts_with("#1  planning  needs you · ") && rows.ends_with("d  add-due-dates\n"),
        "{rows}"
    );
    assert_eq!(
        show,
        (Some(0), "Add due dates\n".to_string(), String::new())
    );
    let (code, text, stderr) = status;
    assert_eq!((code, stderr), (Some(0), String::new()));
    assert!(
        text.starts_with("#1 add-due-dates\nplanning · needs you · "),
        "{text}"
    );
    assert!(text.contains("blocked: a question\n"), "{text}");
    assert!(
        text.contains("open:\n  Q1  What happens to a todo that is already done?\n"),
        "{text}"
    );
    assert!(!text.contains('\x1b'), "{text}");
    assert_eq!(
        answer,
        (
            Some(0),
            "#1 answered Q1 · planning resumes\n".to_string(),
            String::new()
        )
    );
}

#[test]
fn it_should_hide_agent_verbs_from_help() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();

    let top = printed(factory.run(&server, &["--help"])).1;
    let hidden = printed(factory.run(&server, &["report", "--help"]));
    let question = printed(factory.run(&server, &["question", "--help"])).1;

    let verbs: Vec<&str> = top
        .lines()
        .skip_while(|line| !line.starts_with("Commands:"))
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    for shown in ["status", "answer", "show", "attach", "list"] {
        assert!(verbs.contains(&shown), "{shown} in {verbs:?}");
    }
    for hidden_verb in ["report", "gate", "advance", "instructions", "comment"] {
        assert!(!verbs.contains(&hidden_verb), "{hidden_verb} in {verbs:?}");
    }
    assert_eq!(hidden.0, Some(0));
    assert!(hidden.1.contains("Usage: factory report"), "{}", hidden.1);
    assert!(!question.contains("  add"), "{question}");
}

#[test]
fn it_should_add_the_full_status_and_the_cost_only_when_asked() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server);

    let (full_code, full, _) = printed(factory.run(&server, &["status", "1", "--full"]));
    let cost = printed(factory.run(&server, &["status", "1", "--cost"]));

    assert_eq!(full_code, Some(0));
    assert!(full.contains("description:\n  Add due dates\n"), "{full}");
    assert!(
        full.ends_with("all next steps:\n  factory answer add-due-dates\n"),
        "{full}"
    );
    assert!(!full.contains("cost:"), "{full}");
    let (code, text, stderr) = cost;
    assert_eq!((code, stderr), (Some(0), String::new()));
    assert!(
        text.ends_with("next:\n  factory answer 1\ncost:\n  total  $0.00\n"),
        "{text}"
    );
    assert!(!text.contains("description:"), "{text}");
}

#[test]
fn it_should_print_history_and_log_as_json_or_with_absolute_times_when_asked() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server);

    let shown = [
        printed(factory.run(&server, &["history", "1", "--json"])),
        printed(factory.run(&server, &["history", "1", "--absolute"])),
        printed(factory.run(&server, &["log", "1", "--json"])),
        printed(factory.run(&server, &["log", "1", "--absolute"])),
    ];

    let absolute = "2026-01-01 00:00:00  [backlog]  created\n";
    assert_eq!(
        shown,
        [
            (
                Some(0),
                "[\n  {\n    \"at\": \"2026-01-01T00:00:00+00:00\",\n    \"event\": \"created\",\n    \
                 \"from\": \"backlog\",\n    \"to\": \"backlog\",\n    \"note\": null\n  }\n]\n"
                    .to_string(),
                String::new()
            ),
            (Some(0), absolute.to_string(), String::new()),
            (
                Some(0),
                "{\n  \"slug\": \"add-due-dates\",\n  \"entries\": [\n    {\n      \
                 \"kind\": \"history\",\n      \"at\": \"2026-01-01T00:00:00+00:00\",\n      \
                 \"phase\": \"backlog\",\n      \"event\": \"created\",\n      \
                 \"from\": \"backlog\",\n      \"to\": \"backlog\",\n      \"note\": null,\n      \
                 \"details\": null\n    }\n  ]\n}\n"
                    .to_string(),
                String::new()
            ),
            (Some(0), absolute.to_string(), String::new()),
        ]
    );
}

#[test]
fn it_should_send_only_the_answers_given_off_a_terminal() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server);

    let answer = printed(factory.run(&server, &["answer", "1"]));

    assert_eq!(
        answer,
        (
            Some(1),
            String::new(),
            "error: Q1 wait(s) for an answer: factory answer add-due-dates Q1=<answer>\n"
                .to_string()
        )
    );
}

#[test]
fn it_should_say_in_a_line_what_add_and_cancel_did() {
    let temp = tempfile::tempdir().unwrap();
    let factory = Factory::set_up(temp.path());
    let server = factory.serve();
    factory.seed(&server);

    let said = [
        printed(factory.run(&server, &["add", "Add tags to todos"])),
        printed(factory.run(&server, &["cancel", "2"])),
    ];

    assert_eq!(
        said,
        [
            (
                Some(0),
                "#2 added · backlog · needs you · <1m\n".to_string(),
                String::new()
            ),
            (Some(0), "#2 cancelled\n".to_string(), String::new()),
        ]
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

/// A factory in a temp directory, set up for one project named `todo-cli`.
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
        std::fs::write(
            factory.paths().config_file(),
            format!(
                "repository = \"{}\"\nbase_branch = \"main\"\n\n[agent]\ncommand = \"false\"\n",
                factory.paths().root().display()
            ),
        )
        .unwrap();
        factory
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

    /// Pauses the scheduler, so no agent starts, then writes task 1,
    /// blocked on an open question.
    fn seed(&self, server: &Served) {
        let paused = self.run(server, &["scheduler", "pause"]);
        assert!(paused.status.success(), "the scheduler was not paused");
        let blocked = Task {
            blocked: Some("a question".to_string()),
            ..task_in(Phase::Planning).with_number(TaskNumber::new(1).unwrap())
        };
        FileTaskRepository::new(self.paths())
            .save(&blocked)
            .unwrap();
        FileQuestionRepository::new(self.paths())
            .save(&slug(), &question("Q1", QuestionStatus::Open))
            .unwrap();
    }

    /// Runs the command line on the project, from a directory that is no
    /// repository, as a client of `server`, with stdout piped.
    fn run(&self, server: &Served, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_factory"))
            .args(["--project", "todo-cli"])
            .args(args)
            .current_dir(&self.root)
            .env("FACTORY_SERVER", &server.address)
            .env("HOME", &self.root)
            .env_remove("NO_COLOR")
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
