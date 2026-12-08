use std::sync::Arc;
use std::time::Duration;

use crate::api::error::ApiError;
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::mcp_server::McpServer;
use crate::domain::config::agent_config::AgentConfig;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_agent_config::PhaseAgentConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_usage::TaskUsage;
use crate::infrastructure::repositories::claude_agent_runner::{AgentScript, InMemoryAgentRunner};
use crate::infrastructure::repositories::claude_mcp_server_repository::{
    FakeMcpServerRepository, McpServerRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::MovingClock;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    config_repository, now, playbooks_for_every_phase, ready_for_agents, task_repository,
};
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_start_every_agent_with_the_shared_settings_without_phase_tables() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        agent: AgentConfig {
            model: Some("opus".to_string()),
            ..AgentConfig::default()
        },
        ..ci_checked()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    let shared = settings(Some("opus"), None, 60, config.allowed_tools(), None);
    assert_eq!(
        settings_of(&agents),
        vec![
            (Phase::Building, shared.clone()),
            (Phase::Verification, shared.clone()),
            (Phase::Publishing, shared),
        ]
    );
}

#[test]
fn it_should_start_each_phases_agent_with_its_own_settings() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            model: Some("sonnet".to_string()),
            effort: Some("medium".to_string()),
            timeout_minutes: Some(90),
            mcp_servers: Some(vec![]),
            ..PhaseAgentConfig::default()
        }),
        agent: AgentConfig {
            model: Some("opus".to_string()),
            ..AgentConfig::default()
        },
        ..ci_checked()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    let shared = settings(Some("opus"), None, 60, config.allowed_tools(), None);
    assert_eq!(
        settings_of(&agents),
        vec![
            (
                Phase::Building,
                settings(
                    Some("sonnet"),
                    Some("medium"),
                    90,
                    config.allowed_tools(),
                    Some(vec![])
                )
            ),
            (Phase::Verification, shared.clone()),
            (Phase::Publishing, shared),
        ]
    );
}

#[test]
fn it_should_give_a_session_its_mcp_servers_in_the_order_written() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            publishing: ci_checked().publishing.with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["b".to_string(), "a".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks,
        Outcome::Done,
        None,
    )]));
    let (a, b) = (mcp_server("a"), mcp_server("b"));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            mcp_servers: Arc::new(FakeMcpServerRepository::with(vec![a.clone(), b.clone()])),
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    assert_eq!(
        agents
            .sessions()
            .into_iter()
            .map(|session| (session.phase, session.mcp_servers))
            .collect::<Vec<_>>(),
        vec![(Phase::Publishing, Some(vec![b, a]))]
    );
}

#[test]
fn it_should_fail_to_start_a_session_whose_mcp_server_is_gone_naming_its_table() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            publishing: ci_checked().publishing.with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["gone".to_string()]),
                ..PhaseAgentConfig::default()
            }),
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
            mcp_servers: Arc::new(GoneOnceSeen {
                server: mcp_server("gone"),
                seen: std::sync::atomic::AtomicBool::new(false),
            }),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Internal,
            "MCP server `gone` in `mcp_servers` under [publishing.agent] is not in Claude \
             Code's MCP config; add it with `claude mcp add`, or remove it"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Publishing)]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_refuse_to_run_with_a_zero_timeout_in_a_phases_agent_table() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            verification: ci_checked().verification.with_agent(PhaseAgentConfig {
                timeout_minutes: Some(0),
                ..PhaseAgentConfig::default()
            }),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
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
            "project 'repository' is not ready: `timeout_minutes` under \
             [verification.agent] must be at least 1"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_record_a_sessions_cost_and_time_on_its_task() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Planning)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(300));
        writes_its_log(session);
        std::fs::write(&session.log.path, result_line(1.04)).unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            planning: spent(1_040_000, 300),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_count_a_revise_session_as_review() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Revise)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(120));
        writes_its_log(session);
        std::fs::write(&session.log.path, result_line(0.50)).unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            review: spent(500_000, 120),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_record_time_without_cost_if_the_log_has_no_result() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(60));
        writes_its_log(session);
        std::fs::write(&session.log.path, "{}\n").unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            building: spent(0, 60),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_record_time_without_cost_if_the_log_cannot_be_read() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(60));
        std::fs::create_dir_all(&session.log.path).unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            building: spent(0, 60),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_leave_usage_to_the_backfill_if_the_task_has_none() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(
        &dir,
        &[Task {
            usage: None,
            ..at_its_last_round(Phase::Building)
        }],
    );
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Completed)])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    assert_eq!(tasks.list().unwrap()[0].usage, None);
}

/// A server Claude Code defines under `name`.
fn mcp_server(name: &str) -> McpServer {
    McpServer {
        name: name.to_string(),
        definition: serde_json::json!({"command": "npx", "args": [name]}),
    }
}

/// The settings a session ran with: model, effort, timeout, allowed
/// tools, tools and MCP servers.
type Settings = (
    Option<String>,
    Option<String>,
    Duration,
    Vec<String>,
    Option<Vec<String>>,
    Option<Vec<McpServer>>,
);

fn settings_of(agents: &InMemoryAgentRunner) -> Vec<(Phase, Settings)> {
    agents
        .sessions()
        .into_iter()
        .map(|session| {
            (
                session.phase,
                (
                    session.model,
                    session.effort,
                    session.timeout,
                    session.allowed_tools,
                    session.tools,
                    session.mcp_servers,
                ),
            )
        })
        .collect()
}

/// The settings of a session that sets no tools.
fn settings(
    model: Option<&str>,
    effort: Option<&str>,
    minutes: u64,
    allowed_tools: Vec<String>,
    mcp_servers: Option<Vec<McpServer>>,
) -> Settings {
    (
        model.map(String::from),
        effort.map(String::from),
        Duration::from_secs(minutes * 60),
        allowed_tools,
        None,
        mcp_servers,
    )
}

/// A Claude Code MCP config where `server` is gone once it was first
/// looked up, as when someone removes it while the factory gets ready.
struct GoneOnceSeen {
    server: McpServer,
    seen: std::sync::atomic::AtomicBool,
}

impl McpServerRepository for GoneOnceSeen {
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>> {
        let seen = self.seen.swap(true, std::sync::atomic::Ordering::SeqCst);
        Ok(Some(self.server.clone()).filter(|server| !seen && server.name == name))
    }
}
