use std::fmt::Display;
use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser;
use serde::Serialize;

use factory::application::cli::error::CliError;
use factory::application::cli::{
    Cli, Commands, add, advance, answer, approve, cancel, config, feedback, gate, history, init,
    list, plan, remove, report, status,
};
use factory::domain::services::config_finder::ConfigFinder;
use factory::domain::services::factory_initialiser::FactoryInitialiser;
use factory::domain::services::gate_checker::GateChecker;
use factory::domain::services::outcome_reporter::OutcomeReporter;
use factory::domain::services::plan_reviewer::PlanReviewer;
use factory::domain::services::question_answerer::QuestionAnswerer;
use factory::domain::services::task_advancer::TaskAdvancer;
use factory::domain::services::task_canceller::TaskCanceller;
use factory::domain::services::task_creator::TaskCreator;
use factory::domain::services::task_finder::TaskFinder;
use factory::domain::services::task_planner::TaskPlanner;
use factory::domain::services::task_remover::TaskRemover;
use factory::domain::task::task_slug::TaskSlug;
use factory::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use factory::infrastructure::repositories::git_worktree_repository::{
    GitWorktreeRepository, WorktreeRepository,
};
use factory::infrastructure::repositories::github_pull_request_repository::{
    GithubPullRequestRepository, PullRequestRepository,
};
use factory::infrastructure::repositories::openspec_change_repository::OpenspecChangeRepository;
use factory::infrastructure::repositories::shell_check_runner::ShellCheckRunner;
use factory::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use factory::infrastructure::shared::clock::{Clock, SystemClock};
use factory::infrastructure::shared::factory_paths::FactoryPaths;
use factory::infrastructure::shared::repository_root;
use factory::infrastructure::shared::task_lock::{TaskLockGuard, TaskLocks};

struct Services {
    initialiser: FactoryInitialiser,
    config_finder: ConfigFinder,
    creator: TaskCreator,
    finder: TaskFinder,
    planner: TaskPlanner,
    reviewer: PlanReviewer,
    reporter: OutcomeReporter,
    gate_checker: GateChecker,
    advancer: TaskAdvancer,
    answerer: QuestionAnswerer,
    canceller: TaskCanceller,
    remover: TaskRemover,
    locks: TaskLocks,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match execute(cli) {
        Ok(code) => code,
        Err(error) => {
            if json {
                println!("{}", serde_json::json!({ "error": error.message }));
            } else {
                eprintln!("error: {}", error.message);
            }
            ExitCode::FAILURE
        }
    }
}

fn execute(cli: Cli) -> Result<ExitCode, CliError> {
    let root = repository_root::find(&std::env::current_dir().map_err(anyhow::Error::from)?)?;
    let paths = locate(FactoryPaths::new(root))?;
    let services = wire(paths.clone());
    let json = cli.json;

    match cli.command {
        Commands::Init => show(json, &init::run(&services.initialiser, &paths)?),
        Commands::Config => show(json, &config::run(&services.config_finder)?),
        Commands::Add { description, slug } => {
            let _lock = services.locks.acquire_creation()?;
            show(json, &add::run(&services.creator, description, slug)?)
        }
        Commands::List { waiting } => show(json, &list::run(&services.finder, waiting)?),
        Commands::Status { task } => show(json, &status::run(&services.finder, &paths, task)?),
        Commands::History { task } => show(json, &history::run(&services.finder, task)?),
        Commands::Plan { task } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &plan::run(&services.planner, task)?)
        }
        Commands::Approve { task } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &approve::run(&services.reviewer, task)?)
        }
        Commands::Feedback { task, text } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &feedback::run(&services.reviewer, task, text)?)
        }
        Commands::Report {
            task,
            outcome,
            reason,
            advance,
        } => {
            let _lock = lock(&services.locks, &task)?;
            let reported = report::run(&services.reporter, task.clone(), outcome, reason)?;
            if advance && reported.needs_human.is_none() {
                show(json, &advance::run(&services.advancer, task)?)
            } else {
                show(json, &reported)
            }
        }
        Commands::Gate { task } => {
            let view = gate::run(&services.finder, &services.gate_checker, task)?;
            show(json, &view)?;
            Ok(if view.passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Commands::Advance { task } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &advance::run(&services.advancer, task)?)
        }
        Commands::Answer { task, text } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &answer::run(&services.answerer, task, text)?)
        }
        Commands::Cancel { task, force } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &cancel::run(&services.canceller, task, force)?)
        }
        Commands::Remove { task } => {
            let _lock = lock(&services.locks, &task)?;
            show(json, &remove::run(&services.remover, task)?)
        }
    }
}

fn wire(paths: FactoryPaths) -> Services {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let tasks: Arc<dyn TaskRepository> = Arc::new(FileTaskRepository::new(paths.clone()));
    let configs: Arc<dyn ConfigRepository> = Arc::new(TomlConfigRepository::new(paths.clone()));
    let worktrees: Arc<dyn WorktreeRepository> =
        Arc::new(GitWorktreeRepository::new(paths.clone()));
    let pull_requests: Arc<dyn PullRequestRepository> =
        Arc::new(GithubPullRequestRepository::new(paths.clone()));
    let gate_checker = GateChecker::new(
        configs.clone(),
        Arc::new(OpenspecChangeRepository::new(paths.clone())),
        pull_requests.clone(),
        worktrees.clone(),
        Arc::new(ShellCheckRunner::new(paths.clone())),
    );

    Services {
        initialiser: FactoryInitialiser::new(configs.clone(), paths.root()),
        config_finder: ConfigFinder::new(configs.clone()),
        creator: TaskCreator::new(tasks.clone(), configs.clone(), clock.clone()),
        finder: TaskFinder::new(tasks.clone()),
        planner: TaskPlanner::new(
            tasks.clone(),
            configs.clone(),
            worktrees.clone(),
            clock.clone(),
        ),
        reviewer: PlanReviewer::new(tasks.clone(), clock.clone()),
        reporter: OutcomeReporter::new(tasks.clone(), clock.clone()),
        advancer: TaskAdvancer::new(
            tasks.clone(),
            gate_checker.clone(),
            pull_requests.clone(),
            worktrees.clone(),
            clock.clone(),
        ),
        gate_checker,
        answerer: QuestionAnswerer::new(tasks.clone(), clock.clone()),
        canceller: TaskCanceller::new(tasks.clone(), configs, pull_requests, worktrees, clock),
        remover: TaskRemover::new(tasks),
        locks: TaskLocks::new(paths),
    }
}

/// Applies the worktrees directory the repository configured, if any.
fn locate(paths: FactoryPaths) -> Result<FactoryPaths, CliError> {
    let config = TomlConfigRepository::new(paths.clone()).find()?;
    Ok(match config.and_then(|config| config.worktrees_dir) {
        Some(configured) => paths.with_worktrees_dir(&configured),
        None => paths,
    })
}

/// Holds the task's lock while a command reads, changes and saves it.
fn lock(locks: &TaskLocks, task: &str) -> Result<TaskLockGuard, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(locks.acquire(&slug)?)
}

fn show<T: Serialize + Display>(json: bool, view: &T) -> Result<ExitCode, CliError> {
    if json {
        let rendered = serde_json::to_string_pretty(view).map_err(anyhow::Error::from)?;
        println!("{rendered}");
    } else {
        print!("{view}");
    }
    Ok(ExitCode::SUCCESS)
}
