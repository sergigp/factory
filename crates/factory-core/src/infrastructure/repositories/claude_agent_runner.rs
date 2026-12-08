use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use chrono::{DateTime, Utc};
use indexmap::IndexMap;
use serde::Serialize;

use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::agent_session::AgentSession;
use crate::domain::agent::mcp_server::McpServer;
use crate::domain::task::phase::Phase;
use crate::infrastructure::shared::agent_host::AgentHost;

const POLL: Duration = Duration::from_millis(200);
/// The `api_error` of a session's `result` line when Claude's usage limit was reached.
const USAGE_LIMIT_REACHED: &str = "usage_limit_reached";
const STOPPED_FOR_CANCEL: &str = "the agent was stopped: its task was cancelled";
const NOT_STARTED_FOR_CANCEL: &str = "the agent was not started: its task was cancelled";
/// The `type` of the log's first line, which the factory writes itself.
const SESSION_RECORD: &str = "factory_session";

/// The log's first line: the phase and what its agent runs with.
#[derive(Serialize)]
struct SessionRecord<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    phase: Phase,
    model: Option<&'a str>,
    effort: Option<&'a str>,
    tools: Option<&'a [String]>,
    mcp_servers: Option<Vec<&'a str>>,
}

pub trait AgentRunner: Send + Sync {
    /// Fails if no agent can be started on this machine, saying why.
    fn check(&self) -> anyhow::Result<()>;
    /// Runs the agent to its end and says how its session ended.
    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit>;
    /// Whether the session's worktree is there for the agent to work in.
    fn finds_worktree(&self, session: &AgentSession) -> bool;
}

/// Runs each session as a headless Claude Code process in the task's
/// worktree, writing everything it prints to the session's log. The
/// process leads a group of its own, so it and whatever it started are
/// stopped together, and only by the factory: a Ctrl-C meant for the
/// factory does not reach them behind its back.
pub struct ClaudeAgentRunner {
    command: String,
    host: AgentHost,
}

impl ClaudeAgentRunner {
    pub fn new(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            host: AgentHost::default(),
        }
    }

    /// Starts the agents with the host's variables in their environment,
    /// and stops them when the host stops.
    pub fn hosted_by(self, host: AgentHost) -> Self {
        Self { host, ..self }
    }
}

impl AgentRunner for ClaudeAgentRunner {
    fn check(&self) -> anyhow::Result<()> {
        if is_program(&self.command) {
            return Ok(());
        }
        bail!(
            "the agent's command `{}` was not found; install it, or set `command` under \
             [agent] in the config",
            self.command
        )
    }

    /// Fails, with nothing said about how the session ended, if the host
    /// is stopping or stops the session for its task's cancel, also when
    /// the agent ended by itself meanwhile: what it left is for the next
    /// session, if any, and nothing is counted against the task.
    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        if self.host.is_stopping() {
            bail!("the agent was not started: the factory is stopping");
        }
        if self.host.stops_session(&session.log.path) {
            bail!(NOT_STARTED_FOR_CANCEL);
        }
        let child = self.spawn(session)?;
        let exit = wait(child, session, &self.host)?;
        Ok(match exit {
            AgentExit::Completed | AgentExit::Failed(_) => {
                with_usage_limit(exit, &session.log.path)
            }
            AgentExit::TimedOut | AgentExit::UsageLimited(_) => exit,
        })
    }

    fn finds_worktree(&self, session: &AgentSession) -> bool {
        session.worktree.exists()
    }
}

impl ClaudeAgentRunner {
    fn spawn(&self, session: &AgentSession) -> anyhow::Result<Child> {
        let mut log = create_log(session)?;
        write_session_record(&mut log, session)?;
        let errors = log.try_clone().context("could not open the agent's log")?;
        Command::new(&self.command)
            .args(self.arguments(session))
            .current_dir(&session.worktree)
            .env("PATH", path_with_this_binary())
            .envs(self.host.environment().iter().cloned())
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(errors)
            .spawn()
            .with_context(|| {
                format!(
                    "could not start the agent with `{}` in {}",
                    self.command,
                    session.worktree.display()
                )
            })
    }

    /// Nobody is present to approve a tool, so the session only gets the
    /// tools the project allows and is refused the rest without asking.
    fn arguments(&self, session: &AgentSession) -> Vec<OsString> {
        let fixed = [
            "--print".into(),
            session.prompt.clone().into(),
            "--output-format".into(),
            "stream-json".into(),
            "--verbose".into(),
            "--permission-mode".into(),
            "dontAsk".into(),
            "--allowedTools".into(),
            session.allowed_tools.join(",").into(),
            "--add-dir".into(),
            session.task_dir.clone().into_os_string(),
        ];
        let model = session
            .model
            .iter()
            .flat_map(|model| ["--model".into(), OsString::from(model)]);
        let effort = session
            .effort
            .iter()
            .flat_map(|effort| ["--effort".into(), OsString::from(effort)]);
        let tools = session
            .tools
            .iter()
            .flat_map(|tools| ["--tools".into(), OsString::from(tools.join(","))]);
        let mcp_servers = session.mcp_servers.iter().flat_map(|servers| {
            let config = (!servers.is_empty())
                .then(|| ["--mcp-config".into(), OsString::from(mcp_config(servers))]);
            ["--strict-mcp-config".into()]
                .into_iter()
                .chain(config.into_iter().flatten())
        });
        fixed
            .into_iter()
            .chain(model)
            .chain(effort)
            .chain(tools)
            .chain(mcp_servers)
            .collect()
    }
}

/// Whether the command names a file, or a program in one of the folders of
/// `PATH`.
fn is_program(command: &str) -> bool {
    let path = Path::new(command);
    if path.components().count() > 1 {
        return path.is_file();
    }
    std::env::var_os("PATH")
        .is_some_and(|folders| std::env::split_paths(&folders).any(|dir| dir.join(path).is_file()))
}

/// Writes the session's settings as the log's first line, so whoever reads
/// the log knows what the agent ran with.
fn write_session_record(log: &mut File, session: &AgentSession) -> anyhow::Result<()> {
    let record = SessionRecord {
        kind: SESSION_RECORD,
        phase: session.phase,
        model: session.model.as_deref(),
        effort: session.effort.as_deref(),
        tools: session.tools.as_deref(),
        mcp_servers: session
            .mcp_servers
            .as_ref()
            .map(|servers| servers.iter().map(|server| server.name.as_str()).collect()),
    };
    let line = serde_json::to_string(&record).context("could not write the session's record")?;
    writeln!(log, "{line}")
        .with_context(|| format!("could not write to {}", session.log.path.display()))
}

/// `{"mcpServers": {...}}`, the servers in the order given.
fn mcp_config(servers: &[McpServer]) -> String {
    let servers: IndexMap<&str, &serde_json::Value> = servers
        .iter()
        .map(|server| (server.name.as_str(), &server.definition))
        .collect();
    serde_json::to_string(&IndexMap::from([("mcpServers", servers)]))
        .expect("JSON values under string keys always serialize")
}

/// Each session gets a log of its own; one that is already there is added
/// to rather than replaced, so nothing an agent printed is lost.
fn create_log(session: &AgentSession) -> anyhow::Result<File> {
    if let Some(dir) = session.log.path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&session.log.path)
        .with_context(|| format!("could not open {}", session.log.path.display()))
}

/// The agent calls `factory` to read its task and report: it must find this
/// same binary, wherever it was installed.
fn path_with_this_binary() -> OsString {
    let current = std::env::var_os("PATH").unwrap_or_default();
    let own = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()));
    std::env::join_paths(own.into_iter().chain(std::env::split_paths(&current))).unwrap_or(current)
}

/// The exit the session's log tells: `UsageLimited` when its last `result`
/// line says `usage_limit_reached`, else `exit`. An unreadable log keeps `exit`.
fn with_usage_limit(exit: AgentExit, log: &Path) -> AgentExit {
    let Ok(text) = fs::read_to_string(log) else {
        return exit;
    };
    let lines: Vec<serde_json::Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let limited = lines
        .iter()
        .rev()
        .find(|line| line["type"] == "result")
        .is_some_and(|result| result["api_error"] == USAGE_LIMIT_REACHED);
    if limited {
        AgentExit::UsageLimited(usage_limit_reset(&lines))
    } else {
        exit
    }
}

/// `resetsAt` of the last `rate_limit_info` with status `rejected`, in a
/// `rate_limit_event` line or in `api_error_params`.
fn usage_limit_reset(lines: &[serde_json::Value]) -> Option<DateTime<Utc>> {
    lines
        .iter()
        .flat_map(|line| {
            let event = (line["type"] == "rate_limit_event").then(|| &line["rate_limit_info"]);
            [event, Some(&line["api_error_params"]["rate_limit_info"])]
        })
        .flatten()
        .filter(|info| info["status"] == "rejected")
        .filter_map(|info| info["resetsAt"].as_i64())
        .next_back()
        .and_then(|seconds| DateTime::from_timestamp(seconds, 0))
}

#[allow(
    clippy::disallowed_methods,
    reason = "polls a process or a lock, not a test's wait"
)]
fn wait(mut child: Child, session: &AgentSession, host: &AgentHost) -> anyhow::Result<AgentExit> {
    let timeout = session.timeout;
    let started = Instant::now();
    loop {
        let ended = child.try_wait().context("could not wait for the agent")?;
        if host.is_stopping() {
            stop(&mut child, host.stop_grace())?;
            bail!("the agent was stopped: the factory is stopping");
        }
        if host.stops_session(&session.log.path) {
            stop(&mut child, host.stop_grace())?;
            bail!(STOPPED_FOR_CANCEL);
        }
        if let Some(status) = ended {
            return Ok(if status.success() {
                AgentExit::Completed
            } else {
                AgentExit::Failed(status.code())
            });
        }
        if started.elapsed() >= timeout {
            signal_group(child.id(), libc::SIGKILL);
            child.wait().context("could not wait for the agent")?;
            return Ok(AgentExit::TimedOut);
        }
        thread::sleep(POLL.min(timeout));
    }
}

/// Asks the agent and what it started to end, waits until all of them
/// have or the grace is over, and kills whatever is left of them: one that
/// ignores the request does not outlive it.
#[allow(
    clippy::disallowed_methods,
    reason = "polls a process or a lock, not a test's wait"
)]
fn stop(child: &mut Child, grace: Duration) -> anyhow::Result<()> {
    let group = child.id();
    signal_group(group, libc::SIGTERM);
    let asked = Instant::now();
    let mut ended = false;
    while asked.elapsed() < grace {
        ended = ended || (child.try_wait().context("could not wait for the agent")?).is_some();
        if ended && !signal_group(group, 0) {
            return Ok(());
        }
        thread::sleep(POLL / 4);
    }
    signal_group(group, libc::SIGKILL);
    child.wait().context("could not wait for the agent")?;
    Ok(())
}

/// Sends a signal to the process group the agent leads: the agent and
/// every process it started that did not leave the group. `false` if the
/// group has no process left. Signal 0 sends nothing: it only asks.
fn signal_group(group: u32, signal: libc::c_int) -> bool {
    let Ok(group) = libc::pid_t::try_from(group) else {
        return false;
    };
    // SAFETY: `killpg` only takes two integers. The group is the one a
    // child of this process leads: its id is not given to another process
    // while the child is not waited for or a process of the group lives.
    unsafe { libc::killpg(group, signal) == 0 }
}

/// What a test has the agent do in place of a real session.
#[cfg(any(test, feature = "test-support"))]
pub type AgentScript = Box<dyn Fn(&AgentSession) -> AgentExit + Send + Sync>;

/// Agents held in memory: each session runs the next script, which acts on
/// the factory as a real agent would, and every session is remembered.
#[cfg(any(test, feature = "test-support"))]
pub struct InMemoryAgentRunner {
    /// Why no agent can be started, if none can.
    missing: Option<String>,
    /// Whether the sessions' worktree is there.
    worktree: bool,
    scripts: std::sync::Mutex<std::collections::VecDeque<AgentScript>>,
    sessions: std::sync::Mutex<Vec<AgentSession>>,
}

#[cfg(any(test, feature = "test-support"))]
impl InMemoryAgentRunner {
    pub fn with(scripts: Vec<AgentScript>) -> Self {
        Self {
            missing: None,
            worktree: true,
            scripts: std::sync::Mutex::new(scripts.into()),
            sessions: std::sync::Mutex::new(vec![]),
        }
    }

    /// A machine where the agent cannot be started.
    pub fn missing(problem: &str) -> Self {
        Self {
            missing: Some(problem.to_string()),
            ..Self::with(vec![])
        }
    }

    /// A machine where the session's worktree is gone.
    pub fn without_worktree(self) -> Self {
        Self {
            worktree: false,
            ..self
        }
    }

    /// The sessions that were started, in order.
    pub fn sessions(&self) -> Vec<AgentSession> {
        self.sessions.lock().unwrap().clone()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl AgentRunner for InMemoryAgentRunner {
    fn check(&self) -> anyhow::Result<()> {
        match &self.missing {
            Some(problem) => bail!("{problem}"),
            None => Ok(()),
        }
    }

    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        self.sessions.lock().unwrap().push(session.clone());
        let script = self.scripts.lock().unwrap().pop_front();
        match script {
            Some(script) => Ok(script(session)),
            None => anyhow::bail!(
                "an agent was started for {} with no script left",
                session.phase
            ),
        }
    }

    fn finds_worktree(&self, _session: &AgentSession) -> bool {
        self.worktree
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::domain::task::phase::Phase;
    use crate::domain::task::task_slug::TaskSlug;
    use crate::domain::task_log::session_log_location::SessionLogLocation;

    #[test]
    fn it_should_say_whether_the_agent_can_be_started() {
        let dir = tempfile::tempdir().unwrap();
        let installed = script(dir.path(), "true");
        let missing = dir.path().join("no-such-agent").display().to_string();

        let checks = [installed.as_str(), "sh", missing.as_str(), "no-such-agent"].map(|command| {
            ClaudeAgentRunner::new(command)
                .check()
                .map_err(|problem| problem.to_string())
        });

        assert_eq!(
            checks,
            [
                Ok(()),
                Ok(()),
                Err(format!(
                    "the agent's command `{missing}` was not found; install it, or set \
                     `command` under [agent] in the config"
                )),
                Err(
                    "the agent's command `no-such-agent` was not found; install it, or set \
                     `command` under [agent] in the config"
                        .to_string()
                ),
            ]
        );
    }

    #[test]
    fn it_should_run_the_agent_in_the_worktree_and_log_what_it_prints() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(
            dir.path(),
            "pwd; for argument in \"$@\"; do echo \"$argument\"; done",
        );
        let session = AgentSession {
            model: Some("opus".to_string()),
            ..session(dir.path(), Duration::from_secs(10))
        };
        let runner = ClaudeAgentRunner::new(agent);

        let exit = runner.run(&session).unwrap();

        assert_eq!(exit, AgentExit::Completed);
        assert_eq!(
            fs::read_to_string(&session.log.path).unwrap(),
            format!(
                "{{\"type\":\"factory_session\",\"phase\":\"building\",\"model\":\"opus\",\
                 \"effort\":null,\"tools\":null,\"mcp_servers\":null}}\n\
                 {}\n--print\ndo the phase\n--output-format\nstream-json\n--verbose\n\
                 --permission-mode\ndontAsk\n--allowedTools\nRead,Bash(git *)\n--add-dir\n{}\n\
                 --model\nopus\n",
                session.worktree.canonicalize().unwrap().display(),
                session.task_dir.display()
            )
        );
    }

    #[test]
    fn it_should_pass_no_setting_flag_a_session_does_not_set() {
        let dir = tempfile::tempdir().unwrap();
        let (agent, arguments) = records_arguments(dir.path());
        let session = session(dir.path(), Duration::from_secs(10));

        ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(arguments_of(&arguments), fixed_arguments(&session));
    }

    #[test]
    fn it_should_pass_the_sessions_effort_tools_and_mcp_servers_after_the_model() {
        let dir = tempfile::tempdir().unwrap();
        let (agent, arguments) = records_arguments(dir.path());
        let session = AgentSession {
            model: Some("sonnet".to_string()),
            effort: Some("medium".to_string()),
            tools: Some(vec!["Read".to_string(), "Bash".to_string()]),
            mcp_servers: Some(vec![
                McpServer {
                    name: "playwright".to_string(),
                    definition: serde_json::json!({"command": "npx", "args": ["@playwright/mcp"]}),
                },
                McpServer {
                    name: "docs".to_string(),
                    definition: serde_json::json!({"type": "http", "url": "http://docs.test"}),
                },
            ]),
            ..session(dir.path(), Duration::from_secs(10))
        };

        ClaudeAgentRunner::new(agent).run(&session).unwrap();

        let passed = arguments_of(&arguments);
        let (settings, mcp_config) = passed.split_at(passed.len() - 1);
        assert_eq!(
            settings.to_vec(),
            [
                fixed_arguments(&session),
                [
                    "--model",
                    "sonnet",
                    "--effort",
                    "medium",
                    "--tools",
                    "Read,Bash",
                    "--strict-mcp-config",
                    "--mcp-config",
                ]
                .map(String::from)
                .to_vec(),
            ]
            .concat()
        );
        let names_in_order: IndexMap<String, serde_json::Value> = serde_json::from_str::<
            IndexMap<String, IndexMap<String, serde_json::Value>>,
        >(&mcp_config[0])
        .unwrap()
        .shift_remove("mcpServers")
        .unwrap();
        assert_eq!(
            names_in_order.into_iter().collect::<Vec<_>>(),
            vec![
                (
                    "playwright".to_string(),
                    serde_json::json!({"command": "npx", "args": ["@playwright/mcp"]})
                ),
                (
                    "docs".to_string(),
                    serde_json::json!({"type": "http", "url": "http://docs.test"})
                ),
            ]
        );
    }

    #[test]
    fn it_should_pass_only_strict_mcp_config_for_no_mcp_servers() {
        let dir = tempfile::tempdir().unwrap();
        let (agent, arguments) = records_arguments(dir.path());
        let session = AgentSession {
            mcp_servers: Some(vec![]),
            ..session(dir.path(), Duration::from_secs(10))
        };

        ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(
            arguments_of(&arguments),
            [
                fixed_arguments(&session),
                vec!["--strict-mcp-config".to_string()]
            ]
            .concat()
        );
    }

    #[test]
    fn it_should_pass_an_empty_tools_argument_for_no_tools() {
        let dir = tempfile::tempdir().unwrap();
        let (agent, arguments) = records_arguments(dir.path());
        let session = AgentSession {
            tools: Some(vec![]),
            ..session(dir.path(), Duration::from_secs(10))
        };

        ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(
            arguments_of(&arguments),
            [
                fixed_arguments(&session),
                vec!["--tools".to_string(), String::new()]
            ]
            .concat()
        );
    }

    #[test]
    fn it_should_start_the_log_with_the_sessions_settings() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo hello");
        let session = AgentSession {
            model: Some("sonnet".to_string()),
            effort: Some("medium".to_string()),
            mcp_servers: Some(vec![]),
            ..session(dir.path(), Duration::from_secs(10))
        };

        ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(
            fs::read_to_string(&session.log.path).unwrap(),
            "{\"type\":\"factory_session\",\"phase\":\"building\",\"model\":\"sonnet\",\
             \"effort\":\"medium\",\"tools\":null,\"mcp_servers\":[]}\nhello\n"
        );
    }

    #[test]
    fn it_should_say_the_agent_failed_if_it_exits_with_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo broken >&2; exit 3");
        let session = session(dir.path(), Duration::from_secs(10));
        let runner = ClaudeAgentRunner::new(agent);

        let exit = runner.run(&session).unwrap();

        assert_eq!(exit, AgentExit::Failed(Some(3)));
        assert_eq!(
            fs::read_to_string(&session.log.path).unwrap(),
            format!("{RECORD}\nbroken\n")
        );
    }

    #[test]
    fn it_should_say_the_agent_hit_the_usage_limit_with_its_reset_time() {
        let dir = tempfile::tempdir().unwrap();
        let agent = prints(
            dir.path(),
            &[RATE_LIMIT_REJECTED, ASSISTANT_LIMITED, RESULT_LIMITED],
            1,
        );
        let session = session(dir.path(), Duration::from_secs(10));

        let exit = ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(
            exit,
            AgentExit::UsageLimited(Some(
                DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
                    .unwrap()
                    .with_timezone(&Utc)
            ))
        );
    }

    #[test]
    fn it_should_say_the_agent_hit_the_usage_limit_with_the_reset_time_of_its_rate_limit_event() {
        let dir = tempfile::tempdir().unwrap();
        let agent = prints(dir.path(), &[RATE_LIMIT_REJECTED, RESULT_LIMITED], 1);
        let session = session(dir.path(), Duration::from_secs(10));

        let exit = ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(
            exit,
            AgentExit::UsageLimited(Some(
                DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
                    .unwrap()
                    .with_timezone(&Utc)
            ))
        );
    }

    #[test]
    fn it_should_say_the_agent_hit_the_usage_limit_without_a_reset_time() {
        let dir = tempfile::tempdir().unwrap();
        let agent = prints(dir.path(), &["not json", RESULT_LIMITED], 1);
        let session = session(dir.path(), Duration::from_secs(10));

        let exit = ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(exit, AgentExit::UsageLimited(None));
    }

    #[test]
    fn it_should_say_the_agent_failed_if_its_error_is_not_the_usage_limit() {
        let dir = tempfile::tempdir().unwrap();
        let overloaded = RESULT_LIMITED.replace(
            "\"api_error\":\"usage_limit_reached\"",
            "\"api_error\":\"overloaded_error\"",
        );
        let agent = prints(dir.path(), &[&overloaded], 1);
        let session = session(dir.path(), Duration::from_secs(10));

        let exit = ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(exit, AgentExit::Failed(Some(1)));
    }

    #[test]
    fn it_should_say_the_agent_ended_if_its_rate_limit_was_allowed() {
        let dir = tempfile::tempdir().unwrap();
        let agent = prints(dir.path(), &[RATE_LIMIT_ALLOWED, RESULT_SUCCESS], 0);
        let session = session(dir.path(), Duration::from_secs(10));

        let exit = ClaudeAgentRunner::new(agent).run(&session).unwrap();

        assert_eq!(exit, AgentExit::Completed);
    }

    #[test]
    fn it_should_stop_an_agent_that_runs_past_its_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "sleep 30");
        let session = session(dir.path(), Duration::from_millis(50));
        let runner = ClaudeAgentRunner::new(agent);

        let exit = runner.run(&session).unwrap();

        assert_eq!(exit, AgentExit::TimedOut);
    }

    #[test]
    fn it_should_start_the_agent_with_the_variables_of_its_host() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo \"$FACTORY_SERVER\"");
        let session = session(dir.path(), Duration::from_secs(10));
        let host = AgentHost::new(vec![(
            "FACTORY_SERVER".to_string(),
            "http://127.0.0.1:7777".to_string(),
        )]);
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host);

        let exit = runner.run(&session).unwrap();

        assert_eq!(exit, AgentExit::Completed);
        assert_eq!(
            fs::read_to_string(&session.log.path).unwrap(),
            format!("{RECORD}\nhttp://127.0.0.1:7777\n")
        );
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn it_should_stop_the_agent_and_what_it_started_if_its_host_stops() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo started; sleep 30 & wait");
        let session = session(dir.path(), Duration::from_secs(60));
        let host = AgentHost::default();
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        let log = session.log.path.clone();

        let stopping = thread::spawn(move || {
            let waited = Instant::now();
            while fs::read_to_string(&log).unwrap_or_default() != format!("{RECORD}\nstarted\n") {
                assert!(waited.elapsed() < Duration::from_secs(10), "no agent");
                thread::yield_now();
            }
            host.stop();
        });
        let asked = Instant::now();
        let error = runner.run(&session).unwrap_err();
        stopping.join().unwrap();

        assert_eq!(
            error.to_string(),
            "the agent was stopped: the factory is stopping"
        );
        assert!(asked.elapsed() < Duration::from_secs(20));
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn it_should_kill_what_the_agent_started_if_it_ignores_being_asked_to_end() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(
            dir.path(),
            "(trap '' TERM; sleep 30) &\necho $!\necho started\nwait",
        );
        let session = session(dir.path(), Duration::from_secs(60));
        let host = AgentHost::default().with_stop_grace(Duration::from_millis(300));
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        let log = session.log.path.clone();

        let stopping = thread::spawn(move || {
            let waited = Instant::now();
            while !fs::read_to_string(&log)
                .unwrap_or_default()
                .ends_with("started\n")
            {
                assert!(waited.elapsed() < Duration::from_secs(10), "no agent");
                thread::yield_now();
            }
            host.stop();
        });
        let error = runner.run(&session).unwrap_err();
        stopping.join().unwrap();
        let deaf = fs::read_to_string(&session.log.path).unwrap();
        let deaf: libc::pid_t = deaf.lines().nth(1).unwrap().parse().unwrap();

        assert_eq!(
            error.to_string(),
            "the agent was stopped: the factory is stopping"
        );
        let waited = Instant::now();
        while is_alive(deaf) {
            assert!(
                waited.elapsed() < Duration::from_secs(10),
                "what the agent started outlived it"
            );
            thread::yield_now();
        }
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn it_should_say_nothing_of_an_agent_that_ends_by_itself_while_its_host_stops() {
        let dir = tempfile::tempdir().unwrap();
        let go = dir.path().join("go");
        let agent = script(
            dir.path(),
            &format!(
                "trap '' TERM\necho started\nwhile [ ! -f {} ]; do sleep 0.01; done\nexit 3",
                go.display()
            ),
        );
        let session = session(dir.path(), Duration::from_secs(60));
        let host = AgentHost::default();
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        let log = session.log.path.clone();

        let stopping = thread::spawn(move || {
            let waited = Instant::now();
            while fs::read_to_string(&log).unwrap_or_default() != format!("{RECORD}\nstarted\n") {
                assert!(waited.elapsed() < Duration::from_secs(10), "no agent");
                thread::yield_now();
            }
            host.stop();
            fs::write(go, "").unwrap();
        });
        let error = runner.run(&session).unwrap_err();
        stopping.join().unwrap();

        assert_eq!(
            error.to_string(),
            "the agent was stopped: the factory is stopping"
        );
    }

    #[test]
    fn it_should_start_no_agent_once_its_host_stops() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo started");
        let session = session(dir.path(), Duration::from_secs(10));
        let host = AgentHost::default();
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        host.stop();

        let error = runner.run(&session).unwrap_err();

        assert_eq!(
            error.to_string(),
            "the agent was not started: the factory is stopping"
        );
        assert!(!session.log.path.exists());
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn it_should_stop_the_agent_and_what_it_started_if_its_task_is_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(
            dir.path(),
            "(trap '' TERM; sleep 30) &\necho $!\necho started\nwait",
        );
        let session = session(dir.path(), Duration::from_secs(60));
        let host = AgentHost::default().with_stop_grace(Duration::from_millis(300));
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        let log = session.log.path.clone();

        let cancelling = thread::spawn(move || {
            let waited = Instant::now();
            while !fs::read_to_string(&log)
                .unwrap_or_default()
                .ends_with("started\n")
            {
                assert!(waited.elapsed() < Duration::from_secs(10), "no agent");
                thread::yield_now();
            }
            host.stop_session(&log);
        });
        let ended = runner.run(&session).map_err(|error| error.to_string());
        cancelling.join().unwrap();
        let deaf = fs::read_to_string(&session.log.path).unwrap();
        let deaf: libc::pid_t = deaf.lines().nth(1).unwrap().parse().unwrap();

        assert_eq!(
            ended,
            Err("the agent was stopped: its task was cancelled".to_string())
        );
        let waited = Instant::now();
        while is_alive(deaf) {
            assert!(
                waited.elapsed() < Duration::from_secs(10),
                "what the agent started outlived it"
            );
            thread::yield_now();
        }
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn it_should_leave_an_agent_alone_if_another_task_is_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let go = dir.path().join("go");
        let agent = script(
            dir.path(),
            &format!(
                "echo started\nwhile [ ! -f {} ]; do sleep 0.01; done",
                go.display()
            ),
        );
        let session = session(dir.path(), Duration::from_secs(60));
        let host = AgentHost::default();
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        let (log, other) = (session.log.path.clone(), dir.path().join("other.jsonl"));

        let cancelling = thread::spawn(move || {
            let waited = Instant::now();
            while fs::read_to_string(&log).unwrap_or_default() != format!("{RECORD}\nstarted\n") {
                assert!(waited.elapsed() < Duration::from_secs(10), "no agent");
                thread::yield_now();
            }
            host.stop_session(&other);
            thread::sleep(POLL * 2);
            fs::write(go, "").unwrap();
        });
        let exit = runner.run(&session);
        cancelling.join().unwrap();

        assert_eq!(exit.unwrap(), AgentExit::Completed);
    }

    #[test]
    fn it_should_start_no_agent_whose_task_was_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo started");
        let session = session(dir.path(), Duration::from_secs(10));
        let host = AgentHost::default();
        let runner = ClaudeAgentRunner::new(agent).hosted_by(host.clone());
        host.stop_session(&session.log.path);

        let ended = runner.run(&session).map_err(|error| error.to_string());

        assert_eq!(
            ended,
            Err("the agent was not started: its task was cancelled".to_string())
        );
        assert!(!session.log.path.exists());
    }

    #[test]
    fn it_should_fail_if_the_agent_cannot_be_started() {
        let dir = tempfile::tempdir().unwrap();
        let session = session(dir.path(), Duration::from_secs(10));
        let runner = ClaudeAgentRunner::new("no-such-agent-program");

        let error = runner.run(&session).unwrap_err();

        assert_eq!(
            error.to_string(),
            format!(
                "could not start the agent with `no-such-agent-program` in {}",
                session.worktree.display()
            )
        );
    }

    #[test]
    fn it_should_not_find_a_worktree_that_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let present = session(dir.path(), Duration::from_secs(1));
        let gone = AgentSession {
            worktree: dir.path().join("gone"),
            ..present.clone()
        };
        let runner = ClaudeAgentRunner::new("true");

        assert_eq!(
            [&present, &gone].map(|session| runner.finds_worktree(session)),
            [true, false]
        );
    }

    fn session(dir: &Path, timeout: Duration) -> AgentSession {
        let worktree = dir.join("worktree");
        fs::create_dir_all(&worktree).unwrap();
        AgentSession {
            slug: TaskSlug::new("add-due-dates").unwrap(),
            phase: Phase::Building,
            worktree,
            task_dir: dir.join("task"),
            prompt: "do the phase".to_string(),
            allowed_tools: vec!["Read".to_string(), "Bash(git *)".to_string()],
            timeout,
            log: SessionLogLocation {
                name: "building.jsonl".to_string(),
                path: dir.join("task").join("logs").join("building.jsonl"),
            },
            model: None,
            effort: None,
            tools: None,
            mcp_servers: None,
        }
    }

    /// The first line of the log of a session that sets nothing.
    const RECORD: &str = "{\"type\":\"factory_session\",\"phase\":\"building\",\"model\":null,\
                          \"effort\":null,\"tools\":null,\"mcp_servers\":null}";

    /// An agent that writes each argument it gets on a line of its own to
    /// the file returned with it.
    fn records_arguments(dir: &Path) -> (String, PathBuf) {
        let arguments = dir.join("arguments");
        let agent = script(
            dir,
            &format!(
                "for argument in \"$@\"; do echo \"$argument\"; done > '{}'",
                arguments.display()
            ),
        );
        (agent, arguments)
    }

    fn arguments_of(file: &Path) -> Vec<String> {
        fs::read_to_string(file)
            .unwrap()
            .lines()
            .map(String::from)
            .collect()
    }

    /// The arguments every session gets, whatever its settings.
    fn fixed_arguments(session: &AgentSession) -> Vec<String> {
        [
            "--print",
            "do the phase",
            "--output-format",
            "stream-json",
            "--verbose",
            "--permission-mode",
            "dontAsk",
            "--allowedTools",
            "Read,Bash(git *)",
            "--add-dir",
        ]
        .map(String::from)
        .into_iter()
        .chain([session.task_dir.display().to_string()])
        .collect()
    }

    /// An agent that prints these lines, as its stream-json log, and exits
    /// with `status`.
    fn prints(dir: &Path, lines: &[&str], status: i32) -> String {
        let output = dir.join("output.jsonl");
        fs::write(
            &output,
            lines
                .iter()
                .map(|line| format!("{line}\n"))
                .collect::<String>(),
        )
        .unwrap();
        script(dir, &format!("cat '{}'\nexit {status}", output.display()))
    }

    /// Lines of a real log of Claude Code 2.1.336 whose session hit the
    /// usage limit, which reset at 2026-12-04T19:30:00Z.
    const RATE_LIMIT_REJECTED: &str = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1796412600,"rateLimitType":"five_hour","overageStatus":"rejected","overageDisabledReason":"org_level_disabled","isUsingOverage":false,"unifiedWindows":{"five_hour":{"utilization":1,"resetsAt":1796412600,"status":"rejected","surpassedThreshold":1},"seven_day":{"utilization":0.06,"resetsAt":1796850000,"status":"allowed"}}},"uuid":"3b5eeedc-f697-44bc-baa2-b214c269b587","session_id":"182320db-faa5-49b2-ae47-22c221c964e6","written_at":"2026-12-04T15:31:15.485Z"}"#;
    const ASSISTANT_LIMITED: &str = r#"{"type":"assistant","message":{"id":"b6905f53-9ba1-47cb-a093-605d2acd6099","model":"<synthetic>","role":"assistant","stop_reason":"stop_sequence","stop_sequence":"","type":"message","content":[{"type":"text","text":"You've hit your 5-hour limit · resets 8:30pm (Europe/Madrid)"}]},"parent_tool_use_id":null,"session_id":"182320db-faa5-49b2-ae47-22c221c964e6","uuid":"3e8837d6-a375-4992-b07f-224e4678560a","timestamp":"2026-12-04T15:31:15.485Z","error":"rate_limit","is_api_error_message":true,"api_error_status":429,"api_error":"usage_limit_reached","api_error_params":{"rate_limit_info":{"status":"rejected","resetsAt":1796412600,"rateLimitType":"five_hour","overageStatus":"rejected","overageDisabledReason":"org_level_disabled","isUsingOverage":false},"plan_limit_line":"You've hit your 5-hour limit · resets 8:30pm (Europe/Madrid)"},"api_error_type":"rate_limit_error","api_error_origin":"first_party"}"#;
    const RESULT_LIMITED: &str = r#"{"duration_api_ms":0,"stop_reason":"stop_sequence","session_id":"182320db-faa5-49b2-ae47-22c221c964e6","total_cost_usd":0,"permission_denials":[],"terminal_reason":"api_error","is_error":true,"num_turns":1,"subtype":"success","api_error_status":429,"api_error_type":"rate_limit_error","api_error_origin":"first_party","api_error":"usage_limit_reached","result":"You've hit your 5-hour limit · resets 8:30pm (Europe/Madrid)","type":"result","duration_ms":449,"uuid":"7b0340e8-7ccd-4f14-960f-e13073e53c42","written_at":"2026-12-04T15:31:15.495Z"}"#;
    /// A session whose rate limit allowed it, and that ended well.
    const RATE_LIMIT_ALLOWED: &str = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1796412600,"rateLimitType":"five_hour","isUsingOverage":false},"session_id":"182320db-faa5-49b2-ae47-22c221c964e6"}"#;
    const RESULT_SUCCESS: &str = r#"{"type":"result","subtype":"success","is_error":false,"num_turns":3,"result":"Done.","session_id":"182320db-faa5-49b2-ae47-22c221c964e6"}"#;

    /// Whether the process still runs. One that ended and waits to be
    /// collected by whoever adopted it still counts, for a moment.
    fn is_alive(process: libc::pid_t) -> bool {
        // SAFETY: signal 0 sends nothing: it only asks whether the
        // process exists.
        unsafe { libc::kill(process, 0) == 0 }
    }

    /// A program standing in for the agent's command, ready to run.
    fn script(dir: &Path, body: &str) -> String {
        let path: PathBuf = dir.join("agent.sh");
        fs::write(
            &path,
            format!("#!/bin/sh\n[ -n \"$FACTORY_TEST_PROBE\" ] && exit 0\n{body}\n"),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        wait_until_runnable(&path);
        path.display().to_string()
    }

    /// A process another test forks while a script is being written
    /// inherits the script's open file until it execs, and running the
    /// script meanwhile fails with "Text file busy". Once it ran, nothing
    /// holds it open any more. The probe runs the script without its body.
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn wait_until_runnable(script: &Path) {
        const TEXT_FILE_BUSY: i32 = 26;
        while let Err(error) = std::process::Command::new(script)
            .env("FACTORY_TEST_PROBE", "1")
            .output()
        {
            assert_eq!(error.raw_os_error(), Some(TEXT_FILE_BUSY), "{error}");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}
