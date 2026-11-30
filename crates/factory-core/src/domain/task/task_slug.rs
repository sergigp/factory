use std::fmt;

use serde::{Deserialize, Serialize};

use super::task_description::TaskDescription;
use crate::domain::shared::errors::ValidationError;

const MAX_LENGTH: usize = 50;
const DERIVED_WORDS: usize = 6;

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

    pub fn from_description(description: &TaskDescription) -> Result<Self, ValidationError> {
        let words: Vec<String> = deunicode::deunicode(description.as_str())
            .to_lowercase()
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .take(DERIVED_WORDS)
            .map(String::from)
            .collect();
        let joined: String = words.join("-").chars().take(MAX_LENGTH).collect();

        Self::new(joined.trim_end_matches('-')).map_err(|_| {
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
    fn it_should_derive_a_slug_from_the_first_words() {
        let description =
            TaskDescription::new("Add due dates to tasks, with a filter for overdue ones").unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            TaskSlug::new("add-due-dates-to-tasks-with")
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
    fn it_should_cut_a_derived_slug_at_the_maximum_length() {
        let description = TaskDescription::new(
            "Internationalisation of notifications and administration dashboards",
        )
        .unwrap();

        assert_eq!(
            TaskSlug::from_description(&description),
            TaskSlug::new("internationalisation-of-notifications-and-administ")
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
