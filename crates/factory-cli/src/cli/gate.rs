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
        SLUG, config_repository, finding, finding_repository, slug, some_config, some_task,
        task_in, task_repository,
    };
    use factory_core::domain::change::change::Change;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::repositories::openspec_change_repository::FakeChangeRepository;
    use factory_core::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
    use factory_core::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::gate_view::GateCheckView;

    #[test]
    fn it_should_report_every_check_of_a_failing_gate() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let gate_checker = GateChecker::new(
            config_repository(&dir, &some_config()),
            Arc::new(FakeChangeRepository::with(&slug(), change(5, 3))),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::failing(&["lint"])),
            finding_repository(&dir, &[]),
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
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("all tasks ticked", false, "3/5 tasks ticked"),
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
            Arc::new(FakeChangeRepository::empty()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "verification".to_string(),
                passed: true,
                checks: vec![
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
                Arc::new(FakeChangeRepository::empty()),
                Arc::new(FakePullRequestRepository::empty()),
                Arc::new(worktrees),
                Arc::new(FakeCheckRunner::passing()),
                finding_repository(&dir, &[]),
            );
            run(
                &TaskFinder::new(tasks.clone()),
                &gate_checker,
                SLUG.to_string(),
            )
            .unwrap()
            .checks
            .remove(0)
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
            ],
            vec![
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::Left),
                finding("F3", FindingStatus::Fixed),
                finding("F4", FindingStatus::PlanGap),
            ],
        ];

        let checks = recorded.map(|findings| {
            let gate_checker = GateChecker::new(
                config_repository(&dir, &some_config()),
                Arc::new(FakeChangeRepository::empty()),
                Arc::new(FakePullRequestRepository::empty()),
                Arc::new(InMemoryWorktreeRepository::with(
                    Worktree::for_task(&slug(), "main"),
                    0,
                    1,
                )),
                Arc::new(FakeCheckRunner::passing()),
                finding_repository(&dir, &findings),
            );
            run(
                &TaskFinder::new(tasks.clone()),
                &gate_checker,
                SLUG.to_string(),
            )
            .unwrap()
            .checks
            .remove(1)
        });

        assert_eq!(
            checks,
            [
                check(
                    "findings settled",
                    false,
                    "open: F2 (needs-decision), F3 (to-fix)"
                ),
                check("findings settled", true, "4 finding(s), none open"),
            ]
        );
    }

    #[test]
    fn it_should_fail_the_planning_gate_if_there_is_no_change() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let gate_checker = GateChecker::new(
            config_repository(&dir, &some_config()),
            Arc::new(FakeChangeRepository::empty()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Ok(GateView {
                slug: "add-due-dates".to_string(),
                phase: "planning".to_string(),
                passed: false,
                checks: vec![check(
                    "change validates",
                    false,
                    "no OpenSpec change named 'add-due-dates' in the task's worktree"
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
            Arc::new(FakeChangeRepository::empty()),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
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
            Arc::new(FakeChangeRepository::with(&slug(), change(1, 1))),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(FakeCheckRunner::passing()),
            finding_repository(&dir, &[]),
        );

        let response = run(&TaskFinder::new(tasks), &gate_checker, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }

    fn change(tasks_total: u32, tasks_done: u32) -> Change {
        Change {
            valid: true,
            validation_detail: "change is valid".to_string(),
            tasks_total,
            tasks_done,
        }
    }

    fn check(name: &str, passed: bool, detail: &str) -> GateCheckView {
        GateCheckView {
            name: name.to_string(),
            passed,
            detail: detail.to_string(),
        }
    }
}
