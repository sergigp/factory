//! Values shared by the command tests. Only builders of values live here:
//! every test wires its own repositories, fakes and service.

use std::sync::Arc;

use chrono::{DateTime, Utc};

use factory_core::domain::config::commands::Commands;
use factory_core::domain::config::factory_config::FactoryConfig;
use factory_core::domain::config::phase_config::PhaseConfig;
use factory_core::domain::finding::category::Category;
use factory_core::domain::finding::decision::Decision;
use factory_core::domain::finding::finding::Finding;
use factory_core::domain::finding::finding_id::FindingId;
use factory_core::domain::finding::finding_status::FindingStatus;
use factory_core::domain::finding::severity::Severity;
use factory_core::domain::playbook::playbook::Playbook;
use factory_core::domain::playbook::playbook_name::PlaybookName;
use factory_core::domain::task::history_entry::HistoryEntry;
use factory_core::domain::task::outcome::Outcome;
use factory_core::domain::task::phase::Phase;
use factory_core::domain::task::report::Report;
use factory_core::domain::task::task::Task;
use factory_core::domain::task::task_description::TaskDescription;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::repositories::file_finding_repository::{
    FileFindingRepository, FindingRepository,
};
use factory_core::infrastructure::repositories::file_playbook_repository::FilePlaybookRepository;
use factory_core::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use factory_core::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use factory_core::infrastructure::shared::clock::FixedClock;
use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

pub const SLUG: &str = "add-due-dates";

pub fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

pub fn clock() -> Arc<FixedClock> {
    Arc::new(FixedClock::new(now()))
}

pub fn slug() -> TaskSlug {
    TaskSlug::new(SLUG).unwrap()
}

/// A task as `factory add "Add due dates"` leaves it.
pub fn some_task() -> Task {
    Task::create(
        slug(),
        TaskDescription::new("Add due dates").unwrap(),
        now(),
    )
}

pub fn task_in(phase: Phase) -> Task {
    Task {
        phase,
        ..some_task()
    }
}

pub fn reported_in(phase: Phase, outcome: Outcome, note: Option<&str>) -> Task {
    Task {
        reported: Some(Report {
            outcome,
            note: note.map(String::from),
        }),
        ..task_in(phase)
    }
}

/// The task with one more history entry. A move to another phase also
/// leaves its note on the task.
pub fn after(task: Task, event: &str, from: Phase, to: Phase, note: Option<&str>) -> Task {
    let entry = HistoryEntry {
        at: now(),
        event: event.to_string(),
        from,
        to,
        note: note.map(String::from),
    };
    let moved = from != to;
    Task {
        history: [task.history, vec![entry]].concat(),
        note: if moved {
            note.map(String::from)
        } else {
            task.note
        },
        ..task
    }
}

pub fn some_config() -> FactoryConfig {
    FactoryConfig {
        repository: None,
        base_branch: "main".to_string(),
        worktrees_dir: None,
        planning: PhaseConfig::default(),
        building: PhaseConfig::default(),
        verification: PhaseConfig::default(),
        publishing: PhaseConfig::default(),
        commands: Commands {
            build: Some("cargo build".to_string()),
            test: Some("cargo test".to_string()),
            lint: Some("cargo clippy".to_string()),
        },
    }
}

/// A finding of the task, with the assessment a human needs to decide it.
pub fn finding(id: &str, status: FindingStatus) -> Finding {
    Finding {
        id: FindingId::new(id).unwrap(),
        severity: Severity::High,
        category: Category::Correctness,
        location: "src/todo.rs:42".to_string(),
        summary: "done flag not persisted on error".to_string(),
        status,
        risk: Some("changes the error path".to_string()),
        recommendation: Some(Decision::Fix),
    }
}

/// The findings of the task every test uses.
pub fn finding_repository(
    dir: &TestFactoryDir,
    findings: &[Finding],
) -> Arc<FileFindingRepository> {
    let repository = Arc::new(FileFindingRepository::new(dir.paths()));
    findings
        .iter()
        .for_each(|finding| repository.save(&slug(), finding).unwrap());
    repository
}

/// A playbook as it would be in the playbooks library.
pub fn playbook(dir: &TestFactoryDir, name: &str, phase: Phase) -> Playbook {
    Playbook {
        name: PlaybookName::new(name).unwrap(),
        phase,
        description: format!("How to do {phase}."),
        path: dir.playbooks_dir().join(format!("{name}.md")),
    }
}

pub fn playbook_repository(
    dir: &TestFactoryDir,
    playbooks: &[Playbook],
) -> Arc<FilePlaybookRepository> {
    let repository = Arc::new(FilePlaybookRepository::new(dir.playbooks_dir()));
    playbooks
        .iter()
        .for_each(|playbook| repository.write(playbook));
    repository
}

pub fn task_repository(dir: &TestFactoryDir, tasks: &[Task]) -> Arc<FileTaskRepository> {
    let repository = Arc::new(FileTaskRepository::new(dir.paths()));
    tasks.iter().for_each(|task| repository.save(task).unwrap());
    repository
}

pub fn config_repository(
    dir: &TestFactoryDir,
    config: &FactoryConfig,
) -> Arc<TomlConfigRepository> {
    let repository = Arc::new(TomlConfigRepository::new(dir.paths()));
    repository.save(config).unwrap();
    repository
}
