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
    use crate::cli::test_support::{
        SLUG, after, attachments_of, client, image_file, task_in, task_repository,
    };
    use factory_core::domain::shared::error_code::ErrorCode;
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
    fn it_should_send_feedback_with_images() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
        let mockup = image_file(&dir, "mockup.webp", &[9, 8]);
        let expected = Task {
            phase: Phase::Planning,
            ..after(
                task_in(Phase::ReadyToBuild),
                "feedback",
                Phase::ReadyToBuild,
                Phase::Planning,
                Some("match the mockup"),
            )
        };

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "match the mockup".to_string(),
            vec![mockup],
        );

        assert_eq!(
            response,
            Ok(TaskView {
                attachment_names: vec!["01-mockup.webp".to_string()],
                ..TaskView::from(expected.clone())
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(
            attachments_of(&dir),
            vec![("01-mockup.webp".to_string(), vec![9, 8])]
        );
    }

    #[test]
    fn it_should_fail_to_send_feedback_if_an_image_is_over_10_mib() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
        let huge = image_file(&dir, "huge.png", &vec![0; 10 * 1024 * 1024 + 1]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "match the mockup".to_string(),
            vec![huge],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "an image must be at most 10 MiB, not 10485761 bytes"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::ReadyToBuild)]);
        assert_eq!(attachments_of(&dir), vec![]);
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
                ErrorCode::IllegalMove,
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
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "feedback must not be empty"
            ))
        );
    }
}
