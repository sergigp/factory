use std::io::Write;

use super::client::Client;
use super::error::CliError;
use super::scheduler;
use factory_core::api::query::Query;
use factory_core::domain::shared::errors::INTERNAL;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::TaskView;

const AGENT: &str = "agent";

/// Asks the server to start the task's agent now, ahead of the tasks that
/// wait for one. The task as its run found it.
pub fn run(client: &Client, task: String) -> Result<TaskView, CliError> {
    client.run(&task)
}

/// Without a task: the scheduler starts agents again, for every task that
/// waits on one.
pub fn resume(client: &Client) -> Result<SchedulerView, CliError> {
    scheduler::resume(client)
}

/// Starts the task's agent and says on `progress` what happens to the
/// task, until its next move is not an agent's or no agent runs it any
/// more. The task where that left it. It listens before it asks, so
/// nothing the run does is missed.
pub fn follow(
    client: &Client,
    task: String,
    progress: &mut dyn Write,
) -> Result<TaskView, CliError> {
    let events = client.events(&task)?;
    client.run(&task)?;
    for event in events {
        let _ = writeln!(progress, "{task}: {}", event?.kind);
        let now: TaskView = client.query(Query::Status { task: task.clone() })?;
        if now.waits_on != AGENT || !now.agent_running {
            return Ok(now);
        }
    }
    Err(CliError::new(
        INTERNAL,
        "the factory server stopped saying what happens to the task",
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;
    use crate::cli::http_transport::HttpTransport;
    use crate::cli::server_address::{AddressSource, ServerAddress};
    use crate::cli::test_support::{
        SLUG, api_with_agents, asks_a_human, client_of, ready_for_agents, serve, task_in,
        task_repository, waiting_on_an_agent,
    };
    use crate::cli::transport::SchedulerRequest;
    use factory_core::api::project_selector::ProjectSelector;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_server::server::RunningServer;

    const LONG: Duration = Duration::from_secs(10);

    #[test]
    fn it_should_start_the_agent_of_a_task() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let tasks = task_repository(&dir, &[waiting_on_an_agent()]);
        let (release, held) = mpsc::channel::<()>();
        let (held, asks) = (std::sync::Mutex::new(held), asks_a_human(&tasks));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![Box::new(move |session| {
            let _ = held.lock().unwrap().recv_timeout(LONG);
            asks(session)
        })]));
        let server = serve(api_with_agents(&dir, &agents), 0);

        let response = run(&client_of(&server, here(&dir)), SLUG.to_string());
        release.send(()).unwrap();

        assert_eq!(
            response.map(|task| (task.slug, task.phase, task.agent_running)),
            Ok((SLUG.to_string(), "planning".to_string(), true))
        );
        assert!(server.scheduler().wait_idle(LONG));
        assert_eq!(
            blocked(&tasks.list().unwrap()),
            vec![Some("a question".to_string())]
        );
    }

    #[test]
    fn it_should_fail_to_run_a_task_in_a_phase_where_no_agent_works() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 0);

        let response = run(&client_of(&server, here(&dir)), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "no-agent-works",
                "no agent works in ready-to-build: there is nothing to run"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::ReadyToBuild)]);
    }

    #[test]
    fn it_should_follow_a_task_until_it_waits_on_a_human() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let tasks = task_repository(&dir, &[waiting_on_an_agent()]);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![asks_a_human(&tasks)]));
        let server = serve(api_with_agents(&dir, &agents), 0);

        let (response, progress) = followed(&server, &dir);

        assert_eq!(
            response.map(|task| (task.waits_on, task.blocked)),
            Ok(("human".to_string(), Some("a question".to_string())))
        );
        assert!(
            String::from_utf8(progress)
                .unwrap()
                .starts_with("add-due-dates: changed\n")
        );
    }

    #[test]
    fn it_should_fail_to_follow_a_task_it_cannot_run() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[]);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 0);

        let (response, progress) = followed(&server, &dir);

        assert_eq!(
            response,
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
        assert_eq!(progress, Vec::<u8>::new());
    }

    #[test]
    fn it_should_resume_the_scheduler_if_no_task_is_named() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let server = serve(api_with_agents(&dir, &agents), 2);
        let client = client_of(&server, here(&dir));
        let paused = client.scheduler(SchedulerRequest::Pause { project: None });

        let response = resume(&client);

        assert_eq!(
            (paused.map(|view| view.paused), response),
            (
                Ok(true),
                Ok(SchedulerView {
                    max_agents: 2,
                    paused: false,
                    paused_projects: vec![],
                    usage_limit_resets_at: None,
                    claude_usage: None,
                    running: vec![],
                    queue: vec![],
                })
            )
        );
    }

    /// Follows the task every test uses, and what was printed meanwhile.
    /// Following has no end of its own: a test that waited too long for
    /// it fails.
    fn followed(
        server: &RunningServer,
        dir: &TestFactoryDir,
    ) -> (Result<TaskView, CliError>, Vec<u8>) {
        let (address, project) = (server.addresses()[0].to_string(), here(dir));
        let (done, following) = mpsc::channel();
        std::thread::spawn(move || {
            let address = ServerAddress::new(&address, AddressSource::Variable);
            let client = Client::new(Box::new(HttpTransport::new(address)), project);
            let mut progress = Vec::new();
            let response = follow(&client, SLUG.to_string(), &mut progress);
            let _ = done.send((response, progress));
        });
        following
            .recv_timeout(LONG)
            .expect("the task was followed for too long")
    }

    fn here(dir: &TestFactoryDir) -> ProjectSelector {
        ProjectSelector::directory(dir.paths().root())
    }

    fn blocked(tasks: &[factory_core::domain::task::task::Task]) -> Vec<Option<String>> {
        tasks.iter().map(|task| task.blocked.clone()).collect()
    }
}
