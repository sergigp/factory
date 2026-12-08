use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::config_view::ConfigView;

pub fn run(client: &Client) -> Result<ConfigView, CliError> {
    client.query(Query::Config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{client, commit_config, config_repository, some_config};
    use factory_core::domain::config::agent_config::AgentConfig;
    use factory_core::domain::config::auto_merge::AutoMerge;
    use factory_core::domain::config::commands::Commands;
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::human_path::HumanPath;
    use factory_core::domain::config::merging_config::MergingConfig;
    use factory_core::domain::config::phase_agent_config::PhaseAgentConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::config::review_config::ReviewConfig;
    use factory_core::domain::pull_request::merge_method::MergeMethod;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::views::phase_agent_view::PhaseAgentView;
    use indexmap::IndexMap;

    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_show_the_configuration_in_effect() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            building: PhaseConfig::with_playbook("rust-build")
                .with_check("tasks done", "scripts/tasks-done {task}"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            ..some_config()
        };
        config_repository(&dir, &config);

        let response = run(&client(&dir));

        let allowed_tools = tools_of(&[
            "Read",
            "Edit",
            "Write",
            "Glob",
            "Grep",
            "Bash(git *)",
            "Bash(gh *)",
            "Bash(factory *)",
            "Bash(openspec *)",
            "Bash(scripts/tasks-done *)",
            "Bash(cargo *)",
        ]);
        assert_eq!(
            response,
            Ok(ConfigView {
                base_branch: "main".to_string(),
                plan: Some("openspec/changes/{task}".to_string()),
                planning_playbook: None,
                building_playbook: Some("rust-build".to_string()),
                verification_playbook: Some("rust-audit".to_string()),
                publishing_playbook: None,
                planning_checks: IndexMap::new(),
                building_checks: IndexMap::from([(
                    "tasks done".to_string(),
                    "scripts/tasks-done {task}".to_string()
                )]),
                verification_checks: IndexMap::new(),
                publishing_checks: IndexMap::new(),
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: Some("cargo clippy".to_string()),
                agent_command: "claude".to_string(),
                agent_model: None,
                agent_timeout_minutes: 60,
                agent_allowed_tools: allowed_tools.clone(),
                revise_playbook: None,
                revise_checks: IndexMap::new(),
                auto_merge: "never".to_string(),
                human_paths: vec![],
                human_checks: IndexMap::new(),
                bots: vec![],
                max_rounds: 3,
                poll_secs: 60,
                merge_method: None,
                phase_agents: every_phase(PhaseAgentView {
                    model: None,
                    effort: None,
                    timeout_minutes: 60,
                    allowed_tools,
                    tools: None,
                    mcp_servers: None,
                }),
            })
        );
    }

    #[test]
    fn it_should_show_each_phases_agent_settings() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::default().with_agent(PhaseAgentConfig {
                model: Some("sonnet".to_string()),
                effort: Some("medium".to_string()),
                timeout_minutes: Some(90),
                tools: Some(tools_of(&["Read", "Bash"])),
                mcp_servers: Some(vec![]),
                ..PhaseAgentConfig::default()
            }),
            agent: AgentConfig {
                model: Some("opus".to_string()),
                ..AgentConfig::default()
            },
            ..some_config()
        };
        config_repository(&dir, &config);

        let response = run(&client(&dir));

        let shared = PhaseAgentView {
            model: Some("opus".to_string()),
            effort: None,
            timeout_minutes: 60,
            allowed_tools: default_tools_with_cargo(),
            tools: None,
            mcp_servers: None,
        };
        assert_eq!(
            response,
            Ok(ConfigView {
                base_branch: "main".to_string(),
                plan: None,
                planning_playbook: None,
                building_playbook: None,
                verification_playbook: None,
                publishing_playbook: None,
                planning_checks: IndexMap::new(),
                building_checks: IndexMap::new(),
                verification_checks: IndexMap::new(),
                publishing_checks: IndexMap::new(),
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: Some("cargo clippy".to_string()),
                agent_command: "claude".to_string(),
                agent_model: Some("opus".to_string()),
                agent_timeout_minutes: 60,
                agent_allowed_tools: default_tools_with_cargo(),
                revise_playbook: None,
                revise_checks: IndexMap::new(),
                auto_merge: "never".to_string(),
                human_paths: vec![],
                human_checks: IndexMap::new(),
                bots: vec![],
                max_rounds: 3,
                poll_secs: 60,
                merge_method: None,
                phase_agents: IndexMap::from([
                    ("planning".to_string(), shared.clone()),
                    (
                        "building".to_string(),
                        PhaseAgentView {
                            model: Some("sonnet".to_string()),
                            effort: Some("medium".to_string()),
                            timeout_minutes: 90,
                            allowed_tools: default_tools_with_cargo(),
                            tools: Some(tools_of(&["Read", "Bash"])),
                            mcp_servers: Some(vec![]),
                        }
                    ),
                    ("verification".to_string(), shared.clone()),
                    ("publishing".to_string(), shared.clone()),
                    ("revise".to_string(), shared),
                ]),
            })
        );
    }

    #[test]
    fn it_should_read_a_phases_agent_table_from_the_config_file() {
        let dir = TestFactoryDir::new();
        write_config(
            &dir,
            "base_branch = \"main\"\n\n[agent]\nmcp_servers = [\"playwright\"]\n\n\
             [building.agent]\nmcp_servers = []\ntools = []\n",
        );

        let response = run(&client(&dir)).map(|config| {
            config
                .phase_agents
                .into_iter()
                .map(|(phase, agent)| (phase, agent.tools, agent.mcp_servers))
                .collect::<Vec<_>>()
        });

        let playwright = Some(tools_of(&["playwright"]));
        assert_eq!(
            response,
            Ok(vec![
                ("planning".to_string(), None, playwright.clone()),
                ("building".to_string(), Some(vec![]), Some(vec![])),
                ("verification".to_string(), None, playwright.clone()),
                ("publishing".to_string(), None, playwright.clone()),
                ("revise".to_string(), None, playwright),
            ])
        );
    }

    #[test]
    fn it_should_replace_the_allowed_tools_of_a_phase_that_declares_its_own() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::default().with_agent(PhaseAgentConfig {
                allowed_tools: Some(tools_of(&["Read", "Bash(npm *)"])),
                ..PhaseAgentConfig::default()
            }),
            commands: Commands {
                test: Some("cargo test".to_string()),
                ..Commands::default()
            },
            agent: AgentConfig {
                allowed_tools: tools_of(&["Read", "Edit"]),
                ..AgentConfig::default()
            },
            ..some_config()
        };
        config_repository(&dir, &config);

        let response = run(&client(&dir)).map(|config| {
            config
                .phase_agents
                .into_iter()
                .map(|(phase, agent)| (phase, agent.allowed_tools))
                .collect::<Vec<_>>()
        });

        let shared = tools_of(&["Read", "Edit", "Bash(cargo *)"]);
        assert_eq!(
            response,
            Ok(vec![
                ("planning".to_string(), shared.clone()),
                (
                    "building".to_string(),
                    tools_of(&["Read", "Bash(npm *)", "Bash(cargo *)"])
                ),
                ("verification".to_string(), shared.clone()),
                ("publishing".to_string(), shared.clone()),
                ("revise".to_string(), shared),
            ])
        );
    }

    #[test]
    fn it_should_ignore_a_command_under_a_phases_agent_table() {
        let dir = TestFactoryDir::new();
        write_config(
            &dir,
            "base_branch = \"main\"\n\n[building.agent]\ncommand = \"other\"\n",
        );

        let command = run(&client(&dir)).map(|config| config.agent_command);

        assert_eq!(command, Ok("claude".to_string()));
    }

    #[test]
    fn it_should_show_a_config_whose_agent_values_are_invalid() {
        let dir = TestFactoryDir::new();
        write_config(
            &dir,
            "base_branch = \"main\"\n\n[building.agent]\ntimeout_minutes = 0\n\
             mcp_servers = [\"nope\"]\n",
        );

        let building = run(&client(&dir)).map(|config| config.phase_agents["building"].clone());

        assert_eq!(
            building,
            Ok(PhaseAgentView {
                model: None,
                effort: None,
                timeout_minutes: 0,
                allowed_tools: tools_of(&[
                    "Read",
                    "Edit",
                    "Write",
                    "Glob",
                    "Grep",
                    "Bash(git *)",
                    "Bash(gh *)",
                    "Bash(factory *)",
                    "Bash(openspec *)",
                ]),
                tools: None,
                mcp_servers: Some(tools_of(&["nope"])),
            })
        );
    }

    #[test]
    fn it_should_show_the_review_and_merging_config() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            revise: PhaseConfig::with_playbook("revise")
                .with_check("ci green", "gh pr checks {task}"),
            review: ReviewConfig {
                auto_merge: AutoMerge::Low,
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                human_checks: IndexMap::from([(
                    "coverage".to_string(),
                    "scripts/coverage-kept".to_string(),
                )]),
                bots: vec!["renovate".to_string()],
                max_rounds: 5,
                poll_secs: 30,
            },
            merging: MergingConfig {
                method: Some(MergeMethod::Rebase),
            },
            ..some_config()
        };
        config_repository(&dir, &config);

        let response = run(&client(&dir)).map(|view| {
            (
                view.revise_playbook,
                view.revise_checks,
                view.auto_merge,
                view.human_paths,
                view.human_checks,
                view.bots,
                view.max_rounds,
                view.poll_secs,
                view.merge_method,
            )
        });

        assert_eq!(
            response,
            Ok((
                Some("revise".to_string()),
                IndexMap::from([("ci green".to_string(), "gh pr checks {task}".to_string())]),
                "low".to_string(),
                vec!["migrations/**".to_string()],
                IndexMap::from([("coverage".to_string(), "scripts/coverage-kept".to_string())]),
                vec!["renovate".to_string()],
                5,
                30,
                Some("rebase".to_string()),
            ))
        );
    }

    #[test]
    fn it_should_list_checks_in_the_order_they_are_written() {
        let dir = TestFactoryDir::new();
        std::fs::create_dir_all(dir.paths().home()).unwrap();
        std::fs::write(
            dir.paths().config_file(),
            "base_branch = \"main\"\n\n[building]\n\
             checks = { zeta = \"echo zeta\", alpha = \"echo alpha\" }\n",
        )
        .unwrap();

        let checks = run(&client(&dir)).map(|config| config.building_checks);

        assert_eq!(
            checks.map(|checks| checks.into_iter().collect::<Vec<_>>()),
            Ok(vec![
                ("zeta".to_string(), "echo zeta".to_string()),
                ("alpha".to_string(), "echo alpha".to_string()),
            ])
        );
    }

    #[test]
    fn it_should_allow_the_program_after_a_negation() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::default().with_check("no todos", "! grep -r TODO src"),
            ..only_read()
        };
        config_repository(&dir, &config);

        let tools = run(&client(&dir)).map(|config| config.agent_allowed_tools);

        assert_eq!(tools, Ok(tools_of(&["Read", "Bash(grep *)"])));
    }

    #[test]
    fn it_should_allow_the_program_after_variable_assignments() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::default().with_check("tests", "RUST_LOG=debug FOO=1 cargo test"),
            ..only_read()
        };
        config_repository(&dir, &config);

        let tools = run(&client(&dir)).map(|config| config.agent_allowed_tools);

        assert_eq!(tools, Ok(tools_of(&["Read", "Bash(cargo *)"])));
    }

    #[test]
    fn it_should_allow_the_program_after_a_quoted_variable_value() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            commands: Commands {
                lint: Some("RUSTFLAGS=\"-D warnings\" cargo clippy".to_string()),
                ..Commands::default()
            },
            ..only_read()
        };
        config_repository(&dir, &config);

        let tools = run(&client(&dir)).map(|config| config.agent_allowed_tools);

        assert_eq!(tools, Ok(tools_of(&["Read", "Bash(cargo *)"])));
    }

    #[test]
    fn it_should_allow_no_tool_for_a_command_without_a_program() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::default()
                .with_check("only a variable", "FOO=1")
                .with_check("only a negation", "!"),
            ..only_read()
        };
        config_repository(&dir, &config);

        let tools = run(&client(&dir)).map(|config| config.agent_allowed_tools);

        assert_eq!(tools, Ok(tools_of(&["Read"])));
    }

    #[test]
    fn it_should_refuse_a_worktrees_dir_in_another_users_home() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            worktrees_dir: Some("~bob/trees".to_string()),
            ..some_config()
        };
        config_repository(&dir, &config);

        let response = run(&client(&dir));

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Internal,
                "worktrees_dir `~bob/trees` is not supported: use an absolute path, `~`, a path \
                 starting with `~/`, or one relative to the repository"
            ))
        );
    }

    #[test]
    fn it_should_fail_to_show_the_configuration_if_not_initialised() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(&client(&dir)),
            Err(CliError::new(
                ErrorCode::NotInitialised,
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }

    #[test]
    fn it_should_show_the_project_home_config_over_a_committed_one() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        commit_config(&dir, "base_branch = \"trunk\"\n");

        let response = run(&client(&dir));

        assert_eq!(response, Ok(ConfigView::from(some_config())));
    }

    #[test]
    fn it_should_fail_as_not_initialised_with_only_a_committed_config() {
        let dir = TestFactoryDir::new();
        commit_config(&dir, "base_branch = \"trunk\"\n");

        assert_eq!(
            run(&client(&dir)),
            Err(CliError::new(
                ErrorCode::NotInitialised,
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }

    /// A config whose agent may only read, declaring no build commands, so
    /// the allowed tools in effect are those of the checks a test adds.
    fn only_read() -> FactoryConfig {
        FactoryConfig {
            commands: Commands::default(),
            agent: AgentConfig {
                allowed_tools: vec!["Read".to_string()],
                ..AgentConfig::default()
            },
            ..some_config()
        }
    }

    /// Writes `content` as the project's config file, as a human would.
    fn write_config(dir: &TestFactoryDir, content: &str) {
        std::fs::create_dir_all(dir.paths().home()).unwrap();
        std::fs::write(dir.paths().config_file(), content).unwrap();
    }

    fn tools_of(tools: &[&str]) -> Vec<String> {
        tools.iter().map(|tool| tool.to_string()).collect()
    }

    /// The same agent settings for each agent phase, in phase order.
    fn every_phase(settings: PhaseAgentView) -> IndexMap<String, PhaseAgentView> {
        [
            "planning",
            "building",
            "verification",
            "publishing",
            "revise",
        ]
        .map(|phase| (phase.to_string(), settings.clone()))
        .into_iter()
        .collect()
    }

    /// The default allowed tools, plus the program of `some_config`'s
    /// commands.
    fn default_tools_with_cargo() -> Vec<String> {
        tools_of(&[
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
        ])
    }
}
