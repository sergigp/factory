use std::path::PathBuf;

use factory_core::domain::agent::claude_usage::ClaudeUsage;
use factory_core::infrastructure::shared::json_file;

/// The file the usage is kept in, in the factory's home.
const FILE: &str = "claude-usage.json";

pub trait ClaudeUsageRepository: Send + Sync {
    /// The usage last saved. Nothing, if none was.
    fn find(&self) -> anyhow::Result<Option<ClaudeUsage>>;
    fn save(&self, usage: &ClaudeUsage) -> anyhow::Result<()>;
}

/// Keeps the usage in a file of the factory's home, so a server that
/// restarts still knows it.
pub struct FileClaudeUsageRepository {
    home: PathBuf,
}

impl FileClaudeUsageRepository {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }

    fn file(&self) -> PathBuf {
        self.home.join(FILE)
    }
}

impl ClaudeUsageRepository for FileClaudeUsageRepository {
    fn find(&self) -> anyhow::Result<Option<ClaudeUsage>> {
        json_file::read(&self.file())
    }

    /// Written whole to a file beside it and moved over, so a reader never
    /// finds half of it.
    fn save(&self, usage: &ClaudeUsage) -> anyhow::Result<()> {
        json_file::write_atomically(&self.file(), usage, "the Claude usage")
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use factory_core::domain::agent::usage_window::UsageWindow;
    use factory_core::domain::agent::window_status::WindowStatus;

    use std::fs;

    use super::*;

    fn at(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn usage() -> ClaudeUsage {
        ClaudeUsage {
            as_of: Some(at("2026-12-06T13:56:44Z")),
            five_hour: Some(UsageWindow {
                percent: 26,
                resets_at: at("2026-12-06T17:00:00Z"),
                status: WindowStatus::Allowed,
            }),
            seven_day: None,
        }
    }

    #[test]
    fn it_should_find_the_saved_claude_usage() {
        let home = tempfile::tempdir().unwrap();
        let repository = FileClaudeUsageRepository::new(home.path().join("factory"));

        repository.save(&usage()).unwrap();

        assert_eq!(repository.find().unwrap(), Some(usage()));
    }

    #[test]
    fn it_should_find_nothing_if_no_usage_was_saved() {
        let home = tempfile::tempdir().unwrap();

        let found = FileClaudeUsageRepository::new(home.path()).find().unwrap();

        assert_eq!(found, None);
    }

    #[test]
    fn it_should_fail_to_find_an_unreadable_usage_file() {
        let home = tempfile::tempdir().unwrap();
        fs::write(home.path().join(FILE), "{not json").unwrap();

        let found = FileClaudeUsageRepository::new(home.path()).find();

        assert_eq!(
            found.map_err(|error| error.to_string()),
            Err(format!(
                "could not parse {}",
                home.path().join(FILE).display()
            ))
        );
    }
}
