use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(client: &Client, task: String, description: String) -> Result<TaskView, CliError> {
    client.execute(Command::Edit { task, description })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, client, some_task, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_description::TaskDescription;
    use factory_core::domain::task::task_title::TaskTitle;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_edit_a_backlog_task() {
        let dir = TestFactoryDir::new();
        let titled = Task {
            title: Some(TaskTitle::new("Due dates").unwrap()),
            ..some_task()
        };
        let tasks = task_repository(&dir, &[titled]);
        let expected = Task {
            description: TaskDescription::new("Add due dates and an overdue filter").unwrap(),
            ..after(some_task(), "edited", Phase::Backlog, Phase::Backlog, None)
        };

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "Add due dates and an overdue filter".to_string(),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }
}
