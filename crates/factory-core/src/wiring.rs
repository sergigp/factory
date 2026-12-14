//! The composition root: builds every service on the real adapters, so the
//! command line and the desktop app share one wiring and one locking rule.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::api::error_message::refusal_message;
use crate::domain::project::project::Project;
use crate::domain::services::activity_finder::ActivityFinder;
use crate::domain::services::archive_finder::ArchiveFinder;
use crate::domain::services::attachment_finder::AttachmentFinder;
use crate::domain::services::branch_changes_finder::BranchChangesFinder;
use crate::domain::services::comment_finder::CommentFinder;
use crate::domain::services::comment_recorder::CommentRecorder;
use crate::domain::services::config_finder::ConfigFinder;
use crate::domain::services::factory_initialiser::FactoryInitialiser;
use crate::domain::services::finding_finder::FindingFinder;
use crate::domain::services::finding_fixer::FindingFixer;
use crate::domain::services::finding_recorder::FindingRecorder;
use crate::domain::services::gate_checker::GateChecker;
use crate::domain::services::outcome_reporter::OutcomeReporter;
use crate::domain::services::phase_instructions::PhaseInstructions;
use crate::domain::services::plan_finder::PlanFinder;
use crate::domain::services::plan_reviewer::PlanReviewer;
use crate::domain::services::playbook_finder::PlaybookFinder;
use crate::domain::services::project_finder::ProjectFinder;
use crate::domain::services::pull_request_watcher::PullRequestWatcher;
use crate::domain::services::question_finder::QuestionFinder;
use crate::domain::services::question_recorder::QuestionRecorder;
use crate::domain::services::readiness_checker::ReadinessChecker;
use crate::domain::services::route_decider::RouteDecider;
use crate::domain::services::route_setter::RouteSetter;
use crate::domain::services::session_log_finder::SessionLogFinder;
use crate::domain::services::session_log_follower::SessionLogFollower;
use crate::domain::services::task_advancer::TaskAdvancer;
use crate::domain::services::task_answerer::TaskAnswerer;
use crate::domain::services::task_approver::TaskApprover;
use crate::domain::services::task_attacher::TaskAttacher;
use crate::domain::services::task_canceller::TaskCanceller;
use crate::domain::services::task_closer::TaskCloser;
use crate::domain::services::task_creator::TaskCreator;
use crate::domain::services::task_detacher::TaskDetacher;
use crate::domain::services::task_editor::TaskEditor;
use crate::domain::services::task_finder::TaskFinder;
use crate::domain::services::task_lister::TaskLister;
use crate::domain::services::task_numberer::TaskNumberer;
use crate::domain::services::task_planner::TaskPlanner;
use crate::domain::services::task_remover::TaskRemover;
use crate::domain::services::task_runner::TaskRunner;
use crate::domain::services::task_status_finder::TaskStatusFinder;
use crate::domain::services::task_titler::TaskTitler;
use crate::domain::services::task_usage_recorder::TaskUsageRecorder;
use crate::domain::services::timeline_finder::TimelineFinder;
use crate::infrastructure::repositories::claude_agent_runner::{AgentRunner, ClaudeAgentRunner};
use crate::infrastructure::repositories::claude_app_agent::{AppAgent, ClaudeAppAgent};
use crate::infrastructure::repositories::claude_mcp_server_repository::{
    ClaudeMcpServerRepository, McpServerRepository,
};
use crate::infrastructure::repositories::claude_session_log_repository::{
    ClaudeSessionLogRepository, SessionLogRepository,
};
use crate::infrastructure::repositories::file_attachment_repository::{
    AttachmentRepository, FileAttachmentRepository,
};
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_finding_repository::{
    FileFindingRepository, FindingRepository,
};
use crate::infrastructure::repositories::file_green_gate_repository::{
    FileGreenGateRepository, GreenGateRepository,
};
use crate::infrastructure::repositories::file_plan_repository::{
    FilePlanRepository, PlanRepository,
};
use crate::infrastructure::repositories::file_playbook_repository::FilePlaybookRepository;
use crate::infrastructure::repositories::file_project_repository::FileProjectRepository;
use crate::infrastructure::repositories::file_question_repository::{
    FileQuestionRepository, QuestionRepository,
};
use crate::infrastructure::repositories::file_task_log_repository::{
    FileTaskLogRepository, TaskLogRepository,
};
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::git_committed_plan_repository::{
    CommittedPlanRepository, GitCommittedPlanRepository,
};
use crate::infrastructure::repositories::git_worktree_repository::{
    GitWorktreeRepository, WorktreeRepository,
};
use crate::infrastructure::repositories::github_pull_request_repository::{
    GhLoginCache, GithubPullRequestRepository, PullRequestRepository,
};
use crate::infrastructure::repositories::path_program_finder::{PathProgramFinder, ProgramFinder};
use crate::infrastructure::repositories::shell_check_runner::{CheckRunner, ShellCheckRunner};
use crate::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use crate::infrastructure::shared::agent_host::AgentHost;
use crate::infrastructure::shared::agent_supervisor::{AgentSupervisor, NoAgentSupervisor};
use crate::infrastructure::shared::clock::{Clock, SystemClock};
use crate::infrastructure::shared::factory_paths::{FactoryPaths, PLAYBOOKS_DIR, factory_home};
use crate::infrastructure::shared::heavy_slots::{HeavySlotRepository, HeavySlots};
use crate::infrastructure::shared::repository_root;
use crate::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};

/// How many heavy-work slots the pool has when nothing says.
pub const DEFAULT_HEAVY_SLOTS: usize = 1;

/// Everything a caller needs to act on one repository's tasks.
pub struct Services {
    pub paths: FactoryPaths,
    pub initialiser: FactoryInitialiser,
    pub config_finder: ConfigFinder,
    pub readiness: ReadinessChecker,
    pub creator: TaskCreator,
    pub finder: TaskFinder,
    pub lister: TaskLister,
    pub status_finder: TaskStatusFinder,
    pub archive: ArchiveFinder,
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
    pub timeline: TimelineFinder,
    pub activity: ActivityFinder,
    pub numberer: TaskNumberer,
    pub titler: TaskTitler,
    pub editor: TaskEditor,
    pub attacher: TaskAttacher,
    pub detacher: TaskDetacher,
    pub attachment_finder: AttachmentFinder,
    pub plan_finder: PlanFinder,
    pub log_finder: SessionLogFinder,
    pub log_follower: SessionLogFollower,
    pub watcher: PullRequestWatcher,
    pub comment_recorder: CommentRecorder,
    pub comment_finder: CommentFinder,
    pub route_setter: RouteSetter,
    pub approver: TaskApprover,
    pub usage_recorder: TaskUsageRecorder,
    pub heavy_slots: Arc<dyn HeavySlotRepository>,
}

impl Services {
    /// Opens the factory for the repository that contains `from`: its main
    /// checkout or any of its worktrees.
    pub fn open(wiring: &dyn Wiring, from: &Path) -> anyhow::Result<Self> {
        let root = wiring.repository_root(from)?;
        Self::wire(wiring, FactoryPaths::in_home(root, wiring.home()))
    }

    /// Opens the factory for a project by its record in the factory's home,
    /// from anywhere: no repository has to be at hand.
    pub fn open_project(wiring: &dyn Wiring, project: &Project) -> anyhow::Result<Self> {
        Self::wire(wiring, project_paths_in(&wiring.home(), project))
    }

    fn wire(wiring: &dyn Wiring, paths: FactoryPaths) -> anyhow::Result<Self> {
        let paths = locate(paths)?;
        let ports = wiring.ports(&paths);
        let slots = Arc::new(HeavySlots::new(
            paths.clone(),
            wiring.home(),
            wiring.heavy_slots(),
        ));
        Ok(Self::over(paths, ports, slots))
    }

    fn over(paths: FactoryPaths, ports: Ports, heavy_slots: Arc<dyn HeavySlotRepository>) -> Self {
        let Ports {
            clock,
            worktrees,
            pull_requests,
            checks,
            agents,
            playbooks,
            programs,
            app_agent,
            mcp_servers,
            supervisor,
            committed_plans,
        } = ports;
        let tasks: Arc<dyn TaskRepository> = Arc::new(FileTaskRepository::new(paths.clone()));
        let configs: Arc<dyn ConfigRepository> = Arc::new(TomlConfigRepository::new(paths.clone()));
        let findings: Arc<dyn FindingRepository> =
            Arc::new(FileFindingRepository::new(paths.clone()));
        let questions: Arc<dyn QuestionRepository> =
            Arc::new(FileQuestionRepository::new(paths.clone()));
        let task_log: Arc<dyn TaskLogRepository> =
            Arc::new(FileTaskLogRepository::new(paths.clone()));
        let attachments: Arc<dyn AttachmentRepository> =
            Arc::new(FileAttachmentRepository::new(paths.clone()));
        let comments: Arc<dyn CommentRepository> =
            Arc::new(FileCommentRepository::new(paths.clone()));
        let session_logs: Arc<dyn SessionLogRepository> =
            Arc::new(ClaudeSessionLogRepository::new(paths.clone()));
        let plans: Arc<dyn PlanRepository> =
            Arc::new(FilePlanRepository::new(configs.clone(), paths.clone()));
        let green_gates: Arc<dyn GreenGateRepository> =
            Arc::new(FileGreenGateRepository::new(paths.clone()));
        let gate_checker = GateChecker::new(
            configs.clone(),
            pull_requests.clone(),
            worktrees.clone(),
            checks.clone(),
            findings.clone(),
            questions.clone(),
            comments.clone(),
            green_gates.clone(),
            heavy_slots.clone(),
            clock.clone(),
        );
        let locks: Arc<dyn TaskLockRepository> = Arc::new(TaskLocks::new(paths.clone()));
        let decider = || {
            RouteDecider::new(
                configs.clone(),
                findings.clone(),
                comments.clone(),
                checks.clone(),
            )
        };
        let closer = || {
            TaskCloser::new(
                tasks.clone(),
                configs.clone(),
                pull_requests.clone(),
                worktrees.clone(),
                locks.clone(),
                clock.clone(),
            )
        };
        let timeline_finder = || {
            TimelineFinder::new(
                TaskFinder::new(tasks.clone()),
                task_log.clone(),
                session_logs.clone(),
            )
        };

        let playbook_finder = PlaybookFinder::new(
            configs.clone(),
            Arc::new(FilePlaybookRepository::new(playbooks)),
        );
        let readiness = ReadinessChecker::new(
            project_name(&paths),
            paths.root().to_path_buf(),
            configs.clone(),
            playbook_finder.clone(),
            agents.clone(),
            pull_requests.clone(),
            programs,
            mcp_servers.clone(),
        );
        let advancer = TaskAdvancer::new(
            tasks.clone(),
            gate_checker.clone(),
            pull_requests.clone(),
            task_log.clone(),
            locks.clone(),
            clock.clone(),
        );
        let numberer = || TaskNumberer::new(tasks.clone(), locks.clone());
        let creator = || {
            TaskCreator::new(
                tasks.clone(),
                configs.clone(),
                numberer(),
                locks.clone(),
                clock.clone(),
            )
        };
        let lister = || {
            TaskLister::new(
                tasks.clone(),
                questions.clone(),
                findings.clone(),
                plans.clone(),
                attachments.clone(),
                locks.clone(),
                clock.clone(),
            )
        };
        let watcher = || {
            PullRequestWatcher::new(
                tasks.clone(),
                configs.clone(),
                pull_requests.clone(),
                worktrees.clone(),
                comments.clone(),
                decider(),
                closer(),
                locks.clone(),
                clock.clone(),
            )
        };

        Self {
            watcher: watcher(),
            comment_recorder: CommentRecorder::new(
                tasks.clone(),
                comments.clone(),
                questions.clone(),
                findings.clone(),
                pull_requests.clone(),
                creator(),
                locks.clone(),
                clock.clone(),
            ),
            comment_finder: CommentFinder::new(tasks.clone(), comments.clone()),
            route_setter: RouteSetter::new(
                tasks.clone(),
                configs.clone(),
                pull_requests.clone(),
                decider(),
                locks.clone(),
                clock.clone(),
            ),
            approver: TaskApprover::new(tasks.clone(), pull_requests.clone(), locks.clone()),
            initialiser: FactoryInitialiser::new(configs.clone(), paths.root()),
            config_finder: ConfigFinder::new(configs.clone()),
            readiness: readiness.clone(),
            creator: creator(),
            editor: TaskEditor::new(tasks.clone(), locks.clone(), clock.clone()),
            finder: TaskFinder::new(tasks.clone()),
            lister: lister(),
            status_finder: TaskStatusFinder::new(
                lister(),
                playbook_finder.clone(),
                BranchChangesFinder::new(configs.clone(), worktrees.clone()),
                configs.clone(),
                findings.clone(),
                attachments.clone(),
                comments.clone(),
                green_gates.clone(),
                heavy_slots.clone(),
            ),
            archive: ArchiveFinder::new(tasks.clone(), clock.clone()),
            instructions: PhaseInstructions::new(
                TaskFinder::new(tasks.clone()),
                comments.clone(),
                green_gates.clone(),
            ),
            planner: TaskPlanner::new(
                tasks.clone(),
                configs.clone(),
                worktrees.clone(),
                readiness.clone(),
                locks.clone(),
                clock.clone(),
            ),
            reviewer: PlanReviewer::new(
                tasks.clone(),
                readiness.clone(),
                locks.clone(),
                clock.clone(),
            ),
            reporter: OutcomeReporter::new(
                tasks.clone(),
                questions.clone(),
                findings.clone(),
                locks.clone(),
                clock.clone(),
            ),
            advancer: advancer.clone(),
            runner: TaskRunner::new(
                tasks.clone(),
                configs.clone(),
                advancer,
                agents,
                mcp_servers,
                task_log.clone(),
                readiness.clone(),
                locks.clone(),
                Arc::new(paths.clone()),
                session_logs.clone(),
                clock.clone(),
                comments.clone(),
                watcher(),
                green_gates,
            ),
            gate_checker,
            answerer: TaskAnswerer::new(
                tasks.clone(),
                questions.clone(),
                findings.clone(),
                locks.clone(),
                clock.clone(),
            ),
            question_recorder: QuestionRecorder::new(
                tasks.clone(),
                questions.clone(),
                locks.clone(),
            ),
            question_finder: QuestionFinder::new(tasks.clone(), questions),
            finding_recorder: FindingRecorder::new(tasks.clone(), findings.clone(), locks.clone()),
            finding_finder: FindingFinder::new(tasks.clone(), findings.clone()),
            finding_fixer: FindingFixer::new(tasks.clone(), findings, locks.clone()),
            closer: closer(),
            canceller: TaskCanceller::new(
                tasks.clone(),
                configs.clone(),
                pull_requests,
                worktrees.clone(),
                supervisor.clone(),
                locks.clone(),
                clock,
                project_name(&paths),
                refusal_message,
            ),
            usage_recorder: TaskUsageRecorder::new(tasks.clone(), timeline_finder(), locks.clone()),
            activity: ActivityFinder::new(tasks.clone(), timeline_finder()),
            timeline: timeline_finder(),
            numberer: numberer(),
            titler: TaskTitler::new(tasks.clone(), app_agent, locks.clone()),
            attacher: TaskAttacher::new(tasks.clone(), attachments.clone(), locks.clone()),
            detacher: TaskDetacher::new(tasks.clone(), attachments.clone(), locks.clone()),
            attachment_finder: AttachmentFinder::new(tasks.clone(), attachments),
            plan_finder: PlanFinder::new(
                TaskFinder::new(tasks.clone()),
                plans.clone(),
                committed_plans,
            ),
            log_finder: SessionLogFinder::new(TaskFinder::new(tasks.clone()), session_logs.clone()),
            log_follower: SessionLogFollower::new(
                SessionLogFinder::new(TaskFinder::new(tasks.clone()), session_logs.clone()),
                supervisor,
                project_name(&paths),
            ),
            remover: TaskRemover::new(tasks, locks),
            paths,
            heavy_slots,
        }
    }
}

/// The adapters to what lies outside a project's own files: the time, git,
/// GitHub, the shell and the agents. The files themselves are always real.
#[derive(Clone)]
pub struct Ports {
    pub clock: Arc<dyn Clock>,
    pub worktrees: Arc<dyn WorktreeRepository>,
    pub pull_requests: Arc<dyn PullRequestRepository>,
    pub checks: Arc<dyn CheckRunner>,
    pub agents: Arc<dyn AgentRunner>,
    /// The folder of the playbooks every project shares.
    pub playbooks: PathBuf,
    pub programs: Arc<dyn ProgramFinder>,
    /// The agent the factory asks for itself, such as for a task's title.
    pub app_agent: Arc<dyn AppAgent>,
    /// The MCP servers Claude Code defines, for the phases that name some.
    pub mcp_servers: Arc<dyn McpServerRepository>,
    /// Whoever drives the agents on its own, such as a server's scheduler.
    pub supervisor: Arc<dyn AgentSupervisor>,
    /// A task's plan as committed in the main checkout.
    pub committed_plans: Arc<dyn CommittedPlanRepository>,
}

/// What the services are built on: where the factory keeps its files, how a
/// directory leads to its repository, and the adapters of a project.
pub trait Wiring: Send + Sync {
    /// Where every project keeps its files.
    fn home(&self) -> PathBuf;
    /// The main checkout of the repository that contains `from`.
    fn repository_root(&self, from: &Path) -> anyhow::Result<PathBuf>;
    fn ports(&self, paths: &FactoryPaths) -> Ports;
    /// How many heavy-work slots the machine's pool has.
    fn heavy_slots(&self) -> usize;
}

/// This machine: `~/.factory`, `git`, `gh`, the shell and the agent the
/// project configured, started on behalf of a host.
pub struct MachineWiring {
    agents: AgentHost,
    /// The `gh` login, checked once for every project.
    gh_login: GhLoginCache,
    heavy_slots: usize,
}

impl Default for MachineWiring {
    fn default() -> Self {
        Self::hosting(AgentHost::default())
    }
}

impl MachineWiring {
    /// This machine, with its agents started and stopped by `agents`.
    pub fn hosting(agents: AgentHost) -> Self {
        Self {
            agents,
            gh_login: GhLoginCache::default(),
            heavy_slots: DEFAULT_HEAVY_SLOTS,
        }
    }

    /// The same machine with a pool of `slots` heavy-work slots.
    pub fn with_heavy_slots(self, slots: usize) -> Self {
        Self {
            heavy_slots: slots,
            ..self
        }
    }
}

impl Wiring for MachineWiring {
    fn home(&self) -> PathBuf {
        factory_home()
    }

    fn repository_root(&self, from: &Path) -> anyhow::Result<PathBuf> {
        repository_root::find(from)
    }

    fn ports(&self, paths: &FactoryPaths) -> Ports {
        let agent = TomlConfigRepository::new(paths.clone())
            .find()
            .ok()
            .flatten()
            .filter(|config| config.ensure_project(paths.root(), paths.home()).is_ok())
            .map(|config| config.agent)
            .unwrap_or_default();
        Ports {
            clock: Arc::new(SystemClock),
            worktrees: Arc::new(GitWorktreeRepository::new(paths.clone())),
            pull_requests: Arc::new(
                GithubPullRequestRepository::new(paths.clone())
                    .with_login_cache(self.gh_login.clone()),
            ),
            checks: Arc::new(ShellCheckRunner::new(paths.clone())),
            app_agent: Arc::new(ClaudeAppAgent::new(agent.command.clone())),
            agents: Arc::new(ClaudeAgentRunner::new(agent.command).hosted_by(self.agents.clone())),
            playbooks: self.home().join(PLAYBOOKS_DIR),
            programs: Arc::new(PathProgramFinder),
            mcp_servers: Arc::new(ClaudeMcpServerRepository::on_this_machine(
                paths.root().to_path_buf(),
            )),
            supervisor: Arc::new(NoAgentSupervisor),
            committed_plans: Arc::new(GitCommittedPlanRepository::new(
                Arc::new(TomlConfigRepository::new(paths.clone())),
                paths.clone(),
            )),
        }
    }

    fn heavy_slots(&self) -> usize {
        self.heavy_slots
    }
}

/// Another wiring, whose agents a supervisor drives: its ports name that
/// supervisor.
pub struct SupervisedWiring {
    wiring: Arc<dyn Wiring>,
    supervisor: Arc<dyn AgentSupervisor>,
}

impl SupervisedWiring {
    pub fn new(wiring: Arc<dyn Wiring>, supervisor: Arc<dyn AgentSupervisor>) -> Self {
        Self { wiring, supervisor }
    }
}

impl Wiring for SupervisedWiring {
    fn home(&self) -> PathBuf {
        self.wiring.home()
    }

    fn repository_root(&self, from: &Path) -> anyhow::Result<PathBuf> {
        self.wiring.repository_root(from)
    }

    fn ports(&self, paths: &FactoryPaths) -> Ports {
        Ports {
            supervisor: self.supervisor.clone(),
            ..self.wiring.ports(paths)
        }
    }

    fn heavy_slots(&self) -> usize {
        self.wiring.heavy_slots()
    }
}

/// A factory in a temp directory: one repository at `root`, the factory's
/// home at `home`, and the adapters a test chose.
#[cfg(any(test, feature = "test-support"))]
pub struct TestWiring {
    home: PathBuf,
    root: PathBuf,
    ports: Ports,
}

#[cfg(any(test, feature = "test-support"))]
impl TestWiring {
    pub fn new(home: impl Into<PathBuf>, root: impl Into<PathBuf>, ports: Ports) -> Self {
        Self {
            home: home.into(),
            root: root.into(),
            ports,
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Wiring for TestWiring {
    fn home(&self) -> PathBuf {
        self.home.clone()
    }

    /// Only `root` and what is under it is a repository.
    fn repository_root(&self, from: &Path) -> anyhow::Result<PathBuf> {
        if !from.starts_with(&self.root) {
            anyhow::bail!("not inside a git repository: {}", from.display());
        }
        Ok(self.root.clone())
    }

    fn ports(&self, _paths: &FactoryPaths) -> Ports {
        self.ports.clone()
    }

    fn heavy_slots(&self) -> usize {
        DEFAULT_HEAVY_SLOTS
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Ports {
    /// Nothing outside the factory's files exists: no worktree, no pull
    /// request, no agent, every check passes and every program is found.
    pub fn fake(clock: Arc<dyn Clock>, playbooks: impl Into<PathBuf>) -> Self {
        use crate::infrastructure::repositories::claude_agent_runner::InMemoryAgentRunner;
        use crate::infrastructure::repositories::claude_app_agent::InMemoryAppAgent;
        use crate::infrastructure::repositories::claude_mcp_server_repository::FakeMcpServerRepository;
        use crate::infrastructure::repositories::git_committed_plan_repository::InMemoryCommittedPlanRepository;
        use crate::infrastructure::repositories::git_worktree_repository::InMemoryWorktreeRepository;
        use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
        use crate::infrastructure::repositories::path_program_finder::FakeProgramFinder;
        use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;

        Self {
            clock,
            worktrees: Arc::new(InMemoryWorktreeRepository::empty()),
            pull_requests: Arc::new(FakePullRequestRepository::empty()),
            checks: Arc::new(FakeCheckRunner::passing()),
            agents: Arc::new(InMemoryAgentRunner::with(vec![])),
            playbooks: playbooks.into(),
            programs: Arc::new(FakeProgramFinder::all()),
            app_agent: Arc::new(InMemoryAppAgent::failing("no title agent")),
            mcp_servers: Arc::new(FakeMcpServerRepository::empty()),
            supervisor: Arc::new(NoAgentSupervisor),
            committed_plans: Arc::new(InMemoryCommittedPlanRepository::empty()),
        }
    }
}

/// Finds the projects across repositories, which no single repository's
/// services can do.
pub fn project_finder() -> ProjectFinder {
    project_finder_in(&factory_home())
}

/// Finds the projects of the factory whose home is `home`.
pub fn project_finder_in(home: &Path) -> ProjectFinder {
    ProjectFinder::new(Arc::new(FileProjectRepository::new(home)))
}

/// Where a project keeps its files, without asking git: a board reads many
/// projects and must not depend on each repository being reachable.
pub fn project_paths(project: &Project) -> FactoryPaths {
    project_paths_in(&factory_home(), project)
}

/// Where a project keeps its files in the factory whose home is `home`.
pub fn project_paths_in(home: &Path, project: &Project) -> FactoryPaths {
    FactoryPaths::at(&project.repository, home.join(&project.name))
}

/// Reads one project's tasks.
pub fn task_finder(project: &Project) -> TaskFinder {
    TaskFinder::new(Arc::new(FileTaskRepository::new(project_paths(project))))
}

/// Reads one project's tasks with what a board shows next to each.
pub fn task_lister(paths: FactoryPaths, clock: Arc<dyn Clock>) -> TaskLister {
    TaskLister::new(
        Arc::new(FileTaskRepository::new(paths.clone())),
        Arc::new(FileQuestionRepository::new(paths.clone())),
        Arc::new(FileFindingRepository::new(paths.clone())),
        Arc::new(FilePlanRepository::new(
            Arc::new(TomlConfigRepository::new(paths.clone())),
            paths.clone(),
        )),
        Arc::new(FileAttachmentRepository::new(paths.clone())),
        Arc::new(TaskLocks::new(paths)),
        clock,
    )
}

/// The project's name: the name of its home.
pub(crate) fn project_name(paths: &FactoryPaths) -> String {
    paths
        .home()
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Applies the worktrees directory the project configured, if any. Fails
/// if the paths are no project's, or the configuration in its home is
/// another repository's.
fn locate(paths: FactoryPaths) -> anyhow::Result<FactoryPaths> {
    Project::ensure_home(paths.home())?;
    let config = TomlConfigRepository::new(paths.clone()).find()?;
    if let Some(config) = &config {
        config.ensure_belongs_to(paths.root(), paths.home())?;
    }
    Ok(match config.and_then(|config| config.worktrees_dir) {
        Some(configured) => paths.with_worktrees_dir(&configured)?,
        None => paths,
    })
}
