use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(client: &Client, task: String, force: bool) -> Result<TaskView, CliError> {
    client.execute(Command::Cancel { task, force })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, client, client_over, config_repository, ports, slug, some_config, some_task,
        task_in, task_repository,
    };
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::pull_request::pull_request_status::PullRequestStatus;
    use factory_core::domain::pull_request::review_state::ReviewState;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::wiring::Ports;

    #[test]
    fn it_should_cancel_a_task_and_keep_its_branch() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            blocked: Some("stuck".to_string()),
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..task_in(Phase::Review)
        };
        let tasks = task_repository(&dir, &[waiting]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Cancelled,
            ..after(
                task_in(Phase::Review),
                "cancelled",
                Phase::Review,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: pull_requests.clone(),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Closed)]
        );
        assert_eq!(worktrees.list(), vec![]);
        assert_eq!(worktrees.branches(), vec![slug()]);
    }

    #[test]
    fn it_should_show_the_pull_request_closed_once_a_cancel_closes_it() {
        let dir = TestFactoryDir::new();
        let watched = Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            pull_request_status: Some(pull_request_status(PullRequestState::Open)),
            ..task_in(Phase::Review)
        };
        let tasks = task_repository(&dir, &[watched]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Cancelled,
            pull_request_status: Some(pull_request_status(PullRequestState::Closed)),
            ..after(
                task_in(Phase::Review),
                "cancelled",
                Phase::Review,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests,
                    worktrees,
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_cancel_if_uncommitted_work_would_be_lost() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 3, 0));
        config_repository(&dir, &some_config());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: pull_requests.clone(),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::WorkWouldBeLost,
                "the task's worktree has 3 uncommitted file(s) that would be lost; commit them \
                 or pass --force"
            ))
        );
        assert_eq!(
            response.map_err(|error| error.to_json()),
            Err(r#"{"error":"the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force","code":"work-would-be-lost"}"#.to_string())
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Open)]
        );
        assert_eq!(worktrees.list(), vec![worktree()]);
    }

    #[test]
    fn it_should_discard_uncommitted_work_if_forced() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 3, 0));
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Cancelled,
            ..after(
                task_in(Phase::Building),
                "cancelled",
                Phase::Building,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(
            &client_over(
                &dir,
                Ports {
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            true,
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_cancel_a_task_whose_worktree_is_gone() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Cancelled,
            ..after(
                task_in(Phase::Planning),
                "cancelled",
                Phase::Planning,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(&client(&dir), SLUG.to_string(), false);

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_cancel_a_backlog_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Cancelled,
            ..after(
                some_task(),
                "cancelled",
                Phase::Backlog,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(&client(&dir), SLUG.to_string(), false);

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_leave_a_merged_pull_request_alone() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Review)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Merged),
        ));
        config_repository(&dir, &some_config());

        run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: pull_requests.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        )
        .unwrap();

        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Merged)]
        );
    }

    #[test]
    fn it_should_leave_the_pull_request_open_if_the_worktree_cannot_be_removed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        let worktrees = Arc::new(
            InMemoryWorktreeRepository::with(worktree(), 0, 2)
                .failing_removal("cannot remove a locked working tree"),
        );
        config_repository(&dir, &some_config());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: pull_requests.clone(),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Internal,
                "cannot remove a locked working tree"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Open)]
        );
        assert_eq!(worktrees.list(), vec![worktree()]);
    }

    #[test]
    fn it_should_remove_the_worktree_and_keep_the_task_if_the_pull_request_cannot_be_closed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
        let pull_requests = Arc::new(
            FakePullRequestRepository::with(&slug(), pull_request(PullRequestState::Open))
                .failing_close("HTTP 502: Bad Gateway"),
        );
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        config_repository(&dir, &some_config());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: pull_requests.clone(),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(ErrorCode::Internal, "HTTP 502: Bad Gateway"))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Open)]
        );
        assert_eq!(worktrees.list(), vec![]);
        assert_eq!(worktrees.branches(), vec![slug()]);
    }

    #[test]
    fn it_should_finish_a_cancel_whose_pull_request_could_not_be_closed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        config_repository(&dir, &some_config());
        let expected = Task {
            phase: Phase::Cancelled,
            ..after(
                task_in(Phase::Review),
                "cancelled",
                Phase::Review,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: pull_requests.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Closed)]
        );
    }

    #[test]
    fn it_should_fail_to_cancel_if_the_pull_request_cannot_be_looked_up() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        config_repository(&dir, &some_config());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    pull_requests: Arc::new(
                        FakePullRequestRepository::empty().failing_lookup("HTTP 502: Bad Gateway"),
                    ),
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(ErrorCode::Internal, "HTTP 502: Bad Gateway"))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
        assert_eq!(worktrees.list(), vec![worktree()]);
    }

    #[test]
    fn it_should_fail_to_cancel_a_closed_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Closed)]);
        config_repository(&dir, &some_config());

        let response = run(&client(&dir), SLUG.to_string(), false);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::IllegalMove,
                "cannot cancel a task in closed"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Closed)]);
    }

    fn worktree() -> Worktree {
        Worktree::for_task(&slug(), "main")
    }

    fn pull_request_status(state: PullRequestState) -> PullRequestStatus {
        PullRequestStatus {
            state,
            review: ReviewState::Approved,
            up_to_date: true,
            checks: vec![],
        }
    }

    fn pull_request(state: PullRequestState) -> PullRequest {
        PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state,
            head: String::new(),
        }
    }
}
