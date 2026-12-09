use super::client::Client;
use super::console::Console;
use super::error::CliError;
use super::fzf_picker::Choice;
use super::list;
use super::style::Style;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::archive_view::ArchiveView;
use factory_core::views::task_view::TaskListView;

/// How many archived tasks a page asks for.
const ARCHIVE_PAGE: u32 = 200;

/// A task as a human names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskRef {
    Slug(String),
    Number(u32),
}

/// What picking a task came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picked<T> {
    Chosen(T),
    Cancelled,
    /// No picker: main.rs turns it into clap's missing-argument usage error.
    NoPicker,
}

impl TaskRef {
    /// Digits, optionally after `#`, are a number; anything else a slug.
    pub fn parse(given: &str) -> Self {
        let digits = given.strip_prefix('#').unwrap_or(given);
        match digits.parse::<u32>() {
            Ok(number) if digits.chars().all(|c| c.is_ascii_digit()) => Self::Number(number),
            _ => Self::Slug(given.to_string()),
        }
    }
}

/// The slug of a number (task list, then archive pages); a slug as given.
pub fn slug_of(client: &Client, given: &str) -> Result<String, CliError> {
    let TaskRef::Number(number) = TaskRef::parse(given) else {
        return Ok(given.to_string());
    };
    let list: TaskListView = client.query(Query::List { waiting: false })?;
    if let Some(task) = list.tasks.iter().find(|task| task.number == Some(number)) {
        return Ok(task.slug.clone());
    }
    let mut offset = 0;
    loop {
        let page: ArchiveView = client.query(Query::Archive {
            search: None,
            outcome: None,
            sort: None,
            offset: Some(offset),
            limit: Some(ARCHIVE_PAGE),
        })?;
        if let Some(task) = page.tasks.iter().find(|task| task.number == Some(number)) {
            return Ok(task.slug.clone());
        }
        if !page.more || page.tasks.is_empty() {
            return Err(CliError::new(
                ErrorCode::NotFound,
                format!("no task #{number} in this project"),
            ));
        }
        offset += ARCHIVE_PAGE;
    }
}

/// `given` resolved, or the open task picked with fzf when it is None.
pub fn pick_or_resolve(
    client: &Client,
    console: &Console,
    given: Option<String>,
) -> Result<Picked<String>, CliError> {
    if let Some(given) = given {
        return slug_of(client, &given).map(Picked::Chosen);
    }
    let Some(picker) = &console.picker else {
        return Ok(Picked::NoPicker);
    };
    let list = list::run(client, false, false)?;
    if list.tasks.is_empty() {
        return Err(CliError::new(ErrorCode::NotFound, "no open task to pick"));
    }
    let plain = Style::new(console.style.width(), false);
    let choices: Vec<Choice> = list
        .tasks
        .iter()
        .zip(list::row_lines(&list.tasks, &plain, console.clock.as_ref()))
        .map(|(task, label)| Choice {
            key: task.slug.clone(),
            label,
        })
        .collect();
    Ok(match picker.pick("", &choices)? {
        Some(slug) => Picked::Chosen(slug),
        None => Picked::Cancelled,
    })
}
