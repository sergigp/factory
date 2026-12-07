use std::fmt;

use serde::{Deserialize, Serialize};

use super::task_description::TaskDescription;
use crate::domain::shared::errors::ValidationError;

const MAX_LENGTH: usize = 50;
const DERIVED_WORDS: usize = 5;
/// Words that carry no meaning in a task's name.
const FILLER_WORDS: [&str; 44] = [
    "a",
    "an",
    "the",
    "to",
    "of",
    "in",
    "on",
    "at",
    "for",
    "with",
    "without",
    "from",
    "by",
    "and",
    "or",
    "but",
    "so",
    "it",
    "its",
    "this",
    "that",
    "these",
    "those",
    "i",
    "me",
    "my",
    "we",
    "us",
    "our",
    "you",
    "let",
    "lets",
    "please",
    "should",
    "would",
    "could",
    "can",
    "be",
    "is",
    "are",
    "have",
    "has",
    "some",
    "something",
];

/// The one name that identifies a task, its worktree, its branch and, by
/// convention, its plan.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskSlug(String);

impl TaskSlug {
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        if Self::is_valid(&value) {
            Ok(Self(value))
        } else {
            Err(ValidationError(format!(
                "task slug must be kebab-case, start with a letter and be at most \
                 {MAX_LENGTH} characters: '{value}'"
            )))
        }
    }

    /// The words that say what the task is about, in order. Filler words
    /// are skipped so the name reads well, and a word that does not fit is
    /// left out rather than cut in half.
    pub fn from_description(description: &TaskDescription) -> Result<Self, ValidationError> {
        let words: Vec<String> = deunicode::deunicode(description.as_str())
            .to_lowercase()
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(String::from)
            .collect();
        let telling: Vec<&str> = words
            .iter()
            .map(String::as_str)
            .filter(|word| !FILLER_WORDS.contains(word))
            .collect();
        let chosen = if telling.is_empty() {
            words.iter().map(String::as_str).collect()
        } else {
            telling
        };

        Self::new(fitted(&without_leading_number(&chosen))).map_err(|_| {
            ValidationError(format!(
                "cannot derive a slug from '{description}'; pass --slug"
            ))
        })
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_valid(value: &str) -> bool {
        value.len() <= MAX_LENGTH
            && value.starts_with(|first: char| first.is_ascii_lowercase())
            && !value.ends_with('-')
            && !value.contains("--")
            && value.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
            })
    }
}

/// The words from the first one with a letter, its leading digits dropped,
/// since a slug starts with a letter: "404 settings page" is "settings-page",
/// "2fa login" is "fa-login".
fn without_leading_number<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let from_letters: Vec<&str> = words
        .iter()
        .copied()
        .skip_while(|word| !word.contains(|character: char| character.is_ascii_lowercase()))
        .collect();
    match from_letters.split_first() {
        Some((first, rest)) => {
            std::iter::once(first.trim_start_matches(|character: char| character.is_ascii_digit()))
                .chain(rest.iter().copied())
                .collect()
        }
        None => Vec::new(),
    }
}

/// The first words that fit in a slug, joined. A first word longer than a
/// slug is the one case where a word is cut.
fn fitted(words: &[&str]) -> String {
    let joined = words
        .iter()
        .take(DERIVED_WORDS)
        .fold(String::new(), |slug, word| match slug.len() {
            0 => word.to_string(),
            length if length + 1 + word.len() <= MAX_LENGTH => format!("{slug}-{word}"),
            _ => slug,
        });
    joined.chars().take(MAX_LENGTH).collect()
}

impl fmt::Display for TaskSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_kebab_case_slugs() {
        let slugs: Vec<Result<String, ValidationError>> = ["a", "add-due-dates", "v2-api", "x1"]
            .into_iter()
            .map(|value| TaskSlug::new(value).map(|slug| slug.as_str().to_string()))
            .collect();

        assert_eq!(
            slugs,
            vec![
                Ok("a".to_string()),
                Ok("add-due-dates".to_string()),
                Ok("v2-api".to_string()),
                Ok("x1".to_string())
            ]
        );
    }

    #[test]
    fn it_should_fail_if_slug_is_not_kebab_case() {
        let too_long = "a".repeat(51);
        let rejected: Vec<Result<TaskSlug, ValidationError>> = [
            "",
            "Add",
            "add_due",
            "add due",
            "1-add",
            "-add",
            "add-",
            "add--due",
            "../add",
            too_long.as_str(),
        ]
        .into_iter()
        .map(TaskSlug::new)
        .collect();

        let expected: Vec<Result<TaskSlug, ValidationError>> = [
            "",
            "Add",
            "add_due",
            "add due",
            "1-add",
            "-add",
            "add-",
            "add--due",
            "../add",
            too_long.as_str(),
        ]
        .into_iter()
        .map(|value| {
            Err(ValidationError(format!(
                "task slug must be kebab-case, start with a letter and be at most 50 \
                 characters: '{value}'"
            )))
        })
        .collect();

        assert_eq!(rejected, expected);
    }

    #[test]
    fn it_should_derive_a_slug_from_the_first_telling_words() {
        let description =
            TaskDescription::new("Add due dates to tasks, with a filter for overdue ones").unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            TaskSlug::new("add-due-dates-tasks-filter")
        );
    }

    #[test]
    fn it_should_derive_a_slug_from_accented_words() {
        let description = TaskDescription::new("Añadir fechas límite: ¡ya!").unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            TaskSlug::new("anadir-fechas-limite-ya")
        );
    }

    #[test]
    fn it_should_leave_out_a_word_that_does_not_fit_rather_than_cut_it() {
        let description = TaskDescription::new(
            "Internationalisation of notifications and administration dashboards",
        )
        .unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            TaskSlug::new("internationalisation-notifications-administration")
        );
    }

    #[test]
    fn it_should_take_a_word_only_if_the_slug_still_fits() {
        let (first, exact, too_long) = ("x".repeat(20), "y".repeat(29), "y".repeat(30));
        let slugs: Vec<Result<TaskSlug, ValidationError>> =
            [format!("{first} {exact}"), format!("{first} {too_long} z")]
                .into_iter()
                .map(|text| TaskSlug::from_description(&TaskDescription::new(text).unwrap()))
                .collect();

        assert_eq!(
            slugs,
            vec![
                TaskSlug::new(format!("{first}-{exact}")),
                TaskSlug::new(format!("{first}-z")),
            ]
        );
    }

    #[test]
    fn it_should_skip_filler_words() {
        let slugs: Vec<Result<TaskSlug, ValidationError>> = [
            "let me fix a typo in a todo without removing it and adding it again",
            "todos should have priorities or something",
            "Let it be",
        ]
        .into_iter()
        .map(|text| TaskSlug::from_description(&TaskDescription::new(text).unwrap()))
        .collect();

        assert_eq!(
            slugs,
            vec![
                TaskSlug::new("fix-typo-todo-removing-adding"),
                TaskSlug::new("todos-priorities"),
                TaskSlug::new("let-it-be"),
            ]
        );
    }

    #[test]
    fn it_should_cut_a_single_word_longer_than_a_slug() {
        let description = TaskDescription::new("a".repeat(60)).unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            TaskSlug::new("a".repeat(50))
        );
    }

    #[test]
    fn it_should_derive_a_slug_without_the_number_a_description_starts_with() {
        let slugs: Vec<Result<TaskSlug, ValidationError>> = [
            "404 on the settings page",
            "2FA login broken",
            "1 2 3 go",
            "Fix 404 on settings",
        ]
        .into_iter()
        .map(|text| TaskSlug::from_description(&TaskDescription::new(text).unwrap()))
        .collect();

        assert_eq!(
            slugs,
            vec![
                TaskSlug::new("settings-page"),
                TaskSlug::new("fa-login-broken"),
                TaskSlug::new("go"),
                TaskSlug::new("fix-404-settings"),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_derive_if_description_has_no_usable_words() {
        let description = TaskDescription::new("123 !!!").unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            Err(ValidationError(
                "cannot derive a slug from '123 !!!'; pass --slug".to_string()
            ))
        );
    }
}
