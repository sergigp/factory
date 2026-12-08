//! What the tests of the scheduler and of its routes share: a project an
//! agent can be started in, tasks that wait on one, and agents that are
//! scripts.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::Duration as Ago;
use factory_core::domain::agent::agent_exit::AgentExit;
use factory_core::domain::agent::agent_session::AgentSession;
use factory_core::domain::services::outcome_reporter::OutcomeReporterApi;
use factory_core::domain::task::outcome::Outcome;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::repositories::claude_agent_runner::{
    AgentRunner, AgentScript, InMemoryAgentRunner,
};
use factory_core::infrastructure::repositories::file_task_repository::FileTaskRepository;
use factory_core::infrastructure::shared::agent_host::AgentHost;
use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
use factory_core::test_support::{
    clock, now, outcome_reporter, ready_for_agents, task_in, task_repository,
};

/// A project named `repository`, set up so that an agent can be started
/// in every phase, with these tasks.
pub fn project(dir: &TestFactoryDir, tasks: &[Task]) -> Arc<FileTaskRepository> {
    ready_for_agents(dir);
    task_repository(dir, tasks)
}

/// A task in planning, with a worktree, that last changed `ago` seconds
/// ago.
pub fn waiting(slug: &str, ago: i64) -> Task {
    in_worktree(slug, Phase::Planning, ago)
}

pub fn in_worktree(slug: &str, phase: Phase, ago: i64) -> Task {
    Task {
        slug: TaskSlug::new(slug).unwrap(),
        worktree_path: Some(format!("/worktrees/{slug}")),
        updated_at: now() - Ago::seconds(ago),
        ..task_in(phase)
    }
}

/// An agent that asks a human something and ends, which leaves its task
/// waiting on a human.
pub fn asks_a_human(tasks: &Arc<FileTaskRepository>) -> AgentScript {
    let tasks = tasks.clone();
    Box::new(move |session| {
        report(
            &tasks,
            &session.slug,
            Outcome::NeedsHuman,
            Some("a question"),
        );
        AgentExit::Completed
    })
}

pub fn report(
    tasks: &Arc<FileTaskRepository>,
    slug: &TaskSlug,
    outcome: Outcome,
    reason: Option<&str>,
) {
    outcome_reporter(tasks, clock())
        .report(slug, outcome, reason.map(String::from), None)
        .unwrap();
}

/// The tasks an agent was started for, in order.
pub fn started(agents: &InMemoryAgentRunner) -> Vec<String> {
    agents
        .sessions()
        .into_iter()
        .map(|session| session.slug.to_string())
        .collect()
}

/// How long a test waits for what must happen before it fails.
pub const LONG: Duration = Duration::from_secs(10);

/// Asks `condition` every few milliseconds until it holds or `timeout`
/// passed; whether it held. A test that gives up lets its assertion say
/// what it found.
pub fn eventually(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let waited = Instant::now();
    loop {
        if condition() {
            return true;
        }
        if waited.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Keeps agents at work until a test lets them go on. An agent whose test
/// ended goes on by itself.
pub struct Hold {
    release: Sender<()>,
    held: Arc<Mutex<Receiver<()>>>,
    start: Sender<()>,
    started: Receiver<()>,
}

impl Hold {
    pub fn new() -> Self {
        let (release, held) = mpsc::channel();
        let (start, started) = mpsc::channel();
        Self {
            release,
            held: Arc::new(Mutex::new(held)),
            start,
            started,
        }
    }

    /// An agent that says it started, waits to be released, then does
    /// what `script` does.
    pub fn then(&self, script: AgentScript) -> AgentScript {
        let (held, start) = (self.held.clone(), self.start.clone());
        Box::new(move |session| {
            let _ = start.send(());
            let _ = held.lock().unwrap().recv_timeout(LONG);
            script(session)
        })
    }

    /// Something that says it started and waits to be released, for what
    /// is not an agent's session: a preflight that takes its time.
    pub fn pause(&self) -> Box<dyn Fn() + Send + Sync> {
        let (held, start) = (self.held.clone(), self.start.clone());
        Box::new(move || {
            let _ = start.send(());
            let _ = held.lock().unwrap().recv_timeout(LONG);
        })
    }

    /// Waits until this many more agents started.
    pub fn wait_for(&self, agents: usize) {
        (0..agents).for_each(|_| self.started.recv_timeout(LONG).unwrap());
    }

    pub fn release(&self, agents: usize) {
        (0..agents).for_each(|_| self.release.send(()).unwrap());
    }
}

/// Agents whose preflight takes as long as a test holds it, as a `gh` that
/// is slow to answer would, when a run checks them: a pass that reads the
/// projects' readiness is not held.
pub struct SlowToCheck {
    pub agents: Arc<InMemoryAgentRunner>,
    pub checking: Box<dyn Fn() + Send + Sync>,
}

impl AgentRunner for SlowToCheck {
    fn check(&self) -> anyhow::Result<()> {
        if on_a_run() {
            (self.checking)();
        }
        self.agents.check()
    }

    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        self.agents.run(session)
    }

    fn finds_worktree(&self, session: &AgentSession) -> bool {
        self.agents.finds_worktree(session)
    }
}

/// Agents that work until the host stops their session, then fail as the
/// real runner does: a session stopped before it started never starts.
pub struct StoppableAgents {
    pub agents: Arc<InMemoryAgentRunner>,
    pub host: AgentHost,
}

impl AgentRunner for StoppableAgents {
    fn check(&self) -> anyhow::Result<()> {
        self.agents.check()
    }

    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        if self.host.stops_session(&session.log.path) {
            anyhow::bail!("the agent was not started: its task was cancelled");
        }
        let exit = self.agents.run(session)?;
        if self.host.stops_session(&session.log.path) {
            anyhow::bail!("the agent was stopped: its task was cancelled");
        }
        Ok(exit)
    }

    fn finds_worktree(&self, session: &AgentSession) -> bool {
        self.agents.finds_worktree(session)
    }
}

/// An agent that says it started and works until its session is stopped,
/// at most `LONG`.
pub fn works_until_stopped(host: &AgentHost, started: Sender<()>) -> AgentScript {
    let host = host.clone();
    Box::new(move |session| {
        let _ = started.send(());
        eventually(LONG, || host.stops_session(&session.log.path));
        AgentExit::Completed
    })
}

/// Whether this is the thread of a run the scheduler started.
fn on_a_run() -> bool {
    std::thread::current()
        .name()
        .is_some_and(|name| name.starts_with("agent "))
}
