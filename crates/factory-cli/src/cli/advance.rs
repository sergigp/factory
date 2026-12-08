use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::advance_view::AdvanceView;

pub fn run(client: &Client, task: String) -> Result<AdvanceView, CliError> {
    client.execute(Command::Advance { task })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, client_over, config_repository, now, ports, reported_in, slug, some_config,
        task_in, task_repository,
    };
    use chrono::Duration;
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::views::gate_view::GateCheckView;
    use factory_core::views::next_step_view::next_step_commands;
    use factory_core::wiring::Ports;

    use factory_core::domain::task::next_mover::NextMover;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::repositories::shell_check_runner::{
        FakeCheckRunner, ShellCheckRunner,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_move_a_planned_task_to_ready_for_development() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::ReadyToBuild,
            ..after(
                task_in(Phase::Planning),
                "done",
                Phase::Planning,
                Phase::ReadyToBuild,
                None,
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(AdvanceView {
                slug: "add-due-dates".to_string(),
                from: "planning".to_string(),
                to: "ready-to-build".to_string(),
                moved: true,
                blocked: None,
                waits_on: NextMover::Human,
                checks: vec![
                    check("questions answered", true, "no questions"),
                    check("plan validates", true, "openspec validate add-due-dates")
                ],
                next_steps: vec![
                    "factory build add-due-dates".to_string(),
                    "factory feedback add-due-dates \"<text>\"".to_string()
                ],
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_say_that_a_plan_written_again_was_revised() {
        let dir = TestFactoryDir::new();
        let sent_back = Task {
            note: Some("the design has no test plan".to_string()),
            comment: Some("add it, change nothing else".to_string()),
            ..reported_in(Phase::Planning, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&sent_back));
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::ReadyToBuild,
            reported: None,
            comment: None,
            ..after(
                sent_back,
                "done",
                Phase::Planning,
                Phase::ReadyToBuild,
                Some("plan revised after: the design has no test plan"),
            )
        };

        run(&client, SLUG.to_string()).unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_keep_a_task_in_planning_if_change_does_not_validate() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::failing(&["plan validates"]),
        );
        let expected = Task {
            failed_gates: 1,
            ..after(
                task_in(Phase::Planning),
                "gate failed",
                Phase::Planning,
                Phase::Planning,
                Some("plan validates"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Planning,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check(
                        "plan validates",
                        false,
                        "`openspec validate add-due-dates` failed"
                    )
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_count_a_round_if_the_worktree_is_missing() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
        let config = FactoryConfig {
            planning: PhaseConfig::default()
                .with_check("a plan exists", "test -d openspec/changes/{task}"),
            ..some_config()
        };
        config_repository(&dir, &config);
        let client = client_over(
            &dir,
            Ports {
                checks: Arc::new(ShellCheckRunner::new(dir.paths())),
                ..ports(&dir)
            },
        );
        let expected = Task {
            failed_gates: 1,
            ..after(
                task_in(Phase::Planning),
                "gate failed",
                Phase::Planning,
                Phase::Planning,
                Some("a plan exists"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Planning,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check("a plan exists", false, "the task's worktree is missing"),
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_move_a_built_task_to_verification() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(
            &dir,
            &[reported_in(
                Phase::Building,
                Outcome::Done,
                Some("all green"),
            )],
        );
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Verification,
            ..after(
                task_in(Phase::Building),
                "done",
                Phase::Building,
                Phase::Verification,
                Some("all green"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Building,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("tasks done", true, "scripts/tasks-done add-due-dates"),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", true, "cargo clippy"),
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_count_a_round_if_the_building_gate_fails() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::failing(&["tasks done", "test"]),
        );
        let expected = Task {
            failed_gates: 1,
            ..after(
                task_in(Phase::Building),
                "gate failed",
                Phase::Building,
                Phase::Building,
                Some("tasks done, test"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Building,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check(
                        "tasks done",
                        false,
                        "`scripts/tasks-done add-due-dates` failed"
                    ),
                    check("build", true, "cargo build"),
                    check("test", false, "`cargo test` failed"),
                    check("lint", true, "cargo clippy"),
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_need_a_human_if_the_round_cap_is_reached() {
        let dir = TestFactoryDir::new();
        let twice_failed = Task {
            failed_gates: 2,
            ..reported_in(Phase::Building, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, &[twice_failed]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::failing(&["test"]),
        );
        let expected = Task {
            failed_gates: 3,
            blocked: Some("round cap reached in building; gate failed: test".to_string()),
            ..after(
                task_in(Phase::Building),
                "gate failed",
                Phase::Building,
                Phase::Building,
                Some("test"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(AdvanceView {
                slug: "add-due-dates".to_string(),
                from: "building".to_string(),
                to: "building".to_string(),
                moved: false,
                blocked: Some("round cap reached in building; gate failed: test".to_string()),
                waits_on: NextMover::Human,
                checks: vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("tasks done", true, "scripts/tasks-done add-due-dates"),
                    check("build", true, "cargo build"),
                    check("test", false, "`cargo test` failed"),
                    check("lint", true, "cargo clippy"),
                ],
                next_steps: vec!["factory answer add-due-dates".to_string()],
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_drop_the_comment_of_an_earlier_resume_if_the_round_cap_is_reached() {
        let dir = TestFactoryDir::new();
        let twice_failed = Task {
            failed_gates: 2,
            comment: Some("keep it small".to_string()),
            ..reported_in(Phase::Building, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, &[twice_failed]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::failing(&["test"]),
        );
        let expected = Task {
            failed_gates: 3,
            blocked: Some("round cap reached in building; gate failed: test".to_string()),
            ..after(
                task_in(Phase::Building),
                "gate failed",
                Phase::Building,
                Phase::Building,
                Some("test"),
            )
        };

        run(&client, SLUG.to_string()).unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_keep_a_task_in_building_if_work_is_not_committed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                2,
                0,
            )),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            failed_gates: 1,
            ..after(
                task_in(Phase::Building),
                "gate failed",
                Phase::Building,
                Phase::Building,
                Some("work committed"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Building,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check(
                        "work committed",
                        false,
                        "2 uncommitted file(s) in /worktrees/add-due-dates"
                    ),
                    check("tasks done", true, "scripts/tasks-done add-due-dates"),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", true, "cargo clippy"),
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_need_a_human_after_one_retry_of_publishing() {
        let dir = TestFactoryDir::new();
        let once_failed = Task {
            failed_gates: 1,
            ..reported_in(Phase::Publishing, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, &[once_failed]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            failed_gates: 2,
            blocked: Some(
                "round cap reached in publishing; gate failed: pull request open".to_string(),
            ),
            ..after(
                task_in(Phase::Publishing),
                "gate failed",
                Phase::Publishing,
                Phase::Publishing,
                Some("pull request open"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Publishing,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check(
                        "pull request open",
                        false,
                        "no pull request for branch 'add-due-dates'"
                    )
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_send_a_plan_gap_back_to_planning_for_a_human() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(
            &dir,
            &[reported_in(
                Phase::Building,
                Outcome::PlanGap,
                Some("no spec for overdue tasks"),
            )],
        );
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::failing(&["build", "test", "lint"]),
        );
        let expected = Task {
            phase: Phase::Planning,
            blocked: Some("plan gap: no spec for overdue tasks".to_string()),
            ..after(
                task_in(Phase::Building),
                "plan-gap",
                Phase::Building,
                Phase::Planning,
                Some("no spec for overdue tasks"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(Phase::Building, &expected, vec![]))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_move_a_verified_task_to_publishing() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(
            &dir,
            &[reported_in(Phase::Verification, Outcome::Done, None)],
        );
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Publishing,
            ..after(
                task_in(Phase::Verification),
                "done",
                Phase::Verification,
                Phase::Publishing,
                None,
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Verification,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check("work committed", true, "1 commit(s) ahead of main"),
                    check("findings settled", true, "no findings"),
                    check("build", true, "cargo build"),
                    check("test", true, "cargo test"),
                    check("lint", true, "cargo clippy"),
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_remember_the_pull_request_of_a_published_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Publishing, Outcome::Done, None)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Open),
            )),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Review,
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..after(
                task_in(Phase::Publishing),
                "done",
                Phase::Publishing,
                Phase::Review,
                None,
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Publishing,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check("pull request open", true, "https://example.test/pr/1")
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_keep_a_task_in_publishing_if_its_pull_request_is_not_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Publishing, Outcome::Done, None)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Merged),
            )),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            failed_gates: 1,
            ..after(
                task_in(Phase::Publishing),
                "gate failed",
                Phase::Publishing,
                Phase::Publishing,
                Some("pull request open"),
            )
        };

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Publishing,
                &expected,
                vec![
                    check("questions answered", true, "no questions"),
                    check(
                        "pull request open",
                        false,
                        "https://example.test/pr/1 is not open"
                    )
                ]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_start_the_next_phase_with_its_rounds_reset() {
        let dir = TestFactoryDir::new();
        let yesterday = now() - Duration::days(1);
        let retried = Task {
            failed_gates: 2,
            updated_at: yesterday,
            ..reported_in(Phase::Verification, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, &[retried]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Publishing,
            failed_gates: 0,
            updated_at: now(),
            ..after(
                task_in(Phase::Verification),
                "done",
                Phase::Verification,
                Phase::Publishing,
                None,
            )
        };

        run(&client, SLUG.to_string()).unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_advance_if_no_outcome_was_reported() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::NoOutcomeReported,
                "no outcome reported in building; run `factory report` first"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_advance_if_task_is_waiting_on_a_human() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            blocked: Some("plan gap".to_string()),
            ..task_in(Phase::Planning)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );

        let response = run(&client, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Blocked,
                "task is blocked: plan gap"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
    }

    #[test]
    fn it_should_fail_to_advance_a_missing_task() {
        let dir = TestFactoryDir::new();
        let client = checking_client(
            &dir,
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );

        assert_eq!(
            run(&client, SLUG.to_string()),
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
        );
    }

    /// Fills in the configuration, which no test observes.
    fn checking_client(
        dir: &TestFactoryDir,
        pull_requests: Arc<FakePullRequestRepository>,
        worktrees: Arc<InMemoryWorktreeRepository>,
        check_runner: FakeCheckRunner,
    ) -> Client {
        config_repository(dir, &checked_config());
        client_over(
            dir,
            Ports {
                pull_requests,
                worktrees,
                checks: Arc::new(check_runner),
                ..ports(dir)
            },
        )
    }

    fn committed_worktree() -> InMemoryWorktreeRepository {
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
    }

    fn advance_view(from: Phase, task: &Task, checks: Vec<GateCheckView>) -> AdvanceView {
        AdvanceView {
            slug: task.slug.to_string(),
            from: from.to_string(),
            to: task.phase.to_string(),
            moved: from != task.phase,
            blocked: task.blocked.clone(),
            waits_on: task.next_mover(),
            checks,
            next_steps: next_step_commands(&task.next_steps()),
        }
    }

    /// A project that declares what a plan and a finished build must pass.
    fn checked_config() -> FactoryConfig {
        FactoryConfig {
            planning: PhaseConfig::default()
                .with_check("plan validates", "openspec validate {task}"),
            building: PhaseConfig::default().with_check("tasks done", "scripts/tasks-done {task}"),
            ..some_config()
        }
    }

    fn pull_request(state: PullRequestState) -> PullRequest {
        PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state,
            head: String::new(),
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
