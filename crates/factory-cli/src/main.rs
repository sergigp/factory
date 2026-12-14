mod cli;

use std::fmt::Display;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use serde::Serialize;

use cli::client::Client;
use cli::console::Console;
use cli::error::CliError;
use cli::fzf_picker::Choice;
use cli::heavy;
use cli::http_transport::HttpTransport;
use cli::outcome_line::{name_of, outcome_line};
use cli::server_address::ServerAddress;
use cli::show::Doc;
use cli::status::StatusDetail;
use cli::task_ref::{Picked, pick_or_resolve, slug_of};
use cli::{
    Cli, Commands, FindingCommands, QuestionCommands, SchedulerCommands, add, advance, answer,
    approve, attach, build, cancel, close, comment, comments, config, edit, feedback, finding_add,
    finding_fixed, finding_list, gate, history, init, instructions, list, log, plan, projects,
    question_add, question_list, remove, report, route, run, scheduler, serve, show as show_doc,
    status,
};
use factory_core::api::command::{CommentOutcomeInput, RiskInput};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::views::advance_view::AdvanceView;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::TaskView;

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
        Commands::Heavy { task, command } => {
            return heavy::on_this_machine(task, &command, cli.project).map(ExitCode::from);
        }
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

    let console = Console::of_terminal(json);
    // A task argument: its number or slug, or the one picked with fzf.
    // None when the human cancelled the pick.
    let task_of = |given: Option<String>| -> Result<Option<String>, CliError> {
        match pick_or_resolve(&client, &console, given)? {
            Picked::Chosen(slug) => Ok(Some(slug)),
            Picked::Cancelled => Ok(None),
            Picked::NoPicker => Cli::command()
                .error(
                    clap::error::ErrorKind::MissingRequiredArgument,
                    "the following required argument was not provided: <TASK>",
                )
                .exit(),
        }
    };
    // A task argument that is always given: a number or a slug.
    let given = |task: String| slug_of(&client, &task);

    // The task of a verb that takes one, else the end of the verb: the
    // human cancelled.
    macro_rules! picked {
        ($task:expr) => {
            match task_of($task)? {
                Some(task) => task,
                None => return Ok(cancelled()),
            }
        };
    }

    match command {
        Commands::Serve { .. } | Commands::Heavy { .. } => {
            unreachable!("handled before a client is built")
        }
        Commands::Run { task: None, .. } => show_resumed(json, &client, &run::resume(&client)?),
        Commands::Run {
            task: Some(task),
            follow: true,
        } => show(
            json,
            &run::follow(&client, given(task)?, &mut std::io::stderr())?,
        ),
        Commands::Run {
            task: Some(task), ..
        } => terse(
            json,
            "agent started",
            &run::run(&client, given(task)?)?,
            &console,
        ),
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
        Commands::Init { repository } => show(json, &init::run(&client, repository)?),
        Commands::Config => show(json, &config::run(&client)?),
        Commands::Add {
            description,
            slug,
            auto_build,
            images,
        } => terse(
            json,
            "added",
            &add::run(&client, description, slug, images, auto_build)?,
            &console,
        ),
        Commands::Edit { task, description } => terse(
            json,
            "description edited",
            &edit::run(&client, given(task)?, description)?,
            &console,
        ),
        Commands::List { waiting, all, .. } => {
            let tasks = list::run(&client, waiting, all)?;
            if json {
                print_view(json, &tasks)?;
            } else {
                print!("{}", list::rows(&tasks, &console));
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Status {
            task,
            full,
            cost,
            all,
        } => {
            let task = picked!(task);
            if json {
                return show(json, &status::run(&client, task)?);
            }
            let detail = StatusDetail {
                full: full || all,
                cost: cost || all,
            };
            print!(
                "{}",
                status::text(&status::report(&client, task)?, detail, &console)
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::Show { task, doc } => {
            let task = picked!(task);
            let doc = match doc {
                Some(name) => Doc::parse(&name)?,
                None => {
                    let Some(picker) = &console.picker else {
                        Cli::command()
                            .error(
                                clap::error::ErrorKind::MissingRequiredArgument,
                                "the following required argument was not provided: [DOC]",
                            )
                            .exit()
                    };
                    let choices: Vec<Choice> = show_doc::available(&client, &task)?
                        .iter()
                        .map(|doc| Choice {
                            key: doc.name().to_string(),
                            label: doc.name().to_string(),
                        })
                        .collect();
                    match picker.pick("", &choices)? {
                        Some(name) => Doc::parse(&name)?,
                        None => return Ok(cancelled()),
                    }
                }
            };
            show(json, &show_doc::run(&client, task, doc)?)
        }
        Commands::Attach { task } => {
            let task = picked!(task);
            attach::run(&client, &console, task, json, &mut std::io::stdout())?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Instructions { task } => show(json, &instructions::run(&client, given(task)?)?),
        Commands::History { task, absolute } => {
            let view = history::run(&client, picked!(task))?;
            if json || absolute {
                show(json, &view)
            } else {
                print!("{}", history::text(&view, &console));
                Ok(ExitCode::SUCCESS)
            }
        }
        Commands::Log { task, absolute } => {
            let view = log::run(&client, picked!(task))?;
            if json || absolute {
                show(json, &view)
            } else {
                print!("{}", log::text(&view, &console));
                Ok(ExitCode::SUCCESS)
            }
        }
        Commands::Plan { task } => terse(
            json,
            "plan started",
            &plan::run(&client, picked!(task))?,
            &console,
        ),
        Commands::Build { task } => terse(
            json,
            "plan approved",
            &build::run(&client, picked!(task))?,
            &console,
        ),
        Commands::Feedback { task, text, images } => terse(
            json,
            "sent back",
            &feedback::run(&client, given(task)?, text, images)?,
            &console,
        ),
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
            show(
                json,
                &report::run(&client, given(task)?, outcome, reason, risk)?,
            )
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
            show(
                json,
                &comment::run(&client, given(task)?, comment_id, outcome)?,
            )
        }
        Commands::Comments { task } => show(json, &comments::run(&client, picked!(task))?),
        Commands::Route {
            task,
            route,
            reason,
        } => {
            let view = route::run(&client, given(task)?, route.clone(), reason)?;
            terse(json, &format!("route {route}"), &view, &console)
        }
        Commands::Approve { task } => terse(
            json,
            "approved",
            &approve::run(&client, picked!(task))?,
            &console,
        ),
        Commands::Gate { task } => {
            let view = gate::run(&client, given(task)?)?;
            print_view(json, &view)?;
            Ok(success_or_failure(view.passed))
        }
        Commands::Advance { task } => show_advance(json, &advance::run(&client, given(task)?)?),
        Commands::Answer {
            task,
            answers,
            images,
        } => {
            let task = picked!(task);
            let said = if answers.is_empty() && images.is_empty() && console.picker.is_some() {
                match answer::ask(&client, &console, &task)? {
                    Some(said) => said,
                    None => return Ok(cancelled()),
                }
            } else {
                answers
            };
            let view = answer::run(&client, task, said.clone(), images)?;
            if json {
                print_view(json, &view)?;
            } else {
                print!("{}", answer::text(&view, &said, &console));
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Question { command } => match command {
            QuestionCommands::Add { task, question } => {
                show(json, &question_add::run(&client, given(task)?, question)?)
            }
            QuestionCommands::List { task, open } => {
                show(json, &question_list::run(&client, picked!(task), open)?)
            }
        },
        Commands::Finding { command } => match command {
            FindingCommands::Add { task, finding } => {
                show(json, &finding_add::run(&client, given(task)?, finding)?)
            }
            FindingCommands::Fixed { task, ids } => {
                show(json, &finding_fixed::run(&client, given(task)?, ids)?)
            }
            FindingCommands::List { task, markdown } => {
                show(json, &finding_list::run(&client, picked!(task), markdown)?)
            }
        },
        Commands::Close { task } => {
            let view = close::run(&client, picked!(task))?;
            ended(json, "closed", &view)
        }
        Commands::Cancel { task, force } => {
            let view = cancel::run(&client, picked!(task), force)?;
            ended(json, "cancelled", &view)
        }
        Commands::Remove { task } => show(json, &remove::run(&client, picked!(task))?),
    }
}

/// What a human who backed out of a pick leaves behind: nothing but a word
/// on stderr.
fn cancelled() -> ExitCode {
    eprintln!("cancelled");
    ExitCode::from(130)
}

/// Prints what a verb did to the task in a line or two, or the task as JSON.
fn terse(
    json: bool,
    event: &str,
    task: &TaskView,
    console: &Console,
) -> Result<ExitCode, CliError> {
    if json {
        print_view(json, task)?;
    } else {
        print!("{}", outcome_line(event, task, console));
    }
    Ok(ExitCode::SUCCESS)
}

/// `#29 closed`, or the task as JSON.
fn ended(json: bool, what: &str, task: &TaskView) -> Result<ExitCode, CliError> {
    if json {
        print_view(json, task)?;
    } else {
        println!("{} {what}", name_of(task));
    }
    Ok(ExitCode::SUCCESS)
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
