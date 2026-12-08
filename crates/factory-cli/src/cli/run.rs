use std::io::Write;

use super::client::Client;
use super::error::CliError;
use super::scheduler;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::domain::task::waiting_for::WaitingFor;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::TaskView;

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
        if ![WaitingFor::Agent, WaitingFor::PullRequest]
            .map(WaitingFor::as_str)
            .contains(&now.waits_on.as_str())
            || !now.agent_running
        {
            return Ok(now);
        }
    }
    Err(CliError::new(
        ErrorCode::Internal,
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
        SLUG, api_reviewing, api_with_agents, asks_a_human, client_of, clock, now,
        ready_for_agents, reported_risk, serve, slug, some_activity, task_in, task_repository,
        waiting_on_an_agent,
    };
    use crate::cli::transport::SchedulerRequest;
    use factory_core::api::project_selector::ProjectSelector;
    use factory_core::domain::agent::agent_exit::AgentExit;
    use factory_core::domain::pull_request::account::Account;
    use factory_core::domain::pull_request::check_result::CheckResult;
    use factory_core::domain::pull_request::posted_comment::PostedComment;
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_activity::PullRequestActivity;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::review_comment::comment_id::CommentId;
    use factory_core::domain::review_comment::comment_outcome::CommentOutcome;
    use factory_core::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
    use factory_core::domain::review_comment::review_comment::ReviewComment;
    use factory_core::domain::services::outcome_reporter::OutcomeReporterApi;
    use factory_core::domain::task::complexity::Complexity;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::route::Route;
    use factory_core::domain::task::route_basis::RouteBasis;
    use factory_core::domain::task::route_kind::RouteKind;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_number::TaskNumber;
    use factory_core::infrastructure::repositories::claude_agent_runner::{
        AgentScript, InMemoryAgentRunner,
    };
    use factory_core::infrastructure::repositories::file_comment_repository::{
        CommentRepository, FileCommentRepository,
    };
    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::repositories::git_worktree_repository::FAKE_HEAD;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::test_support::{check_run, outcome_reporter};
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
                ErrorCode::NoAgentWorks,
                "no agent works in ready-to-build: there is nothing to run"
            ))
        );
        assert_eq!(
            tasks.list().unwrap(),
            vec![task_in(Phase::ReadyToBuild).with_number(TaskNumber::new(1).unwrap())]
        );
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
    fn it_should_watch_a_task_in_review_at_once() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let tasks = task_repository(&dir, &[reviewing()]);
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let reviews = Arc::new(FakePullRequestRepository::with_activity(
            &slug(),
            PullRequestActivity {
                checks: vec![check_run("test", CheckResult::Pending)],
                ..pull_request(PullRequestState::Open, vec![])
            },
        ));
        let server = serve(api_reviewing(&dir, &agents, reviews), 0);

        let (response, _) = followed(&server, &dir);

        assert_eq!(
            (
                response.map(|task| (task.phase, task.waiting_for)),
                phases(&tasks)
            ),
            (
                Ok(("review".to_string(), Some("checks".to_string()))),
                vec![Phase::Review]
            )
        );
    }

    #[test]
    fn it_should_follow_a_task_through_review_until_it_is_closed() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let tasks = task_repository(&dir, &[reviewing()]);
        let reviews = Arc::new(FakePullRequestRepository::with_activity(
            &slug(),
            pull_request(PullRequestState::Open, vec![comment("r12")]),
        ));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![revises(
            &dir, &tasks, &reviews,
        )]));
        let server = serve(api_reviewing(&dir, &agents, reviews), 0);

        let (response, _) = followed(&server, &dir);

        assert_eq!(
            (
                response.map(|task| task.phase),
                phases(&tasks),
                agents.sessions().len()
            ),
            (Ok("closed".to_string()), vec![Phase::Closed], 1)
        );
    }

    #[test]
    fn it_should_follow_a_task_on_while_its_revise_agent_works() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let tasks = task_repository(&dir, &[reviewing()]);
        let reviews = Arc::new(FakePullRequestRepository::with_activity(
            &slug(),
            pull_request(PullRequestState::Open, vec![comment("r12")]),
        ));
        let (told, heard) = mpsc::channel::<()>();
        let (heard, revise) = (
            std::sync::Mutex::new(heard),
            revises(&dir, &tasks, &reviews),
        );
        let agents = Arc::new(InMemoryAgentRunner::with(vec![Box::new(move |session| {
            let _ = heard.lock().unwrap().recv_timeout(LONG);
            revise(session)
        })]));
        let server = serve(api_reviewing(&dir, &agents, reviews), 0);
        let (address, project) = (server.addresses()[0].to_string(), here(&dir));
        let (done, following) = mpsc::channel();
        std::thread::spawn(move || {
            let address = ServerAddress::new(&address, AddressSource::Variable);
            let client = Client::new(Box::new(HttpTransport::new(address)), project);
            let mut progress = Telling {
                after: 2,
                lines: 0,
                told,
            };
            let _ = done.send(follow(&client, SLUG.to_string(), &mut progress));
        });

        let response = following.recv_timeout(LONG).expect("followed for too long");

        assert_eq!(
            (response.map(|task| task.phase), phases(&tasks)),
            (Ok("closed".to_string()), vec![Phase::Closed])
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
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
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

    /// The task every test uses, in review on an auto route decided on the
    /// head of its pull request, which is its worktree's.
    fn reviewing() -> Task {
        Task {
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            route: Some(Route {
                kind: RouteKind::Auto,
                reasons: vec![],
                set_by_person: true,
                basis: RouteBasis {
                    head: FAKE_HEAD.to_string(),
                    reports: 0,
                    ..RouteBasis::default()
                },
            }),
            ..task_in(Phase::Review)
        }
    }

    /// Its pull request at the worktree's head, with these comments.
    fn pull_request(state: PullRequestState, comments: Vec<PostedComment>) -> PullRequestActivity {
        let activity = some_activity();
        PullRequestActivity {
            pull_request: PullRequest {
                state,
                head: FAKE_HEAD.to_string(),
                ..activity.pull_request
            },
            comments,
            ..activity
        }
    }

    fn comment(id: &str) -> PostedComment {
        PostedComment {
            id: CommentId::new(id).unwrap(),
            author: Account {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: now(),
        }
    }

    /// A revise agent that answers every comment of its round and reports
    /// done with a low risk; meanwhile the pull request is merged.
    fn revises(
        dir: &TestFactoryDir,
        tasks: &Arc<FileTaskRepository>,
        reviews: &Arc<FakePullRequestRepository>,
    ) -> AgentScript {
        let (tasks, reviews) = (tasks.clone(), reviews.clone());
        let comments = FileCommentRepository::new(dir.paths());
        Box::new(move |session| {
            for comment in comments.list(&session.slug).unwrap() {
                let answered = ReviewComment {
                    outcome: Some(CommentOutcome {
                        kind: CommentOutcomeKind::Done,
                        note: "renamed".to_string(),
                        finding: None,
                        question: None,
                        follow_up: None,
                        reply: None,
                        at: now(),
                    }),
                    ..comment
                };
                comments.save(&session.slug, &answered).unwrap();
            }
            outcome_reporter(&tasks, clock())
                .report(
                    &session.slug,
                    Outcome::Done,
                    None,
                    Some(reported_risk(Complexity::Low).risk),
                )
                .unwrap();
            reviews.change_activity(
                &session.slug,
                pull_request(PullRequestState::Merged, vec![]),
            );
            AgentExit::Completed
        })
    }

    fn phases(tasks: &FileTaskRepository) -> Vec<Phase> {
        tasks
            .list()
            .unwrap()
            .into_iter()
            .map(|task| task.phase)
            .collect()
    }

    fn here(dir: &TestFactoryDir) -> ProjectSelector {
        ProjectSelector::directory(dir.paths().root())
    }

    fn blocked(tasks: &[factory_core::domain::task::task::Task]) -> Vec<Option<String>> {
        tasks.iter().map(|task| task.blocked.clone()).collect()
    }

    /// Progress that tells `told` once `after` lines were written, and on
    /// every line after.
    struct Telling {
        after: usize,
        lines: usize,
        told: mpsc::Sender<()>,
    }

    impl Write for Telling {
        fn write(&mut self, written: &[u8]) -> std::io::Result<usize> {
            self.lines += written.iter().filter(|byte| **byte == b'\n').count();
            if self.lines >= self.after {
                let _ = self.told.send(());
            }
            Ok(written.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}
