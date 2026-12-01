mod cli;

use std::fmt::Display;
use std::process::ExitCode;

use clap::Parser;
use serde::Serialize;

use cli::error::CliError;
use cli::run::TerminalObserver;
use cli::{
    Cli, Commands, FindingCommands, QuestionCommands, add, advance, answer, build, cancel, close,
    config, feedback, finding_add, finding_fixed, finding_list, gate, history, init, instructions,
    list, plan, projects, question_add, question_list, remove, report, run, services, status,
};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::task_lock::TaskLockGuard;
use factory_core::wiring::{self, Services};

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

/// The commands that read every project need no repository; `init` always
/// sets up the one you are in; every other command acts on one project.
fn execute(cli: Cli) -> Result<ExitCode, CliError> {
    let json = cli.json;
    let cwd = std::env::current_dir().map_err(anyhow::Error::from)?;
    let projects = wiring::project_finder();

    match cli.command {
        Commands::Projects => show(json, &projects::run(&projects)?),
        Commands::List { all: true, waiting } => {
            let view = list::run_all(
                &projects,
                wiring::task_lister,
                cli.project.as_deref(),
                waiting,
            )?;
            show(json, &view)
        }
        Commands::Init => {
            let services = services::open_repository(&cwd)?;
            show(json, &init::run(&services.initialiser, &services.paths)?)
        }
        command => {
            let services = services::open(&projects, cli.project.as_deref(), &cwd)?;
            execute_in_project(json, command, &services)
        }
    }
}

fn execute_in_project(
    json: bool,
    command: Commands,
    services: &Services,
) -> Result<ExitCode, CliError> {
    match command {
        Commands::Projects | Commands::Init | Commands::List { all: true, .. } => {
            unreachable!("handled before a project is opened")
        }
        Commands::Config => show(json, &config::run(&services.config_finder)?),
        Commands::Add { description, slug } => {
            let _lock = services.lock_creation()?;
            show(
                json,
                &add::run(&services.creator, &services.lister, description, slug)?,
            )
        }
        Commands::List { waiting, .. } => show(json, &list::run(&services.lister, waiting)?),
        Commands::Status { task } => {
            let view = status::run(
                &services.lister,
                &services.config_finder,
                &services.playbook_finder,
                &services.finding_finder,
                &services.paths,
                task,
            )?;
            show(json, &view)
        }
        Commands::Instructions { task } => {
            show(json, &instructions::run(&services.instructions, task)?)
        }
        Commands::History { task } => show(json, &history::run(&services.finder, task)?),
        Commands::Plan { task } => {
            let _lock = lock(services, &task)?;
            show(json, &plan::run(&services.planner, &services.lister, task)?)
        }
        Commands::Build { task } => {
            let _lock = lock(services, &task)?;
            show(
                json,
                &build::run(&services.reviewer, &services.lister, task)?,
            )
        }
        Commands::Feedback { task, text } => {
            let _lock = lock(services, &task)?;
            show(
                json,
                &feedback::run(&services.reviewer, &services.lister, task, text)?,
            )
        }
        Commands::Run { task: Some(task) } => show(
            json,
            &run::run(&services.runner, &services.lister, task, &TerminalObserver)?,
        ),
        Commands::Run { task: None } => show(
            json,
            &run::run_waiting(&services.runner, &services.lister, &TerminalObserver)?,
        ),
        Commands::Report {
            task,
            outcome,
            reason,
        } => {
            let _lock = lock(services, &task)?;
            show(
                json,
                &report::run(&services.reporter, &services.lister, task, outcome, reason)?,
            )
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
            let _lock = lock(services, &task)?;
            show_advance(json, &advance::run(&services.advancer, task)?)
        }
        Commands::Answer { task, answers } => {
            let _lock = lock(services, &task)?;
            show(
                json,
                &answer::run(&services.answerer, &services.lister, task, answers)?,
            )
        }
        Commands::Question { command } => match command {
            QuestionCommands::Add { task, question } => {
                let _lock = lock(services, &task)?;
                let view = question_add::run(&services.question_recorder, task, question)?;
                show(json, &view)
            }
            QuestionCommands::List { task, open } => show(
                json,
                &question_list::run(&services.question_finder, task, open)?,
            ),
        },
        Commands::Finding { command } => match command {
            FindingCommands::Add { task, finding } => {
                let _lock = lock(services, &task)?;
                let view = finding_add::run(&services.finding_recorder, task, finding)?;
                show(json, &view)
            }
            FindingCommands::Fixed { task, ids } => {
                let _lock = lock(services, &task)?;
                show(
                    json,
                    &finding_fixed::run(&services.finding_fixer, task, ids)?,
                )
            }
            FindingCommands::List { task, markdown } => show(
                json,
                &finding_list::run(&services.finding_finder, task, markdown)?,
            ),
        },
        Commands::Close { task } => {
            let _lock = lock(services, &task)?;
            show(json, &close::run(&services.closer, &services.lister, task)?)
        }
        Commands::Cancel { task, force } => {
            let _lock = lock(services, &task)?;
            show(
                json,
                &cancel::run(&services.canceller, &services.lister, task, force)?,
            )
        }
        Commands::Remove { task } => {
            let _lock = lock(services, &task)?;
            let view = remove::run(&services.remover, task.clone())?;
            services.forget_lock(&TaskSlug::new(task)?)?;
            show(json, &view)
        }
    }
}

/// Holds the task's lock while a command reads, changes and saves it.
fn lock(services: &Services, task: &str) -> Result<TaskLockGuard, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(services.lock(&slug)?)
}

/// A task that stays where it was because its gate failed is a failure
/// for whoever asked to move it.
fn show_advance(json: bool, view: &advance::AdvanceView) -> Result<ExitCode, CliError> {
    show(json, view)?;
    Ok(if view.moved {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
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
