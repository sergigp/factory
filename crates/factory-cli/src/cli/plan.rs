use super::error::CliError;
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::services::task_planner::{TaskPlanner, TaskPlannerApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

pub fn run(starter: &TaskPlanner, lister: &TaskLister, task: String) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(lister.summarise(starter.plan(&slug)?)?.into())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, config_repository, slug, some_config, some_task, task_in, task_lister,
        task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_move_a_task_to_planning() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let config = FactoryConfig {
            base_branch: "trunk".to_string(),
            ..some_config()
        };
        let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
        let starter = TaskPlanner::new(
            tasks.clone(),
            config_repository(&dir, &config),
            worktrees.clone(),
            clock(),
        );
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

        let response = run(&starter, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![Worktree::for_task(&slug(), "trunk")]);
    }

    #[test]
    fn it_should_fail_to_start_if_task_is_not_in_backlog() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
        let starter = TaskPlanner::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            worktrees.clone(),
            clock(),
        );

        let response = run(&starter, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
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
        let starter = TaskPlanner::new(
            tasks.clone(),
            Arc::new(TomlConfigRepository::new(dir.paths())),
            worktrees.clone(),
            clock(),
        );

        let response = run(&starter, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "not-initialised",
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![some_task()]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_fail_to_start_a_missing_task() {
        let dir = TestFactoryDir::new();
        let starter = TaskPlanner::new(
            task_repository(&dir, &[]),
            config_repository(&dir, &some_config()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            clock(),
        );

        assert_eq!(
            run(&starter, &task_lister(&dir, &[]), SLUG.to_string()),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }
}
