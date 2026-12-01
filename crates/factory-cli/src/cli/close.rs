use super::error::CliError;
use factory_core::domain::services::task_closer::{TaskCloser, TaskCloserApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

pub fn run(closer: &TaskCloser, lister: &TaskLister, task: String) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(lister.summarise(closer.close(&slug)?)?.into())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, slug, task_in, task_lister, task_repository,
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
    fn it_should_close_a_task_and_remove_its_worktree() {
        let dir = TestFactoryDir::new();
        let published = Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..task_in(Phase::Published)
        };
        let tasks = task_repository(&dir, &[published]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        let closer = TaskCloser::new(
            tasks.clone(),
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Merged),
            )),
            worktrees.clone(),
            clock(),
        );
        let expected = Task {
            phase: Phase::Closed,
            ..after(
                task_in(Phase::Published),
                "closed",
                Phase::Published,
                Phase::Closed,
                None,
            )
        };

        let response = run(&closer, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_fail_to_close_if_the_pull_request_is_not_merged() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Published)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::with(worktree(), 0, 2));
        let closer = TaskCloser::new(
            tasks.clone(),
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Open),
            )),
            worktrees.clone(),
            clock(),
        );

        let response = run(&closer, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "pull-request-not-merged",
                "the pull request of 'add-due-dates' is not merged; merge it first, or drop \
                 the task with `factory cancel add-due-dates`"
            ))
        );
        assert_eq!(
            response.map_err(|error| error.to_json()),
            Err(r#"{"error":"the pull request of 'add-due-dates' is not merged; merge it first, or drop the task with `factory cancel add-due-dates`","code":"pull-request-not-merged"}"#.to_string())
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Published)]);
        assert_eq!(worktrees.list(), vec![worktree()]);
    }

    #[test]
    fn it_should_fail_to_close_a_task_that_is_not_published() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let closer = TaskCloser::new(
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            clock(),
        );

        let response = run(&closer, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
                "cannot close a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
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
