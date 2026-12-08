use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(client: &Client, task: String) -> Result<TaskView, CliError> {
    client.execute(Command::Close { task })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, client, client_over, config_repository, ports, slug, some_config, task_in,
        task_repository,
    };
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::{
        FAKE_HEAD, InMemoryWorktreeRepository,
    };
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::wiring::Ports;

    #[test]
    fn it_should_close_a_task_and_remove_its_worktree() {
        let dir = TestFactoryDir::new();
        let published = Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..task_in(Phase::Review)
        };
        let tasks = task_repository(&dir, &[published]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Closed,
            ..after(
                task_in(Phase::Review),
                "closed",
                Phase::Review,
                Phase::Closed,
                None,
            )
        };

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: Arc::new(FakePullRequestRepository::with(
                        &slug(),
                        pull_request(PullRequestState::Merged),
                    )),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_fail_to_close_if_the_pull_request_is_not_merged() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: Arc::new(FakePullRequestRepository::with(
                        &slug(),
                        pull_request(PullRequestState::Open),
                    )),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::PullRequestNotMerged,
                "the pull request of 'add-due-dates' is not merged; merge it first, or drop \
                 the task with `factory cancel add-due-dates`"
            ))
        );
        assert_eq!(
            response.map_err(|error| error.to_json()),
            Err(r#"{"error":"the pull request of 'add-due-dates' is not merged; merge it first, or drop the task with `factory cancel add-due-dates`","code":"pull-request-not-merged"}"#.to_string())
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
        assert_eq!(worktrees.list(), vec![worktree()]);
    }

    #[test]
    fn it_should_fail_to_close_if_uncommitted_work_would_be_lost() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 3, 2));
        config_repository(&dir, &some_config());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: Arc::new(FakePullRequestRepository::with(
                        &slug(),
                        pull_request(PullRequestState::Merged),
                    )),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
        );

        assert_eq!(
            response.map_err(|error| error.to_json()),
            Err(r#"{"error":"the task's worktree has 3 uncommitted file(s) that would be lost; commit or delete them, then close again","code":"work-would-be-lost"}"#.to_string())
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
        assert_eq!(worktrees.list(), vec![worktree()]);
        assert_eq!(worktrees.branches(), vec![slug()]);
    }

    #[test]
    fn it_should_fail_to_close_a_task_that_is_not_published() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

        let response = run(&client(&dir), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::IllegalMove,
                "cannot close a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    fn worktree() -> Worktree {
        Worktree::for_task(&slug(), "main")
    }

    /// A pull request at the head of the task's branch.
    fn pull_request(state: PullRequestState) -> PullRequest {
        PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state,
            head: FAKE_HEAD.to_string(),
        }
    }
}
