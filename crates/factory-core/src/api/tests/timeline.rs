use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::services::outcome_reporter::OutcomeReporterApi;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::history_details::HistoryDetails;
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::stall_exit::StallExit;
use crate::domain::task::task::Task;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::claude_agent_runner::{AgentScript, InMemoryAgentRunner};
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::FileTaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, config_repository, detailed, now, outcome_reporter, ready_for_agents, reported_in, slug,
    some_config, some_task, task_in, task_log_repository, task_repository,
};
use crate::views::gate_view::GateCheckView;
use crate::views::timeline_view::{SessionUsageView, TimelineEntryView, TimelineView};
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_show_the_history_of_a_task_as_its_timeline() {
    let dir = TestFactoryDir::new();
    let planned = after(
        some_task(),
        "started",
        Phase::Backlog,
        Phase::Planning,
        None,
    );
    task_repository(&dir, &[planned]);

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog", None),
                history("started", "backlog", "planning", None),
            ],
        }))
    );
}

#[test]
fn it_should_fail_the_timeline_of_a_missing_task() {
    let dir = TestFactoryDir::new();

    let response = api(&dir).query(
        &here(&dir),
        Query::Timeline {
            task: "ghost".to_string(),
        },
    );

    assert_eq!(
        response,
        Err(ApiError::new(ErrorCode::NotFound, "task 'ghost' not found"))
    );
}

#[test]
fn it_should_log_how_a_session_ended() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Failed(
                Some(1),
            ))])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: LATER.to_string(),
            phase: "building".to_string(),
            log: "20260101T010000Z-building.jsonl".to_string(),
            ended: Some("the agent exited with status 1".to_string()),
            seconds: Some(0),
            outcome: None,
            usage: None,
        }]
    );
}

#[test]
fn it_should_show_a_session_once_without_its_agent_started_entry() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Completed)])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(history_events(response), vec!["created", "agent stalled"]);
}

#[test]
fn it_should_give_a_session_the_outcome_its_agent_reported() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![reports(
                tasks,
                Outcome::Done,
            )])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: LATER.to_string(),
            phase: "planning".to_string(),
            log: "20260101T010000Z-planning.jsonl".to_string(),
            ended: Some("the agent ended".to_string()),
            seconds: Some(0),
            outcome: Some("done".to_string()),
            usage: None,
        }]
    );
}

#[test]
fn it_should_give_a_session_no_outcome_when_its_agent_reported_nothing() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[at_its_last_round(Phase::Verification)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::TimedOut)])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: LATER.to_string(),
            phase: "verification".to_string(),
            log: "20260101T010000Z-verification.jsonl".to_string(),
            ended: Some("the agent ran out of time and was stopped".to_string()),
            seconds: Some(0),
            outcome: None,
            usage: None,
        }]
    );
}

#[test]
fn it_should_show_a_session_without_an_end_when_none_is_logged() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: "2026-01-01T00:01:00+00:00".to_string(),
            phase: "building".to_string(),
            log: "20260101T000100Z-building.jsonl".to_string(),
            ended: None,
            seconds: None,
            outcome: None,
            usage: None,
        }]
    );
}

#[test]
fn it_should_log_a_failed_gate_round_with_every_check() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::failing(&["lint"])));

    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        gates(response),
        vec![TimelineEntryView::Gate {
            at: LATER.to_string(),
            phase: "building".to_string(),
            passed: false,
            checks: vec![
                check("questions answered", "no questions"),
                check("work committed", "1 commit(s) ahead of main"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                GateCheckView {
                    passed: false,
                    ..check("lint", "`cargo clippy` failed")
                },
            ],
        }]
    );
}

#[test]
fn it_should_carry_history_details_in_the_timeline() {
    let dir = TestFactoryDir::new();
    let stalled = detailed(
        after(
            task_in(Phase::Building),
            "agent stalled",
            Phase::Building,
            Phase::Building,
            Some("the agent exited with status 1"),
        ),
        HistoryDetails::AgentStalled {
            exit: StallExit::Failed,
        },
    );
    task_repository(&dir, &[stalled]);

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    let details: Vec<_> = match response {
        Ok(Reply::Timeline(timeline)) => timeline
            .entries
            .into_iter()
            .filter_map(|entry| match entry {
                TimelineEntryView::History { event, details, .. } => Some((event, details)),
                _ => None,
            })
            .collect(),
        other => panic!("not a timeline: {other:?}"),
    };
    assert_eq!(
        details.last(),
        Some(&(
            "agent stalled".to_string(),
            Some(HistoryDetails::AgentStalled {
                exit: StallExit::Failed
            })
        ))
    );
    assert!(
        details[..details.len() - 1]
            .iter()
            .all(|(_, details)| details.is_none())
    );
}

#[test]
fn it_should_log_a_passing_gate_round() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::passing()));

    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        gates(response),
        vec![TimelineEntryView::Gate {
            at: LATER.to_string(),
            phase: "planning".to_string(),
            passed: true,
            checks: vec![check("questions answered", "no questions")],
        }]
    );
}

#[test]
fn it_should_log_nothing_for_a_gate_query() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::failing(&["lint"])));

    api.query(&here(&dir), Query::Gate { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![history("created", "backlog", "backlog", None)],
        }))
    );
}

#[test]
fn it_should_put_the_gate_round_before_its_history_entry() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::passing()));

    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog", None),
                TimelineEntryView::Gate {
                    at: LATER.to_string(),
                    phase: "planning".to_string(),
                    passed: true,
                    checks: vec![check("questions answered", "no questions")],
                },
                TimelineEntryView::History {
                    at: LATER.to_string(),
                    phase: "planning".to_string(),
                    event: "done".to_string(),
                    from: "planning".to_string(),
                    to: "ready-to-build".to_string(),
                    note: None,
                    details: None,
                },
            ],
        }))
    );
}

#[test]
fn it_should_order_sessions_that_started_in_the_same_second() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building-2.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    let session = |log: &str| TimelineEntryView::Session {
        at: AT.to_string(),
        phase: "building".to_string(),
        log: log.to_string(),
        ended: None,
        seconds: None,
        outcome: None,
        usage: None,
    };
    assert_eq!(
        sessions(response),
        vec![
            session("20260101T000000Z-building.jsonl"),
            session("20260101T000000Z-building-2.jsonl"),
        ]
    );
}

#[test]
fn it_should_give_each_session_only_the_outcome_reported_during_it() {
    let dir = TestFactoryDir::new();
    let reported = Task {
        history: vec![reported_at(3, Outcome::Done)],
        ..task_in(Phase::Building)
    };
    task_repository(&dir, &[reported]);
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    log_file(&dir, "20260101T000010Z-building.jsonl", "{}\n");
    session_ended(
        &dir,
        5,
        "20260101T000000Z-building.jsonl",
        "the agent ended",
        5,
    );
    session_ended(
        &dir,
        20,
        "20260101T000010Z-building.jsonl",
        "the agent exited with status 1",
        10,
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![
            TimelineEntryView::Session {
                at: "2026-01-01T00:00:00+00:00".to_string(),
                phase: "building".to_string(),
                log: "20260101T000000Z-building.jsonl".to_string(),
                ended: Some("the agent ended".to_string()),
                seconds: Some(5),
                outcome: Some("done".to_string()),
                usage: None,
            },
            TimelineEntryView::Session {
                at: "2026-01-01T00:00:10+00:00".to_string(),
                phase: "building".to_string(),
                log: "20260101T000010Z-building.jsonl".to_string(),
                ended: Some("the agent exited with status 1".to_string()),
                seconds: Some(10),
                outcome: None,
                usage: None,
            },
        ]
    );
}

#[test]
fn it_should_give_a_session_without_an_end_the_outcome_reported_before_the_next_one() {
    let dir = TestFactoryDir::new();
    let reported = Task {
        history: vec![
            reported_at(5, Outcome::PlanGap),
            reported_at(15, Outcome::Done),
        ],
        ..task_in(Phase::Building)
    };
    task_repository(&dir, &[reported]);
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    log_file(&dir, "20260101T000010Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    let session = |at: &str, log: &str, outcome: &str| TimelineEntryView::Session {
        at: at.to_string(),
        phase: "building".to_string(),
        log: log.to_string(),
        ended: None,
        seconds: None,
        outcome: Some(outcome.to_string()),
        usage: None,
    };
    assert_eq!(
        sessions(response),
        vec![
            session(
                "2026-01-01T00:00:00+00:00",
                "20260101T000000Z-building.jsonl",
                "plan-gap"
            ),
            session(
                "2026-01-01T00:00:10+00:00",
                "20260101T000010Z-building.jsonl",
                "done"
            ),
        ]
    );
}

#[test]
fn it_should_give_a_session_the_usage_its_log_ends_with() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{ASSISTANT_LINE}\n{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![building_session(Some(SessionUsageView {
            cost_usd: 1_040_000,
            output_tokens: 9982,
            cache_write_tokens: 59690,
        }))]
    );
}

#[test]
fn it_should_give_a_session_no_usage_while_its_log_has_no_result() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{ASSISTANT_LINE}\n{ASSISTANT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(sessions(response), vec![building_session(None)]);
}

#[test]
fn it_should_give_a_session_no_usage_when_its_result_line_is_cut_short() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{ASSISTANT_LINE}\n{{\"type\":\"result\",\"total_cost_usd\":1."),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(sessions(response), vec![building_session(None)]);
}

#[test]
fn it_should_give_a_session_no_usage_when_its_result_lacks_a_field() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        "{\"type\":\"result\",\"total_cost_usd\":1.04,\"usage\":{\"output_tokens\":9982}}\n",
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(sessions(response), vec![building_session(None)]);
}

#[test]
fn it_should_read_the_usage_of_the_last_result_line() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let earlier = r#"{"type":"result","total_cost_usd":0.5,"usage":{"output_tokens":10,"cache_creation_input_tokens":20}}"#;
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{earlier}\n{ASSISTANT_LINE}\n{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![building_session(Some(SessionUsageView {
            cost_usd: 1_040_000,
            output_tokens: 9982,
            cache_write_tokens: 59690,
        }))]
    );
}

#[test]
fn it_should_print_a_session_line_the_same_with_usage() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response.unwrap().to_string(),
        "2026-01-01 00:00:00  [building]  session 20260101T000000Z-building.jsonl: no end \
         recorded, reported nothing\n2026-01-01 00:00:00  [backlog]  created\n"
    );
}

/// A line of a session log where the agent spoke.
const ASSISTANT_LINE: &str = r#"{"type":"assistant","message":{"content":[]}}"#;

/// An agent that writes its log, reports `outcome` as `factory report`
/// does, and ends.
fn reports(tasks: Arc<FileTaskRepository>, outcome: Outcome) -> AgentScript {
    Box::new(move |session| {
        writes_its_log(session);
        outcome_reporter(&tasks, an_hour_later())
            .report(&session.slug, outcome, None, None)
            .unwrap();
        AgentExit::Completed
    })
}

/// The events of a timeline's history entries, in order.
fn history_events(reply: Result<Reply, ApiError>) -> Vec<String> {
    entries(reply)
        .into_iter()
        .filter_map(|entry| match entry {
            TimelineEntryView::History { event, .. } => Some(event),
            _ => None,
        })
        .collect()
}

/// The gate rounds of a timeline.
fn gates(reply: Result<Reply, ApiError>) -> Vec<TimelineEntryView> {
    entries(reply)
        .into_iter()
        .filter(|entry| matches!(entry, TimelineEntryView::Gate { .. }))
        .collect()
}

/// A factory an hour after its tasks were made, whose task's worktree is a
/// commit ahead of main and whose checks run as `checks` says.
fn checking(dir: &TestFactoryDir, checks: FakeCheckRunner) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        checks: Arc::new(checks),
        ..Ports::fake(an_hour_later(), dir.playbooks_dir())
    }
}

/// A history entry, `seconds` after the tasks were made, recording that an
/// agent reported `outcome` in building.
fn reported_at(seconds: i64, outcome: Outcome) -> HistoryEntry {
    HistoryEntry {
        details: None,
        at: now() + chrono::Duration::seconds(seconds),
        event: format!("reported {outcome}"),
        from: Phase::Building,
        to: Phase::Building,
        note: None,
    }
}

/// Logs that the building session logging to `log` ended as `ended`,
/// `seconds` after the tasks were made and `ran` seconds after it started.
fn session_ended(dir: &TestFactoryDir, seconds: i64, log: &str, ended: &str, ran: u64) {
    let at = now() + chrono::Duration::seconds(seconds);
    task_log_repository(dir)
        .append(
            &slug(),
            &TaskLogEntry {
                at,
                phase: Phase::Building,
                event: TaskLogEvent::SessionEnded {
                    log: log.to_string(),
                    ended: ended.to_string(),
                    seconds: ran,
                },
            },
        )
        .unwrap();
}
