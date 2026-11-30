use std::fmt;

use serde::Serialize;

use super::error::CliError;
use factory_core::domain::services::task_advancer::{Advancement, TaskAdvancer, TaskAdvancerApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::gate_view::GateCheckView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdvanceView {
    pub slug: String,
    pub from: String,
    pub to: String,
    pub moved: bool,
    pub needs_human: Option<String>,
    /// Who makes the next move now: human, reviewer, agent, factory or
    /// nobody.
    pub waits_on: String,
    pub checks: Vec<GateCheckView>,
    /// The commands that are legal now, for whoever makes the next move.
    pub next_steps: Vec<String>,
}

pub fn run(advancer: &TaskAdvancer, task: String) -> Result<AdvanceView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(advancer.advance(&slug)?.into())
}

impl From<Advancement> for AdvanceView {
    fn from(advancement: Advancement) -> Self {
        let task = advancement.task;
        Self {
            next_steps: task.next_steps(),
            waits_on: task.waits_on().to_string(),
            slug: task.slug.to_string(),
            from: advancement.from.to_string(),
            to: task.phase.to_string(),
            moved: advancement.from != task.phase,
            needs_human: task.needs_human,
            checks: advancement
                .gate
                .checks
                .into_iter()
                .map(GateCheckView::from)
                .collect(),
        }
    }
}

impl fmt::Display for AdvanceView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.moved {
            writeln!(f, "{}  [{}] -> [{}]", self.slug, self.from, self.to)?;
        } else {
            writeln!(f, "{}  stays in [{}]: gate failed", self.slug, self.from)?;
        }
        self.checks.iter().try_for_each(|check| check.fmt(f))?;
        if let Some(reason) = &self.needs_human {
            writeln!(f, "  needs human:  {reason}")?;
        }
        if self.moved {
            writeln!(
                f,
                "  now:          in {}, the next move is {}",
                self.to,
                whose(&self.waits_on)
            )?;
        }
        self.next_steps
            .iter()
            .try_for_each(|step| writeln!(f, "  next:         {step}"))
    }
}

/// Who moves next, in words. After a move the commands listed belong to
/// the new phase, usually to someone other than whoever just reported.
fn whose(waits_on: &str) -> &'static str {
    match waits_on {
        "human" => "a human's",
        "reviewer" => "a reviewer's",
        "agent" => "the agent's that works this phase",
        "factory" => "the factory's",
        _ => "nobody's",
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, config_repository, finding_repository, reported_in, slug, some_config,
        task_in, task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::services::gate_checker::GateChecker;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::repositories::git_worktree_repository::{
        FAKE_HEAD, InMemoryWorktreeRepository,
    };
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_move_a_planned_task_to_ready_for_development() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::ReadyForDevelopment,
            ..after(
                task_in(Phase::Planning),
                "done",
                Phase::Planning,
                Phase::ReadyForDevelopment,
                None,
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(AdvanceView {
                slug: "add-due-dates".to_string(),
                from: "planning".to_string(),
                to: "ready-for-development".to_string(),
                moved: true,
                needs_human: None,
                waits_on: "human".to_string(),
                checks: vec![check(
                    "plan validates",
                    true,
                    "openspec validate add-due-dates"
                )],
                next_steps: vec![
                    "factory approve add-due-dates".to_string(),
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::ReadyForDevelopment,
            reported: None,
            comment: None,
            ..after(
                sent_back,
                "done",
                Phase::Planning,
                Phase::ReadyForDevelopment,
                Some("plan revised after: the design has no test plan"),
            )
        };

        run(&advancer, SLUG.to_string()).unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_keep_a_task_in_planning_if_change_does_not_validate() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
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

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Planning,
                &expected,
                vec![check(
                    "plan validates",
                    false,
                    "`openspec validate add-due-dates` failed"
                )]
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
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

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Building,
                &expected,
                vec![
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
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

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Building,
                &expected,
                vec![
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::failing(&["test"]),
        );
        let expected = Task {
            failed_gates: 3,
            needs_human: Some("round cap reached in building; gate failed: test".to_string()),
            ..after(
                task_in(Phase::Building),
                "gate failed",
                Phase::Building,
                Phase::Building,
                Some("test"),
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(AdvanceView {
                slug: "add-due-dates".to_string(),
                from: "building".to_string(),
                to: "building".to_string(),
                moved: false,
                needs_human: Some("round cap reached in building; gate failed: test".to_string()),
                waits_on: "human".to_string(),
                checks: vec![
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
    fn it_should_keep_a_task_in_building_if_work_is_not_committed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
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

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Building,
                &expected,
                vec![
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            failed_gates: 2,
            needs_human: Some(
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

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Publishing,
                &expected,
                vec![check(
                    "pull request open",
                    false,
                    "no pull request for branch 'add-due-dates'"
                )]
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::failing(&["build", "test", "lint"]),
        );
        let expected = Task {
            phase: Phase::Planning,
            needs_human: Some("plan gap: no spec for overdue tasks".to_string()),
            ..after(
                task_in(Phase::Building),
                "plan-gap",
                Phase::Building,
                Phase::Planning,
                Some("no spec for overdue tasks"),
            )
        };

        let response = run(&advancer, SLUG.to_string());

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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(committed_worktree()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Publishing,
            verified_commit: Some(FAKE_HEAD.to_string()),
            ..after(
                task_in(Phase::Verification),
                "done",
                Phase::Verification,
                Phase::Publishing,
                None,
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Verification,
                &expected,
                vec![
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
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Open),
            )),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::ReadyToReview,
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..after(
                task_in(Phase::Publishing),
                "done",
                Phase::Publishing,
                Phase::ReadyToReview,
                None,
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::Publishing,
                &expected,
                vec![check(
                    "pull request open",
                    true,
                    "https://example.test/pr/1"
                )]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_remove_the_worktree_of_a_merged_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(
            &dir,
            &[reported_in(
                Phase::ReadyToReview,
                Outcome::ReviewApproved,
                None,
            )],
        );
        let worktrees = Arc::new(committed_worktree());
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Merged),
            )),
            worktrees.clone(),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Merged,
            ..after(
                task_in(Phase::ReadyToReview),
                "review-approved",
                Phase::ReadyToReview,
                Phase::Merged,
                None,
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::ReadyToReview,
                &expected,
                vec![check(
                    "pull request merged",
                    true,
                    "https://example.test/pr/1"
                )]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![]);
    }

    #[test]
    fn it_should_keep_an_approved_task_in_review_until_it_is_merged() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(
            &dir,
            &[reported_in(
                Phase::ReadyToReview,
                Outcome::ReviewApproved,
                None,
            )],
        );
        let worktrees = Arc::new(committed_worktree());
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Open),
            )),
            worktrees.clone(),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            failed_gates: 1,
            ..after(
                task_in(Phase::ReadyToReview),
                "gate failed",
                Phase::ReadyToReview,
                Phase::ReadyToReview,
                Some("pull request merged"),
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(
                Phase::ReadyToReview,
                &expected,
                vec![check(
                    "pull request merged",
                    false,
                    "https://example.test/pr/1 is not merged"
                )]
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
        assert_eq!(worktrees.list(), vec![Worktree::for_task(&slug(), "main")]);
    }

    #[test]
    fn it_should_send_requested_changes_back_to_building() {
        let dir = TestFactoryDir::new();
        let reviewed = Task {
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..reported_in(
                Phase::ReadyToReview,
                Outcome::ChangesRequested,
                Some("rename the flag"),
            )
        };
        let tasks = task_repository(&dir, &[reviewed]);
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::with(
                &slug(),
                pull_request(PullRequestState::Open),
            )),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Building,
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            review_request: Some("rename the flag".to_string()),
            review_round: 1,
            ..after(
                task_in(Phase::ReadyToReview),
                "changes-requested",
                Phase::ReadyToReview,
                Phase::Building,
                Some("rename the flag"),
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Ok(advance_view(Phase::ReadyToReview, &expected, vec![]))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_close_a_task_once_deployed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(
            &dir,
            &[reported_in(Phase::Merged, Outcome::DeployDetected, None)],
        );
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );
        let expected = Task {
            phase: Phase::Deployed,
            ..after(
                task_in(Phase::Merged),
                "deploy-detected",
                Phase::Merged,
                Phase::Deployed,
                None,
            )
        };

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(response, Ok(advance_view(Phase::Merged, &expected, vec![])));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_advance_if_no_outcome_was_reported() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "no outcome reported in building; run `factory report` first"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_advance_if_task_is_waiting_on_a_human() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            needs_human: Some("plan gap".to_string()),
            ..task_in(Phase::Planning)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
        let advancer = task_advancer(
            &dir,
            tasks.clone(),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );

        let response = run(&advancer, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new("task is waiting on a human: plan gap"))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
    }

    #[test]
    fn it_should_fail_to_advance_a_missing_task() {
        let dir = TestFactoryDir::new();
        let advancer = task_advancer(
            &dir,
            task_repository(&dir, &[]),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(InMemoryWorktreeRepository::empty()),
            FakeCheckRunner::passing(),
        );

        assert_eq!(
            run(&advancer, SLUG.to_string()),
            Err(CliError::new("task 'add-due-dates' not found"))
        );
    }

    /// Fills in the configuration and the clock, which no test observes.
    fn task_advancer(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        pull_requests: Arc<FakePullRequestRepository>,
        worktrees: Arc<InMemoryWorktreeRepository>,
        check_runner: FakeCheckRunner,
    ) -> TaskAdvancer {
        let configs = config_repository(dir, &checked_config());
        let gate_checker = GateChecker::new(
            configs.clone(),
            pull_requests.clone(),
            worktrees.clone(),
            Arc::new(check_runner),
            finding_repository(dir, &[]),
        );
        TaskAdvancer::new(
            tasks,
            configs,
            gate_checker,
            pull_requests,
            worktrees,
            clock(),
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
            needs_human: task.needs_human.clone(),
            waits_on: task.waits_on().to_string(),
            checks,
            next_steps: task.next_steps(),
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
