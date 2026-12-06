use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::auto_merge::AutoMerge;
use super::human_path::HumanPath;
use crate::domain::gate::check::Check;
use crate::domain::task::task_slug::TaskSlug;

const DEFAULT_MAX_ROUNDS: u32 = 3;
const DEFAULT_POLL_SECS: u64 = 60;

/// How the factory watches a task's pull request and decides its route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewConfig {
    /// The highest complexity that may merge alone.
    #[serde(default)]
    pub auto_merge: AutoMerge,
    /// Globs of files that always need a person.
    #[serde(default)]
    pub human_paths: Vec<HumanPath>,
    /// Commands that need a person when they exit non-zero.
    #[serde(default)]
    pub human_checks: IndexMap<String, String>,
    /// Logins whose comments and approvals are a bot's.
    #[serde(default)]
    pub bots: Vec<String>,
    /// Revise rounds before the task waits for a person.
    #[serde(default = "default_max_rounds")]
    pub max_rounds: u32,
    /// Seconds between two watches of a task's pull request.
    #[serde(default = "default_poll_secs")]
    pub poll_secs: u64,
}

impl Default for ReviewConfig {
    fn default() -> Self {
        Self {
            auto_merge: AutoMerge::default(),
            human_paths: vec![],
            human_checks: IndexMap::new(),
            bots: vec![],
            max_rounds: DEFAULT_MAX_ROUNDS,
            poll_secs: DEFAULT_POLL_SECS,
        }
    }
}

impl ReviewConfig {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    pub fn human_checks_for(&self, slug: &TaskSlug) -> Vec<Check> {
        self.human_checks
            .iter()
            .map(|(name, command)| Check::new(name, command).for_task(slug))
            .collect()
    }

    /// The files that match a glob of `human_paths`, each with the first
    /// glob it matches: (file, glob).
    pub fn touched_human_paths(&self, files: &[String]) -> Vec<(String, String)> {
        files
            .iter()
            .filter_map(|file| {
                self.human_paths
                    .iter()
                    .find(|path| path.matches(file))
                    .map(|path| (file.clone(), path.as_str().to_string()))
            })
            .collect()
    }
}

fn default_max_rounds() -> u32 {
    DEFAULT_MAX_ROUNDS
}

fn default_poll_secs() -> u64 {
    DEFAULT_POLL_SECS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_match_human_paths_across_folders_only_with_double_star() {
        let config = ReviewConfig {
            human_paths: ["migrations/*.sql", "billing/**"]
                .map(|glob| HumanPath::new(glob).unwrap())
                .to_vec(),
            ..ReviewConfig::default()
        };
        let files = [
            "migrations/0042.sql",
            "migrations/old/0001.sql",
            "billing/invoices/tax.rs",
            "src/billing.rs",
        ]
        .map(String::from);

        let touched = config.touched_human_paths(&files);

        assert_eq!(
            touched,
            vec![
                (
                    "migrations/0042.sql".to_string(),
                    "migrations/*.sql".to_string()
                ),
                (
                    "billing/invoices/tax.rs".to_string(),
                    "billing/**".to_string()
                ),
            ]
        );
    }
}
