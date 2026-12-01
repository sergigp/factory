use std::path::Path;

use super::error::CliError;
use factory_core::domain::agent::phase_run::PhaseRun;
use factory_core::domain::agent::run_observer::RunObserver;
use factory_core::domain::agent::task_run::TaskRun;
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::services::task_runner::{TaskRunner, TaskRunnerApi};
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::run_view::{PhaseRunView, RunListView, RunView};

/// Says on the terminal what happens while a task is driven. It writes to
/// the error stream, which leaves the output to the result alone.
pub struct TerminalObserver;

pub fn run(
    runner: &TaskRunner,
    lister: &TaskLister,
    task: String,
    observer: &dyn RunObserver,
) -> Result<RunView, CliError> {
    let slug = TaskSlug::new(task)?;
    shown(lister, runner.run(&slug, observer)?)
}

/// Every task that waits on an agent, one after another.
pub fn run_waiting(
    runner: &TaskRunner,
    lister: &TaskLister,
    observer: &dyn RunObserver,
) -> Result<RunListView, CliError> {
    let runs = runner
        .run_waiting(observer)?
        .into_iter()
        .map(|run| shown(lister, run))
        .collect::<Result<Vec<RunView>, CliError>>()?;
    Ok(RunListView { runs })
}

impl RunObserver for TerminalObserver {
    fn agent_started(&self, slug: &TaskSlug, phase: Phase, log: &Path) {
        eprintln!("{slug}: {phase}: agent started, log: {}", log.display());
    }

    fn phase_ended(&self, run: &PhaseRun) {
        eprint!("{}: {}", run.task.slug, PhaseRunView::from(run));
    }
}

/// The task where the run left it, with what waits for a human now.
fn shown(lister: &TaskLister, run: TaskRun) -> Result<RunView, CliError> {
    Ok(RunView::new(&run.phases, lister.summarise(run.task)?))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, config_repository, finding_repository, idle, now, playbook,
        playbook_repository, question_repository, reported_in, slug, some_config, task_in,
        task_lister, task_repository,
    };
    use factory_core::domain::agent::agent_exit::AgentExit;
    use factory_core::domain::agent::run_observer::SilentObserver;
    use factory_core::domain::agent::task_run::TaskRun;
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::pull_request::pull_request::PullRequest;
    use factory_core::domain::pull_request::pull_request_state::PullRequestState;
    use factory_core::domain::services::gate_checker::GateChecker;
    use factory_core::domain::services::outcome_reporter::{OutcomeReporter, OutcomeReporterApi};
    use factory_core::domain::services::playbook_finder::PlaybookFinder;
    use factory_core::domain::services::task_advancer::{TaskAdvancer, TaskAdvancerApi};
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::worktree::worktree::Worktree;
    use factory_core::infrastructure::repositories::claude_agent_runner::{
        AgentScript, InMemoryAgentRunner,
    };
    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::infrastructure::shared::task_lock::TaskLocks;

    const WORKTREE: &str = "/worktrees/add-due-dates";
    const PULL_REQUEST: &str = "https://example.test/pr/1";

    #[test]
    fn it_should_run_every_phase_until_the_pull_request_is_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
            reports(tasks.clone(), Outcome::Done, None),
        ]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let built = passed(
            in_worktree(Phase::Building),
            Phase::Building,
            Phase::Verification,
        );
        let verified = passed(built.clone(), Phase::Verification, Phase::Publishing);
        let published = Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            ..passed(verified.clone(), Phase::Publishing, Phase::Published)
        };

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Building, AgentExit::Completed, &built),
                    phase_run(&dir, Phase::Verification, AgentExit::Completed, &verified),
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &published),
                ],
                task: published.clone(),
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![published]);
        assert_eq!(
            started(&agents),
            vec![
                session(&dir, Phase::Building),
                session(&dir, Phase::Verification),
                session(&dir, Phase::Publishing),
            ]
        );
    }

    #[test]
    fn it_should_stop_where_a_human_judges_the_plan() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::Done,
            None,
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents, &declared());
        let planned = passed(
            in_worktree(Phase::Planning),
            Phase::Planning,
            Phase::ReadyToBuild,
        );

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Planning,
                    AgentExit::Completed,
                    &planned
                )],
                task: planned.clone(),
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![planned]);
    }

    #[test]
    fn it_should_stop_if_the_agent_needs_a_human() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::NeedsHuman,
            Some("2 question(s)"),
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let waiting = Task {
            blocked: Some("2 question(s)".to_string()),
            ..after(
                agent_started(in_worktree(Phase::Planning), Phase::Planning),
                "needs-human",
                Phase::Planning,
                Phase::Planning,
                Some("2 question(s)"),
            )
        };

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![phase_run(
                    &dir,
                    Phase::Planning,
                    AgentExit::Completed,
                    &waiting
                )],
                task: waiting.clone(),
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
    }

    #[test]
    fn it_should_run_the_phase_again_if_its_gate_fails() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::failing(&["ci green"]));
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            reports(tasks.clone(), Outcome::Done, None),
            advances_by_hand(tasks.clone(), advancer.clone()),
        ]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let failed_once = Task {
            failed_gates: 1,
            ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
        };
        let failed_twice = Task {
            failed_gates: 2,
            blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
            ..gate_failed(failed_once.clone(), Phase::Publishing)
        };

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                    phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
                ],
                task: failed_twice.clone(),
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
    }

    #[test]
    fn it_should_count_a_round_if_the_agent_reports_nothing() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![
            ends(AgentExit::TimedOut),
            ends(AgentExit::Failed(Some(1))),
        ]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let log = log(&dir, Phase::Publishing).display().to_string();
        let timed_out = format!(
            "the agent ran out of time and was stopped without reporting an outcome; its log \
             is {log}"
        );
        let failed = format!(
            "the agent exited with status 1 without reporting an outcome; its log is {log}"
        );
        let stalled_once = Task {
            failed_gates: 1,
            ..after(
                agent_started(in_worktree(Phase::Publishing), Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&timed_out),
            )
        };
        let stalled_twice = Task {
            failed_gates: 2,
            blocked: Some(format!("round cap reached in publishing; {failed}")),
            ..after(
                agent_started(stalled_once.clone(), Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&failed),
            )
        };

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![
                    phase_run(&dir, Phase::Publishing, AgentExit::TimedOut, &stalled_once),
                    phase_run(
                        &dir,
                        Phase::Publishing,
                        AgentExit::Failed(Some(1)),
                        &stalled_twice
                    ),
                ],
                task: stalled_twice.clone(),
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
    }

    #[test]
    fn it_should_start_nothing_if_what_the_run_needs_is_missing() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::missing(
            "the agent's command `claude` was not found",
        ));
        let configs = config_repository(
            &dir,
            &FactoryConfig {
                building: PhaseConfig::with_playbook("rust-build"),
                verification: PhaseConfig::with_playbook("rust-audit"),
                ..some_config()
            },
        );
        let playbooks = PlaybookFinder::new(
            configs.clone(),
            playbook_repository(&dir, &[playbook(&dir, "rust-build", Phase::Building)]),
        );
        let runner = TaskRunner::new(
            tasks.clone(),
            configs,
            playbooks,
            advancer,
            agents.clone(),
            Arc::new(FakePullRequestRepository::unreachable(
                "`gh` is not logged in to GitHub",
            )),
            TaskLocks::new(dir.paths()),
            dir.paths(),
            clock(),
        );

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "not-ready-to-run",
                "cannot run 'add-due-dates': the agent's command `claude` was not found; `gh` \
                 is not logged in to GitHub; playbook 'rust-audit' not found; create \
                 rust-audit.md in the playbooks directory (~/.factory/playbooks, or \
                 $FACTORY_HOME/playbooks); no playbook declared for publishing; set `playbook` \
                 under [publishing] in the config"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_act_on_a_report_nobody_acted_on_without_starting_an_agent() {
        let dir = TestFactoryDir::new();
        let reported = Task {
            worktree_path: Some(WORKTREE.to_string()),
            ..reported_in(Phase::Publishing, Outcome::Done, None)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&reported));
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let published = Task {
            phase: Phase::Published,
            reported: None,
            pull_request_url: Some(PULL_REQUEST.to_string()),
            ..after(reported, "done", Phase::Publishing, Phase::Published, None)
        };

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![PhaseRun {
                    phase: Phase::Publishing,
                    exit: None,
                    log: None,
                    task: published.clone(),
                }],
                task: published.clone(),
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![published]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_run_every_task_that_waits_on_an_agent() {
        let dir = TestFactoryDir::new();
        let waiting_on_a_human = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            created_at: now() + chrono::Duration::seconds(1),
            ..in_worktree(Phase::ReadyToBuild)
        };
        let tasks = task_repository(
            &dir,
            &[in_worktree(Phase::Publishing), waiting_on_a_human.clone()],
        );
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![reports(
            tasks.clone(),
            Outcome::Done,
            None,
        )]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let published = Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            ..passed(
                in_worktree(Phase::Publishing),
                Phase::Publishing,
                Phase::Published,
            )
        };

        let response = run_waiting(&runner, &task_lister(&dir, &[]), &SilentObserver);

        assert_eq!(
            response,
            Ok(RunListView {
                runs: vec![view(TaskRun {
                    phases: vec![phase_run(
                        &dir,
                        Phase::Publishing,
                        AgentExit::Completed,
                        &published
                    )],
                    task: published.clone(),
                })]
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![published, waiting_on_a_human]);
        assert_eq!(started(&agents), vec![session(&dir, Phase::Publishing)]);
    }

    #[test]
    fn it_should_run_nothing_if_no_task_waits_on_an_agent() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::ReadyToBuild)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks, advancer, agents.clone(), &declared());

        let response = run_waiting(&runner, &task_lister(&dir, &[]), &SilentObserver);

        assert_eq!(response, Ok(RunListView { runs: vec![] }));
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_run_nothing_if_the_next_move_is_not_an_agents() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::ReadyToBuild)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Ok(view(TaskRun {
                phases: vec![],
                task: in_worktree(Phase::ReadyToBuild),
            }))
        );
        assert_eq!(
            tasks.list().unwrap(),
            vec![in_worktree(Phase::ReadyToBuild)]
        );
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_fail_to_run_a_task_an_agent_is_already_running() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks.clone(), advancer, agents.clone(), &declared());
        let _running = TaskLocks::new(dir.paths())
            .try_acquire_run(&slug())
            .unwrap();

        let response = run(
            &runner,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            &SilentObserver,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "already-running",
                "an agent is already running task 'add-due-dates'"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
        assert_eq!(started(&agents), vec![]);
    }

    #[test]
    fn it_should_fail_to_run_a_missing_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[]);
        let advancer = task_advancer(&dir, tasks.clone(), FakeCheckRunner::passing());
        let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
        let runner = task_runner(&dir, tasks, advancer, agents, &declared());

        assert_eq!(
            run(
                &runner,
                &task_lister(&dir, &[]),
                SLUG.to_string(),
                &SilentObserver
            ),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }

    /// Fills in the playbooks, access to pull requests, the locks and the
    /// clock, which no test observes.
    fn task_runner(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        advancer: TaskAdvancer,
        agents: Arc<InMemoryAgentRunner>,
        config: &FactoryConfig,
    ) -> TaskRunner {
        let configs = config_repository(dir, config);
        let playbooks = PlaybookFinder::new(
            configs.clone(),
            playbook_repository(
                dir,
                &[
                    playbook(dir, "openspec-plan", Phase::Planning),
                    playbook(dir, "rust-build", Phase::Building),
                    playbook(dir, "rust-audit", Phase::Verification),
                    playbook(dir, "pr-with-evidence", Phase::Publishing),
                ],
            ),
        );
        TaskRunner::new(
            tasks,
            configs,
            playbooks,
            advancer,
            agents,
            Arc::new(FakePullRequestRepository::empty()),
            TaskLocks::new(dir.paths()),
            dir.paths(),
            clock(),
        )
    }

    /// An advancer over a task whose work is committed and whose pull
    /// request is open, so that only the declared checks decide a gate.
    fn task_advancer(
        dir: &TestFactoryDir,
        tasks: Arc<FileTaskRepository>,
        check_runner: FakeCheckRunner,
    ) -> TaskAdvancer {
        let pull_requests = Arc::new(FakePullRequestRepository::with(
            &slug(),
            PullRequest {
                url: PULL_REQUEST.to_string(),
                state: PullRequestState::Open,
            },
        ));
        let gate_checker = GateChecker::new(
            config_repository(dir, &declared()),
            pull_requests.clone(),
            Arc::new(InMemoryWorktreeRepository::with(
                Worktree::for_task(&slug(), "main"),
                0,
                1,
            )),
            Arc::new(check_runner),
            finding_repository(dir, &[]),
            question_repository(dir, &[]),
        );
        TaskAdvancer::new(tasks, gate_checker, pull_requests, clock())
    }

    /// A project with a playbook for every phase an agent works in.
    fn declared() -> FactoryConfig {
        FactoryConfig {
            planning: PhaseConfig::with_playbook("openspec-plan"),
            building: PhaseConfig::with_playbook("rust-build"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            publishing: PhaseConfig::with_playbook("pr-with-evidence")
                .with_check("ci green", "gh pr checks {task}"),
            ..some_config()
        }
    }

    fn in_worktree(phase: Phase) -> Task {
        Task {
            worktree_path: Some(WORKTREE.to_string()),
            ..task_in(phase)
        }
    }

    /// An agent that reports done and then advances the task by hand, which
    /// leaves the factory nothing to act on.
    fn advances_by_hand(tasks: Arc<FileTaskRepository>, advancer: TaskAdvancer) -> AgentScript {
        Box::new(move |session| {
            OutcomeReporter::new(tasks.clone(), clock())
                .report(&session.slug, Outcome::Done, None)
                .unwrap();
            advancer.advance(&session.slug).unwrap();
            AgentExit::Completed
        })
    }

    /// An agent that reports an outcome and leaves acting on it to the
    /// factory, as the phase skills tell it to.
    fn reports(
        tasks: Arc<FileTaskRepository>,
        outcome: Outcome,
        reason: Option<&'static str>,
    ) -> AgentScript {
        Box::new(move |session| {
            OutcomeReporter::new(tasks.clone(), clock())
                .report(&session.slug, outcome, reason.map(String::from))
                .unwrap();
            AgentExit::Completed
        })
    }

    /// An agent that ends without telling the factory anything.
    fn ends(exit: AgentExit) -> AgentScript {
        Box::new(move |_| exit)
    }

    fn agent_started(task: Task, phase: Phase) -> Task {
        after(task, "agent started", phase, phase, None)
    }

    /// The task after an agent reported done in a phase and its gate passed.
    fn passed(task: Task, from: Phase, to: Phase) -> Task {
        let reported = after(agent_started(task, from), "reported done", from, from, None);
        Task {
            phase: to,
            ..after(reported, "done", from, to, None)
        }
    }

    /// The task after an agent reported done in a phase and its gate failed
    /// on the declared check.
    fn gate_failed(task: Task, phase: Phase) -> Task {
        let reported = after(
            agent_started(task, phase),
            "reported done",
            phase,
            phase,
            None,
        );
        after(reported, "gate failed", phase, phase, Some("ci green"))
    }

    fn log(dir: &TestFactoryDir, phase: Phase) -> PathBuf {
        dir.paths()
            .logs_dir(&slug())
            .join(format!("20260101T000000Z-{phase}.jsonl"))
    }

    fn view(run: TaskRun) -> RunView {
        RunView::new(&run.phases, idle(run.task))
    }

    fn phase_run(dir: &TestFactoryDir, phase: Phase, exit: AgentExit, task: &Task) -> PhaseRun {
        PhaseRun {
            phase,
            exit: Some(exit),
            log: Some(log(dir, phase)),
            task: task.clone(),
        }
    }

    /// What identifies a session the factory started, without the text of
    /// its prompt.
    type Started = (Phase, PathBuf, PathBuf, Vec<String>, Duration, PathBuf);

    fn started(agents: &InMemoryAgentRunner) -> Vec<Started> {
        agents
            .sessions()
            .into_iter()
            .map(|session| {
                (
                    session.phase,
                    session.worktree,
                    session.task_dir,
                    session.allowed_tools,
                    session.timeout,
                    session.log,
                )
            })
            .collect()
    }

    fn session(dir: &TestFactoryDir, phase: Phase) -> Started {
        let allowed = [
            "Read",
            "Edit",
            "Write",
            "Glob",
            "Grep",
            "Bash(git *)",
            "Bash(gh *)",
            "Bash(factory *)",
            "Bash(openspec *)",
            "Bash(cargo *)",
        ];
        (
            phase,
            PathBuf::from(WORKTREE),
            dir.paths().task_dir(&slug()),
            allowed.map(String::from).to_vec(),
            Duration::from_secs(3600),
            log(dir, phase),
        )
    }
}
