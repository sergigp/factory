use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::remove_view::RemoveView;

pub fn run(client: &Client, task: String) -> Result<RemoveView, CliError> {
    client.execute(Command::Remove { task })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, client, some_task, task_in, task_repository};
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_remove_a_cancelled_task() {
        let dir = TestFactoryDir::new();
        let other = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            ..some_task()
        };
        let tasks = task_repository(&dir, &[task_in(Phase::Cancelled), other.clone()]);

        let response = run(&client(&dir), SLUG.to_string());

        assert_eq!(
            response,
            Ok(RemoveView {
                slug: "add-due-dates".to_string(),
                phase: "cancelled".to_string()
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![other]);
    }

    #[test]
    fn it_should_remove_backlog_and_closed_tasks() {
        let dir = TestFactoryDir::new();

        let phases: Vec<String> = [Phase::Backlog, Phase::Closed]
            .into_iter()
            .map(|phase| {
                task_repository(&dir, &[task_in(phase)]);
                run(&client(&dir), SLUG.to_string()).unwrap().phase
            })
            .collect();

        assert_eq!(phases, vec!["backlog".to_string(), "closed".to_string()]);
    }

    #[test]
    fn it_should_fail_to_remove_a_task_in_flight() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

        let response = run(&client(&dir), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::IllegalMove,
                "cannot remove a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_remove_a_missing_task() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(&client(&dir), SLUG.to_string()),
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
        );
    }
}
