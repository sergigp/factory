use super::error::CliError;
use factory_core::domain::services::task_creator::{TaskCreator, TaskCreatorApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::task::task_description::TaskDescription;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

pub fn run(
    creator: &TaskCreator,
    lister: &TaskLister,
    description: String,
    slug: Option<String>,
) -> Result<TaskView, CliError> {
    let description = TaskDescription::new(description)?;
    let slug = match slug {
        Some(slug) => TaskSlug::new(slug)?,
        None => TaskSlug::from_description(&description)?,
    };
    Ok(lister.summarise(creator.create(slug, description)?)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        clock, config_repository, slug, some_config, some_task, task_lister, task_repository,
    };
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use std::sync::Arc;

    #[test]
    fn it_should_add_a_task_to_the_backlog() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        let creator = TaskCreator::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            clock(),
        );

        let response = run(
            &creator,
            &task_lister(&dir, &[]),
            "Add due dates".to_string(),
            None,
        );

        assert_eq!(
            response,
            Ok(TaskView {
                slug: "add-due-dates".to_string(),
                description: "Add due dates".to_string(),
                phase: "backlog".to_string(),
                blocked: None,
                failed_gates: 0,
                round_cap: None,
                reported: None,
                pull_request_url: None,
                worktree: None,
                branch: None,
                task_dir: None,
                playbook: None,
                playbook_problem: None,
                plan: None,
                waits_on: "human".to_string(),
                agent_running: false,
                open_questions: 0,
                findings_awaiting_decision: 0,
                note: None,
                comment: None,
                failed_checks: None,
                next_steps: vec!["factory plan add-due-dates".to_string()],
                updated_at: "2026-01-01T00:00:00+00:00".to_string(),
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![some_task()]);
    }

    #[test]
    fn it_should_add_a_task_with_the_given_slug() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        let creator = TaskCreator::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            clock(),
        );
        let expected = Task {
            slug: TaskSlug::new("due-dates").unwrap(),
            ..some_task()
        };

        let response = run(
            &creator,
            &task_lister(&dir, &[]),
            "Add due dates".to_string(),
            Some("due-dates".to_string()),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_add_if_slug_is_taken() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let creator = TaskCreator::new(
            tasks.clone(),
            config_repository(&dir, &some_config()),
            clock(),
        );

        let response = run(
            &creator,
            &task_lister(&dir, &[]),
            "Add due dates again".to_string(),
            Some(slug().to_string()),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "already-exists",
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
        assert_eq!(tasks.list().unwrap(), vec![some_task()]);
    }

    #[test]
    fn it_should_fail_to_add_if_factory_is_not_initialised() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        let creator = TaskCreator::new(
            tasks.clone(),
            Arc::new(TomlConfigRepository::new(dir.paths())),
            clock(),
        );

        let response = run(
            &creator,
            &task_lister(&dir, &[]),
            "Add due dates".to_string(),
            None,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "not-initialised",
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_add_if_description_is_empty() {
        let dir = TestFactoryDir::new();
        let creator = TaskCreator::new(
            task_repository(&dir, &[]),
            config_repository(&dir, &some_config()),
            clock(),
        );

        let response = run(&creator, &task_lister(&dir, &[]), "  ".to_string(), None);

        assert_eq!(
            response,
            Err(CliError::new(
                "invalid-input",
                "task description must not be empty"
            ))
        );
    }

    #[test]
    fn it_should_fail_to_add_if_slug_is_invalid() {
        let dir = TestFactoryDir::new();
        let creator = TaskCreator::new(
            task_repository(&dir, &[]),
            config_repository(&dir, &some_config()),
            clock(),
        );

        let response = run(
            &creator,
            &task_lister(&dir, &[]),
            "Add due dates".to_string(),
            Some("Due Dates".to_string()),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "invalid-input",
                "task slug must be kebab-case, start with a letter and be at most 50 \
                 characters: 'Due Dates'"
            ))
        );
    }
}
