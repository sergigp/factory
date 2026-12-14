use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::agent_session::AgentSession;
use crate::domain::agent::phase_run::PhaseRun;
use crate::domain::agent::task_run::TaskRun;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::pull_request::account::Account;
use crate::domain::pull_request::check_result::CheckResult;
use crate::domain::pull_request::posted_comment::PostedComment;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_activity::PullRequestActivity;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::services::outcome_reporter::OutcomeReporterApi;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::history_details::HistoryDetails;
use crate::domain::task::human_wait::HumanWait;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::route_reason::RouteReason;
use crate::domain::task::stall_exit::StallExit;
use crate::domain::task::task::Task;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::claude_agent_runner::{
    AgentRunner, AgentScript, InMemoryAgentRunner,
};
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
use crate::test_support::{
    REVIEW_HEAD, after, check_run, clock, config_repository, detailed, now, outcome_reporter,
    playbook, playbook_repository, playbooks_for_every_phase, reported_in, slug, some_activity,
    some_config, task_in, task_log_repository, task_repository,
};
use crate::views::timeline_view::{TimelineEntryView, TimelineView};
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_log_a_refused_run_without_changing_the_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
    let api = api_over(&dir, Ports::fake(an_hour_later(), dir.playbooks_dir()));

    let run = run(&api, &dir);
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        run,
        Err(ApiError::new(ErrorCode::ProjectNotReady, NOT_READY))
    );
    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog", None),
                TimelineEntryView::RunFailed {
                    at: LATER.to_string(),
                    phase: "planning".to_string(),
                    message: NOT_READY.to_string(),
                },
            ],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
}

#[test]
fn it_should_log_nothing_when_the_task_is_already_running() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let api = api(&dir);
    let _running = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();

    let run = run(&api, &dir);
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        run,
        Err(ApiError::new(
            ErrorCode::AlreadyRunning,
            "an agent is already running task 'add-due-dates'"
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![history("created", "backlog", "backlog", None)],
        }))
    );
}

#[test]
fn it_should_run_every_phase_until_the_pull_request_is_open() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
    ]));
    let reviews = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        PullRequestActivity {
            checks: vec![check_run("test", CheckResult::Pending)],
            ..some_activity()
        },
    ));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..watching(&dir, reviews.clone())
        },
    );
    let built = passed(
        in_worktree(Phase::Building),
        Phase::Building,
        Phase::Verification,
    );
    let verified = passed(built.clone(), Phase::Verification, Phase::Publishing);
    let published = Task {
        pull_request_url: Some(PULL_REQUEST.to_string()),
        ..passed(verified.clone(), Phase::Publishing, Phase::Review)
    };
    let watched = Task {
        review_wait: Some(ReviewWait::Checks),
        pull_request_status: Some(PullRequestStatus::of(&PullRequestReview::of(
            PullRequestActivity {
                checks: vec![check_run("test", CheckResult::Pending)],
                ..some_activity()
            },
            &[],
        ))),
        ..published.clone().with_route(never_merges_alone(), now())
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Building, AgentExit::Completed, &built),
                phase_run(&dir, Phase::Verification, AgentExit::Completed, &verified),
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &published),
            ],
            task: watched.clone(),
        })
    );
    assert_eq!(
        (tasks.list().unwrap(), reviews.labels()),
        (
            vec![watched],
            vec![(some_activity().pull_request, RouteKind::Human)]
        )
    );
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
fn it_should_watch_a_task_in_review_and_run_its_revise_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let reviewing = Task {
        pull_request_url: Some(PULL_REQUEST.to_string()),
        route: Some(auto_route()),
        ..in_worktree(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let reviews = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        PullRequestActivity {
            comments: vec![alices_comment("r12")],
            ..some_activity()
        },
    ));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![revises(
        &dir,
        tasks.clone(),
        reviews.clone(),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..watching(&dir, reviews)
        },
    );

    let response = run(&api, &dir).map(|run| {
        let phases: Vec<(Phase, Option<AgentExit>)> = run
            .phases
            .iter()
            .map(|phase| (phase.phase, phase.exit))
            .collect();
        (phases, run.task.phase, events_since(&reviewing, &run.task))
    });

    assert_eq!(
        response,
        Ok((
            vec![(Phase::Revise, Some(AgentExit::Completed))],
            Phase::Closed,
            [
                "revise",
                "agent started",
                "reported done",
                "done",
                "merged outside"
            ]
            .map(String::from)
            .to_vec(),
        ))
    );
    assert_eq!(
        (tasks.list().unwrap()[0].phase, started(&agents)),
        (Phase::Closed, vec![session(&dir, Phase::Revise)])
    );
}

#[test]
fn it_should_stop_a_run_where_a_human_judges_the_plan() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks.clone(),
        Outcome::Done,
        None,
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let planned = passed(
        in_worktree(Phase::Planning),
        Phase::Planning,
        Phase::ReadyToBuild,
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Planning,
                AgentExit::Completed,
                &planned
            )],
            task: planned.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![planned]);
}

#[test]
fn it_should_run_on_into_building_if_the_task_builds_by_itself() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let planning = in_worktree(Phase::Planning).with_auto_build(true);
    let tasks = task_repository(&dir, std::slice::from_ref(&planning));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::NeedsHuman, Some("2 question(s)")),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir).map(|run| {
        let phases: Vec<Phase> = run.phases.iter().map(|phase| phase.phase).collect();
        (phases, run.task.phase, events_since(&planning, &run.task))
    });

    assert_eq!(
        response,
        Ok((
            vec![Phase::Planning, Phase::Building],
            Phase::Building,
            [
                "agent started",
                "reported done",
                "auto build",
                "agent started",
                "needs-human"
            ]
            .map(String::from)
            .to_vec(),
        ))
    );
    assert_eq!(tasks.list().unwrap()[0].phase, Phase::Building);
    assert_eq!(
        started(&agents),
        vec![
            session(&dir, Phase::Planning),
            session(&dir, Phase::Building)
        ]
    );
}

#[test]
fn it_should_block_a_task_whose_worktree_is_missing_instead_of_starting_its_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]).without_worktree());
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let blocked = Task {
        blocked: Some("the task's worktree is missing".to_string()),
        ..after(
            in_worktree(Phase::Planning),
            "worktree missing",
            Phase::Planning,
            Phase::Planning,
            None,
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![PhaseRun {
                phase: Phase::Planning,
                exit: None,
                log: None,
                task: blocked.clone(),
            }],
            task: blocked.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![blocked]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_not_block_a_task_cancelled_between_two_phases_whose_worktree_went_with_it() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(CancelledOnceASessionRan {
        agents: InMemoryAgentRunner::with(vec![reports_as_told(
            tasks.clone(),
            Outcome::Done,
            None,
        )]),
        tasks: tasks.clone(),
    });
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let built = passed(
        in_worktree(Phase::Building),
        Phase::Building,
        Phase::Verification,
    );
    let cancelled = built.clone().cancel(now()).unwrap();

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Building,
                AgentExit::Completed,
                &built
            )],
            task: built.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![cancelled]);
}

#[test]
fn it_should_stop_a_run_if_the_agent_needs_a_human() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks.clone(),
        Outcome::NeedsHuman,
        Some("2 question(s)"),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let waiting = Task {
        blocked: Some("2 question(s)".to_string()),
        ..detailed(
            after(
                agent_started(in_worktree(Phase::Planning), Phase::Planning),
                "needs-human",
                Phase::Planning,
                Phase::Planning,
                Some("2 question(s)"),
            ),
            HistoryDetails::Waiting {
                on: HumanWait::Other,
            },
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Planning,
                AgentExit::Completed,
                &waiting
            )],
            task: waiting.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
}

#[test]
fn it_should_run_the_phase_again_if_its_gate_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let ports = Ports {
        checks: Arc::new(FakeCheckRunner::failing(&["ci green"])),
        ..at_work(&dir)
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        advances_by_hand(&dir, tasks.clone(), ports.clone()),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports
        },
    );
    let failed_once = Task {
        failed_gates: 1,
        ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
    };
    let failed_twice = Task {
        failed_gates: 2,
        blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
        ..gate_failed(failed_once.clone(), Phase::Publishing)
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
            ],
            task: failed_twice.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
}

#[test]
fn it_should_count_a_gate_the_agent_tried_by_hand_as_its_round() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let ports = Ports {
        checks: Arc::new(FakeCheckRunner::failing(&["ci green"])),
        ..at_work(&dir)
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        advances_by_hand(&dir, tasks.clone(), ports.clone()),
        advances_by_hand(&dir, tasks.clone(), ports.clone()),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports
        },
    );
    let failed_once = Task {
        failed_gates: 1,
        ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
    };
    let failed_twice = Task {
        failed_gates: 2,
        blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
        ..gate_failed(failed_once.clone(), Phase::Publishing)
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
            ],
            task: failed_twice.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
}

#[test]
fn it_should_count_a_round_if_the_agent_reports_nothing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        ends(AgentExit::TimedOut),
        ends(AgentExit::Failed(Some(1))),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let first = session_log(&dir, Phase::Publishing);
    // Both sessions start in the same second: the second's log gets a name of its own.
    let second = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000000Z-publishing-2.jsonl");
    let timed_out = format!(
        "the agent ran out of time and was stopped without reporting an outcome; its log is {}",
        first.display()
    );
    let failed = format!(
        "the agent exited with status 1 without reporting an outcome; its log is {}",
        second.display()
    );
    let stalled_once = Task {
        failed_gates: 1,
        ..detailed(
            after(
                agent_started(in_worktree(Phase::Publishing), Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&timed_out),
            ),
            HistoryDetails::AgentStalled {
                exit: StallExit::TimedOut,
            },
        )
    };
    let stalled_twice = Task {
        failed_gates: 2,
        blocked: Some(format!("round cap reached in publishing; {failed}")),
        ..detailed(
            after(
                agent_started(stalled_once.clone(), Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&failed),
            ),
            HistoryDetails::AgentStalled {
                exit: StallExit::Failed,
            },
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Publishing, AgentExit::TimedOut, &stalled_once),
                PhaseRun {
                    log: Some(second),
                    ..phase_run(
                        &dir,
                        Phase::Publishing,
                        AgentExit::Failed(Some(1)),
                        &stalled_twice,
                    )
                },
            ],
            task: stalled_twice.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
}

#[test]
fn it_should_leave_the_task_as_it_was_if_the_agent_hit_the_usage_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let twice_failed = Task {
        failed_gates: 2,
        ..in_worktree(Phase::Planning)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&twice_failed));
    let limited = AgentExit::UsageLimited(Some(resets_at()));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(limited)]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let unchanged = agent_started(twice_failed, Phase::Planning);

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(&dir, Phase::Planning, limited, &unchanged)],
            task: unchanged.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![unchanged]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
}

#[test]
fn it_should_log_that_the_agent_hit_the_usage_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(
        AgentExit::UsageLimited(Some(resets_at())),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    assert_eq!(
        task_log_repository(&dir).list(&slug()).unwrap(),
        vec![TaskLogEntry {
            at: now(),
            phase: Phase::Planning,
            event: TaskLogEvent::SessionEnded {
                log: "20260101T000000Z-planning.jsonl".to_string(),
                ended: "the agent hit the Claude usage limit, which resets at \
                        2026-12-04T19:30:00Z"
                    .to_string(),
                seconds: 0,
            },
        }]
    );
}

#[test]
fn it_should_end_the_run_if_the_agent_hit_the_usage_limit_after_reporting() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let reports_then_hits_the_limit: AgentScript = {
        let tasks = tasks.clone();
        Box::new(move |session| {
            outcome_reporter(&tasks, clock())
                .report(&session.slug, Outcome::Done, None, None)
                .unwrap();
            AgentExit::UsageLimited(None)
        })
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_then_hits_the_limit]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let built = passed(
        in_worktree(Phase::Building),
        Phase::Building,
        Phase::Verification,
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Building,
                AgentExit::UsageLimited(None),
                &built
            )],
            task: built.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![built]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
}

#[test]
fn it_should_drop_the_comment_of_an_earlier_resume_if_the_agent_stalls_past_the_cap() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let stalled_once = Task {
        failed_gates: 1,
        comment: Some("keep it small".to_string()),
        ..in_worktree(Phase::Publishing)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&stalled_once));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Failed(
        Some(1),
    ))]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let log = session_log(&dir, Phase::Publishing).display().to_string();
    let failed =
        format!("the agent exited with status 1 without reporting an outcome; its log is {log}");
    let stalled_twice = Task {
        failed_gates: 2,
        comment: None,
        blocked: Some(format!("round cap reached in publishing; {failed}")),
        ..detailed(
            after(
                agent_started(stalled_once, Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&failed),
            ),
            HistoryDetails::AgentStalled {
                exit: StallExit::Failed,
            },
        )
    };

    run(&api, &dir).unwrap();

    assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
}

#[test]
fn it_should_refuse_to_run_when_an_earlier_phase_has_no_playbook() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::default(),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            "project 'repository' is not ready: no playbook declared for planning; set \
             `playbook` under [planning] in the config"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Publishing)]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_check_the_project_is_ready_before_a_revise_agent_a_watch_asked_for() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::default(),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    task_repository(
        &dir,
        &[Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            route: Some(auto_route()),
            ..in_worktree(Phase::Review)
        }],
    );
    let reviews = Arc::new(FakePullRequestRepository::with_activity(
        &slug(),
        PullRequestActivity {
            comments: vec![alices_comment("r12")],
            ..some_activity()
        },
    ));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..watching(&dir, reviews)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            "project 'repository' is not ready: no playbook declared for planning; set \
             `playbook` under [planning] in the config"
        ))
    );
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_run_a_phase_with_set_playbooks() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::with_playbook("typescript/plan"),
            building: PhaseConfig::with_playbook("typescript/build"),
            verification: PhaseConfig::with_playbook("typescript/audit"),
            publishing: PhaseConfig::with_playbook("typescript/publish"),
            ..ci_checked()
        },
    );
    playbook_repository(
        &dir,
        &[
            playbook(&dir, "typescript/plan", Phase::Planning),
            playbook(&dir, "typescript/build", Phase::Building),
            playbook(&dir, "typescript/audit", Phase::Verification),
            playbook(&dir, "typescript/publish", Phase::Publishing),
            playbook(&dir, "pr-revise", Phase::Revise),
        ],
    );
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks.clone(),
        Outcome::NeedsHuman,
        Some("1 question(s)"),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let waiting = Task {
        blocked: Some("1 question(s)".to_string()),
        ..detailed(
            after(
                agent_started(in_worktree(Phase::Building), Phase::Building),
                "needs-human",
                Phase::Building,
                Phase::Building,
                Some("1 question(s)"),
            ),
            HistoryDetails::Waiting {
                on: HumanWait::Other,
            },
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Building,
                AgentExit::Completed,
                &waiting
            )],
            task: waiting.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
}

#[test]
fn it_should_log_a_session_to_its_own_file_when_one_started_in_the_same_second() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks,
        Outcome::NeedsHuman,
        Some("2 question(s)"),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    std::fs::create_dir_all(dir.paths().agent_logs_dir(&slug())).unwrap();
    std::fs::write(session_log(&dir, Phase::Planning), "an earlier session\n").unwrap();

    let response = run(&api, &dir).map(|run| run.phases[0].log.clone());

    let second = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000000Z-planning-2.jsonl");
    let (phase, worktree, task_dir, tools, timeout, _) = session(&dir, Phase::Planning);
    assert_eq!(response, Ok(Some(second.clone())));
    assert_eq!(
        started(&agents),
        vec![(phase, worktree, task_dir, tools, timeout, second)]
    );
}

#[test]
fn it_should_act_on_a_report_nobody_acted_on_without_starting_an_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let reported = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..reported_in(Phase::Publishing, Outcome::Done, None)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reported));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let published = Task {
        phase: Phase::Review,
        reported: None,
        pull_request_url: Some(PULL_REQUEST.to_string()),
        ..after(reported, "done", Phase::Publishing, Phase::Review, None)
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![PhaseRun {
                phase: Phase::Publishing,
                exit: None,
                log: None,
                task: published.clone(),
            }],
            task: published.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![published]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_run_nothing_if_the_next_move_is_not_an_agents() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::ReadyToBuild)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![],
            task: in_worktree(Phase::ReadyToBuild),
        })
    );
    assert_eq!(
        tasks.list().unwrap(),
        vec![in_worktree(Phase::ReadyToBuild)]
    );
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_fail_to_run_a_missing_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    task_repository(&dir, &[]);

    let response = run(&api(&dir), &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
}

/// Why a task in planning cannot run in a project with no playbooks.
const NOT_READY: &str = "project 'repository' is not ready: no playbook declared for planning; set \
                         `playbook` under [planning] in the config; no playbook declared for \
                         building; set `playbook` under [building] in the config; no playbook \
                         declared for verification; set `playbook` under [verification] in the \
                         config; no playbook declared for publishing; set `playbook` under \
                         [publishing] in the config; no playbook declared for revise; set \
                         `playbook` under [revise] in the config";

/// An agent that reports done and then advances the task by hand, with
/// `factory advance` on the factory `ports` make, which leaves the factory
/// nothing to act on.
fn advances_by_hand(
    dir: &TestFactoryDir,
    tasks: Arc<FileTaskRepository>,
    ports: Ports,
) -> AgentScript {
    let (api, here) = (api_over(dir, ports), here(dir));
    Box::new(move |session| {
        outcome_reporter(&tasks, clock())
            .report(&session.slug, Outcome::Done, None, None)
            .unwrap();
        api.execute(
            &here,
            Command::Advance {
                task: session.slug.to_string(),
            },
        )
        .unwrap();
        AgentExit::Completed
    })
}

/// A revise agent that records an outcome for every comment of its
/// round and reports done with a low risk; meanwhile its pull request
/// is merged on GitHub.
fn revises(
    dir: &TestFactoryDir,
    tasks: Arc<FileTaskRepository>,
    reviews: Arc<FakePullRequestRepository>,
) -> AgentScript {
    let comments = FileCommentRepository::new(dir.paths());
    Box::new(move |session| {
        for comment in comments.list(&session.slug).unwrap() {
            let answered = ReviewComment {
                outcome: Some(CommentOutcome {
                    kind: CommentOutcomeKind::Done,
                    note: "renamed".to_string(),
                    finding: None,
                    question: None,
                    follow_up: None,
                    reply: None,
                    at: now(),
                }),
                ..comment
            };
            comments.save(&session.slug, &answered).unwrap();
        }
        let risk = RiskReport {
            complexity: Complexity::Low,
            reason: "a rename".to_string(),
            deploy_steps: false,
            manual_rollback: false,
        };
        outcome_reporter(&tasks, clock())
            .report(&session.slug, Outcome::Done, None, Some(risk))
            .unwrap();
        let merged = PullRequestActivity {
            pull_request: PullRequest {
                state: PullRequestState::Merged,
                ..some_activity().pull_request
            },
            ..some_activity()
        };
        reviews.change_activity(&session.slug, merged);
        AgentExit::Completed
    })
}

/// A comment of alice on the pull request, waiting for an outcome.
fn alices_comment(id: &str) -> PostedComment {
    PostedComment {
        id: CommentId::new(id).unwrap(),
        author: Account {
            login: "alice".to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "rename this".to_string(),
        created_at: now(),
    }
}

/// The auto route a person set on the head of the task's pull request.
fn auto_route() -> Route {
    Route {
        kind: RouteKind::Auto,
        reasons: vec![],
        set_by_person: true,
        basis: RouteBasis {
            head: REVIEW_HEAD.to_string(),
            reports: 0,
            ..RouteBasis::default()
        },
    }
}

/// The route the factory decides for a pull request in a project whose
/// `auto_merge` is `never`, as the tests' is.
fn never_merges_alone() -> Route {
    Route {
        kind: RouteKind::Human,
        reasons: vec![RouteReason::AutoMergeNever],
        set_by_person: false,
        basis: RouteBasis {
            head: REVIEW_HEAD.to_string(),
            reports: 0,
            ..RouteBasis::default()
        },
    }
}

/// The history events of `after` that `before` did not have.
fn events_since(before: &Task, after: &Task) -> Vec<String> {
    after.history[before.history.len()..]
        .iter()
        .map(|entry| entry.event.clone())
        .collect()
}

/// When the usage limit of the tests resets.
fn resets_at() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
        .unwrap()
        .with_timezone(&Utc)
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

fn phase_run(dir: &TestFactoryDir, phase: Phase, exit: AgentExit, task: &Task) -> PhaseRun {
    PhaseRun {
        phase,
        exit: Some(exit),
        log: Some(session_log(dir, phase)),
        task: task.clone(),
    }
}

/// A machine where, once a session ran, the task is cancelled just as
/// the run looks for its worktree for the next one, which the cancel
/// detached.
struct CancelledOnceASessionRan {
    agents: InMemoryAgentRunner,
    tasks: Arc<FileTaskRepository>,
}

impl AgentRunner for CancelledOnceASessionRan {
    fn check(&self) -> anyhow::Result<()> {
        self.agents.check()
    }

    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        self.agents.run(session)
    }

    fn finds_worktree(&self, session: &AgentSession) -> bool {
        if self.agents.sessions().is_empty() {
            return true;
        }
        let task = self.tasks.find(&session.slug).unwrap().unwrap();
        self.tasks.save(&task.cancel(now()).unwrap()).unwrap();
        false
    }
}
