use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use factory_core::domain::agent::claude_usage::ClaudeUsage;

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
        let file = self.file();
        if !file.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&file)
            .with_context(|| format!("could not read {}", file.display()))?;
        serde_json::from_str(&text)
            .map(Some)
            .with_context(|| format!("could not read {}", file.display()))
    }

    /// Written whole to a file beside it and moved over, so a reader never
    /// finds half of it.
    fn save(&self, usage: &ClaudeUsage) -> anyhow::Result<()> {
        let file = self.file();
        fs::create_dir_all(&self.home)
            .with_context(|| format!("could not create {}", self.home.display()))?;
        let draft = file.with_extension("json.tmp");
        fs::write(
            &draft,
            format!("{}\n", serde_json::to_string_pretty(usage)?),
        )
        .with_context(|| format!("could not write {}", draft.display()))?;
        fs::rename(&draft, &file).with_context(|| format!("could not write {}", file.display()))
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use factory_core::domain::agent::usage_window::UsageWindow;
    use factory_core::domain::agent::window_status::WindowStatus;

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
                "could not read {}",
                home.path().join(FILE).display()
            ))
        );
    }
}
