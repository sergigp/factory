use std::path::PathBuf;
use std::sync::Arc;

use super::playbook_finder::{PlaybookFinder, PlaybookFinderApi};
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::project::readiness::Readiness;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::infrastructure::repositories::claude_agent_runner::AgentRunner;
use crate::infrastructure::repositories::claude_mcp_server_repository::McpServerRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::path_program_finder::ProgramFinder;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

const GIT: &str = "git";

#[derive(Clone)]
pub struct ReadinessChecker {
    project: String,
    root: PathBuf,
    configs: Arc<dyn ConfigRepository>,
    playbooks: PlaybookFinder,
    agents: Arc<dyn AgentRunner>,
    pull_requests: Arc<dyn PullRequestRepository>,
    programs: Arc<dyn ProgramFinder>,
    mcp_servers: Arc<dyn McpServerRepository>,
}

impl ReadinessChecker {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        project: String,
        root: PathBuf,
        configs: Arc<dyn ConfigRepository>,
        playbooks: PlaybookFinder,
        agents: Arc<dyn AgentRunner>,
        pull_requests: Arc<dyn PullRequestRepository>,
        programs: Arc<dyn ProgramFinder>,
        mcp_servers: Arc<dyn McpServerRepository>,
    ) -> Self {
        Self {
            project,
            root,
            configs,
            playbooks,
            agents,
            pull_requests,
            programs,
            mcp_servers,
        }
    }
}

pub trait ReadinessCheckerApi: Send + Sync {
    /// What the project misses to run tasks, in this order: `git`, the
    /// agent's command, `gh`, the config values a run needs, the programs
    /// of the declared checks and commands, and the playbook of every agent
    /// phase. Fails if the project is not initialised.
    fn check(&self) -> Result<Readiness, TaskError>;
    /// Fails with `ProjectNotReady` unless `check` finds nothing missing.
    fn ensure_ready(&self) -> Result<(), TaskError>;
}

impl ReadinessCheckerApi for ReadinessChecker {
    fn check(&self) -> Result<Readiness, TaskError> {
        let config = self.find_config()?;
        let missing = [
            self.missing_git(),
            problem(self.agents.check()),
            problem(self.pull_requests.check()),
        ]
        .into_iter()
        .flatten()
        .chain(config.invalid_agent_values())
        .chain(self.missing_mcp_servers(&config))
        .chain(self.missing_programs(&config))
        .chain(self.missing_playbooks())
        .collect();
        Ok(Readiness::new(missing))
    }

    fn ensure_ready(&self) -> Result<(), TaskError> {
        let readiness = self.check()?;
        if readiness.is_ready() {
            return Ok(());
        }
        Err(TaskError::ProjectNotReady {
            project: self.project.clone(),
            missing: readiness.missing().join("; "),
        })
    }
}

impl ReadinessChecker {
    fn find_config(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }

    fn missing_git(&self) -> Option<String> {
        (!self.programs.finds(GIT, &self.root))
            .then(|| format!("`{GIT}` was not found in the factory server's PATH; install it"))
    }

    /// Each MCP server a table names that Claude Code does not define, in
    /// table order, or one item if its config cannot be read. Nothing is
    /// read when no table names a server.
    fn missing_mcp_servers(&self, config: &FactoryConfig) -> Vec<String> {
        let found: Result<Vec<String>, anyhow::Error> = config
            .declared_mcp_servers()
            .into_iter()
            .filter_map(|declared| match self.mcp_servers.find(&declared.name) {
                Ok(Some(_)) => None,
                Ok(None) => Some(Ok(missing_mcp_server(&declared.name, &declared.table))),
                Err(problem) => Some(Err(problem)),
            })
            .collect();
        found.unwrap_or_else(|problem| {
            vec![format!(
                "could not read Claude Code's MCP config: {problem:#}"
            )]
        })
    }

    /// Each program of a declared check or command that cannot be found,
    /// named after the first declaration that runs it.
    fn missing_programs(&self, config: &FactoryConfig) -> Vec<String> {
        let search_path = self.programs.search_path();
        config
            .declared_programs()
            .into_iter()
            .filter(|declared| !self.programs.finds(&declared.program, &self.root))
            .map(|declared| {
                format!(
                    "`{}`, run by {}, was not found in the factory server's PATH ({})",
                    declared.program, declared.used_by, search_path
                )
            })
            .collect()
    }

    /// What is wrong with the playbook of each agent phase, in phase order.
    fn missing_playbooks(&self) -> Vec<String> {
        Phase::ALL
            .into_iter()
            .filter(|phase| phase.has_playbook())
            .filter_map(|phase| self.playbooks.find(phase).err())
            .map(|problem| format!("{:#}", anyhow::Error::from(problem)))
            .collect()
    }
}

/// What to do about an MCP server Claude Code does not define. The run
/// says the same of a server it cannot find.
pub fn missing_mcp_server(name: &str, table: &str) -> String {
    format!(
        "MCP server `{name}` in `mcp_servers` under [{table}] is not in Claude Code's MCP \
         config; add it with `claude mcp add`, or remove it"
    )
}

/// What a check of the machine found wrong, if anything.
fn problem(checked: anyhow::Result<()>) -> Option<String> {
    checked.err().map(|problem| format!("{problem:#}"))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::api::error::ApiError;
    use crate::domain::agent::mcp_server::McpServer;
    use crate::domain::config::agent_config::AgentConfig;
    use crate::domain::config::phase_agent_config::PhaseAgentConfig;
    use crate::domain::config::phase_config::PhaseConfig;
    use crate::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
    use crate::infrastructure::repositories::claude_mcp_server_repository::FakeMcpServerRepository;
    use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use crate::infrastructure::repositories::path_program_finder::FakeProgramFinder;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{
        config_repository, playbooks_for_every_phase, readiness_checker, some_config,
        with_playbooks,
    };

    #[test]
    fn it_should_find_a_project_ready_when_nothing_is_missing() {
        let dir = TestFactoryDir::new();
        let checker = checker(
            &dir,
            &declared(),
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            FakeProgramFinder::all(),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![]))
        );
    }

    #[test]
    fn it_should_list_every_undeclared_playbook_in_phase_order() {
        let dir = TestFactoryDir::new();
        let checker = checker(
            &dir,
            &FactoryConfig::initial(dir.paths().root()),
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            FakeProgramFinder::all(),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "no playbook declared for planning; set `playbook` under [planning] in the config"
                    .to_string(),
                "no playbook declared for building; set `playbook` under [building] in the config"
                    .to_string(),
                "no playbook declared for verification; set `playbook` under [verification] in \
                 the config"
                    .to_string(),
                "no playbook declared for publishing; set `playbook` under [publishing] in the \
                 config"
                    .to_string(),
                "no playbook declared for revise; set `playbook` under [revise] in the config"
                    .to_string(),
            ]))
        );
    }

    #[test]
    fn it_should_list_what_is_missing_in_readiness_order() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            verification: PhaseConfig::with_playbook("go-audit"),
            agent: AgentConfig {
                timeout_minutes: 0,
                ..AgentConfig::default()
            },
            ..declared()
        };
        let checker = checker(
            &dir,
            &config,
            Arc::new(InMemoryAgentRunner::missing(
                "the agent's command `claude` was not found; install it, or set `command` under \
                 [agent] in the config",
            )),
            Arc::new(FakePullRequestRepository::unreachable(
                "`gh` is not logged in to GitHub; run `gh auth login`",
            )),
            FakeProgramFinder::without(&["git", "cargo"]),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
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
            ]))
        );
    }

    #[test]
    fn it_should_list_a_zero_timeout_of_each_agent_table_in_order() {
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
        let checker = checker(
            &dir,
            &config,
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::unreachable(
                "`gh` is not logged in to GitHub; run `gh auth login`",
            )),
            FakeProgramFinder::all(),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "`gh` is not logged in to GitHub; run `gh auth login`".to_string(),
                "`timeout_minutes` under [agent] must be at least 1".to_string(),
                "`timeout_minutes` under [building.agent] must be at least 1".to_string(),
            ]))
        );
    }

    #[test]
    fn it_should_list_each_mcp_server_claude_code_does_not_define() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["playwright".to_string(), "nope".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            ..declared()
        };
        let configs = config_repository(&dir, &config);
        let checker = ReadinessChecker::new(
            "repository".to_string(),
            dir.paths().root().to_path_buf(),
            configs.clone(),
            PlaybookFinder::new(configs, playbooks_for_every_phase(&dir)),
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(FakeProgramFinder::all()),
            Arc::new(FakeMcpServerRepository::with(vec![McpServer {
                name: "playwright".to_string(),
                definition: serde_json::json!({"command": "npx"}),
            }])),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "MCP server `nope` in `mcp_servers` under [building.agent] is not in Claude \
                 Code's MCP config; add it with `claude mcp add`, or remove it"
                    .to_string()
            ]))
        );
    }

    #[test]
    fn it_should_list_an_unreadable_mcp_config_once() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["docs".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            publishing: PhaseConfig::with_playbook("pr-with-evidence").with_agent(
                PhaseAgentConfig {
                    mcp_servers: Some(vec!["playwright".to_string()]),
                    ..PhaseAgentConfig::default()
                },
            ),
            ..declared()
        };
        let configs = config_repository(&dir, &config);
        let checker = ReadinessChecker::new(
            "repository".to_string(),
            dir.paths().root().to_path_buf(),
            configs.clone(),
            PlaybookFinder::new(configs, playbooks_for_every_phase(&dir)),
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(FakeProgramFinder::all()),
            Arc::new(FakeMcpServerRepository::unreadable(
                "/home/me/.claude.json is not JSON",
            )),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "could not read Claude Code's MCP config: /home/me/.claude.json is not JSON"
                    .to_string()
            ]))
        );
    }

    #[test]
    fn it_should_not_read_the_mcp_config_if_no_table_names_a_server() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec![]),
                ..PhaseAgentConfig::default()
            }),
            ..declared()
        };
        let configs = config_repository(&dir, &config);
        let checker = ReadinessChecker::new(
            "repository".to_string(),
            dir.paths().root().to_path_buf(),
            configs.clone(),
            PlaybookFinder::new(configs, playbooks_for_every_phase(&dir)),
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            Arc::new(FakeProgramFinder::all()),
            Arc::new(FakeMcpServerRepository::unreadable(
                "/home/me/.claude.json is not JSON",
            )),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![]))
        );
    }

    #[test]
    fn it_should_list_a_missing_set_playbook_with_its_expected_file() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::with_playbook("typescript/build"),
            ..declared()
        };
        let checker = checker(
            &dir,
            &config,
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            FakeProgramFinder::all(),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "playbook 'typescript/build' not found; create typescript/build.md in the \
                 playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                    .to_string()
            ]))
        );
    }

    #[test]
    fn it_should_list_an_invalid_playbook_name_with_the_rule() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            verification: PhaseConfig::with_playbook("a/b/c"),
            ..declared()
        };
        let checker = checker(
            &dir,
            &config,
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            FakeProgramFinder::all(),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "playbook name must be <name> or <set>/<name>, each part kebab-case, starting \
                 with a letter and at most 50 characters: 'a/b/c'"
                    .to_string()
            ]))
        );
    }

    #[test]
    fn it_should_name_the_check_that_needs_a_missing_program() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            planning: PhaseConfig::with_playbook("openspec-plan")
                .with_check("plan validates", "openspec validate {task} --strict"),
            ..declared()
        };
        let checker = checker(
            &dir,
            &config,
            Arc::new(InMemoryAgentRunner::with(vec![])),
            Arc::new(FakePullRequestRepository::empty()),
            FakeProgramFinder::without(&["openspec"]),
        );

        assert_eq!(
            checker.check().map_err(ApiError::from),
            Ok(Readiness::new(vec![
                "`openspec`, run by the planning check 'plan validates', was not found in the \
                 factory server's PATH (/usr/bin:/bin)"
                    .to_string()
            ]))
        );
    }

    /// The readiness of a project configured with `config`, whose playbooks
    /// directory has a playbook for every phase.
    fn checker(
        dir: &TestFactoryDir,
        config: &FactoryConfig,
        agents: Arc<InMemoryAgentRunner>,
        pull_requests: Arc<FakePullRequestRepository>,
        programs: FakeProgramFinder,
    ) -> ReadinessChecker {
        let configs = config_repository(dir, config);
        let playbooks = PlaybookFinder::new(configs.clone(), playbooks_for_every_phase(dir));
        readiness_checker(dir, configs, playbooks, agents, pull_requests, programs)
    }

    /// A project with a playbook declared for every phase an agent works in.
    fn declared() -> FactoryConfig {
        with_playbooks(some_config())
    }
}
