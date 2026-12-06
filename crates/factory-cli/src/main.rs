mod cli;

use std::fmt::Display;
use std::process::ExitCode;

use clap::Parser;
use serde::Serialize;

use cli::client::Client;
use cli::error::CliError;
use cli::http_transport::HttpTransport;
use cli::server_address::ServerAddress;
use cli::{
    Cli, Commands, FindingCommands, QuestionCommands, SchedulerCommands, add, advance, answer,
    approve, build, cancel, close, comment, comments, config, edit, feedback, finding_add,
    finding_fixed, finding_list, gate, history, init, instructions, list, log, plan, projects,
    question_add, question_list, remove, report, route, run, scheduler, serve, status,
};
use factory_core::api::command::{CommentOutcomeInput, RiskInput};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::views::advance_view::AdvanceView;
use factory_core::views::scheduler_view::SchedulerView;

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
/// repository you are in.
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
    let client = Client::new(
        Box::new(HttpTransport::new(ServerAddress::find()?)),
        project,
    );

    match command {
        Commands::Serve { .. } => unreachable!("handled before a client is built"),
        Commands::Run { task: None, .. } => show_resumed(json, &client, &run::resume(&client)?),
        Commands::Run {
            task: Some(task),
            follow: true,
        } => show(json, &run::follow(&client, task, &mut std::io::stderr())?),
        Commands::Run {
            task: Some(task), ..
        } => show(json, &run::run(&client, task)?),
        Commands::Scheduler { command } => match command {
            SchedulerCommands::Status => show(json, &scheduler::status(&client)?),
            SchedulerCommands::Pause => show(json, &scheduler::pause(&client)?),
            SchedulerCommands::Resume => show_resumed(json, &client, &scheduler::resume(&client)?),
        },
        Commands::Projects => show(json, &projects::run(&client)?),
        Commands::List {
            archived: true,
            sort,
            offset,
            limit,
            ..
        } => show(json, &list::run_archived(&client, sort, offset, limit)?),
        Commands::List {
            all: true, waiting, ..
        } => show(json, &list::run_all(&client, waiting)?),
        Commands::Init { repository } => show(json, &init::run(&client, repository)?),
        Commands::Config => show(json, &config::run(&client)?),
        Commands::Add {
            description,
            slug,
            images,
        } => show(json, &add::run(&client, description, slug, images)?),
        Commands::Edit { task, description } => show(json, &edit::run(&client, task, description)?),
        Commands::List { waiting, .. } => show(json, &list::run(&client, waiting)?),
        Commands::Status { task } => show(json, &status::run(&client, task)?),
        Commands::Instructions { task } => show(json, &instructions::run(&client, task)?),
        Commands::History { task } => show(json, &history::run(&client, task)?),
        Commands::Log { task } => show(json, &log::run(&client, task)?),
        Commands::Plan { task } => show(json, &plan::run(&client, task)?),
        Commands::Build { task } => show(json, &build::run(&client, task)?),
        Commands::Feedback { task, text, images } => {
            show(json, &feedback::run(&client, task, text, images)?)
        }
        Commands::Report {
            task,
            outcome,
            reason,
            complexity,
            complexity_reason,
            deploy_steps,
            manual_rollback,
        } => {
            let risk = RiskInput {
                complexity,
                complexity_reason,
                deploy_steps,
                manual_rollback,
            };
            show(json, &report::run(&client, task, outcome, reason, risk)?)
        }
        Commands::Comment {
            task,
            comment_id,
            outcome,
            note,
            reply,
            finding,
            question,
        } => {
            let outcome = CommentOutcomeInput {
                outcome,
                note,
                reply,
                finding,
                question,
            };
            show(json, &comment::run(&client, task, comment_id, outcome)?)
        }
        Commands::Comments { task } => show(json, &comments::run(&client, task)?),
        Commands::Route {
            task,
            route,
            reason,
        } => show(json, &route::run(&client, task, route, reason)?),
        Commands::Approve { task } => show(json, &approve::run(&client, task)?),
        Commands::Gate { task } => {
            let view = gate::run(&client, task)?;
            print_view(json, &view)?;
            Ok(success_or_failure(view.passed))
        }
        Commands::Advance { task } => show_advance(json, &advance::run(&client, task)?),
        Commands::Answer {
            task,
            answers,
            images,
        } => show(json, &answer::run(&client, task, answers, images)?),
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

/// A task that stays where it was because its gate failed is a failure
/// for whoever asked to move it.
fn show_advance(json: bool, view: &AdvanceView) -> Result<ExitCode, CliError> {
    print_view(json, view)?;
    Ok(success_or_failure(view.moved))
}

/// Prints the scheduler a resume left, and says on stderr, but not in
/// JSON, why the project named is still paused if it is.
fn show_resumed(json: bool, client: &Client, view: &SchedulerView) -> Result<ExitCode, CliError> {
    if let Some(note) = scheduler::still_paused_note(client, view).filter(|_| !json) {
        eprintln!("{note}");
    }
    show(json, view)
}

/// Prints the view and succeeds: the exit code of every verb whose view
/// says nothing about failing.
fn show<T: Serialize + Display>(json: bool, view: &T) -> Result<ExitCode, CliError> {
    print_view(json, view)?;
    Ok(ExitCode::SUCCESS)
}

fn print_view<T: Serialize + Display>(json: bool, view: &T) -> Result<(), CliError> {
    if json {
        let rendered = serde_json::to_string_pretty(view).map_err(anyhow::Error::from)?;
        println!("{rendered}");
    } else {
        print!("{view}");
    }
    Ok(())
}

fn success_or_failure(succeeded: bool) -> ExitCode {
    if succeeded {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
