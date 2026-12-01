use super::error::CliError;
use factory_core::domain::services::gate_checker::{GateChecker, GateCheckerApi};
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::gate_view::GateView;

pub fn run(
    finder: &TaskFinder,
    gate_checker: &GateChecker,
    task: String,
) -> Result<GateView, CliError> {
    let slug = TaskSlug::new(task)?;
    let task = finder.find(&slug)?;
    let gate = gate_checker.check(&task)?;
    Ok(GateView::new(&task, gate))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, config_repository, finding, finding_repository, question, question_repository, slug,
        some_config, some_task, task_in, task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
    use factory_core::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::gate_view::GateCheckView;

    #[test]
    fn it_should_report_every_check_of_a_failing_gate() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let config = FactoryConfig {
            building: PhaseConfig::default().with_check("tasks done", "scripts/tasks-done {task}"),
            ..some_config()
        };
        let gate_checker = GateChecker::new(
            config_repository(&dir, &config),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::failing(&["tasks done", "lint"])),
            finding_repository(&dir, &[]),
            question_repository(&dir, &[]),
        );

        let response = run(
            &TaskFinder::new(tasks.clone()),
            &gate_checker,
            SLUG.to_string(),
        );

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "building".to_string(),
                passed: false,
                checks: vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check(
                        "tasks done",
                        false,
                        "`scripts/tasks-done add-due-dates` failed"
                    ),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", false, "`cargo clippy` failed"),
                ],
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_report_a_passing_gate() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let gate_checker = GateChecker::new(
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
            question_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "verification".to_string(),
                passed: true,
                checks: vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("findings settled", true, "no findings"),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", true, "cargo clippy"),
                ],
            })
        );
    }

    #[test]
    fn it_should_fail_the_gate_if_work_is_not_committed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let work_committed = |worktrees: InMemoryWorktreeRepository| {
            let gate_checker = GateChecker::new(
                config_repository(&dir, &some_config()),
                Arc::new(FakePullRequestRepository::empty()),
                Arc::new(worktrees),
                Arc::new(FakeCheckRunner::passing()),
                finding_repository(&dir, &[]),
                question_repository(&dir, &[]),
            );
            run(
                &TaskFinder::new(tasks.clone()),
                &gate_checker,
                SLUG.to_string(),
            )
            .unwrap()
            .checks
            .remove(1)
        };
        let worktree = || Worktree::for_task(&slug(), "main");

        let checks = [
            work_committed(InMemoryWorktreeRepository::with(worktree(), 3, 1)),
            work_committed(InMemoryWorktreeRepository::with(worktree(), 0, 0)),
            work_committed(InMemoryWorktreeRepository::empty()),
        ];

        assert_eq!(
            checks,
            [
                check(
                    "work committed",
                    false,
                    "3 uncommitted file(s) in /worktrees/add-due-dates"
                ),
                check("work committed", false, "no commits ahead of main"),
                check("work committed", false, "the task's worktree is missing"),
            ]
        );
    }

    #[test]
    fn it_should_fail_the_verification_gate_while_a_finding_is_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let recorded = [
            vec![
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::ToFix),
                finding("F4", FindingStatus::PlanGap),
            ],
            vec![
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::Left),
                finding("F3", FindingStatus::Fixed),
                finding("F4", FindingStatus::Fixed),
            ],
        ];

        let checks = recorded.map(|findings| {
            let gate_checker = GateChecker::new(
                config_repository(&dir, &some_config()),
                Arc::new(FakePullRequestRepository::empty()),
                Arc::new(InMemoryWorktreeRepository::with(
                    Worktree::for_task(&slug(), "main"),
                    0,
                    1,
                )),
                Arc::new(FakeCheckRunner::passing()),
                finding_repository(&dir, &findings),
                question_repository(&dir, &[]),
            );
            run(
                &TaskFinder::new(tasks.clone()),
                &gate_checker,
                SLUG.to_string(),
            )
            .unwrap()
            .checks
            .remove(2)
        });

        assert_eq!(
            checks,
            [
                check(
                    "findings settled",
                    false,
                    "open: F2 (needs-decision), F3 (to-fix), F4 (plan-gap)"
                ),
                check("findings settled", true, "4 finding(s), none open"),
            ]
        );
    }

    #[test]
    fn it_should_run_the_checks_a_project_declares_for_each_phase() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            planning: PhaseConfig::default()
                .with_check("plan validates", "openspec validate {task} --type change")
                .with_check("a plan exists", "test -d openspec/changes/{task}"),
            publishing: PhaseConfig::default().with_check("ci green", "gh pr checks {task}"),
            ..some_config()
        };
        let configs = config_repository(&dir, &config);

        let checks = [Phase::Planning, Phase::Publishing].map(|phase| {
            let gate_checker = GateChecker::new(
                configs.clone(),
                Arc::new(FakePullRequestRepository::empty()),
                Arc::new(InMemoryWorktreeRepository::empty()),
                Arc::new(FakeCheckRunner::failing(&["plan validates"])),
                finding_repository(&dir, &[]),
                question_repository(&dir, &[]),
            );
            let tasks = task_repository(&dir, &[task_in(phase)]);
            run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string())
                .unwrap()
                .checks
        });

        assert_eq!(
            checks,
            [
                vec![
                    check("questions answered", true, "no questions"),
                    check(
                        "a plan exists",
                        true,
                        "test -d openspec/changes/add-due-dates"
                    ),
                    check(
                        "plan validates",
                        false,
                        "`openspec validate add-due-dates --type change` failed"
                    ),
                ],
                vec![
                    check("questions answered", true, "no questions"),
                    check(
                        "pull request open",
                        false,
                        "no pull request for branch 'add-due-dates'"
                    ),
                    check("ci green", true, "gh pr checks add-due-dates"),
                ],
            ]
        );
    }

    #[test]
    fn it_should_report_no_checks_for_planning_if_the_project_declares_none() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let gate_checker = GateChecker::new(
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
            question_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "planning".to_string(),
                passed: true,
                checks: vec![check("questions answered", true, "no questions")],
            })
        );
    }

    #[test]
    fn it_should_fail_the_gate_while_a_question_is_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let asked = [
            question("Q1", QuestionStatus::Answered),
            question("Q2", QuestionStatus::Open),
        ];
        let gate_checker = GateChecker::new(
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
            question_repository(&dir, &asked),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "planning".to_string(),
                passed: false,
                checks: vec![check(
                    "questions answered",
                    false,
                    "open: Q2; report needs-human instead"
                )],
            })
        );
    }

    #[test]
    fn it_should_report_no_checks_for_a_phase_without_a_gate() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let gate_checker = GateChecker::new(
            config_repository(&dir, &some_config()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
            question_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "backlog".to_string(),
                passed: true,
                checks: vec![],
            })
        );
    }

    #[test]
    fn it_should_fail_to_check_the_gate_if_factory_is_not_initialised() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let gate_checker = GateChecker::new(
            Arc::new(TomlConfigRepository::new(dir.paths())),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
            question_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "not-initialised",
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }

    fn check(name: &str, passed: bool, detail: &str) -> GateCheckView {
        GateCheckView {
            name: name.to_string(),
            passed,
            detail: detail.to_string(),
        }
    }
}
