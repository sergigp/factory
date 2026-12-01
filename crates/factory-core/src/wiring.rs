//! The composition root: builds every service on the real adapters, so the
//! command line and the desktop app share one wiring and one locking rule.

use std::path::Path;
use std::sync::Arc;

use crate::domain::project::project::Project;
use crate::domain::services::config_finder::ConfigFinder;
use crate::domain::services::factory_initialiser::FactoryInitialiser;
use crate::domain::services::finding_finder::FindingFinder;
use crate::domain::services::finding_fixer::FindingFixer;
use crate::domain::services::finding_recorder::FindingRecorder;
use crate::domain::services::gate_checker::GateChecker;
use crate::domain::services::outcome_reporter::OutcomeReporter;
use crate::domain::services::phase_instructions::PhaseInstructions;
use crate::domain::services::plan_reviewer::PlanReviewer;
use crate::domain::services::playbook_finder::PlaybookFinder;
use crate::domain::services::project_finder::ProjectFinder;
use crate::domain::services::question_finder::QuestionFinder;
use crate::domain::services::question_recorder::QuestionRecorder;
use crate::domain::services::task_advancer::TaskAdvancer;
use crate::domain::services::task_answerer::TaskAnswerer;
use crate::domain::services::task_canceller::TaskCanceller;
use crate::domain::services::task_closer::TaskCloser;
use crate::domain::services::task_creator::TaskCreator;
use crate::domain::services::task_finder::TaskFinder;
use crate::domain::services::task_lister::TaskLister;
use crate::domain::services::task_planner::TaskPlanner;
use crate::domain::services::task_remover::TaskRemover;
use crate::domain::services::task_runner::TaskRunner;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::claude_agent_runner::ClaudeAgentRunner;
use crate::infrastructure::repositories::file_finding_repository::{
    FileFindingRepository, FindingRepository,
};
use crate::infrastructure::repositories::file_playbook_repository::FilePlaybookRepository;
use crate::infrastructure::repositories::file_project_repository::FileProjectRepository;
use crate::infrastructure::repositories::file_question_repository::{
    FileQuestionRepository, QuestionRepository,
};
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::git_worktree_repository::{
    GitWorktreeRepository, WorktreeRepository,
};
use crate::infrastructure::repositories::github_pull_request_repository::{
    GithubPullRequestRepository, PullRequestRepository,
};
use crate::infrastructure::repositories::shell_check_runner::ShellCheckRunner;
use crate::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use crate::infrastructure::shared::clock::{Clock, SystemClock};
use crate::infrastructure::shared::factory_paths::{FactoryPaths, factory_home};
use crate::infrastructure::shared::repository_root;
use crate::infrastructure::shared::task_lock::{TaskLockGuard, TaskLocks};

/// The one library of playbooks, shared by every project, in the factory's
/// home.
const PLAYBOOKS_DIR: &str = "playbooks";

/// Everything a caller needs to act on one repository's tasks.
pub struct Services {
    pub paths: FactoryPaths,
    pub initialiser: FactoryInitialiser,
    pub config_finder: ConfigFinder,
    pub playbook_finder: PlaybookFinder,
    pub creator: TaskCreator,
    pub finder: TaskFinder,
    pub lister: TaskLister,
    pub instructions: PhaseInstructions,
    pub planner: TaskPlanner,
    pub reviewer: PlanReviewer,
    pub reporter: OutcomeReporter,
    pub gate_checker: GateChecker,
    pub advancer: TaskAdvancer,
    pub runner: TaskRunner,
    pub answerer: TaskAnswerer,
    pub question_recorder: QuestionRecorder,
    pub question_finder: QuestionFinder,
    pub canceller: TaskCanceller,
    pub closer: TaskCloser,
    pub remover: TaskRemover,
    pub finding_recorder: FindingRecorder,
    pub finding_finder: FindingFinder,
    pub finding_fixer: FindingFixer,
    locks: TaskLocks,
}

impl Services {
    /// Opens the factory for the repository that contains `from`: its main
    /// checkout or any of its worktrees.
    pub fn open(from: &Path) -> anyhow::Result<Self> {
        let root = repository_root::find(from)?;
        Ok(Self::wire(locate(FactoryPaths::new(root))?))
    }

    /// Opens the factory for a project by its record in the factory's home,
    /// from anywhere: no repository has to be at hand.
    pub fn open_project(project: &Project) -> anyhow::Result<Self> {
        Ok(Self::wire(locate(project_paths(project))?))
    }

    /// Holds the task's lock while a caller reads, changes and saves it.
    /// Every command that changes a task takes it first.
    pub fn lock(&self, slug: &TaskSlug) -> anyhow::Result<TaskLockGuard> {
        self.locks.acquire(slug)
    }

    /// Forgets the lock of a task whose record was removed.
    pub fn forget_lock(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        self.locks.forget(slug)
    }

    /// Serialises task creation, where the slug may not exist yet.
    pub fn lock_creation(&self) -> anyhow::Result<TaskLockGuard> {
        self.locks.acquire_creation()
    }

    fn wire(paths: FactoryPaths) -> Self {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let tasks: Arc<dyn TaskRepository> = Arc::new(FileTaskRepository::new(paths.clone()));
        let configs: Arc<dyn ConfigRepository> = Arc::new(TomlConfigRepository::new(paths.clone()));
        let findings: Arc<dyn FindingRepository> =
            Arc::new(FileFindingRepository::new(paths.clone()));
        let questions: Arc<dyn QuestionRepository> =
            Arc::new(FileQuestionRepository::new(paths.clone()));
        let worktrees: Arc<dyn WorktreeRepository> =
            Arc::new(GitWorktreeRepository::new(paths.clone()));
        let pull_requests: Arc<dyn PullRequestRepository> =
            Arc::new(GithubPullRequestRepository::new(paths.clone()));
        let gate_checker = GateChecker::new(
            configs.clone(),
            pull_requests.clone(),
            worktrees.clone(),
            Arc::new(ShellCheckRunner::new(paths.clone())),
            findings.clone(),
            questions.clone(),
        );

        let playbook_finder = PlaybookFinder::new(
            configs.clone(),
            Arc::new(FilePlaybookRepository::new(
                factory_home().join(PLAYBOOKS_DIR),
            )),
        );
        let advancer = TaskAdvancer::new(
            tasks.clone(),
            gate_checker.clone(),
            pull_requests.clone(),
            clock.clone(),
        );
        let agent = configs
            .find()
            .ok()
            .flatten()
            .map(|config| config.agent)
            .unwrap_or_default();
        let locks = TaskLocks::new(paths.clone());

        Self {
            initialiser: FactoryInitialiser::new(configs.clone(), paths.root()),
            config_finder: ConfigFinder::new(configs.clone()),
            playbook_finder: playbook_finder.clone(),
            creator: TaskCreator::new(tasks.clone(), configs.clone(), clock.clone()),
            finder: TaskFinder::new(tasks.clone()),
            lister: TaskLister::new(
                tasks.clone(),
                questions.clone(),
                findings.clone(),
                locks.clone(),
            ),
            instructions: PhaseInstructions::new(TaskFinder::new(tasks.clone())),
            planner: TaskPlanner::new(
                tasks.clone(),
                configs.clone(),
                worktrees.clone(),
                clock.clone(),
            ),
            reviewer: PlanReviewer::new(tasks.clone(), clock.clone()),
            reporter: OutcomeReporter::new(tasks.clone(), clock.clone()),
            advancer: advancer.clone(),
            runner: TaskRunner::new(
                tasks.clone(),
                configs.clone(),
                playbook_finder,
                advancer,
                Arc::new(ClaudeAgentRunner::new(agent.command, agent.model)),
                pull_requests.clone(),
                locks.clone(),
                paths.clone(),
                clock.clone(),
            ),
            gate_checker,
            answerer: TaskAnswerer::new(
                tasks.clone(),
                questions.clone(),
                findings.clone(),
                clock.clone(),
            ),
            question_recorder: QuestionRecorder::new(tasks.clone(), questions.clone()),
            question_finder: QuestionFinder::new(tasks.clone(), questions),
            finding_recorder: FindingRecorder::new(tasks.clone(), findings.clone()),
            finding_finder: FindingFinder::new(tasks.clone(), findings.clone()),
            finding_fixer: FindingFixer::new(tasks.clone(), findings),
            closer: TaskCloser::new(
                tasks.clone(),
                pull_requests.clone(),
                worktrees.clone(),
                clock.clone(),
            ),
            canceller: TaskCanceller::new(tasks.clone(), configs, pull_requests, worktrees, clock),
            remover: TaskRemover::new(tasks),
            locks,
            paths,
        }
    }
}

/// Finds the projects across repositories, which no single repository's
/// services can do.
pub fn project_finder() -> ProjectFinder {
    ProjectFinder::new(Arc::new(FileProjectRepository::new(factory_home())))
}

/// Where a project keeps its files, without asking git: a board reads many
/// projects and must not depend on each repository being reachable.
pub fn project_paths(project: &Project) -> FactoryPaths {
    FactoryPaths::at(&project.repository, factory_home().join(&project.name))
}

/// Reads one project's tasks.
pub fn task_finder(project: &Project) -> TaskFinder {
    TaskFinder::new(Arc::new(FileTaskRepository::new(project_paths(project))))
}

/// Reads one project's tasks with what a board shows next to each.
pub fn task_lister(project: &Project) -> TaskLister {
    let paths = project_paths(project);
    TaskLister::new(
        Arc::new(FileTaskRepository::new(paths.clone())),
        Arc::new(FileQuestionRepository::new(paths.clone())),
        Arc::new(FileFindingRepository::new(paths.clone())),
        TaskLocks::new(paths),
    )
}

/// Applies the worktrees directory the project configured, if any.
fn locate(paths: FactoryPaths) -> anyhow::Result<FactoryPaths> {
    let config = TomlConfigRepository::new(paths.clone()).find()?;
    Ok(match config.and_then(|config| config.worktrees_dir) {
        Some(configured) => paths.with_worktrees_dir(&configured),
        None => paths,
    })
}
