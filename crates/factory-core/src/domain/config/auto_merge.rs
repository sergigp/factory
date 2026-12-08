use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::complexity::Complexity;

/// The highest complexity a pull request may have to merge alone, or never.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AutoMerge {
    #[default]
    Never,
    Low,
    Medium,
    High,
}

impl AutoMerge {
    pub fn allows(self, complexity: Complexity) -> bool {
        match self {
            AutoMerge::Never => false,
            AutoMerge::Low => complexity <= Complexity::Low,
            AutoMerge::Medium => complexity <= Complexity::Medium,
            AutoMerge::High => true,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AutoMerge::Never => "never",
            AutoMerge::Low => "low",
            AutoMerge::Medium => "medium",
            AutoMerge::High => "high",
        }
    }
}

impl fmt::Display for AutoMerge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_allow_only_complexities_up_to_its_own() {
        let allowed = [
            AutoMerge::Never,
            AutoMerge::Low,
            AutoMerge::Medium,
            AutoMerge::High,
        ]
        .map(|auto_merge| Complexity::ALL.map(|complexity| auto_merge.allows(complexity)));

        assert_eq!(
            allowed,
            [
                [false, false, false],
                [true, false, false],
                [true, true, false],
                [true, true, true],
            ]
        );
    }

    #[test]
    fn it_should_never_merge_alone_by_default() {
        assert_eq!(AutoMerge::default(), AutoMerge::Never);
    }

    #[test]
    fn it_should_show_every_setting_as_it_is_written() {
        let shown = [
            AutoMerge::Never,
            AutoMerge::Low,
            AutoMerge::Medium,
            AutoMerge::High,
        ]
        .map(|auto_merge| auto_merge.to_string());

        assert_eq!(shown, ["never", "low", "medium", "high"]);
    }
}
