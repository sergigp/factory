use std::env;
use std::time::Duration;

use anyhow::bail;

use crate::infrastructure::shared::process;

const MODEL: &str = "sonnet";
const TIMEOUT: Duration = Duration::from_secs(120);
/// How much of what a failed agent printed its error carries.
const LAST_LINES: usize = 5;

/// An agent the factory asks for itself: a prompt in, text out, no tools.
pub trait AppAgent: Send + Sync {
    /// Fails if the agent could not be started, exited with an error (its
    /// last lines in the message) or ran past its time.
    fn ask(&self, prompt: &str) -> anyhow::Result<String>;
}

/// `<command> --print <prompt> --output-format text --model sonnet
/// --permission-mode dontAsk`, run in the temp dir, killed after the timeout.
pub struct ClaudeAppAgent {
    command: String,
    timeout: Duration,
}

impl ClaudeAppAgent {
    pub fn new(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            timeout: TIMEOUT,
        }
    }

    pub fn with_timeout(self, timeout: Duration) -> Self {
        Self { timeout, ..self }
    }
}

impl AppAgent for ClaudeAppAgent {
    fn ask(&self, prompt: &str) -> anyhow::Result<String> {
        let arguments = [
            "--print",
            prompt,
            "--output-format",
            "text",
            "--model",
            MODEL,
            "--permission-mode",
            "dontAsk",
        ];
        let output =
            process::run_within(&self.command, &arguments, &env::temp_dir(), self.timeout)?;
        match output {
            Some(output) if !output.success => {
                bail!("the app agent failed: {}", output.tail(LAST_LINES))
            }
            Some(output) => Ok(output.stdout),
            None => bail!("the app agent was stopped: it ran past {:?}", self.timeout),
        }
    }
}

/// An agent held in memory: it answers every prompt the same way, and
/// remembers what it was asked.
#[cfg(any(test, feature = "test-support"))]
pub struct InMemoryAppAgent {
    answer: Result<String, String>,
    prompts: std::sync::Mutex<Vec<String>>,
    /// Whether `ask` waits for `release` before it answers.
    held: std::sync::Mutex<bool>,
    released: std::sync::Condvar,
}

#[cfg(any(test, feature = "test-support"))]
impl InMemoryAppAgent {
    fn new(answer: Result<String, String>, held: bool) -> Self {
        Self {
            answer,
            prompts: std::sync::Mutex::new(vec![]),
            held: std::sync::Mutex::new(held),
            released: std::sync::Condvar::new(),
        }
    }

    pub fn answering(answer: &str) -> Self {
        Self::new(Ok(answer.to_string()), false)
    }

    pub fn failing(problem: &str) -> Self {
        Self::new(Err(problem.to_string()), false)
    }

    /// Answers `answer` only once `release` is called; until then `ask` waits.
    pub fn holding(answer: &str) -> Self {
        Self::new(Ok(answer.to_string()), true)
    }

    /// Lets every `ask`, waiting or to come, answer.
    pub fn release(&self) {
        *self.held.lock().unwrap() = false;
        self.released.notify_all();
    }

    /// The prompts it was asked, in order.
    pub fn prompts(&self) -> Vec<String> {
        self.prompts.lock().unwrap().clone()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl AppAgent for InMemoryAppAgent {
    fn ask(&self, prompt: &str) -> anyhow::Result<String> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        let held = self.held.lock().unwrap();
        drop(self.released.wait_while(held, |held| *held).unwrap());
        self.answer
            .clone()
            .map_err(|problem| anyhow::anyhow!(problem))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use super::*;

    #[test]
    fn it_should_ask_the_agent_with_no_tools_and_return_what_it_prints() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(
            dir.path(),
            "for argument in \"$@\"; do echo \"$argument\"; done",
        );

        let answer = ClaudeAppAgent::new(agent).ask("name this task");

        assert_eq!(
            answer.unwrap(),
            "--print\nname this task\n--output-format\ntext\n--model\nsonnet\n\
             --permission-mode\ndontAsk\n"
        );
    }

    #[test]
    fn it_should_fail_if_the_agent_exits_with_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "echo broken >&2; exit 3");

        let answer = ClaudeAppAgent::new(agent).ask("name this task");

        assert_eq!(
            answer.map_err(|error| error.to_string()),
            Err("the app agent failed: broken".to_string())
        );
    }

    #[test]
    fn it_should_fail_if_the_agent_runs_past_its_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let agent = script(dir.path(), "sleep 30");

        let answer = ClaudeAppAgent::new(agent)
            .with_timeout(Duration::from_millis(50))
            .ask("name this task");

        assert_eq!(
            answer.map_err(|error| error.to_string()),
            Err("the app agent was stopped: it ran past 50ms".to_string())
        );
    }

    #[test]
    fn it_should_fail_if_the_agent_cannot_be_started() {
        let answer = ClaudeAppAgent::new("no-such-agent-program").ask("name this task");

        assert_eq!(
            answer.map_err(|error| error.to_string()),
            Err(format!(
                "could not run `no-such-agent-program` in {}",
                env::temp_dir().display()
            ))
        );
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
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Against the real `claude`, logged in on this machine: run by name, never
/// by `cargo test`.
#[cfg(test)]
mod claude_contract_tests {
    use std::sync::Arc;

    use super::*;
    use crate::domain::services::task_titler::{TaskTitler, TaskTitlerApi};
    use crate::domain::task::task::Task;
    use crate::domain::task::task_description::TaskDescription;
    use crate::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::infrastructure::shared::task_lock::TaskLocks;
    use crate::test_support::{now, slug};

    #[test]
    #[ignore = "needs a logged-in `claude`"]
    fn it_should_answer_with_a_short_title() {
        let dir = TestFactoryDir::new();
        let tasks = Arc::new(FileTaskRepository::new(dir.paths()));
        let description = TaskDescription::new(
            "Let a todo have a due date, set with --due when it is added or later with an edit \
             command. The list command shows the due date next to each todo, and a new \
             --overdue flag lists only the todos whose due date has passed and that are not done.",
        )
        .unwrap();
        tasks
            .save(&Task::create(slug(), description, now()))
            .unwrap();
        let titler = TaskTitler::new(
            tasks,
            Arc::new(ClaudeAppAgent::new("claude")),
            Arc::new(TaskLocks::new(dir.paths())),
        );

        let titled = titler.title(&slug());

        assert!(
            matches!(titled, Ok(Task { title: Some(_), .. })),
            "{titled:?}"
        );
    }
}
