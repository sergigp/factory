use std::io::Write;
use std::sync::mpsc;
use std::thread;

use super::client::Client;
use super::console::Console;
use super::error::{CliError, CliErrorCode};
use super::outcome_line::{heading, name_of};
use super::style::Tone;
use super::transcript::{Transcript, TranscriptLine};
use super::transport::LogLine;
use super::waiting_label::painted_label;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::task_view::TaskView;

/// How many lines of the log come first, before it goes live.
const TAIL: usize = 20;

/// What the two streams the attach reads say.
enum Heard {
    Log(Result<LogLine, CliError>),
    Event,
    EventsFailed,
}

/// Follows the task's session log and events until the log ends. It starts
/// and stops nothing.
pub fn run(
    client: &Client,
    console: &Console,
    task: String,
    json: bool,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let first: TaskView = client.query(Query::Status { task: task.clone() })?;
    let log = match client.log_lines(&task, TAIL) {
        Ok(log) => log,
        Err(error) if error.code == CliErrorCode::Known(ErrorCode::LogNotFound) => {
            say(
                out,
                &format!("no agent has worked on {} yet", name_of(&first)),
            )?;
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    let events = client.events(&task)?;
    let (sender, heard) = mpsc::channel();
    let logs = sender.clone();
    thread::spawn(move || {
        for line in log {
            let over = !matches!(line, Ok(LogLine::Line(_)));
            if logs.send(Heard::Log(line)).is_err() || over {
                return;
            }
        }
    });
    thread::spawn(move || {
        for event in events {
            let heard = match event {
                Ok(_) => Heard::Event,
                Err(_) => Heard::EventsFailed,
            };
            if sender.send(heard).is_err() {
                return;
            }
        }
    });

    let agent_runs = first.agent_running;
    if !json && agent_runs {
        say(out, &header(&first, console))?;
    }
    let mut transcript = Transcript::new();
    let mut shown = state_of(&first);
    let mut events_follow = true;
    while let Ok(message) = heard.recv() {
        match message {
            Heard::Log(Err(error)) => return Err(error),
            Heard::Log(Ok(LogLine::Line(line))) if json => say(out, &line)?,
            Heard::Log(Ok(LogLine::Line(line))) => {
                let (next, lines) = transcript.read(&line);
                transcript = next;
                for line in lines {
                    say(out, &printed(&line, console))?;
                }
            }
            Heard::Log(Ok(LogLine::End)) => {
                if !json {
                    let now: TaskView = client.query(Query::Status { task })?;
                    let label = painted_label(&now, console);
                    let ending = if agent_runs {
                        format!(
                            "session over · {} now {} · {label}",
                            name_of(&now),
                            now.phase
                        )
                    } else {
                        format!(
                            "no agent runs {} now · {} · {label}",
                            name_of(&now),
                            now.phase
                        )
                    };
                    say(out, &ending)?;
                }
                return Ok(());
            }
            Heard::Event if !json && events_follow => {
                let now: TaskView = client.query(Query::Status { task: task.clone() })?;
                if state_of(&now) != shown {
                    shown = state_of(&now);
                    say(
                        out,
                        &format!("→ {} · {}", now.phase, painted_label(&now, console)),
                    )?;
                }
            }
            Heard::Event => {}
            Heard::EventsFailed => events_follow = false,
        }
    }
    Err(CliError::new(
        ErrorCode::Internal,
        "the streams of the task ended",
    ))
}

fn header(task: &TaskView, console: &Console) -> String {
    format!(
        "{}\n{} · {}",
        console.style.cut(0, &heading(task)),
        task.phase,
        painted_label(task, console)
    )
}

/// What a move of the task changes: its phase and who it waits on.
fn state_of(task: &TaskView) -> (String, String) {
    (task.phase.clone(), task.waits_on.clone())
}

fn printed(line: &TranscriptLine, console: &Console) -> String {
    let cut = console.style.cut(0, &line.text());
    match line {
        TranscriptLine::Failed(_) => console.style.paint(Tone::Failure, &cut),
        _ => cut,
    }
}

fn say(out: &mut dyn Write, text: &str) -> Result<(), CliError> {
    writeln!(out, "{text}").map_err(|error| CliError::from(anyhow::Error::from(error)))?;
    out.flush()
        .map_err(|error| CliError::from(anyhow::Error::from(error)))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;
    use crate::cli::http_transport::HttpTransport;
    use crate::cli::report;
    use crate::cli::server_address::{AddressSource, ServerAddress};
    use crate::cli::style::Style;
    use crate::cli::test_support::{
        SLUG, api_with_agents, client, client_of, console, numbered, ready_for_agents, serve, slug,
        task_in, task_repository, waiting_on_an_agent,
    };
    use factory_core::api::command::RiskInput;
    use factory_core::api::project_selector::ProjectSelector;
    use factory_core::domain::agent::agent_exit::AgentExit;
    use factory_core::domain::agent::agent_session::AgentSession;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::test_support::eventually;

    #[test]
    fn it_should_follow_the_agent_until_its_session_ends() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(waiting_on_an_agent(), 29)]);
        let (release, script) = writes_then_waits(concat!(
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"cargo test"}}]}}"#,
            "\n",
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","is_error":true,"content":"error[E0425]: cannot find value"}]}}"#,
            "\n",
            r#"{"type":"result","duration_ms":75000,"num_turns":52,"total_cost_usd":1.84}"#,
            "\n"
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![script]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let client = client_of(&server, here(&dir));
        crate::cli::run::run(&client, SLUG.to_string()).unwrap();
        let printed = Printed::default();
        let mut out = printed.clone();
        let watcher = printed.clone();
        let releasing = std::thread::spawn(move || {
            watcher.wait_for("session ended");
            release.send(()).unwrap();
        });

        let result = run(&client, &console(), SLUG.to_string(), false, &mut out);

        releasing.join().unwrap();
        assert_eq!(result, Ok(()));
        // The move that ends the session may be told before or after its end.
        let without_moves: String = printed
            .text()
            .lines()
            .filter(|line| !line.starts_with('→'))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(
            without_moves,
            "#29 add-due-dates\n\
             planning · agent · <1m\n\
             Bash: cargo test\n\
             \x20 failed: error[E0425]: cannot find value\n\
             session ended · 1m 15s · 52 turns · $1.84\n\
             session over · #29 now planning · queued\n"
        );
    }

    #[test]
    fn it_should_print_when_the_task_moves_while_attached() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(waiting_on_an_agent(), 29)]);
        let (release, script) = writes_then_waits(concat!(
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"cargo test"}}]}}"#,
            "\n"
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![script]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let client = client_of(&server, here(&dir));
        crate::cli::run::run(&client, SLUG.to_string()).unwrap();
        let printed = Printed::default();
        let mut out = printed.clone();
        let watcher = printed.clone();
        let (address, project) = (server.addresses()[0].to_string(), here(&dir));
        let moving = std::thread::spawn(move || {
            let address = ServerAddress::new(&address, AddressSource::Variable);
            let reporter = Client::new(Box::new(HttpTransport::new(address)), project);
            watcher.wait_for("Bash: cargo test");
            report::run(
                &reporter,
                SLUG.to_string(),
                "needs-human".to_string(),
                Some("why".to_string()),
                RiskInput::default(),
            )
            .unwrap();
            watcher.wait_for("→ planning");
            release.send(()).unwrap();
        });

        run(&client, &console(), SLUG.to_string(), false, &mut out).unwrap();

        moving.join().unwrap();
        assert!(
            printed
                .text()
                .contains("Bash: cargo test\n→ planning · needs you · <1m\n"),
            "{}",
            printed.text()
        );
    }

    #[test]
    fn it_should_print_a_move_once_if_only_the_agent_stops() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(waiting_on_an_agent(), 29)]);
        let (release, script) = writes_then_waits(concat!(
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"cargo test"}}]}}"#,
            "\n"
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![script]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let client = client_of(&server, here(&dir));
        crate::cli::run::run(&client, SLUG.to_string()).unwrap();
        let printed = Printed::default();
        let mut out = printed.clone();
        let watcher = printed.clone();
        let (address, project) = (server.addresses()[0].to_string(), here(&dir));
        let moving = std::thread::spawn(move || {
            let address = ServerAddress::new(&address, AddressSource::Variable);
            let reporter = Client::new(Box::new(HttpTransport::new(address)), project);
            watcher.wait_for("Bash: cargo test");
            report::run(
                &reporter,
                SLUG.to_string(),
                "needs-human".to_string(),
                Some("why".to_string()),
                RiskInput::default(),
            )
            .unwrap();
            watcher.wait_for("→ planning");
            release.send(()).unwrap();
        });

        run(&client, &console(), SLUG.to_string(), false, &mut out).unwrap();

        moving.join().unwrap();
        let moves: Vec<String> = printed
            .text()
            .lines()
            .filter(|line| line.starts_with('→'))
            .map(String::from)
            .collect();
        assert_eq!(moves, vec!["→ planning · needs you · <1m".to_string()]);
    }

    #[test]
    fn it_should_show_the_last_session_if_no_agent_runs() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(task_in(Phase::Building), 29)]);
        log_file(&dir, &format!("{TOOL_CALL}\n"));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let mut out = Vec::new();

        run(
            &client_of(&server, here(&dir)),
            &console(),
            SLUG.to_string(),
            false,
            &mut out,
        )
        .unwrap();

        assert_eq!(
            String::from_utf8(out).unwrap(),
            "Bash: cargo test\nno agent runs #29 now · building · queued\n"
        );
    }

    #[test]
    fn it_should_say_no_agent_has_worked_on_the_task() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(task_in(Phase::Building), 29)]);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let mut out = Vec::new();

        let result = run(
            &client_of(&server, here(&dir)),
            &console(),
            SLUG.to_string(),
            false,
            &mut out,
        );

        assert_eq!(result, Ok(()));
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "no agent has worked on #29 yet\n"
        );
    }

    #[test]
    fn it_should_fail_to_attach_without_a_server() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[numbered(task_in(Phase::Building), 29)]);
        let mut out = Vec::new();

        let result = run(&client(&dir), &console(), SLUG.to_string(), false, &mut out);

        assert_eq!(
            (result, String::from_utf8(out).unwrap()),
            (
                Err(CliError::new(
                    ErrorCode::Internal,
                    "only a factory server runs agents: there is none in this process"
                )),
                String::new()
            )
        );
    }

    #[test]
    fn it_should_paint_failed_results_red() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(task_in(Phase::Building), 29)]);
        log_file(&dir, &format!("{TOOL_CALL}\n{FAILED_RESULT}\n"));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let colour = Console {
            style: Style::new(60, true),
            ..console()
        };
        let mut out = Vec::new();

        run(
            &client_of(&server, here(&dir)),
            &colour,
            SLUG.to_string(),
            false,
            &mut out,
        )
        .unwrap();

        assert_eq!(
            String::from_utf8(out).unwrap(),
            "Bash: cargo test\n\
             \x1b[31m  failed: error[E0425]: cannot find value\x1b[0m\n\
             no agent runs #29 now · building · queued\n"
        );
    }

    #[test]
    fn it_should_print_only_raw_lines_as_json_while_the_task_moves() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(waiting_on_an_agent(), 29)]);
        let (release, script) = writes_then_waits(concat!(
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"cargo test"}}]}}"#,
            "\n"
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![script]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let client = client_of(&server, here(&dir));
        crate::cli::run::run(&client, SLUG.to_string()).unwrap();
        let printed = Printed::default();
        let mut out = printed.clone();
        let watcher = printed.clone();
        let (address, project) = (server.addresses()[0].to_string(), here(&dir));
        let moving = std::thread::spawn(move || {
            let address = ServerAddress::new(&address, AddressSource::Variable);
            let reporter = Client::new(Box::new(HttpTransport::new(address)), project);
            watcher.wait_for("cargo test");
            report::run(
                &reporter,
                SLUG.to_string(),
                "needs-human".to_string(),
                Some("why".to_string()),
                RiskInput::default(),
            )
            .unwrap();
            release.send(()).unwrap();
        });

        run(&client, &console(), SLUG.to_string(), true, &mut out).unwrap();

        moving.join().unwrap();
        assert_eq!(printed.text(), format!("{TOOL_CALL}\n"));
    }

    #[test]
    fn it_should_print_raw_lines_as_json() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[numbered(task_in(Phase::Building), 29)]);
        log_file(&dir, &format!("{TOOL_CALL}\nnot json\n"));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 0);
        let mut out = Vec::new();

        run(
            &client_of(&server, here(&dir)),
            &console(),
            SLUG.to_string(),
            true,
            &mut out,
        )
        .unwrap();

        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!("{TOOL_CALL}\nnot json\n")
        );
    }

    const LONG: Duration = Duration::from_secs(10);
    const TOOL_CALL: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"cargo test"}}]}}"#;
    const FAILED_RESULT: &str = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","is_error":true,"content":"error[E0425]: cannot find value"}]}}"#;

    /// What attach prints, read by the test while attach still runs.
    #[derive(Clone, Default)]
    struct Printed(Arc<Mutex<Vec<u8>>>);

    impl Write for Printed {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Printed {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }

        fn wait_for(&self, needle: &str) {
            let seen = eventually(LONG, || self.text().contains(needle));
            assert!(seen, "{needle} in {}", self.text());
        }
    }

    fn here(dir: &TestFactoryDir) -> ProjectSelector {
        ProjectSelector::directory(dir.paths().root())
    }

    type Script = Box<dyn Fn(&AgentSession) -> AgentExit + Send + Sync>;

    /// An agent that writes `lines` to its log, then waits to be released.
    fn writes_then_waits(lines: &'static str) -> (std::sync::mpsc::Sender<()>, Script) {
        let (release, held) = std::sync::mpsc::channel::<()>();
        let held = Mutex::new(held);
        (
            release,
            Box::new(move |session| {
                std::fs::create_dir_all(session.log.path.parent().unwrap()).unwrap();
                std::fs::write(&session.log.path, lines).unwrap();
                let _ = held.lock().unwrap().recv_timeout(LONG);
                AgentExit::Completed
            }),
        )
    }

    fn log_file(dir: &TestFactoryDir, content: &str) {
        let logs = dir.paths().agent_logs_dir(&slug());
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::write(logs.join("20260102T000000Z-building.jsonl"), content).unwrap();
    }
}
