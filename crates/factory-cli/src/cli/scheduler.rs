use super::client::Client;
use super::error::CliError;
use super::transport::SchedulerRequest;
use factory_core::views::scheduler_view::SchedulerView;

/// What the server's scheduler is doing. With `--project`, only what it
/// runs, what waits and what it is paused for by name in that project.
pub fn status(client: &Client) -> Result<SchedulerView, CliError> {
    let view = client.scheduler(SchedulerRequest::Status)?;
    Ok(match client.named_project() {
        Some(project) => SchedulerView {
            running: (view.running.into_iter())
                .filter(|run| run.project == project)
                .collect(),
            queue: (view.queue.into_iter())
                .filter(|queued| queued.project == project)
                .collect(),
            paused_projects: (view.paused_projects.into_iter())
                .filter(|paused| *paused == project)
                .collect(),
            ..view
        },
        None => view,
    })
}

/// What to tell a user who resumed the project named with `--project`
/// and still sees it paused, because every project is.
pub fn still_paused_note(client: &Client, view: &SchedulerView) -> Option<String> {
    client
        .named_project()
        .filter(|_| view.paused)
        .map(|project| {
            format!(
                "note: every project is paused, so '{project}' still starts no agent; \
                 `factory scheduler resume` without --project resumes them all"
            )
        })
}

/// Stops the scheduler starting agents: for the project named with
/// `--project`, or for every project.
pub fn pause(client: &Client) -> Result<SchedulerView, CliError> {
    client.scheduler(SchedulerRequest::Pause {
        project: client.named_project(),
    })
}

/// Lets the scheduler start agents again: for the project named with
/// `--project`, or for every project.
pub fn resume(client: &Client) -> Result<SchedulerView, CliError> {
    client.scheduler(SchedulerRequest::Resume {
        project: client.named_project(),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, api_with_agents, client_of, initialise_project, now, ready_for_agents, serve,
        task_repository, waiting_on_an_agent,
    };
    use factory_core::api::project_selector::ProjectSelector;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::scheduler_view::QueuedTaskView;
    use factory_server::server::RunningServer;

    #[test]
    fn it_should_show_what_waits_for_an_agent() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);

        let response = status(&client_of(&server, here(&dir)));

        assert_eq!(
            response,
            Ok(SchedulerView {
                queue: vec![queued(false)],
                ..nothing_running()
            })
        );
    }

    #[test]
    fn it_should_show_only_what_waits_in_the_project_named() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);
        initialise_project(&dir.home(), "api", "/code/api");

        let response = status(&client_of(&server, here(&dir).named("api")));

        assert_eq!(response, Ok(nothing_running()));
    }

    #[test]
    fn it_should_show_only_the_pauses_of_the_project_named() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);
        initialise_project(&dir.home(), "api", "/code/api");
        pause(&client_of(&server, here(&dir).named("api"))).unwrap();

        let response = status(&client_of(&server, here(&dir).named("repository")));

        assert_eq!(
            response,
            Ok(SchedulerView {
                queue: vec![queued(false)],
                ..nothing_running()
            })
        );
    }

    #[test]
    fn it_should_pause_every_project_if_none_is_named() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);

        let response = pause(&client_of(&server, here(&dir)));

        assert_eq!(
            response,
            Ok(SchedulerView {
                paused: true,
                queue: vec![queued(true)],
                ..nothing_running()
            })
        );
    }

    #[test]
    fn it_should_pause_and_resume_the_project_named() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);
        let client = client_of(&server, here(&dir).named("repository"));

        let responses = [pause(&client), resume(&client)];

        assert_eq!(
            responses,
            [
                Ok(SchedulerView {
                    paused_projects: vec!["repository".to_string()],
                    queue: vec![queued(true)],
                    ..nothing_running()
                }),
                Ok(SchedulerView {
                    queue: vec![queued(false)],
                    ..nothing_running()
                }),
            ]
        );
    }

    #[test]
    fn it_should_note_that_the_project_named_stays_paused_while_everything_is() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);
        pause(&client_of(&server, here(&dir))).unwrap();
        let client = client_of(&server, here(&dir).named("repository"));
        let view = resume(&client).unwrap();

        let note = still_paused_note(&client, &view);

        assert_eq!(
            note,
            Some(
                "note: every project is paused, so 'repository' still starts no agent; \
                 `factory scheduler resume` without --project resumes them all"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_note_nothing_when_the_project_named_runs_again() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);
        let named = client_of(&server, here(&dir).named("repository"));
        let everywhere = client_of(&server, here(&dir));
        pause(&named).unwrap();
        let resumed_by_name = resume(&named).unwrap();
        pause(&everywhere).unwrap();
        let resumed_everywhere = resume(&everywhere).unwrap();

        let notes = [
            still_paused_note(&named, &resumed_by_name),
            still_paused_note(&everywhere, &resumed_everywhere),
        ];

        assert_eq!(notes, [None, None]);
    }

    #[test]
    fn it_should_fail_to_pause_a_project_that_does_not_exist() {
        let dir = TestFactoryDir::new();
        let server = serving(&dir);

        let response = pause(&client_of(&server, here(&dir).named("api")));

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::ProjectNotFound,
                "project 'api' not found; `factory projects` lists the projects the factory is set up for"
            ))
        );
    }

    /// A server whose scheduler starts no agent by itself, over a project
    /// with one task that waits on an agent.
    fn serving(dir: &TestFactoryDir) -> RunningServer {
        ready_for_agents(dir);
        task_repository(dir, &[waiting_on_an_agent()]);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        serve(api_with_agents(dir, &agents), 0)
    }

    fn here(dir: &TestFactoryDir) -> ProjectSelector {
        ProjectSelector::directory(dir.paths().root())
    }

    fn nothing_running() -> SchedulerView {
        SchedulerView {
            max_agents: 0,
            paused: false,
            paused_projects: vec![],
            usage_limit_resets_at: None,
            claude_usage: None,
            running: vec![],
            queue: vec![],
        }
    }

    fn queued(paused: bool) -> QueuedTaskView {
        QueuedTaskView {
            project: "repository".to_string(),
            task: SLUG.to_string(),
            waiting_since: now().to_rfc3339(),
            paused,
            problem: None,
        }
    }
}
