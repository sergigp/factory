use super::error::CliError;
use factory_core::domain::services::task_canceller::{TaskCanceller, TaskCancellerApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

pub fn run(
    canceller: &TaskCanceller,
    lister: &TaskLister,
    task: String,
    force: bool,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(lister.summarise(canceller.cancel(&slug, force)?)?.into())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, config_repository, slug, some_config, some_task, task_in, task_lister,
        task_repository,
    };
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_cancel_a_task_and_keep_its_branch() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            blocked: Some("stuck".to_string()),
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..task_in(Phase::Published)
        };
        let tasks = task_repository(&dir, &[waiting]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        let canceller = TaskCanceller::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            pull_requests.clone(),
            worktrees.clone(),
            clock(),
        );
        let expected = Task {
            phase: Phase::Cancelled,
            ..after(
                task_in(Phase::Published),
                "cancelled",
                Phase::Published,
                Phase::Cancelled,
                None,
            )
        };

        let response = run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), false);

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
    fn it_should_fail_to_cancel_if_uncommitted_work_would_be_lost() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Open),
        ));
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 3, 0));
        let canceller = TaskCanceller::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            pull_requests.clone(),
            worktrees.clone(),
            clock(),
        );

        let response = run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), false);

        assert_eq!(
            response,
            Err(CliError::new(
                "work-would-be-lost",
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
        let canceller = TaskCanceller::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            worktrees.clone(),
            clock(),
        );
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

        let response = run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), true);

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_cancel_a_task_whose_worktree_is_gone() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let canceller = TaskCanceller::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            clock(),
        );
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

        let response = run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), false);

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_cancel_a_backlog_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let canceller = TaskCanceller::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            clock(),
        );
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

        let response = run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), false);

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_leave_a_merged_pull_request_alone() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Published)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            pull_request(PullRequestState::Merged),
        ));
        let canceller = TaskCanceller::new(
            tasks,
            config_repository(&dir, &some_config()),
            pull_requests.clone(),
            Arc::new(InMemoryWorktreeRepository::empty()),
            clock(),
        );

        run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), false).unwrap();

        assert_eq!(
            pull_requests.list(),
            vec![pull_request(PullRequestState::Merged)]
        );
    }

    #[test]
    fn it_should_fail_to_cancel_a_closed_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Closed)]);
        let canceller = TaskCanceller::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            clock(),
        );

        let response = run(&canceller, &task_lister(&dir, &[]), SLUG.to_string(), false);

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
                "cannot cancel a task in closed"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Closed)]);
    }

    fn worktree() -> Worktree {
        Worktree::for_task(&slug(), "main")
    }

    fn pull_request(state: PullRequestState) -> PullRequest {
        PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state,
        }
    }
}
