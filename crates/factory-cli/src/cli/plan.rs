use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(client: &Client, task: String) -> Result<TaskView, CliError> {
    client.execute(Command::Plan { task })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, client, client_over, config_repository, playbooks_for_every_phase, ports,
        slug, some_config, some_task, task_in, task_repository, with_playbooks,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::wiring::Ports;

    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_move_a_task_to_planning() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let config = FactoryConfig {
            base_branch: "trunk".to_string(),
            ..with_playbooks(some_config())
        };
        let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
        config_repository(&dir, &config);
        playbooks_for_every_phase(&dir);
        let expected = Task {
            phase: Phase::Planning,
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..after(
                some_task(),
                "started",
                Phase::Backlog,
                Phase::Planning,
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
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![Worktree::for_task(&slug(), "trunk")]);
    }

    #[test]
    fn it_should_fail_to_start_if_task_is_not_in_backlog() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
        config_repository(&dir, &some_config());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::IllegalMove,
                "cannot plan a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_fail_to_start_if_factory_is_not_initialised() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::empty());

        let response = run(
            &client_over(
                &dir,
                Ports {
                    worktrees: worktrees.clone(),
                    ..ports(&dir)
                },
            ),
            SLUG.to_string(),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::NotInitialised,
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![some_task()]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_fail_to_start_a_missing_task() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());

        assert_eq!(
            run(&client(&dir), SLUG.to_string()),
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
        );
    }
}
