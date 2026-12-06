use glob::{MatchOptions, Pattern};
use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// `*` stays within a folder; only `**` crosses folders.
const PATH_MATCH: MatchOptions = MatchOptions {
    case_sensitive: true,
    require_literal_separator: true,
    require_literal_leading_dot: false,
};

/// A valid `human_paths` glob. Serde reads it through `new`, so a bad glob
/// fails the config read instead of being dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct HumanPath {
    glob: String,
    pattern: Pattern,
}

impl HumanPath {
    /// Fails with `invalid human_paths glob '<glob>': <why>`.
    pub fn new(glob: impl Into<String>) -> Result<Self, ValidationError> {
        let glob = glob.into();
        match Pattern::new(&glob) {
            Ok(pattern) => Ok(Self { glob, pattern }),
            Err(error) => Err(ValidationError(format!(
                "invalid human_paths glob '{glob}': {error}"
            ))),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.glob
    }

    pub fn matches(&self, file: &str) -> bool {
        self.pattern.matches_with(file, PATH_MATCH)
    }
}

impl TryFrom<String> for HumanPath {
    type Error = ValidationError;

    fn try_from(glob: String) -> Result<Self, Self::Error> {
        Self::new(glob)
    }
}

impl From<HumanPath> for String {
    fn from(path: HumanPath) -> Self {
        path.glob
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_valid_globs() {
        let globs = ["migrations/**", "**/*.sql", "billing/*.rs", "[ab]/x"];

        let paths: Vec<_> = globs.map(HumanPath::new).into_iter().collect();

        assert!(paths.iter().all(Result::is_ok));
        let sql = HumanPath::new("**/*.sql").unwrap();
        assert_eq!(sql.as_str(), "**/*.sql");
        assert!(sql.matches("db/0042.sql"));
        assert!(!sql.matches("db/0042.rs"));
    }

    #[test]
    fn it_should_fail_if_the_glob_is_invalid() {
        let errors: Vec<String> = ["**.sql", "migrations**", "[a"]
            .into_iter()
            .map(|glob| HumanPath::new(glob).unwrap_err().to_string())
            .collect();

        assert_eq!(
            errors,
            vec![
                "invalid human_paths glob '**.sql': Pattern syntax error near position 2: \
                 recursive wildcards must form a single path component"
                    .to_string(),
                "invalid human_paths glob 'migrations**': Pattern syntax error near position 9: \
                 recursive wildcards must form a single path component"
                    .to_string(),
                "invalid human_paths glob '[a': Pattern syntax error near position 0: \
                 invalid range pattern"
                    .to_string(),
            ]
        );
    }
}
