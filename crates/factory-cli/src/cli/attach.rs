use std::io::Write;
use std::sync::mpsc;
use std::thread;

use super::client::Client;
use super::console::Console;
use super::error::{CliError, CliErrorCode};
use super::outcome_line::name_of;
use super::style::Tone;
use super::transcript::{Transcript, TranscriptLine};
use super::transport::LogLine;
use super::waiting_label::waiting_label;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::task_view::TaskView;

/// How many lines of the log come first, before it goes live.
const TAIL: usize = 20;

/// What the two streams the attach reads say.
enum Heard {
    Log(Result<LogLine, CliError>),
    Event,
    EventsFailed,
}

/// Follows the task's session log and events until the log ends. It starts
/// and stops nothing.
pub fn run(
    client: &Client,
    console: &Console,
    task: String,
    json: bool,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let first: TaskView = client.query(Query::Status { task: task.clone() })?;
    let log = match client.log_lines(&task, TAIL) {
        Ok(log) => log,
        Err(error) if error.code == CliErrorCode::Known(ErrorCode::LogNotFound) => {
            say(
                out,
                &format!("no agent has worked on {} yet", name_of(&first)),
            )?;
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    let events = client.events(&task)?;
    let (sender, heard) = mpsc::channel();
    let logs = sender.clone();
    thread::spawn(move || {
        for line in log {
            let over = !matches!(line, Ok(LogLine::Line(_)));
            if logs.send(Heard::Log(line)).is_err() || over {
                return;
            }
        }
    });
    thread::spawn(move || {
        for event in events {
            let heard = match event {
                Ok(_) => Heard::Event,
                Err(_) => Heard::EventsFailed,
            };
            if sender.send(heard).is_err() {
                return;
            }
        }
    });

    let agent_runs = first.agent_running;
    if !json && agent_runs {
        say(out, &header(&first, console))?;
    }
    let mut transcript = Transcript::new();
    let mut shown = state_of(&first);
    let mut events_follow = true;
    while let Ok(message) = heard.recv() {
        match message {
            Heard::Log(Err(error)) => return Err(error),
            Heard::Log(Ok(LogLine::Line(line))) if json => say(out, &line)?,
            Heard::Log(Ok(LogLine::Line(line))) => {
                let (next, lines) = transcript.read(&line);
                transcript = next;
                for line in lines {
                    say(out, &printed(&line, console))?;
                }
            }
            Heard::Log(Ok(LogLine::End)) => {
                if !json {
                    let now: TaskView = client.query(Query::Status { task })?;
                    let label = label_of(&now, console);
                    let ending = if agent_runs {
                        format!(
                            "session over · {} now {} · {label}",
                            name_of(&now),
                            now.phase
                        )
                    } else {
                        format!(
                            "no agent runs {} now · {} · {label}",
                            name_of(&now),
                            now.phase
                        )
                    };
                    say(out, &ending)?;
                }
                return Ok(());
            }
            Heard::Event if !json && events_follow => {
                let now: TaskView = client.query(Query::Status { task: task.clone() })?;
                if state_of(&now) != shown {
                    shown = state_of(&now);
                    say(
                        out,
                        &format!("→ {} · {}", now.phase, label_of(&now, console)),
                    )?;
                }
            }
            Heard::Event => {}
            Heard::EventsFailed => events_follow = false,
        }
    }
    Err(CliError::new(
        ErrorCode::Internal,
        "the streams of the task ended",
    ))
}

fn header(task: &TaskView, console: &Console) -> String {
    let title = task.title.as_deref().unwrap_or(&task.slug);
    format!(
        "{}\n{} · {}",
        console.style.cut(0, &format!("{} {title}", name_of(task))),
        task.phase,
        label_of(task, console)
    )
}

fn label_of(task: &TaskView, console: &Console) -> String {
    let (label, tone) = waiting_label(task, console.clock.as_ref());
    tone.map_or_else(|| label.clone(), |tone| console.style.paint(tone, &label))
}

/// What a move of the task changes: its phase and who it waits on.
fn state_of(task: &TaskView) -> (String, String, bool) {
    (
        task.phase.clone(),
        task.waits_on.clone(),
        task.agent_running,
    )
}

fn printed(line: &TranscriptLine, console: &Console) -> String {
    let cut = console.style.cut(0, &line.text());
    match line {
        TranscriptLine::Failed(_) => console.style.paint(Tone::Failure, &cut),
        _ => cut,
    }
}

fn say(out: &mut dyn Write, text: &str) -> Result<(), CliError> {
    writeln!(out, "{text}").map_err(|error| CliError::from(anyhow::Error::from(error)))?;
    out.flush()
        .map_err(|error| CliError::from(anyhow::Error::from(error)))
}
