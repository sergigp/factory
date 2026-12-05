use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context;

use super::pauses::Pauses;

/// The file the pauses are kept in, next to `server.toml` in the factory's
/// home.
const FILE: &str = "scheduler.json";

pub trait PauseRepository: Send + Sync {
    /// What the scheduler is paused for. Nothing, if it was never paused.
    fn find(&self) -> anyhow::Result<Pauses>;
    fn save(&self, pauses: &Pauses) -> anyhow::Result<()>;
}

/// Keeps the pauses in a file of the factory's home, so a server that
/// restarts is still paused.
pub struct FilePauseRepository {
    home: PathBuf,
}

impl FilePauseRepository {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }
}

impl PauseRepository for FilePauseRepository {
    fn find(&self) -> anyhow::Result<Pauses> {
        let file = self.file();
        if !file.exists() {
            return Ok(Pauses::default());
        }
        let text = fs::read_to_string(&file)
            .with_context(|| format!("could not read {}", file.display()))?;
        serde_json::from_str(&text).with_context(|| format!("could not read {}", file.display()))
    }

    /// Written whole to a file beside it and moved over, so a reader never
    /// finds half of it.
    fn save(&self, pauses: &Pauses) -> anyhow::Result<()> {
        let file = self.file();
        fs::create_dir_all(&self.home)
            .with_context(|| format!("could not create {}", self.home.display()))?;
        let text = serde_json::to_string_pretty(pauses)?;
        let draft = file.with_extension("json.tmp");
        write(&draft, &text)?;
        fs::rename(&draft, &file).with_context(|| format!("could not write {}", file.display()))
    }
}

impl FilePauseRepository {
    fn file(&self) -> PathBuf {
        self.home.join(FILE)
    }
}

fn write(file: &Path, text: &str) -> anyhow::Result<()> {
    fs::write(file, format!("{text}\n"))
        .with_context(|| format!("could not write {}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scheduler::TaskKey;
    use crate::scheduler::queue_order::QueueOrder;

    #[test]
    fn it_should_find_nothing_paused_if_nothing_was_saved() {
        let home = tempfile::tempdir().unwrap();
        let repository = FilePauseRepository::new(home.path().join("factory"));

        assert_eq!(repository.find().unwrap(), Pauses::default());
    }

    #[test]
    fn it_should_find_the_pauses_that_were_saved() {
        let home = tempfile::tempdir().unwrap();
        let pauses = Pauses::default()
            .paused(Some("api".to_string()))
            .paused(None);

        FilePauseRepository::new(home.path().join("factory"))
            .save(&pauses)
            .unwrap();

        assert_eq!(
            FilePauseRepository::new(home.path().join("factory"))
                .find()
                .unwrap(),
            pauses
        );
        assert_eq!(
            fs::read_to_string(home.path().join("factory/scheduler.json")).unwrap(),
            "{\n  \"paused\": true,\n  \"paused_projects\": [\n    \"api\"\n  ]\n}\n"
        );
    }

    #[test]
    fn it_should_find_the_usage_limit_wait_that_was_saved() {
        let home = tempfile::tempdir().unwrap();
        let resets_at = chrono::DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let pauses = Pauses {
            usage_limit_resets_at: Some(resets_at),
            ..Pauses::default()
        };

        FilePauseRepository::new(home.path()).save(&pauses).unwrap();

        assert_eq!(
            FilePauseRepository::new(home.path()).find().unwrap(),
            pauses
        );
        assert_eq!(
            fs::read_to_string(home.path().join("scheduler.json")).unwrap(),
            "{\n  \"paused\": false,\n  \"paused_projects\": [],\n  \
             \"usage_limit_resets_at\": \"2026-12-04T19:30:00Z\"\n}\n"
        );
    }

    #[test]
    fn it_should_find_no_usage_limit_wait_in_a_file_of_an_earlier_version() {
        let home = tempfile::tempdir().unwrap();
        fs::write(
            home.path().join("scheduler.json"),
            "{\"paused\": true, \"paused_projects\": [\"api\"]}\n",
        )
        .unwrap();

        let found = FilePauseRepository::new(home.path()).find().unwrap();

        assert_eq!(
            found,
            Pauses::default()
                .paused(Some("api".to_string()))
                .paused(None)
        );
        assert_eq!(found.usage_limit_resets_at, None);
    }

    #[test]
    fn it_should_find_the_queue_order_that_was_saved() {
        let home = tempfile::tempdir().unwrap();
        let order = QueueOrder::moved(&[task("a-first"), task("b-second")], &task("b-second"), 0);
        let pauses = Pauses::default().with_queue_order(order);

        FilePauseRepository::new(home.path()).save(&pauses).unwrap();

        assert_eq!(
            FilePauseRepository::new(home.path()).find().unwrap(),
            pauses
        );
        assert_eq!(
            fs::read_to_string(home.path().join("scheduler.json")).unwrap(),
            "{\n  \"paused\": false,\n  \"paused_projects\": [],\n  \"queue_order\": [\n    \
             {\n      \"project\": \"todo-cli\",\n      \"task\": \"b-second\"\n    },\n    \
             {\n      \"project\": \"todo-cli\",\n      \"task\": \"a-first\"\n    }\n  ]\n}\n"
        );
    }

    #[test]
    fn it_should_find_no_queue_order_in_a_file_of_an_earlier_version() {
        let home = tempfile::tempdir().unwrap();
        fs::write(
            home.path().join("scheduler.json"),
            "{\"paused\": false, \"paused_projects\": []}\n",
        )
        .unwrap();

        let found = FilePauseRepository::new(home.path()).find().unwrap();

        assert_eq!(found.queue_order, QueueOrder::default());
    }

    #[test]
    fn it_should_fail_if_the_file_cannot_be_read() {
        let home = tempfile::tempdir().unwrap();
        fs::write(home.path().join("scheduler.json"), "paused").unwrap();

        let error = FilePauseRepository::new(home.path()).find().unwrap_err();

        assert_eq!(
            error.to_string(),
            format!(
                "could not read {}",
                home.path().join("scheduler.json").display()
            )
        );
    }

    /// A task of `todo-cli`.
    fn task(task: &str) -> TaskKey {
        TaskKey {
            project: "todo-cli".to_string(),
            task: task.to_string(),
        }
    }
}
