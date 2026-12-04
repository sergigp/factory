use std::path::PathBuf;

use super::client::Client;
use super::error::CliError;
use super::image_file::ImageFile;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

/// Attaches the images, then sends the plan back with the feedback.
pub fn run(
    client: &Client,
    task: String,
    text: String,
    images: Vec<PathBuf>,
) -> Result<TaskView, CliError> {
    let images = ImageFile::read_all(&images)?;
    ImageFile::attach_all(client, &task, images)?;
    client.execute(Command::Feedback { task, text })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, client, task_in, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_send_a_plan_back_to_planning() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
        let expected = Task {
            phase: Phase::Planning,
            ..after(
                task_in(Phase::ReadyToBuild),
                "feedback",
                Phase::ReadyToBuild,
                Phase::Planning,
                Some("split the migration out"),
            )
        };

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            " split the migration out ".to_string(),
            vec![],
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_give_feedback_if_plan_is_not_ready() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "too late".to_string(),
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
                "cannot give feedback on a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_give_feedback_if_text_is_empty() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(&client(&dir), SLUG.to_string(), "  ".to_string(), vec![]),
            Err(CliError::new("invalid-input", "feedback must not be empty"))
        );
    }
}
