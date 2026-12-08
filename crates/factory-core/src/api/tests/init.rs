use std::sync::Arc;

use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::agent::mcp_server::McpServer;
use crate::domain::config::agent_config::AgentConfig;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::phase_agent_config::PhaseAgentConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
use crate::infrastructure::repositories::claude_mcp_server_repository::FakeMcpServerRepository;
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::repositories::path_program_finder::FakeProgramFinder;
use crate::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{config_repository, playbooks_for_every_phase, without_playbooks};
use crate::views::init_view::InitView;
use crate::views::readiness_view::ReadinessView;
use crate::wiring::Ports;

use super::support::*;

#[test]
fn it_should_initialise_the_factory() {
    let dir = TestFactoryDir::new();
    let configs = TomlConfigRepository::new(dir.paths());

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        Ok(Reply::Init(InitView {
            created: true,
            base_branch: "main".to_string(),
            config_file: dir.paths().config_file().display().to_string(),
            readiness: without_playbooks(),
        }))
    );
    assert_eq!(
        configs.find().unwrap(),
        Some(FactoryConfig::initial(dir.paths().root()))
    );
}

#[test]
fn it_should_initialise_the_repository_of_the_directory_whatever_project_is_named() {
    let dir = TestFactoryDir::new();
    let configs = TomlConfigRepository::new(dir.paths());

    let response = api(&dir).execute(&here(&dir).named("api"), Command::Init);

    assert_eq!(
        response,
        Ok(Reply::Init(InitView {
            created: true,
            base_branch: "main".to_string(),
            config_file: dir.paths().config_file().display().to_string(),
            readiness: without_playbooks(),
        }))
    );
    assert_eq!(
        configs.find().unwrap(),
        Some(FactoryConfig::initial(dir.paths().root()))
    );
}

#[test]
fn it_should_report_readiness_after_init() {
    let dir = TestFactoryDir::new();
    let config_file = dir.paths().config_file().display().to_string();

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response.as_ref().map(ToString::to_string),
        Ok(format!(
            "initialised with base branch 'main'; declare the build, test and lint commands in \
             {config_file}\n\
             not ready to run tasks yet:\n{}",
            without_playbooks()
                .missing
                .iter()
                .map(|item| format!("  - {item}\n"))
                .collect::<String>()
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Init(InitView {
            created: true,
            base_branch: "main".to_string(),
            config_file,
            readiness: without_playbooks(),
        }))
    );
}

#[test]
fn it_should_report_a_project_ready_on_init_if_nothing_is_missing() {
    let dir = TestFactoryDir::new();
    let configs = config_repository(&dir, &declared());
    playbooks_for_every_phase(&dir);

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(response, reinitialised(&dir, vec![]));
    assert_eq!(configs.find().unwrap(), Some(declared()));
}

#[test]
fn it_should_report_what_is_missing_on_init_in_readiness_order() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        verification: PhaseConfig::with_playbook("go-audit"),
        agent: AgentConfig {
            timeout_minutes: 0,
            ..AgentConfig::default()
        },
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        agents: Arc::new(InMemoryAgentRunner::missing(
            "the agent's command `claude` was not found; install it, or set `command` under \
             [agent] in the config",
        )),
        pull_requests: Arc::new(FakePullRequestRepository::unreachable(
            "`gh` is not logged in to GitHub; run `gh auth login`",
        )),
        programs: Arc::new(FakeProgramFinder::without(&["git", "cargo"])),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "`git` was not found in the factory server's PATH; install it".to_string(),
                "the agent's command `claude` was not found; install it, or set `command` under \
                 [agent] in the config"
                    .to_string(),
                "`gh` is not logged in to GitHub; run `gh auth login`".to_string(),
                "`timeout_minutes` under [agent] must be at least 1".to_string(),
                "`cargo`, run by the build command, was not found in the factory server's PATH \
                 (/usr/bin:/bin)"
                    .to_string(),
                "playbook 'go-audit' not found; create go-audit.md in the playbooks directory \
                 (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                    .to_string(),
            ]
        )
    );
}

#[test]
fn it_should_report_a_zero_timeout_of_each_agent_table_on_init_in_order() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            timeout_minutes: Some(0),
            ..PhaseAgentConfig::default()
        }),
        agent: AgentConfig {
            timeout_minutes: 0,
            ..AgentConfig::default()
        },
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        pull_requests: Arc::new(FakePullRequestRepository::unreachable(
            "`gh` is not logged in to GitHub; run `gh auth login`",
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "`gh` is not logged in to GitHub; run `gh auth login`".to_string(),
                "`timeout_minutes` under [agent] must be at least 1".to_string(),
                "`timeout_minutes` under [building.agent] must be at least 1".to_string(),
            ]
        )
    );
}

#[test]
fn it_should_report_each_mcp_server_claude_code_does_not_define_on_init() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec!["playwright".to_string(), "nope".to_string()]),
            ..PhaseAgentConfig::default()
        }),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        mcp_servers: Arc::new(FakeMcpServerRepository::with(vec![McpServer {
            name: "playwright".to_string(),
            definition: serde_json::json!({"command": "npx"}),
        }])),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "MCP server `nope` in `mcp_servers` under [building.agent] is not in Claude \
                 Code's MCP config; add it with `claude mcp add`, or remove it"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_report_an_unreadable_mcp_config_once_on_init() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec!["docs".to_string()]),
            ..PhaseAgentConfig::default()
        }),
        publishing: PhaseConfig::with_playbook("pr-with-evidence").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec!["playwright".to_string()]),
            ..PhaseAgentConfig::default()
        }),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        mcp_servers: Arc::new(FakeMcpServerRepository::unreadable(
            "/home/me/.claude.json is not JSON",
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "could not read Claude Code's MCP config: /home/me/.claude.json is not JSON"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_not_read_the_mcp_config_on_init_if_no_table_names_a_server() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec![]),
            ..PhaseAgentConfig::default()
        }),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        mcp_servers: Arc::new(FakeMcpServerRepository::unreadable(
            "/home/me/.claude.json is not JSON",
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(response, reinitialised(&dir, vec![]));
}

#[test]
fn it_should_report_a_missing_set_playbook_on_init_with_its_expected_file() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("typescript/build"),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "playbook 'typescript/build' not found; create typescript/build.md in the \
                 playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_report_an_invalid_playbook_name_on_init_with_the_rule() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        verification: PhaseConfig::with_playbook("a/b/c"),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "playbook name must be <name> or <set>/<name>, each part kebab-case, starting \
                 with a letter and at most 50 characters: 'a/b/c'"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_report_on_init_the_check_that_needs_a_missing_program() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        planning: PhaseConfig::with_playbook("openspec-plan")
            .with_check("plan validates", "openspec validate {task} --strict"),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        programs: Arc::new(FakeProgramFinder::without(&["openspec"])),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "`openspec`, run by the planning check 'plan validates', was not found in the \
                 factory server's PATH (/usr/bin:/bin)"
                    .to_string()
            ]
        )
    );
}

/// What `init` answers in a project already initialised with `declared`'s
/// base branch, missing `missing` to run tasks.
fn reinitialised(dir: &TestFactoryDir, missing: Vec<String>) -> Result<Reply, ApiError> {
    Ok(Reply::Init(InitView {
        created: false,
        base_branch: "main".to_string(),
        config_file: dir.paths().config_file().display().to_string(),
        readiness: ReadinessView {
            ready: missing.is_empty(),
            missing,
        },
    }))
}
