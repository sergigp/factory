use super::error::CliError;
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
use factory_core::views::task_view::TaskView;

pub fn run(finder: &TaskFinder, paths: &FactoryPaths, task: String) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(TaskView {
        task_dir: Some(paths.task_dir(&slug).display().to_string()),
        ..finder.find(&slug)?.into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, reported_in, slug, task_in, task_repository};
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_show_a_task_with_its_next_steps() {
        let dir = TestFactoryDir::new();
        let task = Task {
            failed_gates: 1,
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..task_in(Phase::Building)
        };
        let finder = TaskFinder::new(task_repository(&dir, &[task]));

        let response = run(&finder, &dir.paths(), SLUG.to_string());

        assert_eq!(
            response,
            Ok(TaskView {
                slug: "add-due-dates".to_string(),
                description: "Add due dates".to_string(),
                phase: "building".to_string(),
                needs_human: None,
                failed_gates: 1,
                round_cap: Some(2),
                reported: None,
                pull_request_url: Some("https://example.test/pr/1".to_string()),
                worktree: None,
                branch: Some("add-due-dates".to_string()),
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                waits_on: "agent".to_string(),
                note: None,
                next_steps: vec![
                    "factory report add-due-dates done --advance".to_string(),
                    "factory report add-due-dates plan-gap --reason \"<why>\" --advance"
                        .to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                updated_at: "2026-01-01T00:00:00+00:00".to_string(),
            })
        );
    }

    #[test]
    fn it_should_show_the_next_steps_of_every_situation() {
        let dir = TestFactoryDir::new();
        let situations = [
            task_in(Phase::Backlog),
            task_in(Phase::Planning),
            task_in(Phase::ReadyForDevelopment),
            reported_in(Phase::Building, Outcome::Done, None),
            Task {
                needs_human: Some("which format?".to_string()),
                ..task_in(Phase::Verification)
            },
            task_in(Phase::ReadyToReview),
            task_in(Phase::Merged),
            task_in(Phase::Deployed),
            task_in(Phase::Cancelled),
        ];

        let next_steps: Vec<Vec<String>> = situations
            .into_iter()
            .map(|task| {
                let finder = TaskFinder::new(task_repository(&dir, &[task]));
                run(&finder, &dir.paths(), SLUG.to_string())
                    .unwrap()
                    .next_steps
            })
            .collect();

        assert_eq!(
            next_steps,
            vec![
                vec!["factory plan add-due-dates".to_string()],
                vec![
                    "factory report add-due-dates done --advance".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                vec![
                    "factory approve add-due-dates".to_string(),
                    "factory feedback add-due-dates \"<text>\"".to_string()
                ],
                vec!["factory advance add-due-dates".to_string()],
                vec!["factory answer add-due-dates".to_string()],
                vec![
                    "factory report add-due-dates review-approved --advance".to_string(),
                    "factory report add-due-dates changes-requested --reason \"<why>\" --advance"
                        .to_string(),
                ],
                vec!["factory report add-due-dates deploy-detected --advance".to_string()],
                vec![],
                vec![],
            ]
        );
    }

    #[test]
    fn it_should_fail_to_show_a_missing_task() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(
            run(&finder, &dir.paths(), SLUG.to_string()),
            Err(CliError::new("task 'add-due-dates' not found"))
        );
    }

    #[test]
    fn it_should_fail_to_show_if_slug_is_invalid() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(
            run(&finder, &dir.paths(), "../etc".to_string()),
            Err(CliError::new(
                "task slug must be kebab-case, start with a letter and be at most 50 \
                 characters: '../etc'"
            ))
        );
    }
}
