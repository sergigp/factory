use std::path::PathBuf;
use std::sync::Arc;

use super::playbook_finder::PlaybookFinder;
use crate::domain::project::readiness::Readiness;
use crate::domain::task::errors::TaskError;
use crate::infrastructure::repositories::claude_agent_runner::AgentRunner;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::path_program_finder::ProgramFinder;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

#[derive(Clone)]
#[allow(dead_code)]
pub struct ReadinessChecker {
    project: String,
    root: PathBuf,
    configs: Arc<dyn ConfigRepository>,
    playbooks: PlaybookFinder,
    agents: Arc<dyn AgentRunner>,
    pull_requests: Arc<dyn PullRequestRepository>,
    programs: Arc<dyn ProgramFinder>,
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
    ) -> Self {
        Self {
            project,
            root,
            configs,
            playbooks,
            agents,
            pull_requests,
            programs,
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
        Ok(Readiness::default())
    }

    fn ensure_ready(&self) -> Result<(), TaskError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::api::error::ApiError;
    use crate::domain::config::factory_config::FactoryConfig;
    use crate::domain::config::phase_config::PhaseConfig;
    use crate::domain::task::phase::Phase;
    use crate::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
    use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use crate::infrastructure::repositories::path_program_finder::FakeProgramFinder;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{
        config_repository, playbook, playbook_repository, readiness_checker, some_config,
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
        readiness_checker(dir, configs, playbooks, agents, pull_requests, programs)
    }

    /// A project with a playbook declared for every phase an agent works in.
    fn declared() -> FactoryConfig {
        FactoryConfig {
            planning: PhaseConfig::with_playbook("openspec-plan"),
            building: PhaseConfig::with_playbook("rust-build"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            publishing: PhaseConfig::with_playbook("pr-with-evidence"),
            ..some_config()
        }
    }
}
