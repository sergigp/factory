//! Runs the real `factory serve` over a factory in a temp directory, with a
//! script in the place of the agent and of `gh`, and follows one agent from
//! the moment the server starts it by itself to the moment the server is
//! told to stop. It lives in its own test binary because it spawns
//! processes.

use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(30);

#[test]
fn it_should_start_an_agent_by_itself_and_stop_it_when_it_is_told_to_stop() {
    start_an_agent_and_stop_the_server_with("TERM");
}

#[test]
fn it_should_stop_its_agent_when_its_terminal_goes() {
    start_an_agent_and_stop_the_server_with("HUP");
}

fn start_an_agent_and_stop_the_server_with(signal: &str) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let factory_at = Factory::set_up(&root);
    let mut server = factory_at.serve();

    let planned = [
        factory_at.run(&server.address, &["add", "Add due dates"]),
        factory_at.run(&server.address, &["plan", "add-due-dates"]),
    ];
    let (agent, child, told) = factory_at.agent_started();
    let scheduler = factory_at.run(&server.address, &["scheduler", "status", "--json"]);
    let stopped = server.stop_with(signal);

    assert_eq!(planned.map(|output| output.status.success()), [true, true]);
    assert_eq!(told, format!("http://{}", server.address));
    assert_eq!(
        running(&scheduler.stdout),
        vec![("todo-cli".to_string(), "add-due-dates".to_string())]
    );
    assert_eq!(stopped, Some(0));
    assert!(!is_alive(&agent), "the agent outlived the server");
    assert!(
        is_gone(&child),
        "what the agent started outlived the server"
    );
    assert_eq!(
        factory_at.task(),
        ("planning".to_string(), serde_json::Value::Null, 0)
    );
}

/// A factory in a temp directory, set up for one repository named
/// `todo-cli`, whose agent is a script that says it started and then stays.
struct Factory {
    root: PathBuf,
}

impl Factory {
    fn set_up(root: &Path) -> Self {
        let factory = Self {
            root: root.to_path_buf(),
        };
        let repository = factory.repository();
        std::fs::create_dir_all(&repository).unwrap();
        git(
            &repository,
            &["init", "--quiet", "--initial-branch", "main"],
        );
        git(
            &repository,
            &["commit", "--quiet", "--allow-empty", "--message", "start"],
        );
        script(&factory.bin().join("gh"), "exit 0");
        script(
            &factory.bin().join("agent"),
            &format!(
                "[ \"$3\" = \"--output-format\" ] && [ \"$4\" = \"text\" ] && exit 1\nsleep 60 &\necho \"$$ $! $FACTORY_SERVER\" > {started}.part\nmv {started}.part {started}\nwait",
                started = factory.started().display()
            ),
        );
        let project = factory.home().join("todo-cli");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(
            project.join("config.toml"),
            format!(
                "repository = \"{}\"\nbase_branch = \"main\"\n\n[planning]\nplaybook = \"planning\"\n\n\
                 [building]\nplaybook = \"building\"\n\n[verification]\nplaybook = \"verification\"\n\n\
                 [publishing]\nplaybook = \"publishing\"\n\n[revise]\nplaybook = \"revise\"\n\n\
                 [agent]\ncommand = \"{}\"\n",
                repository.display(),
                factory.bin().join("agent").display()
            ),
        )
        .unwrap();
        let playbooks = factory.home().join("playbooks");
        std::fs::create_dir_all(&playbooks).unwrap();
        for phase in [
            "planning",
            "building",
            "verification",
            "publishing",
            "revise",
        ] {
            std::fs::write(
                playbooks.join(format!("{phase}.md")),
                format!("---\nname: {phase}\nphase: {phase}\n---\n\n# {phase}\n"),
            )
            .unwrap();
        }
        factory
    }

    fn home(&self) -> PathBuf {
        self.root.join("home")
    }

    fn repository(&self) -> PathBuf {
        self.root.join("todo-cli")
    }

    fn bin(&self) -> PathBuf {
        self.root.join("bin")
    }

    /// The file the agent writes once it runs: its process and the server
    /// it was told of.
    fn started(&self) -> PathBuf {
        self.root.join("agent-started")
    }

    /// Starts the server, which finds the scripts before any real `gh`,
    /// and waits until it says where it listens.
    fn serve(&self) -> Served {
        let path = std::env::join_paths(
            std::iter::once(self.bin())
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        )
        .unwrap();
        let mut process = Command::new(env!("CARGO_BIN_EXE_factory"))
            .args(["serve", "--listen", "127.0.0.1:0"])
            .env("FACTORY_HOME", self.home())
            .env("PATH", path)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut output = BufReader::new(process.stdout.take().unwrap());
        let (say, hear) = mpsc::channel();
        std::thread::spawn(move || {
            let mut said = String::new();
            let _ = output.read_line(&mut said);
            let _ = say.send(said);
        });
        let said = hear
            .recv_timeout(LONG)
            .expect("the server did not say where it listens");
        let address = said
            .trim()
            .strip_prefix("factory server listening on http://")
            .unwrap()
            .to_string();
        Served { process, address }
    }

    /// Runs the command line on the project, from a directory that is no
    /// repository, as a client of the server at `server`.
    fn run(&self, server: &str, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_factory"))
            .args(["--project", "todo-cli"])
            .args(args)
            .current_dir(&self.root)
            .env("FACTORY_SERVER", server)
            .env("HOME", &self.root)
            .output()
            .unwrap()
    }

    /// Waits for the agent to say it started: its process, the process it
    /// started itself, and the server it was told of.
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn agent_started(&self) -> (String, String, String) {
        let waiting = Instant::now();
        while !self.started().exists() {
            assert!(waiting.elapsed() < LONG, "no agent was started");
            std::thread::sleep(Duration::from_millis(20));
        }
        let said = std::fs::read_to_string(self.started()).unwrap();
        let said: Vec<&str> = said.trim().split(' ').collect();
        (
            said[0].to_string(),
            said[1].to_string(),
            said[2].to_string(),
        )
    }

    /// The task's phase, why it is blocked and its failed gates, as its
    /// record says.
    fn task(&self) -> (String, serde_json::Value, u64) {
        let record = self.home().join("todo-cli/tasks/add-due-dates/task.json");
        let task: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(record).unwrap()).unwrap();
        (
            task["phase"].as_str().unwrap().to_string(),
            task["blocked"].clone(),
            task["failed_gates"].as_u64().unwrap(),
        )
    }
}

struct Served {
    process: Child,
    address: String,
}

impl Served {
    /// Sends the server a signal that asks it to end, as a service manager
    /// or a terminal that closes does, and waits for it: the status it
    /// exited with.
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn stop_with(&mut self, signal: &str) -> Option<i32> {
        let asked = Command::new("kill")
            .args([&format!("-{signal}"), &self.process.id().to_string()])
            .status()
            .unwrap();
        assert!(asked.success());
        let waiting = Instant::now();
        loop {
            if let Some(status) = self.process.try_wait().unwrap() {
                return status.code();
            }
            assert!(waiting.elapsed() < LONG, "the server did not stop");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn is_alive(process: &str) -> bool {
    Command::new("kill")
        .args(["-0", process])
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

/// Waits for a process nobody collects here to be gone: once killed it
/// still counts, for a moment, until whoever adopted it collects it.
#[expect(
    clippy::disallowed_methods,
    reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
)]
fn is_gone(process: &str) -> bool {
    let waiting = Instant::now();
    while is_alive(process) {
        if waiting.elapsed() > LONG {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// The project and the task of each run a scheduler's status shows.
fn running(status: &[u8]) -> Vec<(String, String)> {
    let view: serde_json::Value = serde_json::from_slice(status).unwrap();
    view["running"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            (
                run["project"].as_str().unwrap().to_string(),
                run["task"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn git(repository: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args([
            "-c",
            "user.name=factory",
            "-c",
            "user.email=factory@example.test",
        ])
        .args(args)
        .current_dir(repository)
        .status()
        .unwrap();
    assert!(done.success());
}

fn script(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        format!("#!/bin/sh\n[ -n \"$FACTORY_TEST_PROBE\" ] && exit 0\n{body}\n"),
    )
    .unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    wait_until_runnable(path);
}

/// The other test of this binary may fork while a script is being written:
/// its child holds the script open until it execs, and running the script
/// meanwhile fails with "Text file busy". The probe runs it without its body.
#[expect(
    clippy::disallowed_methods,
    reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
)]
fn wait_until_runnable(script: &Path) {
    const TEXT_FILE_BUSY: i32 = 26;
    while let Err(error) = Command::new(script).env("FACTORY_TEST_PROBE", "1").output() {
        assert_eq!(error.raw_os_error(), Some(TEXT_FILE_BUSY), "{error}");
        std::thread::sleep(Duration::from_millis(5));
    }
}
