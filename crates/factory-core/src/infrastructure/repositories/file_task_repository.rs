use std::fs;

use anyhow::Context;

use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::json_file;

pub trait TaskRepository: Send + Sync {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<Task>>;
    /// Every task, oldest first.
    fn list(&self) -> anyhow::Result<Vec<Task>>;
    /// The slug of every task directory, whether its record can be read or
    /// not.
    fn slugs(&self) -> anyhow::Result<Vec<TaskSlug>>;
    fn save(&self, task: &Task) -> anyhow::Result<()>;
    fn delete(&self, slug: &TaskSlug) -> anyhow::Result<()>;
}

/// Stores each task as `tasks/<slug>/task.json` in the project's home.
pub struct FileTaskRepository {
    paths: FactoryPaths,
}

impl FileTaskRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }

    /// Where it keeps the tasks: the other files of a task live there too.
    pub fn paths(&self) -> FactoryPaths {
        self.paths.clone()
    }
}

impl TaskRepository for FileTaskRepository {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<Task>> {
        json_file::read(&self.paths.task_file(slug))
    }

    fn list(&self) -> anyhow::Result<Vec<Task>> {
        let mut tasks: Vec<Task> = self
            .slugs()?
            .iter()
            .filter_map(|slug| self.find_readable(slug))
            .collect();
        tasks.sort_by(|a, b| (a.created_at, a.slug.as_str()).cmp(&(b.created_at, b.slug.as_str())));
        Ok(tasks)
    }

    fn slugs(&self) -> anyhow::Result<Vec<TaskSlug>> {
        let dir = self.paths.tasks_dir();
        if !dir.exists() {
            return Ok(vec![]);
        }
        Ok(fs::read_dir(&dir)
            .with_context(|| format!("could not read {}", dir.display()))?
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter_map(|name| TaskSlug::new(name).ok())
            .collect())
    }

    fn save(&self, task: &Task) -> anyhow::Result<()> {
        json_file::write_atomically(&self.paths.task_file(&task.slug), task, "task")
    }

    fn delete(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        let dir = self.paths.task_dir(slug);
        if !dir.exists() {
            return Ok(());
        }
        fs::remove_dir_all(&dir).with_context(|| format!("could not remove {}", dir.display()))
    }
}

impl FileTaskRepository {
    /// One unreadable task file must not hide every other task, so a
    /// listing warns about it and carries on.
    fn find_readable(&self, slug: &TaskSlug) -> Option<Task> {
        self.find(slug).unwrap_or_else(|error| {
            eprintln!("warning: skipping task '{slug}': {error:#}");
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, Utc};

    use super::*;
    use crate::domain::task::human_wait::HumanWait;
    use crate::domain::task::outcome::Outcome;
    use crate::domain::task::phase::Phase;
    use crate::domain::task::task_description::TaskDescription;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::now;

    #[test]
    fn it_should_find_a_saved_task_with_all_its_state() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let task = task("add-due-dates", now())
            .plan(now())
            .unwrap()
            .report(
                Outcome::NeedsHuman,
                Some("which format?".to_string()),
                None,
                HumanWait::Other,
                now(),
            )
            .unwrap()
            .with_pull_request_url("https://example.test/pr/1".to_string())
            .with_number(crate::domain::task::task_number::TaskNumber::new(7).unwrap());

        repository.save(&task).unwrap();

        assert_eq!(repository.find(&task.slug).unwrap(), Some(task));
    }

    #[test]
    fn it_should_find_nothing_if_task_is_missing() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());

        assert_eq!(
            repository.find(&TaskSlug::new("missing").unwrap()).unwrap(),
            None
        );
    }

    #[test]
    fn it_should_list_tasks_oldest_first() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let newer = task("a-newer", now() + Duration::seconds(1));
        let older = task("z-older", now());
        repository.save(&newer).unwrap();
        repository.save(&older).unwrap();

        assert_eq!(repository.list().unwrap(), vec![older, newer]);
    }

    #[test]
    fn it_should_replace_a_task_saved_again() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let created = task("add-due-dates", now());
        let started = created.clone().plan(now()).unwrap();
        repository.save(&created).unwrap();

        repository.save(&started).unwrap();

        assert_eq!(repository.list().unwrap(), vec![started]);
    }

    #[test]
    fn it_should_list_the_other_tasks_if_one_file_is_unreadable() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let readable = task("add-due-dates", now());
        let broken = task("json-output", now());
        repository.save(&readable).unwrap();
        repository.save(&broken).unwrap();
        fs::write(dir.paths().task_file(&broken.slug), "{").unwrap();

        assert_eq!(repository.list().unwrap(), vec![readable]);
    }

    #[test]
    fn it_should_fail_to_find_a_task_whose_file_is_unreadable() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let broken = task("json-output", now());
        repository.save(&broken).unwrap();
        fs::write(dir.paths().task_file(&broken.slug), "{").unwrap();

        assert_eq!(
            repository
                .find(&broken.slug)
                .map_err(|error| error.to_string()),
            Err(format!(
                "could not parse {}",
                dir.paths().task_file(&broken.slug).display()
            ))
        );
    }

    #[test]
    fn it_should_read_a_task_saved_with_the_names_used_before() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let saved = Task {
            phase: Phase::ReadyToBuild,
            blocked: Some("which date format?".to_string()),
            ..task("add-due-dates", now())
        };
        repository.save(&saved).unwrap();
        let file = dir.paths().task_file(&saved.slug);
        let before = fs::read_to_string(&file)
            .unwrap()
            .replace("\"blocked\"", "\"needs_human\"")
            .replace("ready-to-build", "ready-for-development");
        fs::write(&file, before).unwrap();

        assert_eq!(repository.list().unwrap(), vec![saved]);
    }

    #[test]
    fn it_should_read_a_task_stored_as_published_as_in_review() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let saved = Task {
            phase: Phase::Review,
            ..task("add-due-dates", now())
        };
        repository.save(&saved).unwrap();
        let file = dir.paths().task_file(&saved.slug);
        let before = fs::read_to_string(&file)
            .unwrap()
            .replace("\"review\"", "\"published\"");
        fs::write(&file, before).unwrap();

        assert_eq!(repository.list().unwrap(), vec![saved]);
    }

    #[test]
    fn it_should_read_a_history_entry_stored_without_details() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let created = task("add-due-dates", now());
        repository.save(&created).unwrap();
        let file = dir.paths().task_file(&created.slug);
        let mut record: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        record["history"][0]
            .as_object_mut()
            .unwrap()
            .remove("details");
        fs::write(&file, record.to_string()).unwrap();

        assert_eq!(repository.list().unwrap(), vec![created]);
    }

    #[test]
    fn it_should_store_history_details_only_when_set() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let stopped = task("add-due-dates", now())
            .plan(now())
            .unwrap()
            .report(
                Outcome::NeedsHuman,
                Some("2 question(s)".to_string()),
                None,
                HumanWait::Questions,
                now(),
            )
            .unwrap();
        repository.save(&stopped).unwrap();
        let record: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.paths().task_file(&stopped.slug)).unwrap(),
        )
        .unwrap();

        let details: Vec<Option<&serde_json::Value>> = record["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry.get("details"))
            .collect();
        assert_eq!(
            details,
            vec![
                None,
                None,
                Some(&serde_json::json!({"kind": "waiting", "on": "questions"}))
            ]
        );
    }

    #[test]
    fn it_should_read_a_task_stored_without_a_pull_request_status() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let unwatched = task("add-due-dates", now());
        repository.save(&unwatched).unwrap();
        let record: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.paths().task_file(&unwatched.slug)).unwrap(),
        )
        .unwrap();

        assert_eq!(
            (
                record.get("pull_request_status"),
                repository.list().unwrap()
            ),
            (None, vec![unwatched])
        );
    }

    #[test]
    fn it_should_read_a_task_stored_before_auto_build_as_waiting_for_approval() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let task = task("add-due-dates", now());
        repository.save(&task).unwrap();
        let file = dir.paths().task_file(&task.slug);
        let mut record: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        record.as_object_mut().unwrap().remove("auto_build");
        fs::write(&file, record.to_string()).unwrap();

        assert_eq!(repository.find(&task.slug).unwrap(), Some(task));
    }

    #[test]
    fn it_should_store_auto_build_only_when_it_is_on() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let manual = task("add-due-dates", now());
        let auto = task("json-output", now()).with_auto_build(true);
        repository.save(&manual).unwrap();
        repository.save(&auto).unwrap();

        let stored = |slug: &TaskSlug| {
            let file = fs::read_to_string(dir.paths().task_file(slug)).unwrap();
            serde_json::from_str::<serde_json::Value>(&file).unwrap()["auto_build"].clone()
        };

        assert_eq!(
            (stored(&manual.slug), stored(&auto.slug)),
            (serde_json::Value::Null, serde_json::Value::Bool(true))
        );
        assert_eq!(repository.find(&auto.slug).unwrap(), Some(auto));
    }

    #[test]
    fn it_should_read_a_task_record_without_a_number() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let unnumbered = task("add-due-dates", now());
        repository.save(&unnumbered).unwrap();
        let record: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.paths().task_file(&unnumbered.slug)).unwrap(),
        )
        .unwrap();

        assert_eq!(
            (record.get("number"), repository.list().unwrap()),
            (None, vec![unnumbered])
        );
    }

    #[test]
    fn it_should_read_a_task_record_without_a_title() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let untitled = task("add-due-dates", now());
        repository.save(&untitled).unwrap();
        let record: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.paths().task_file(&untitled.slug)).unwrap(),
        )
        .unwrap();

        assert_eq!(
            (record.get("title"), repository.list().unwrap()),
            (
                None,
                vec![Task {
                    title: None,
                    ..untitled
                }]
            )
        );
    }

    #[test]
    fn it_should_delete_a_task() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let kept = task("add-due-dates", now());
        let removed = task("json-output", now());
        repository.save(&kept).unwrap();
        repository.save(&removed).unwrap();

        repository.delete(&removed.slug).unwrap();

        assert_eq!(repository.list().unwrap(), vec![kept]);
    }

    #[test]
    fn it_should_skip_deleting_a_task_that_is_gone() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());

        assert!(
            repository
                .delete(&TaskSlug::new("missing").unwrap())
                .is_ok()
        );
    }

    #[test]
    fn it_should_ignore_files_that_are_not_tasks() {
        let dir = TestFactoryDir::new();
        let repository = FileTaskRepository::new(dir.paths());
        let saved = task("add-due-dates", now());
        repository.save(&saved).unwrap();
        fs::write(dir.paths().tasks_dir().join("add-due-dates.lock"), "").unwrap();
        fs::create_dir_all(dir.paths().tasks_dir().join("empty-dir")).unwrap();

        assert_eq!(repository.list().unwrap(), vec![saved]);
    }

    fn task(slug: &str, at: DateTime<Utc>) -> Task {
        Task::create(
            TaskSlug::new(slug).unwrap(),
            TaskDescription::new("Add due dates").unwrap(),
            at,
        )
    }
}
