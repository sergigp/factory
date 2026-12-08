use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};

use anyhow::Context;

use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub trait TaskLogRepository: Send + Sync {
    fn append(&self, slug: &TaskSlug, entry: &TaskLogEntry) -> anyhow::Result<()>;
    /// Appended order; unreadable lines skipped; no file = no entries.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<TaskLogEntry>>;
}

/// Keeps a task's factory log as `logs/factory.jsonl`, one entry per line.
pub struct FileTaskLogRepository {
    paths: FactoryPaths,
}

impl FileTaskLogRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl TaskLogRepository for FileTaskLogRepository {
    /// One write of one whole line, so entries appended at once never
    /// interleave; a line left cut short is ended first, so it does not
    /// swallow this one.
    fn append(&self, slug: &TaskSlug, entry: &TaskLogEntry) -> anyhow::Result<()> {
        let path = self.paths.factory_log(slug);
        let dir = self.paths.logs_dir(slug);
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let line = serde_json::to_string(entry).context("could not serialise a log entry")? + "\n";
        OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&path)
            .and_then(|mut file| {
                let line = match ends_cut_short(&mut file)? {
                    true => format!("\n{line}"),
                    false => line,
                };
                file.write_all(line.as_bytes())
            })
            .with_context(|| format!("could not write {}", path.display()))
    }

    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<TaskLogEntry>> {
        let path = self.paths.factory_log(slug);
        if !path.exists() {
            return Ok(vec![]);
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("could not read {}", path.display()))?;
        Ok(content
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect())
    }
}

/// Whether the file's last line has no newline: a write cut short.
fn ends_cut_short(file: &mut File) -> std::io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(false);
    }
    let mut last = [0u8; 1];
    file.seek(SeekFrom::End(-1))?;
    file.read_exact(&mut last)?;
    Ok(last[0] != b'\n')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::task::phase::Phase;
    use crate::domain::task_log::logged_check::LoggedCheck;
    use crate::domain::task_log::task_log_event::TaskLogEvent;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{now, slug};

    #[test]
    fn it_should_read_back_entries_in_the_order_they_were_appended() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskLogRepository::new(dir.paths());

        repository.append(&slug(), &run_failed()).unwrap();
        repository.append(&slug(), &gate()).unwrap();

        assert_eq!(
            (
                repository.list(&slug()).unwrap(),
                std::fs::read_to_string(dir.paths().factory_log(&slug())).unwrap_or_default()
            ),
            (
                vec![run_failed(), gate()],
                "{\"at\":\"2026-01-01T00:00:00Z\",\"phase\":\"planning\",\"kind\":\"run-failed\",\
                 \"message\":\"cannot run 'add-due-dates'\"}\n\
                 {\"at\":\"2026-01-01T00:00:00Z\",\"phase\":\"building\",\"kind\":\"gate\",\
                 \"passed\":false,\"checks\":[{\"name\":\"lint\",\"passed\":false,\
                 \"detail\":\"`cargo clippy` failed\"}]}\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_skip_lines_it_cannot_read() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskLogRepository::new(dir.paths());
        repository.append(&slug(), &gate()).unwrap();
        repository.append(&slug(), &run_failed()).unwrap();
        let log = dir.paths().factory_log(&slug());
        let written = std::fs::read_to_string(&log).unwrap();
        let (first, second) = written.split_once('\n').unwrap();
        let unknown = "{\"at\":\"2026-01-01T00:00:00Z\",\"phase\":\"building\",\"kind\":\"later\"}";
        std::fs::write(
            &log,
            format!("{first}\n{unknown}\n{second}{{\"at\": \"2026-12"),
        )
        .unwrap();

        assert_eq!(
            repository.list(&slug()).ok(),
            Some(vec![gate(), run_failed()])
        );
    }

    #[test]
    fn it_should_append_after_a_line_cut_short() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskLogRepository::new(dir.paths());
        repository.append(&slug(), &run_failed()).unwrap();
        let log = dir.paths().factory_log(&slug());
        let written = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, format!("{written}{{\"at\": \"2026-12")).unwrap();

        repository.append(&slug(), &gate()).unwrap();

        assert_eq!(
            repository.list(&slug()).ok(),
            Some(vec![run_failed(), gate()])
        );
    }

    #[test]
    fn it_should_read_no_entries_without_a_factory_log() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskLogRepository::new(dir.paths());

        assert_eq!(repository.list(&slug()).ok(), Some(vec![]));
    }

    fn run_failed() -> TaskLogEntry {
        TaskLogEntry {
            at: now(),
            phase: Phase::Planning,
            event: TaskLogEvent::RunFailed {
                message: "cannot run 'add-due-dates'".to_string(),
            },
        }
    }

    fn gate() -> TaskLogEntry {
        TaskLogEntry {
            at: now(),
            phase: Phase::Building,
            event: TaskLogEvent::Gate {
                passed: false,
                checks: vec![LoggedCheck {
                    name: "lint".to_string(),
                    passed: false,
                    detail: "`cargo clippy` failed".to_string(),
                }],
            },
        }
    }
}
