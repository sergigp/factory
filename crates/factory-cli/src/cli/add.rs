use std::path::PathBuf;

use super::client::Client;
use super::error::CliError;
use super::image_file::ImageFile;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

/// Adds the task, then attaches its images in order. Every image is read
/// and checked first, so a bad one adds nothing.
pub fn run(
    client: &Client,
    description: String,
    slug: Option<String>,
    images: Vec<PathBuf>,
    auto_build: bool,
) -> Result<TaskView, CliError> {
    let images = ImageFile::read_all(&images)?;
    let view: TaskView = client.execute(Command::Add {
        description,
        slug,
        auto_build,
    })?;
    ImageFile::attach_all(client, &view.slug, images)?;
    Ok(view)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        attachments_of, client, config_repository, image_file, slug, some_config, some_task,
        task_repository,
    };
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_number::TaskNumber;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;

    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_add_a_task_to_the_backlog() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        config_repository(&dir, &some_config());

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            None,
            vec![],
            false,
        );

        assert_eq!(
            response,
            Ok(TaskView {
                cost_usd: Some(0),
                green_gate: None,
                queued_for_slot: false,
                slug: "add-due-dates".to_string(),
                number: Some(1),
                title: None,
                title_pending: false,
                auto_build: false,
                description: "Add due dates".to_string(),
                phase: "backlog".to_string(),
                blocked: None,
                failed_gates: 0,
                round_cap: None,
                reported: None,
                pull_request_url: None,
                worktree: None,
                branch: None,
                kept_branch: None,
                task_dir: None,
                attachments: None,
                attachment_names: vec![],
                playbook: None,
                playbook_problem: None,
                plan: None,
                waits_on: "human".to_string(),
                agent_running: false,
                agent_started_at: None,
                phase_clock: None,
                plan_gap: None,
                open_questions: 0,
                findings_awaiting_decision: 0,
                plan_progress: None,
                archived: false,
                note: None,
                comment: None,
                failed_checks: None,
                problem: None,
                next_steps: vec!["factory plan add-due-dates".to_string()],
                updated_at: "2026-01-01T00:00:00+00:00".to_string(),
                route: None,
                complexity: None,
                revise_rounds: 0,
                review_round_cap: None,
                revise_reasons: vec![],
                waiting_for: None,
                comments_waiting: 0,
                follow_up_of: None,
                pull_request_status: None,
                changes: None,
                current_log: None,
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![first()]);
    }

    #[test]
    fn it_should_add_a_task_that_builds_by_itself() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        config_repository(&dir, &some_config());
        let expected = first().with_auto_build(true);

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            None,
            vec![],
            true,
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_add_a_task_with_its_images() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        config_repository(&dir, &some_config());
        let images = [
            image_file(&dir, "bug.png", &[1, 2, 3]),
            image_file(&dir, "mockup.JPG", &[4, 5]),
        ];

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            None,
            images.to_vec(),
            false,
        );

        assert_eq!(response, Ok(TaskView::from(first())));
        assert_eq!(tasks.list().unwrap(), vec![first()]);
        assert_eq!(
            attachments_of(&dir),
            vec![
                ("01-bug.png".to_string(), vec![1, 2, 3]),
                ("02-mockup.jpg".to_string(), vec![4, 5]),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_add_if_an_image_is_not_png_jpeg_gif_or_webp() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        config_repository(&dir, &some_config());
        let notes = image_file(&dir, "notes.txt", b"not an image");

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            None,
            vec![notes.clone()],
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                format!(
                    "'{}' is not a PNG, JPEG, GIF or WebP image",
                    notes.display()
                )
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_add_if_an_image_cannot_be_read() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        config_repository(&dir, &some_config());
        let missing = dir.home().join("missing.png");

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            None,
            vec![missing.clone()],
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                format!(
                    "could not read the image '{}': {}",
                    missing.display(),
                    std::fs::read(&missing).unwrap_err()
                )
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![]);
    }

    #[test]
    fn it_should_add_a_task_with_the_given_slug() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        config_repository(&dir, &some_config());
        let expected = Task {
            slug: TaskSlug::new("due-dates").unwrap(),
            ..first()
        };

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            Some("due-dates".to_string()),
            vec![],
            false,
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_add_if_slug_is_taken() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        config_repository(&dir, &some_config());

        let response = run(
            &client(&dir),
            "Add due dates again".to_string(),
            Some(slug().to_string()),
            vec![],
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::AlreadyExists,
                "task 'add-due-dates' already exists"
            ))
        );
        assert_eq!(
            response.map_err(|error| error.to_json()),
            Err(
                r#"{"error":"task 'add-due-dates' already exists","code":"already-exists"}"#
                    .to_string()
            )
        );
        assert_eq!(tasks.list().unwrap(), vec![first()]);
    }

    #[test]
    fn it_should_fail_to_add_if_factory_is_not_initialised() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            None,
            vec![],
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::NotInitialised,
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_add_if_description_is_empty() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());

        let response = run(&client(&dir), "  ".to_string(), None, vec![], false);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "task description must not be empty"
            ))
        );
    }

    #[test]
    fn it_should_fail_to_add_if_slug_is_invalid() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());

        let response = run(
            &client(&dir),
            "Add due dates".to_string(),
            Some("Due Dates".to_string()),
            vec![],
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "task slug must be kebab-case, start with a letter and be at most 50 \
                 characters: 'Due Dates'"
            ))
        );
    }

    fn first() -> Task {
        some_task().with_number(TaskNumber::new(1).unwrap())
    }
}
