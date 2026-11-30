use super::error::CliError;
use factory_core::domain::playbook::errors::PlaybookError;
use factory_core::domain::playbook::playbook::Playbook;
use factory_core::domain::services::playbook_finder::{PlaybookFinder, PlaybookFinderApi};
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
use factory_core::views::task_view::TaskView;

pub fn run(
    finder: &TaskFinder,
    playbooks: &PlaybookFinder,
    paths: &FactoryPaths,
    task: String,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    let task = finder.find(&slug)?;
    let (playbook, playbook_problem) = shown(playbooks.find(task.phase));
    Ok(TaskView {
        task_dir: Some(paths.task_dir(&slug).display().to_string()),
        playbook,
        playbook_problem,
        ..task.into()
    })
}

/// A phase without a usable playbook is still shown: the problem is part of
/// the task's status, not a reason to hide the task.
fn shown(found: Result<Option<Playbook>, PlaybookError>) -> (Option<String>, Option<String>) {
    match found {
        Ok(playbook) => (
            playbook.map(|playbook| playbook.path.display().to_string()),
            None,
        ),
        Err(error) => (None, Some(format!("{:#}", anyhow::Error::from(error)))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, config_repository, playbook, playbook_repository, reported_in, slug, some_config,
        task_in, task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use std::sync::Arc;

    #[test]
    fn it_should_show_a_task_with_its_next_steps() {
        let dir = TestFactoryDir::new();
        let task = Task {
            failed_gates: 1,
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..task_in(Phase::Building)
        };
        let finder = TaskFinder::new(task_repository(&dir, &[task]));
        let rust_build = playbook(&dir, "rust-build", Phase::Building);
        let playbooks = PlaybookFinder::new(
            config_repository(&dir, &building_with("rust-build")),
            playbook_repository(&dir, std::slice::from_ref(&rust_build)),
        );

        let response = run(&finder, &playbooks, &dir.paths(), SLUG.to_string());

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
                playbook: Some(rust_build.path.display().to_string()),
                playbook_problem: None,
                waits_on: "agent".to_string(),
                note: None,
                comment: None,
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
                run(
                    &finder,
                    &any_playbooks(&dir),
                    &dir.paths(),
                    SLUG.to_string(),
                )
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
    fn it_should_show_a_playbook_only_where_an_agent_works() {
        let dir = TestFactoryDir::new();
        let declared = FactoryConfig {
            planning: PhaseConfig::with_playbook("openspec-plan"),
            building: PhaseConfig::with_playbook("rust-build"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            publishing: PhaseConfig::with_playbook("pr-with-evidence"),
            ..some_config()
        };
        let playbooks = PlaybookFinder::new(
            config_repository(&dir, &declared),
            playbook_repository(
                &dir,
                &[
                    playbook(&dir, "openspec-plan", Phase::Planning),
                    playbook(&dir, "rust-build", Phase::Building),
                    playbook(&dir, "rust-audit", Phase::Verification),
                    playbook(&dir, "pr-with-evidence", Phase::Publishing),
                ],
            ),
        );

        let shown: Vec<(Option<String>, Option<String>)> = Phase::ALL
            .into_iter()
            .map(|phase| {
                let finder = TaskFinder::new(task_repository(&dir, &[task_in(phase)]));
                let view = run(&finder, &playbooks, &dir.paths(), SLUG.to_string()).unwrap();
                (view.playbook, view.playbook_problem)
            })
            .collect();

        let path = |name: &str| {
            let file = dir.playbooks_dir().join(format!("{name}.md"));
            (Some(file.display().to_string()), None)
        };
        assert_eq!(
            shown,
            vec![
                (None, None),
                path("openspec-plan"),
                (None, None),
                path("rust-build"),
                path("rust-audit"),
                path("pr-with-evidence"),
                (None, None),
                (None, None),
                (None, None),
                (None, None),
            ]
        );
    }

    #[test]
    fn it_should_show_why_a_phase_has_no_usable_playbook() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[task_in(Phase::Building)]));
        let written = playbook_repository(
            &dir,
            &[
                playbook(&dir, "rust-audit", Phase::Verification),
                playbook(&dir, "broken", Phase::Building),
            ],
        );
        let broken = dir.playbooks_dir().join("broken.md");
        std::fs::write(&broken, "# no frontmatter\n").unwrap();
        let configs = [
            some_config(),
            building_with("rust-build"),
            building_with("rust-audit"),
            building_with("../rust-build"),
            building_with("broken"),
        ];

        let problems: Vec<(Option<String>, Option<String>)> = configs
            .into_iter()
            .map(|config| {
                let playbooks =
                    PlaybookFinder::new(config_repository(&dir, &config), written.clone());
                let view = run(&finder, &playbooks, &dir.paths(), SLUG.to_string()).unwrap();
                (view.playbook, view.playbook_problem)
            })
            .collect();

        assert_eq!(
            problems,
            vec![
                (
                    None,
                    Some(
                        "no playbook declared for building; set `playbook` under [building] in \
                         the config"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(
                        "playbook 'rust-build' not found; create rust-build.md in the playbooks \
                         directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(
                        "playbook 'rust-audit' is written for verification, but it is declared \
                         for building"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(
                        "playbook name must be kebab-case, start with a letter and be at most \
                         50 characters: '../rust-build'"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(format!(
                        "could not read the playbook at {}: it does not start with a frontmatter",
                        broken.display()
                    ))
                ),
            ]
        );
    }

    #[test]
    fn it_should_show_that_the_factory_is_not_initialised() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[task_in(Phase::Building)]));
        let playbooks = PlaybookFinder::new(
            Arc::new(TomlConfigRepository::new(dir.paths())),
            playbook_repository(&dir, &[]),
        );

        let view = run(&finder, &playbooks, &dir.paths(), SLUG.to_string()).unwrap();

        assert_eq!(
            (view.playbook, view.playbook_problem),
            (
                None,
                Some(
                    "the factory is not initialised in this repository; run `factory init`"
                        .to_string()
                )
            )
        );
    }

    #[test]
    fn it_should_fail_to_show_a_missing_task() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(
            run(
                &finder,
                &any_playbooks(&dir),
                &dir.paths(),
                SLUG.to_string()
            ),
            Err(CliError::new("task 'add-due-dates' not found"))
        );
    }

    #[test]
    fn it_should_fail_to_show_if_slug_is_invalid() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(
            run(
                &finder,
                &any_playbooks(&dir),
                &dir.paths(),
                "../etc".to_string()
            ),
            Err(CliError::new(
                "task slug must be kebab-case, start with a letter and be at most 50 \
                 characters: '../etc'"
            ))
        );
    }

    fn building_with(playbook: &str) -> FactoryConfig {
        FactoryConfig {
            building: PhaseConfig::with_playbook(playbook),
            ..some_config()
        }
    }

    /// For the tests that do not look at the playbook.
    fn any_playbooks(dir: &TestFactoryDir) -> PlaybookFinder {
        PlaybookFinder::new(
            config_repository(dir, &some_config()),
            playbook_repository(dir, &[]),
        )
    }
}
