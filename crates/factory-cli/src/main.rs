mod cli;

use std::fmt::Display;
use std::process::ExitCode;

use clap::Parser;
use serde::Serialize;

use cli::error::CliError;
use cli::run::TerminalObserver;
use cli::{
    Cli, Commands, FindingCommands, QuestionCommands, add, advance, answer, approve, cancel, close,
    config, decide, feedback, finding_add, finding_fixed, finding_list, gate, history, init,
    instructions, list, plan, question_add, question_list, remove, report, run, status,
};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::task_lock::TaskLockGuard;
use factory_core::wiring::Services;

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
    let services = Services::open(&std::env::current_dir().map_err(anyhow::Error::from)?)?;
    let json = cli.json;

    match cli.command {
        Commands::Init => show(json, &init::run(&services.initialiser, &services.paths)?),
        Commands::Config => show(json, &config::run(&services.config_finder)?),
        Commands::Add { description, slug } => {
            let _lock = services.lock_creation()?;
            show(json, &add::run(&services.creator, description, slug)?)
        }
        Commands::List { waiting } => show(json, &list::run(&services.finder, waiting)?),
        Commands::Status { task } => {
            let view = status::run(
                &services.finder,
                &services.config_finder,
                &services.playbook_finder,
                &services.finding_finder,
                services.locks(),
                &services.paths,
                task,
            )?;
            show(json, &view)
        }
        Commands::Instructions { task } => {
            show(json, &instructions::run(&services.instructions, task)?)
        }
        Commands::History { task } => show(json, &history::run(&services.finder, task)?),
        Commands::Plan { task, run } => {
            let view = locked(&services, &task, || {
                plan::run(&services.planner, task.clone())
            })?;
            show_or_run(json, &services, task, run, &view)
        }
        Commands::Approve { task, run } => {
            let view = locked(&services, &task, || {
                approve::run(&services.reviewer, task.clone())
            })?;
            show_or_run(json, &services, task, run, &view)
        }
        Commands::Feedback { task, text, run } => {
            let view = locked(&services, &task, || {
                feedback::run(&services.reviewer, task.clone(), text)
            })?;
            show_or_run(json, &services, task, run, &view)
        }
        Commands::Run { task } => show(json, &run::run(&services.runner, task, &TerminalObserver)?),
        Commands::Report {
            task,
            outcome,
            reason,
            advance,
        } => {
            let _lock = lock(&services, &task)?;
            let reported = report::run(&services.reporter, task.clone(), outcome, reason)?;
            if advance && reported.needs_human.is_none() {
                show_advance(json, &advance::run(&services.advancer, task)?)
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
            let _lock = lock(&services, &task)?;
            show_advance(json, &advance::run(&services.advancer, task)?)
        }
        Commands::Answer { task, answers, run } => {
            let view = locked(&services, &task, || {
                answer::run(&services.answerer, task.clone(), answers)
            })?;
            show_or_run(json, &services, task, run, &view)
        }
        Commands::Question { command } => match command {
            QuestionCommands::Add { task, question } => {
                let _lock = lock(&services, &task)?;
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
                let _lock = lock(&services, &task)?;
                let view = finding_add::run(&services.finding_recorder, task, finding)?;
                show(json, &view)
            }
            FindingCommands::Fixed { task, ids } => {
                let _lock = lock(&services, &task)?;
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
        Commands::Decide {
            task,
            decisions,
            run,
        } => {
            let view = locked(&services, &task, || {
                decide::run(&services.finding_decider, task.clone(), decisions)
            })?;
            show_or_run(json, &services, task, run, &view)
        }
        Commands::Close { task } => {
            let _lock = lock(&services, &task)?;
            show(json, &close::run(&services.closer, task)?)
        }
        Commands::Cancel { task, force } => {
            let _lock = lock(&services, &task)?;
            show(json, &cancel::run(&services.canceller, task, force)?)
        }
        Commands::Remove { task } => {
            let _lock = lock(&services, &task)?;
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

/// Does a human's move while holding the task's lock, and lets go of it
/// before anything else: the agents a `--run` starts take it themselves.
fn locked<T>(
    services: &Services,
    task: &str,
    action: impl FnOnce() -> Result<T, CliError>,
) -> Result<T, CliError> {
    let _lock = lock(services, task)?;
    action()
}

/// Shows what a human's move did, or with `--run` goes on with the agents'
/// phases and shows where the task stopped.
fn show_or_run<T: Serialize + Display>(
    json: bool,
    services: &Services,
    task: String,
    run: bool,
    view: &T,
) -> Result<ExitCode, CliError> {
    if run {
        show(json, &run::run(&services.runner, task, &TerminalObserver)?)
    } else {
        show(json, view)
    }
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
