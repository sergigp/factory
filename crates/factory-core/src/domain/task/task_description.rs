use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// What a human wants done, in their own words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskDescription(String);

impl TaskDescription {
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into().trim().to_string();
        if value.is_empty() {
            Err(ValidationError(
                "task description must not be empty".to_string(),
            ))
        } else {
            Ok(Self(value))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_trim_the_description() {
        assert_eq!(
            TaskDescription::new("  Add due dates \n").map(|description| description.to_string()),
            Ok("Add due dates".to_string())
        );
    }

    #[test]
    fn it_should_fail_if_description_is_empty() {
        let rejected: Vec<Result<TaskDescription, ValidationError>> = ["", "   ", "\n\t"]
            .into_iter()
            .map(TaskDescription::new)
            .collect();

        assert_eq!(
            rejected,
            vec![
                Err(ValidationError(
                    "task description must not be empty".to_string()
                ));
                3
            ]
        );
    }
}
