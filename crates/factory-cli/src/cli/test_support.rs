//! The command line as the command tests use it: over a factory in a temp
//! directory. Every test seeds its own files and chooses its own fakes; the
//! client only reads what is in the directory.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::client::Client;
use super::console::Console;
use super::fzf_picker::FzfPicker;
pub use super::fzf_picker::tests::fake_fzf;
use super::http_transport::HttpTransport;
use super::in_process_transport::InProcessTransport;
use super::server_address::{AddressSource, ServerAddress};
use super::style::Style;
use super::terminal_prompt::ScriptedPrompt;
use factory_core::api::Api;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::domain::agent::agent_exit::AgentExit;
use factory_core::domain::services::outcome_reporter::OutcomeReporterApi;
use factory_core::domain::task::outcome::Outcome;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task::Task;
use factory_core::domain::worktree::worktree::Worktree;
use factory_core::infrastructure::repositories::claude_agent_runner::{
    AgentScript, InMemoryAgentRunner,
};
use factory_core::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use factory_core::infrastructure::repositories::file_task_repository::FileTaskRepository;
use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
pub use factory_core::test_support::*;
use factory_core::wiring::{Ports, TestWiring};
use factory_server::listen_addresses::ListenAddresses;
use factory_server::server::{self, RunningServer};
use factory_server::server_config::ServerConfig;

/// The command line in the repository of `dir`, with nothing outside the
/// factory's files: no worktree, no pull request, and every check passes.
pub fn client(dir: &TestFactoryDir) -> Client {
    client_over(dir, ports(dir))
}

/// The command line in the repository of `dir`, over the fakes a test
/// observes or seeds.
pub fn client_over(dir: &TestFactoryDir, ports: Ports) -> Client {
    in_process(
        Api::over(Arc::new(TestWiring::new(
            dir.home(),
            dir.paths().root(),
            ports,
        ))),
        ProjectSelector::directory(dir.paths().root()),
    )
}

/// The command line in the repository at `root`, in the factory whose
/// home is `home`, with nothing outside the factory's files.
pub fn client_in(home: &Path, root: &Path) -> Client {
    in_process(
        Api::over(Arc::new(TestWiring::new(
            home,
            root,
            Ports::fake(clock(), home.join("playbooks")),
        ))),
        ProjectSelector::directory(root),
    )
}

/// The command line in a directory that is no repository, in the factory
/// whose home is `home`, asked to act on `project`.
pub fn client_outside(home: &Path, project: Option<&str>) -> Client {
    in_process(
        api_outside(home),
        ProjectSelector {
            directory: home.to_path_buf(),
            project: project.map(String::from),
        },
    )
}

/// The factory whose home is `home`, where only `home/no-repository` is a
/// repository.
pub fn api_outside(home: &Path) -> Api {
    Api::over(Arc::new(TestWiring::new(
        home,
        home.join("no-repository"),
        Ports::fake(clock(), home.join("playbooks")),
    )))
}

/// The command line calling the API in this process, with no server.
fn in_process(api: Api, project: ProjectSelector) -> Client {
    Client::new(Box::new(InProcessTransport::new(api)), project)
}

/// The factory server over `api` on a free port of this machine, until
/// it is dropped. Its scheduler starts `max_agents` agents at once: with
/// none, only what a test asks to run is.
pub fn serve(api: Api, max_agents: usize) -> RunningServer {
    let anywhere = ListenAddresses::new(vec!["127.0.0.1:0".parse().unwrap()], false).unwrap();
    server::start(
        &anywhere,
        &ServerConfig {
            max_agents,
            ..ServerConfig::default()
        },
        |_| api,
    )
    .unwrap()
}

/// The command line as it talks to `server`, in the repository of `dir`.
pub fn client_of(server: &RunningServer, project: ProjectSelector) -> Client {
    let address = ServerAddress::new(&server.addresses()[0].to_string(), AddressSource::Variable);
    Client::new(Box::new(HttpTransport::new(address)), project)
}

/// The factory of the repository in `dir`, whose agents are `agents`, as a
/// server serves it.
pub fn api_with_agents(dir: &TestFactoryDir, agents: &Arc<InMemoryAgentRunner>) -> Api {
    let ports = Ports {
        agents: agents.clone(),
        ..ports(dir)
    };
    Api::over(Arc::new(TestWiring::new(
        dir.home(),
        dir.paths().root(),
        ports,
    )))
}

/// The factory of the repository in `dir`, whose agents are `agents` and
/// whose pull requests are `pull_requests`, with the task's worktree
/// clean and at `FAKE_HEAD`, as a server serves it.
pub fn api_reviewing(
    dir: &TestFactoryDir,
    agents: &Arc<InMemoryAgentRunner>,
    pull_requests: Arc<FakePullRequestRepository>,
) -> Api {
    let ports = Ports {
        agents: agents.clone(),
        pull_requests,
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        ..ports(dir)
    };
    Api::over(Arc::new(TestWiring::new(
        dir.home(),
        dir.paths().root(),
        ports,
    )))
}

/// A task in planning with a worktree: it waits on an agent, and one can
/// be started for it.
pub fn waiting_on_an_agent() -> Task {
    Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(Phase::Planning)
    }
}

/// An agent that asks a human something and ends, which leaves its task
/// waiting on a human.
pub fn asks_a_human(tasks: &Arc<FileTaskRepository>) -> AgentScript {
    let tasks = tasks.clone();
    Box::new(move |session| {
        outcome_reporter(&tasks, clock())
            .report(
                &session.slug,
                Outcome::NeedsHuman,
                Some("a question".to_string()),
                None,
            )
            .unwrap();
        AgentExit::Completed
    })
}

/// A file named `name` holding `content`, outside the repository, as a
/// human would pass to `--image`.
pub fn image_file(dir: &TestFactoryDir, name: &str, content: &[u8]) -> PathBuf {
    let images = dir.home().join("images");
    std::fs::create_dir_all(&images).unwrap();
    let path = images.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// The name and bytes of each image attached to the task, in order.
pub fn attachments_of(dir: &TestFactoryDir) -> Vec<(String, Vec<u8>)> {
    let attachments = attachment_repository(dir);
    attachments
        .list(&slug())
        .unwrap()
        .into_iter()
        .map(|attachment| {
            let content = attachments.content(&slug(), &attachment.name).unwrap();
            (attachment.name.to_string(), content)
        })
        .collect()
}

/// Fakes with nothing in them, to override the ones a test cares about.
pub fn ports(dir: &TestFactoryDir) -> Ports {
    Ports::fake(clock(), dir.playbooks_dir())
}

/// The console of the tests: 60 columns, no colour, the fixed clock, no
/// picker, and nothing typed.
pub fn console() -> Console {
    Console {
        picker: None,
        prompt: Box::new(ScriptedPrompt::typing(&[])),
        clock: clock(),
        style: Style::new(60, false),
    }
}

/// The console of the tests with the real `FzfPicker` over a fake `fzf`
/// that picks, one line number per call (0 cancels), and a prompt that
/// types `typed`. The headers fzf is given are appended to
/// `<dir>/headers`.
pub fn console_picking(dir: &Path, picks: &[usize], typed: &[&str]) -> Console {
    let queue = dir.join("picks");
    let numbers: String = picks.iter().map(|pick| format!("{pick}\n")).collect();
    std::fs::write(&queue, numbers).unwrap();
    let script = format!(
        "n=$(head -n 1 {queue})\n\
         tail -n +2 {queue} > {queue}.next && mv {queue}.next {queue}\n\
         while [ \"$1\" != \"--header\" ] && [ $# -gt 0 ]; do shift; done\n\
         printf '%s\\n---\\n' \"$2\" >> {headers}\n\
         cat > {queue}.in\n\
         [ \"$n\" = 0 ] && exit 130\n\
         sed -n \"${{n}}p\" {queue}.in",
        queue = queue.display(),
        headers = dir.join("headers").display(),
    );
    let program = fake_fzf(dir, &script);
    Console {
        picker: Some(Box::new(FzfPicker::new(program))),
        prompt: Box::new(ScriptedPrompt::typing(typed)),
        ..console()
    }
}

/// The task with the number it has in its project.
pub fn numbered(task: Task, number: u32) -> Task {
    Task {
        number: Some(factory_core::domain::task::task_number::TaskNumber::new(number).unwrap()),
        ..task
    }
}

/// The task named `slug`, in `phase`, with its number and title.
pub fn titled(slug: &str, number: u32, phase: Phase, title: &str) -> Task {
    Task {
        slug: factory_core::domain::task::task_slug::TaskSlug::new(slug).unwrap(),
        title: Some(factory_core::domain::task::task_title::TaskTitle::new(title).unwrap()),
        ..numbered(task_in(phase), number)
    }
}
