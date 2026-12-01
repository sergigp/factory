use std::path::Path;

use super::error::CliError;
use factory_core::domain::playbook::errors::PlaybookError;
use factory_core::domain::playbook::playbook::Playbook;
use factory_core::domain::services::config_finder::{ConfigFinder, ConfigFinderApi};
use factory_core::domain::services::finding_finder::{FindingFinder, FindingFinderApi};
use factory_core::domain::services::playbook_finder::{PlaybookFinder, PlaybookFinderApi};
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
use factory_core::infrastructure::shared::task_lock::TaskLocks;
use factory_core::views::task_view::TaskView;

pub fn run(
    finder: &TaskFinder,
    configs: &ConfigFinder,
    playbooks: &PlaybookFinder,
    findings: &FindingFinder,
    locks: &TaskLocks,
    paths: &FactoryPaths,
    task: String,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    let task = finder.find(&slug)?;
    let (playbook, playbook_problem) = shown(playbooks.find(task.phase));
    let decide = decide_step(findings, &task)?;
    let view = TaskView {
        task_dir: Some(paths.task_dir(&slug).display().to_string()),
        agent_running: locks.is_running(&slug)?,
        plan: plan_in_worktree(configs, &task),
        playbook,
        playbook_problem,
        ..task.into()
    };
    Ok(match decide {
        Some(step) => TaskView {
            next_steps: vec![step],
            ..view
        },
        None => view,
    })
}

/// A task that is blocked because findings wait for a decision resumes
/// once each of them is decided: the next step names them.
fn decide_step(findings: &FindingFinder, task: &Task) -> Result<Option<String>, CliError> {
    if task.blocked.is_none() || task.phase != Phase::Verification {
        return Ok(None);
    }
    let waiting: Vec<String> = findings
        .list(&task.slug)?
        .iter()
        .filter(|finding| finding.awaits_decision())
        .map(|finding| format!("{}=<fix|leave|plan>", finding.id))
        .collect();
    Ok(
        (!waiting.is_empty())
            .then(|| format!("factory answer {} {}", task.slug, waiting.join(" "))),
    )
}

/// Where the task's plan is, while the task has a worktree and if the
/// project said where its plans go.
fn plan_in_worktree(configs: &ConfigFinder, task: &Task) -> Option<String> {
    let worktree = task.worktree_path.as_ref()?;
    let plan = configs.find().ok()?.plan_path(&task.slug)?;
    Some(Path::new(worktree).join(plan).display().to_string())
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
        SLUG, config_repository, finding, finding_repository, playbook, playbook_repository,
        reported_in, slug, some_config, task_in, task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::task::outcome::Outcome;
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

        let response = run(
            &finder,
            &any_configs(&dir),
            &playbooks,
            &any_findings(&dir),
            &TaskLocks::new(dir.paths()),
            &dir.paths(),
            SLUG.to_string(),
        );

        assert_eq!(
            response,
            Ok(TaskView {
                slug: "add-due-dates".to_string(),
                description: "Add due dates".to_string(),
                phase: "building".to_string(),
                blocked: None,
                failed_gates: 1,
                round_cap: Some(2),
                reported: None,
                pull_request_url: Some("https://example.test/pr/1".to_string()),
                worktree: None,
                branch: Some("add-due-dates".to_string()),
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                playbook: Some(rust_build.path.display().to_string()),
                playbook_problem: None,
                plan: None,
                waits_on: "agent".to_string(),
                agent_running: false,
                note: None,
                comment: None,
                failed_checks: None,
                next_steps: vec![
                    "factory run add-due-dates".to_string(),
                    "factory report add-due-dates done".to_string(),
                    "factory report add-due-dates plan-gap --reason \"<why>\"".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                updated_at: "2026-01-01T00:00:00+00:00".to_string(),
            })
        );
    }

    #[test]
    fn it_should_say_whether_an_agent_is_running_the_task() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[task_in(Phase::Building)]));
        let locks = TaskLocks::new(dir.paths());
        let running = |locks: &TaskLocks| {
            run(
                &finder,
                &any_configs(&dir),
                &any_playbooks(&dir),
                &any_findings(&dir),
                locks,
                &dir.paths(),
                SLUG.to_string(),
            )
            .unwrap()
            .agent_running
        };

        let idle = running(&locks);
        let held = locks.try_acquire_run(&slug()).unwrap();
        let busy = running(&locks);
        drop(held);
        let idle_again = running(&locks);

        assert_eq!((idle, busy, idle_again), (false, true, false));
    }

    #[test]
    fn it_should_show_the_next_steps_of_every_situation() {
        let dir = TestFactoryDir::new();
        let situations = [
            task_in(Phase::Backlog),
            task_in(Phase::Planning),
            task_in(Phase::ReadyToBuild),
            reported_in(Phase::Building, Outcome::Done, None),
            Task {
                blocked: Some("which format?".to_string()),
                ..task_in(Phase::Verification)
            },
            task_in(Phase::Published),
            task_in(Phase::Closed),
            task_in(Phase::Cancelled),
        ];

        let next_steps: Vec<Vec<String>> = situations
            .into_iter()
            .map(|task| {
                let finder = TaskFinder::new(task_repository(&dir, &[task]));
                run(
                    &finder,
                    &any_configs(&dir),
                    &any_playbooks(&dir),
                    &any_findings(&dir),
                    &TaskLocks::new(dir.paths()),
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
                    "factory run add-due-dates".to_string(),
                    "factory report add-due-dates done".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                vec![
                    "factory build add-due-dates".to_string(),
                    "factory feedback add-due-dates \"<text>\"".to_string()
                ],
                vec![
                    "factory run add-due-dates".to_string(),
                    "factory advance add-due-dates".to_string(),
                ],
                vec!["factory answer add-due-dates".to_string()],
                vec!["factory close add-due-dates".to_string()],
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
                let view = run(
                    &finder,
                    &any_configs(&dir),
                    &playbooks,
                    &any_findings(&dir),
                    &TaskLocks::new(dir.paths()),
                    &dir.paths(),
                    SLUG.to_string(),
                )
                .unwrap();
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
                let view = run(
                    &finder,
                    &any_configs(&dir),
                    &playbooks,
                    &any_findings(&dir),
                    &TaskLocks::new(dir.paths()),
                    &dir.paths(),
                    SLUG.to_string(),
                )
                .unwrap();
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

        let view = run(
            &finder,
            &any_configs(&dir),
            &playbooks,
            &any_findings(&dir),
            &TaskLocks::new(dir.paths()),
            &dir.paths(),
            SLUG.to_string(),
        )
        .unwrap();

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
                &any_configs(&dir),
                &any_playbooks(&dir),
                &any_findings(&dir),
                &TaskLocks::new(dir.paths()),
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
                &any_configs(&dir),
                &any_playbooks(&dir),
                &any_findings(&dir),
                &TaskLocks::new(dir.paths()),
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

    /// The findings of the task, read as they are when asked.
    fn any_findings(dir: &TestFactoryDir) -> FindingFinder {
        FindingFinder::new(task_repository(dir, &[]), finding_repository(dir, &[]))
    }

    #[test]
    fn it_should_say_to_decide_if_findings_wait_for_a_decision() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            blocked: Some("2 findings need a decision".to_string()),
            ..task_in(Phase::Verification)
        };
        let tasks = task_repository(&dir, &[waiting]);
        let findings = FindingFinder::new(
            tasks.clone(),
            finding_repository(
                &dir,
                &[
                    finding("F1", FindingStatus::Fixed),
                    finding("F2", FindingStatus::NeedsDecision),
                    finding("F3", FindingStatus::NeedsDecision),
                ],
            ),
        );

        let view = run(
            &TaskFinder::new(tasks),
            &any_configs(&dir),
            &any_playbooks(&dir),
            &findings,
            &TaskLocks::new(dir.paths()),
            &dir.paths(),
            SLUG.to_string(),
        )
        .unwrap();

        assert_eq!(
            view.next_steps,
            vec![
                "factory answer add-due-dates F2=<fix|leave|plan> F3=<fix|leave|plan>".to_string()
            ]
        );
    }

    /// Reads whatever configuration the test saved last, or none.
    fn any_configs(dir: &TestFactoryDir) -> ConfigFinder {
        ConfigFinder::new(Arc::new(TomlConfigRepository::new(dir.paths())))
    }

    #[test]
    fn it_should_show_where_the_plan_is_if_the_project_says_where_plans_go() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            ..some_config()
        };
        let saved = config_repository(&dir, &config);
        let configs = ConfigFinder::new(saved.clone());
        let playbooks = PlaybookFinder::new(saved, playbook_repository(&dir, &[]));
        let in_worktree = Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..task_in(Phase::ReadyToBuild)
        };
        let tasks = [in_worktree, task_in(Phase::Backlog)];

        let plans: Vec<Option<String>> = tasks
            .into_iter()
            .map(|task| {
                let finder = TaskFinder::new(task_repository(&dir, &[task]));
                run(
                    &finder,
                    &configs,
                    &playbooks,
                    &any_findings(&dir),
                    &TaskLocks::new(dir.paths()),
                    &dir.paths(),
                    SLUG.to_string(),
                )
                .unwrap()
                .plan
            })
            .collect();

        assert_eq!(
            plans,
            vec![
                Some("/worktrees/add-due-dates/openspec/changes/add-due-dates".to_string()),
                None
            ]
        );
    }

    /// For the tests that do not look at the playbook.
    fn any_playbooks(dir: &TestFactoryDir) -> PlaybookFinder {
        PlaybookFinder::new(
            config_repository(dir, &some_config()),
            playbook_repository(dir, &[]),
        )
    }
}
