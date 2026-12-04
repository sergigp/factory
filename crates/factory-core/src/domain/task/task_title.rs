use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

const MAX_WORDS: usize = 10;
/// What is stripped from the ends of the agent's answer: quotes and the
/// marks of markdown it may wrap a title in.
const MARKS: [char; 5] = ['"', '\'', '`', '*', '#'];

/// A task's name at a glance, made from its description by the title agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskTitle(String);

impl TaskTitle {
    /// From what the title agent printed: its first non-empty line, trimmed,
    /// with `"`, `'`, `` ` ``, `*` and `#` stripped from its ends, cut to its
    /// first 10 words. Fails with "task title must not be empty".
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        let line = value
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or_default();
        let title = line
            .trim_matches(|c: char| MARKS.contains(&c) || c.is_whitespace())
            .split_whitespace()
            .take(MAX_WORDS)
            .collect::<Vec<&str>>()
            .join(" ");
        if title.is_empty() {
            Err(ValidationError("task title must not be empty".to_string()))
        } else {
            Ok(Self(title))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskTitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_keep_the_first_non_empty_line_trimmed() {
        let titles: Vec<Result<String, ValidationError>> = [
            "Due dates for todos",
            "\n  \n  Due dates for todos  \nMore text\n",
        ]
        .into_iter()
        .map(|answer| TaskTitle::new(answer).map(|title| title.to_string()))
        .collect();

        assert_eq!(titles, vec![Ok("Due dates for todos".to_string()); 2]);
    }

    #[test]
    fn it_should_strip_quotes_and_markdown_marks_from_the_ends() {
        let titles: Vec<Result<String, ValidationError>> = [
            "\"Due dates for todos\"",
            "'Due dates for todos'",
            "`Due dates for todos`",
            "**Due dates for todos**",
            "# Due dates for todos",
            "## \"Due dates for todo's\" ",
        ]
        .into_iter()
        .map(|answer| TaskTitle::new(answer).map(|title| title.to_string()))
        .collect();

        assert_eq!(
            titles,
            vec![
                Ok("Due dates for todos".to_string()),
                Ok("Due dates for todos".to_string()),
                Ok("Due dates for todos".to_string()),
                Ok("Due dates for todos".to_string()),
                Ok("Due dates for todos".to_string()),
                Ok("Due dates for todo's".to_string()),
            ]
        );
    }

    #[test]
    fn it_should_cut_the_title_to_ten_words() {
        let title = TaskTitle::new(
            "\n\"Add due dates to todos and a filter for overdue ones in the list\"\nMore text",
        );

        assert_eq!(
            title.map(|title| title.to_string()),
            Ok("Add due dates to todos and a filter for overdue".to_string())
        );
    }

    #[test]
    fn it_should_fail_if_title_is_empty() {
        let rejected: Vec<Result<TaskTitle, ValidationError>> = ["", "\n  \n", "\"\"", "**"]
            .into_iter()
            .map(TaskTitle::new)
            .collect();

        assert_eq!(
            rejected,
            vec![Err(ValidationError("task title must not be empty".to_string())); 4]
        );
    }
}
