use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// How `gh pr merge` merges a pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MergeMethod {
    Squash,
    Merge,
    Rebase,
}

impl MergeMethod {
    /// The order the factory picks a method the repository allows in.
    pub const PREFERRED: [MergeMethod; 3] =
        [MergeMethod::Squash, MergeMethod::Merge, MergeMethod::Rebase];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::PREFERRED
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown merge method '{value}'; expected one of: {}",
                    Self::PREFERRED.map(MergeMethod::as_str).join(", ")
                ))
            })
    }

    /// The first method of `allowed` in `PREFERRED` order, if any.
    pub fn preferred(allowed: &[MergeMethod]) -> Option<Self> {
        Self::PREFERRED
            .into_iter()
            .find(|method| allowed.contains(method))
    }

    pub fn as_str(self) -> &'static str {
        match self {
            MergeMethod::Squash => "squash",
            MergeMethod::Merge => "merge",
            MergeMethod::Rebase => "rebase",
        }
    }
}

impl fmt::Display for MergeMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_merge_method() {
        let parsed = ["squash", "merge", "rebase"].map(MergeMethod::parse);

        assert_eq!(
            parsed,
            [
                Ok(MergeMethod::Squash),
                Ok(MergeMethod::Merge),
                Ok(MergeMethod::Rebase)
            ]
        );
    }

    #[test]
    fn it_should_fail_if_the_merge_method_is_unknown() {
        let parsed = MergeMethod::parse("fast-forward");

        assert_eq!(
            parsed,
            Err(ValidationError(
                "unknown merge method 'fast-forward'; expected one of: squash, merge, rebase"
                    .to_string()
            ))
        );
    }

    #[test]
    fn it_should_prefer_squash_then_merge_then_rebase() {
        let preferred = [
            vec![MergeMethod::Rebase, MergeMethod::Merge, MergeMethod::Squash],
            vec![MergeMethod::Rebase, MergeMethod::Merge],
            vec![MergeMethod::Rebase],
        ]
        .map(|allowed| MergeMethod::preferred(&allowed));

        assert_eq!(
            preferred,
            [
                Some(MergeMethod::Squash),
                Some(MergeMethod::Merge),
                Some(MergeMethod::Rebase)
            ]
        );
    }

    #[test]
    fn it_should_prefer_no_method_if_none_is_allowed() {
        assert_eq!(MergeMethod::preferred(&[]), None);
    }

    #[test]
    fn it_should_show_a_merge_method_as_gh_names_it() {
        let shown = MergeMethod::PREFERRED.map(|method| method.to_string());

        assert_eq!(shown, ["squash", "merge", "rebase"]);
    }
}
