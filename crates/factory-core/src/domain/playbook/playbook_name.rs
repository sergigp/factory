use std::fmt;

use crate::domain::shared::errors::ValidationError;

const MAX_LENGTH: usize = 50;
const MAX_PARTS: usize = 2;

/// The name a project's config declares a playbook by: `<name>` or
/// `<set>/<name>`, the playbook's file (in its set's folder) under the
/// playbooks directory. Each part is kebab-case, so it can never leave it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlaybookName(String);

impl PlaybookName {
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        if Self::is_valid(&value) {
            Ok(Self(value))
        } else {
            Err(ValidationError(format!(
                "playbook name must be <name> or <set>/<name>, each part kebab-case, \
                 starting with a letter and at most {MAX_LENGTH} characters: '{value}'"
            )))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_valid(value: &str) -> bool {
        value.split('/').count() <= MAX_PARTS && value.split('/').all(Self::is_valid_part)
    }

    fn is_valid_part(value: &str) -> bool {
        value.len() <= MAX_LENGTH
            && value.starts_with(|first: char| first.is_ascii_lowercase())
            && !value.ends_with('-')
            && !value.contains("--")
            && value.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
            })
    }
}

impl fmt::Display for PlaybookName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_kebab_case_names() {
        let names: Vec<Result<String, ValidationError>> = ["a", "rust-audit", "pr-v2", "x1"]
            .into_iter()
            .map(|value| PlaybookName::new(value).map(|name| name.as_str().to_string()))
            .collect();

        assert_eq!(
            names,
            vec![
                Ok("a".to_string()),
                Ok("rust-audit".to_string()),
                Ok("pr-v2".to_string()),
                Ok("x1".to_string())
            ]
        );
    }

    #[test]
    fn it_should_accept_a_set_and_a_name() {
        let longest = format!("{}/{}", "a".repeat(50), "b".repeat(50));
        let values = [
            "typescript/build",
            "shared/publish",
            "rust2/pr-v2",
            longest.as_str(),
        ];

        let names: Vec<Result<String, ValidationError>> = values
            .into_iter()
            .map(|value| PlaybookName::new(value).map(|name| name.as_str().to_string()))
            .collect();

        let expected: Vec<Result<String, ValidationError>> = values
            .into_iter()
            .map(|value| Ok(value.to_string()))
            .collect();
        assert_eq!(names, expected);
    }

    #[test]
    fn it_should_fail_if_name_is_not_kebab_case() {
        let too_long = "a".repeat(51);
        let values = [
            "",
            "Rust",
            "rust_audit",
            "rust audit",
            "1-audit",
            "-audit",
            "audit-",
            "rust--audit",
            "../audit",
            "audit.md",
            "/tmp/audit",
            too_long.as_str(),
        ];

        let rejected: Vec<Result<PlaybookName, ValidationError>> =
            values.into_iter().map(PlaybookName::new).collect();

        let expected: Vec<Result<PlaybookName, ValidationError>> = values
            .into_iter()
            .map(|value| {
                Err(ValidationError(format!(
                    "playbook name must be <name> or <set>/<name>, each part kebab-case, \
                     starting with a letter and at most 50 characters: '{value}'"
                )))
            })
            .collect();
        assert_eq!(rejected, expected);
    }

    #[test]
    fn it_should_fail_if_a_set_name_could_leave_the_playbooks_dir() {
        let too_long = format!("typescript/{}", "a".repeat(51));
        let values = [
            "a/b/c",
            "../x",
            "/x",
            "x/",
            "x//y",
            "X/y",
            "x/.y",
            "x/..",
            "./x",
            too_long.as_str(),
        ];

        let rejected: Vec<Result<PlaybookName, ValidationError>> =
            values.into_iter().map(PlaybookName::new).collect();

        let expected: Vec<Result<PlaybookName, ValidationError>> = values
            .into_iter()
            .map(|value| {
                Err(ValidationError(format!(
                    "playbook name must be <name> or <set>/<name>, each part kebab-case, \
                     starting with a letter and at most 50 characters: '{value}'"
                )))
            })
            .collect();
        assert_eq!(rejected, expected);
    }
}
