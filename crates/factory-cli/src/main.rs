mod cli;

use std::fmt::Display;
use std::process::ExitCode;

use clap::Parser;
use serde::Serialize;

use cli::client::Client;
use cli::error::CliError;
use cli::http_transport::HttpTransport;
use cli::run::TerminalObserver;
use cli::server_address::ServerAddress;
use cli::{
    Cli, Commands, FindingCommands, QuestionCommands, add, advance, answer, build, cancel, close,
    config, feedback, finding_add, finding_fixed, finding_list, gate, history, init, instructions,
    list, plan, projects, question_add, question_list, remove, report, run, serve, services,
    status,
};
use factory_core::api::Api;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::views::advance_view::AdvanceView;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match execute(cli) {
        Ok(code) => code,
        Err(error) => {
            if json {
                println!("{}", error.to_json());
            } else {
                eprintln!("error: {}", error.message);
            }
            ExitCode::FAILURE
        }
    }
}

/// `serve` starts the factory server. Every other verb is sent to it with
/// the project it is about: the one named with `--project`, or else the
/// repository you are in. `run` is the one verb that still drives the
/// services itself, in this process.
fn execute(cli: Cli) -> Result<ExitCode, CliError> {
    let json = cli.json;
    let command = match cli.command {
        Commands::Serve {
            listen,
            allow_all_interfaces,
        } => return serve::run(listen, allow_all_interfaces).map(|()| ExitCode::SUCCESS),
        command => command,
    };
    let project = ProjectSelector {
        directory: std::env::current_dir().map_err(anyhow::Error::from)?,
        project: cli.project,
    };
    let command = match command {
        Commands::Run { task } => return run_here(json, &project, task),
        command => command,
    };
    let client = Client::new(
        Box::new(HttpTransport::new(ServerAddress::find()?)),
        project,
    );

    match command {
        Commands::Serve { .. } | Commands::Run { .. } => {
            unreachable!("handled before a client is built")
        }
        Commands::Projects => show(json, &projects::run(&client)?),
        Commands::List { all: true, waiting } => show(json, &list::run_all(&client, waiting)?),
        Commands::Init { repository } => show(json, &init::run(&client, repository)?),
        Commands::Config => show(json, &config::run(&client)?),
        Commands::Add { description, slug } => show(json, &add::run(&client, description, slug)?),
        Commands::List { waiting, .. } => show(json, &list::run(&client, waiting)?),
        Commands::Status { task } => show(json, &status::run(&client, task)?),
        Commands::Instructions { task } => show(json, &instructions::run(&client, task)?),
        Commands::History { task } => show(json, &history::run(&client, task)?),
        Commands::Plan { task } => show(json, &plan::run(&client, task)?),
        Commands::Build { task } => show(json, &build::run(&client, task)?),
        Commands::Feedback { task, text } => show(json, &feedback::run(&client, task, text)?),
        Commands::Report {
            task,
            outcome,
            reason,
        } => show(json, &report::run(&client, task, outcome, reason)?),
        Commands::Gate { task } => {
            let view = gate::run(&client, task)?;
            show(json, &view)?;
            Ok(if view.passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Commands::Advance { task } => show_advance(json, &advance::run(&client, task)?),
        Commands::Answer { task, answers } => show(json, &answer::run(&client, task, answers)?),
        Commands::Question { command } => match command {
            QuestionCommands::Add { task, question } => {
                show(json, &question_add::run(&client, task, question)?)
            }
            QuestionCommands::List { task, open } => {
                show(json, &question_list::run(&client, task, open)?)
            }
        },
        Commands::Finding { command } => match command {
            FindingCommands::Add { task, finding } => {
                show(json, &finding_add::run(&client, task, finding)?)
            }
            FindingCommands::Fixed { task, ids } => {
                show(json, &finding_fixed::run(&client, task, ids)?)
            }
            FindingCommands::List { task, markdown } => {
                show(json, &finding_list::run(&client, task, markdown)?)
            }
        },
        Commands::Close { task } => show(json, &close::run(&client, task)?),
        Commands::Cancel { task, force } => show(json, &cancel::run(&client, task, force)?),
        Commands::Remove { task } => show(json, &remove::run(&client, task)?),
    }
}

/// Drives the agents in this process, on the factory of this machine: no
/// server is asked, so where the server is does not matter here.
fn run_here(
    json: bool,
    project: &ProjectSelector,
    task: Option<String>,
) -> Result<ExitCode, CliError> {
    let services = services::open(&Api::new(), project)?;
    match task {
        Some(task) => show(
            json,
            &run::run(&services.runner, &services.lister, task, &TerminalObserver)?,
        ),
        None => show(
            json,
            &run::run_waiting(&services.runner, &services.lister, &TerminalObserver)?,
        ),
    }
}

/// A task that stays where it was because its gate failed is a failure
/// for whoever asked to move it.
fn show_advance(json: bool, view: &AdvanceView) -> Result<ExitCode, CliError> {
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
