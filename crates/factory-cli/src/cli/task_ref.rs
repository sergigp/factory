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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        client, console, console_picking, ended, numbered, task_repository, titled,
    };
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_resolve_a_task_by_number() {
        let dir = TestFactoryDir::new();
        tasks(&dir);

        let resolved = (
            slug_of(&client(&dir), "29"),
            slug_of(&client(&dir), "#30"),
            slug_of(&client(&dir), "27"),
        );

        assert_eq!(
            resolved,
            (
                Ok("add-due-dates".to_string()),
                Ok("json-output".to_string()),
                Ok("last-week".to_string())
            )
        );
    }

    #[test]
    fn it_should_resolve_an_archived_task_by_number() {
        let dir = TestFactoryDir::new();
        tasks(&dir);

        assert_eq!(slug_of(&client(&dir), "3"), Ok("old-merge".to_string()));
    }

    #[test]
    fn it_should_resolve_an_archived_task_by_number_past_the_first_page() {
        let dir = TestFactoryDir::new();
        let archived: Vec<_> = (1..=201)
            .map(|n| {
                numbered(
                    ended(&format!("ended-{n}"), Phase::Closed, "closed", 3 + n),
                    n as u32 + 100,
                )
            })
            .collect();
        task_repository(&dir, &archived);

        assert_eq!(slug_of(&client(&dir), "301"), Ok("ended-201".to_string()));
    }

    #[test]
    fn it_should_pass_a_slug_as_given() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            slug_of(&client(&dir), "no-such-task"),
            Ok("no-such-task".to_string())
        );
    }

    #[test]
    fn it_should_fail_to_resolve_an_unknown_number() {
        let dir = TestFactoryDir::new();
        tasks(&dir);

        assert_eq!(
            slug_of(&client(&dir), "99"),
            Err(CliError::new(
                ErrorCode::NotFound,
                "no task #99 in this project"
            ))
        );
    }

    #[test]
    fn it_should_parse_numbers_and_slugs() {
        assert_eq!(
            ["29", "#29", "a29", "#", "2-9"].map(TaskRef::parse),
            [
                TaskRef::Number(29),
                TaskRef::Number(29),
                TaskRef::Slug("a29".to_string()),
                TaskRef::Slug("#".to_string()),
                TaskRef::Slug("2-9".to_string()),
            ]
        );
    }

    #[test]
    fn it_should_parse_a_signed_number_as_a_slug() {
        assert_eq!(TaskRef::parse("+29"), TaskRef::Slug("+29".to_string()));
    }

    #[test]
    fn it_should_pick_an_open_task_with_fzf() {
        let dir = TestFactoryDir::new();
        tasks(&dir);
        let fzf = tempfile::tempdir().unwrap();
        let console = console_picking(fzf.path(), &[2], &[]);

        let picked = pick_or_resolve(&client(&dir), &console, None);

        assert_eq!(picked, Ok(Picked::Chosen("json-output".to_string())));
    }

    #[test]
    fn it_should_offer_only_open_tasks() {
        let dir = TestFactoryDir::new();
        tasks(&dir);
        let fzf = tempfile::tempdir().unwrap();
        let console = console_picking(fzf.path(), &[1], &[]);

        pick_or_resolve(&client(&dir), &console, None).unwrap();

        assert_eq!(
            std::fs::read_to_string(fzf.path().join("picks.in")).unwrap(),
            "add-due-dates\t#29  planning  queued  Phone CLI\n\
             json-output\t#30  building  queued  Due dates\n"
        );
    }

    #[test]
    fn it_should_cancel_if_the_pick_is_escaped() {
        let dir = TestFactoryDir::new();
        tasks(&dir);
        let fzf = tempfile::tempdir().unwrap();
        let console = console_picking(fzf.path(), &[0], &[]);

        assert_eq!(
            pick_or_resolve(&client(&dir), &console, None),
            Ok(Picked::Cancelled)
        );
    }

    #[test]
    fn it_should_say_there_is_no_picker_off_a_terminal() {
        let dir = TestFactoryDir::new();
        tasks(&dir);

        assert_eq!(
            pick_or_resolve(&client(&dir), &console(), None),
            Ok(Picked::NoPicker)
        );
    }

    #[test]
    fn it_should_fail_to_pick_if_no_task_is_open() {
        let dir = TestFactoryDir::new();
        let fzf = tempfile::tempdir().unwrap();
        let console = console_picking(fzf.path(), &[1], &[]);

        assert_eq!(
            pick_or_resolve(&client(&dir), &console, None),
            Err(CliError::new(ErrorCode::NotFound, "no open task to pick"))
        );
    }

    fn tasks(dir: &TestFactoryDir) {
        task_repository(
            dir,
            &[
                titled("add-due-dates", 29, Phase::Planning, "Phone CLI"),
                titled("json-output", 30, Phase::Building, "Due dates"),
                numbered(ended("old-merge", Phase::Closed, "closed", 14), 3),
                numbered(ended("last-week", Phase::Closed, "closed", 1), 27),
            ],
        );
    }
}
