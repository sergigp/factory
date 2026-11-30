use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// What a finding is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    /// The implementation and the plan disagree.
    Plan,
    /// The repository's conventions are not followed.
    Conventions,
    /// The code is wrong.
    Correctness,
    /// The tests would not catch a regression.
    Tests,
}

impl Category {
    pub const ALL: [Category; 4] = [
        Category::Plan,
        Category::Conventions,
        Category::Correctness,
        Category::Tests,
    ];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown category '{value}'; expected one of: {}",
                    Self::ALL.map(Category::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Category::Plan => "plan",
            Category::Conventions => "conventions",
            Category::Correctness => "correctness",
            Category::Tests => "tests",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_category() {
        let parsed: Vec<Result<Category, ValidationError>> =
            ["plan", "conventions", "correctness", "tests"]
                .into_iter()
                .map(Category::parse)
                .collect();

        assert_eq!(
            parsed,
            vec![
                Ok(Category::Plan),
                Ok(Category::Conventions),
                Ok(Category::Correctness),
                Ok(Category::Tests)
            ]
        );
    }

    #[test]
    fn it_should_fail_if_category_is_unknown() {
        assert_eq!(
            Category::parse("Unknown"),
            Err(ValidationError(
                "unknown category 'Unknown'; expected one of: plan, conventions, correctness, tests".to_string()
            ))
        );
    }
}
