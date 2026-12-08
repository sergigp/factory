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
