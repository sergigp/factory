//! Values shared by the tests of the API and of the front ends built on
//! it. Only builders of values and seeded repositories live here: every
//! test seeds its own files and chooses its own fakes.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};

use crate::domain::config::agent_config::AgentConfig;
use crate::domain::config::commands::Commands;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::merging_config::MergingConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::config::review_config::ReviewConfig;
use crate::domain::finding::category::Category;
use crate::domain::finding::decision::Decision;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::finding::severity::Severity;
use crate::domain::playbook::playbook::Playbook;
use crate::domain::playbook::playbook_name::PlaybookName;
use crate::domain::pull_request::check_conclusion::CheckConclusion;
use crate::domain::pull_request::check_result::CheckResult;
use crate::domain::pull_request::check_run::CheckRun;
use crate::domain::pull_request::check_status::CheckStatus;
use crate::domain::pull_request::mergeability::Mergeability;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_activity::PullRequestActivity;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::question::question::Question;
use crate::domain::question::question_id::QuestionId;
use crate::domain::question::question_option::QuestionOption;
use crate::domain::question::question_status::QuestionStatus;
use crate::domain::services::outcome_reporter::OutcomeReporter;
use crate::domain::services::task_lister::TaskLister;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::report::Report;
use crate::domain::task::reported_risk::ReportedRisk;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_summary::TaskSummary;
use crate::infrastructure::repositories::file_attachment_repository::FileAttachmentRepository;
use crate::infrastructure::repositories::file_finding_repository::{
    FileFindingRepository, FindingRepository,
};
use crate::infrastructure::repositories::file_plan_repository::FilePlanRepository;
use crate::infrastructure::repositories::file_playbook_repository::FilePlaybookRepository;
use crate::infrastructure::repositories::file_question_repository::{
    FileQuestionRepository, QuestionRepository,
};
use crate::infrastructure::repositories::file_task_log_repository::FileTaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use crate::infrastructure::shared::clock::FixedClock;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::infrastructure::shared::task_lock::TaskLocks;
use crate::views::readiness_view::ReadinessView;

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

/// A task named `slug` that went into `phase` (closed or cancelled) with
/// `event`, `days` days before `now()`.
pub fn ended(slug: &str, phase: Phase, event: &str, days: i64) -> Task {
    let at = now() - chrono::Duration::days(days);
    let mut task = Task {
        slug: TaskSlug::new(slug).unwrap(),
        phase,
        ..some_task()
    };
    task.history.push(HistoryEntry {
        details: None,
        at,
        event: event.to_string(),
        from: Phase::Review,
        to: phase,
        note: None,
    });
    task
}

pub fn reported_in(phase: Phase, outcome: Outcome, note: Option<&str>) -> Task {
    Task {
        reported: Some(Report {
            outcome,
            note: note.map(String::from),
            risk: None,
        }),
        ..task_in(phase)
    }
}

/// The task with one more history entry. A move to another phase also
/// leaves its note on the task.
pub fn after(task: Task, event: &str, from: Phase, to: Phase, note: Option<&str>) -> Task {
    let entry = HistoryEntry {
        details: None,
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
        agent: AgentConfig::default(),
        revise: PhaseConfig::default(),
        review: ReviewConfig::default(),
        merging: MergingConfig::default(),
    }
}

/// The head commit of the task's pull request in `some_activity`.
pub const REVIEW_HEAD: &str = "3f2a1c0d9e8f";

/// An open pull request without checks, mergeable and up to date with its
/// base, touching one file, with no label, review or comment.
pub fn some_activity() -> PullRequestActivity {
    PullRequestActivity {
        pull_request: PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state: PullRequestState::Open,
            head: REVIEW_HEAD.to_string(),
        },
        head_committed_at: now(),
        mergeability: Mergeability::Mergeable,
        behind_base: 0,
        files: vec!["src/todo.rs".to_string()],
        labels: vec![],
        checks: vec![],
        reviews: vec![],
        comments: vec![],
    }
}

/// A check as GitHub reports one whose result is `result`.
pub fn check_run(name: &str, result: CheckResult) -> CheckRun {
    let (status, conclusion) = match result {
        CheckResult::Passed => (CheckStatus::Completed, Some(CheckConclusion::Success)),
        CheckResult::Failed => (CheckStatus::Completed, Some(CheckConclusion::Failure)),
        CheckResult::Pending => (CheckStatus::Pending, None),
        CheckResult::Skipped => (CheckStatus::Completed, Some(CheckConclusion::Skipped)),
    };
    CheckRun {
        name: name.to_string(),
        status: Some(status),
        conclusion,
    }
}

/// A risk reported in publishing with `complexity` and nothing else.
pub fn reported_risk(complexity: Complexity) -> ReportedRisk {
    ReportedRisk {
        at: now(),
        phase: Phase::Publishing,
        risk: RiskReport {
            complexity,
            reason: "a one-line fix".to_string(),
            deploy_steps: false,
            manual_rollback: false,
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
        asked_human: false,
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

/// A question asked in planning, with two options and no answer yet.
pub fn question(id: &str, status: QuestionStatus) -> Question {
    Question {
        id: QuestionId::new(id).unwrap(),
        phase: Phase::Planning,
        question: "What happens to a todo that is already done?".to_string(),
        context: Some("It decides the exit code scripts rely on.".to_string()),
        options: QuestionOption::lettered(vec![
            "no-op, exit 0".to_string(),
            "error, exit 1".to_string(),
        ]),
        recommendation: "a".to_string(),
        status,
        answer: None,
    }
}

/// The questions of the task every test uses.
pub fn question_repository(
    dir: &TestFactoryDir,
    questions: &[Question],
) -> Arc<FileQuestionRepository> {
    let repository = Arc::new(FileQuestionRepository::new(dir.paths()));
    questions
        .iter()
        .for_each(|question| repository.save(&slug(), question).unwrap());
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

pub fn attachment_repository(dir: &TestFactoryDir) -> Arc<FileAttachmentRepository> {
    Arc::new(FileAttachmentRepository::new(dir.paths()))
}

pub fn task_log_repository(dir: &TestFactoryDir) -> Arc<FileTaskLogRepository> {
    Arc::new(FileTaskLogRepository::new(dir.paths()))
}

pub fn config_repository(
    dir: &TestFactoryDir,
    config: &FactoryConfig,
) -> Arc<TomlConfigRepository> {
    let repository = Arc::new(TomlConfigRepository::new(dir.paths()));
    repository.save(config).unwrap();
    repository
}

/// Commits `content` as `.factory/config.toml` in the repository of `dir`,
/// as teams did before the configuration moved to the project's home.
pub fn commit_config(dir: &TestFactoryDir, content: &str) {
    let committed = dir.paths().root().join(".factory/config.toml");
    fs::create_dir_all(committed.parent().unwrap()).unwrap();
    fs::write(committed, content).unwrap();
}

/// Sets the project of `dir` up so that an agent can be started in every
/// phase: listed under its name, `repository`, with a playbook per phase.
pub fn ready_for_agents(dir: &TestFactoryDir) {
    let config = FactoryConfig {
        repository: Some(dir.paths().root().display().to_string()),
        ..with_playbooks(some_config())
    };
    config_repository(dir, &config);
    playbooks_for_every_phase(dir);
}

/// `config` with a playbook declared for every phase an agent works in.
pub fn with_playbooks(config: FactoryConfig) -> FactoryConfig {
    FactoryConfig {
        planning: PhaseConfig::with_playbook("openspec-plan"),
        building: PhaseConfig::with_playbook("rust-build"),
        verification: PhaseConfig::with_playbook("rust-audit"),
        publishing: PhaseConfig::with_playbook("pr-with-evidence"),
        revise: PhaseConfig::with_playbook("pr-revise"),
        ..config
    }
}

/// The playbooks `with_playbooks` declares, in the playbooks directory of
/// `dir`.
pub fn playbooks_for_every_phase(dir: &TestFactoryDir) -> Arc<FilePlaybookRepository> {
    playbook_repository(
        dir,
        &[
            playbook(dir, "openspec-plan", Phase::Planning),
            playbook(dir, "rust-build", Phase::Building),
            playbook(dir, "rust-audit", Phase::Verification),
            playbook(dir, "pr-with-evidence", Phase::Publishing),
            playbook(dir, "pr-revise", Phase::Revise),
        ],
    )
}

/// Reads the tasks given, with the questions, findings and locks of the
/// task every test uses as they are in `dir`.
pub fn task_lister(dir: &TestFactoryDir, tasks: &[Task]) -> TaskLister {
    TaskLister::new(
        task_repository(dir, tasks),
        Arc::new(FileQuestionRepository::new(dir.paths())),
        Arc::new(FileFindingRepository::new(dir.paths())),
        Arc::new(FilePlanRepository::new(
            Arc::new(TomlConfigRepository::new(dir.paths())),
            dir.paths(),
        )),
        Arc::new(FileAttachmentRepository::new(dir.paths())),
        Arc::new(TaskLocks::new(dir.paths())),
        clock(),
    )
}

/// Sets a project up in the factory's home `home`, as `factory init` would.
pub fn initialise_project(home: &Path, name: &str, repository: &str) {
    fs::create_dir_all(home.join(name)).unwrap();
    fs::write(
        home.join(name).join("config.toml"),
        format!("repository = \"{repository}\"\nbase_branch = \"main\"\n"),
    )
    .unwrap();
}

/// The task with nothing next to it: no agent running, nothing waiting.
pub fn idle(task: Task) -> TaskSummary {
    TaskSummary {
        task,
        agent_running: false,
        agent_started_at: None,
        open_questions: 0,
        findings_awaiting_decision: 0,
        plan_progress: None,
        archived: false,
        attachments: Vec::new(),
    }
}

/// The readiness of a project that misses nothing.
pub fn ready() -> ReadinessView {
    ReadinessView {
        ready: true,
        missing: vec![],
    }
}

/// The readiness of a project that declares no playbook, as `init` leaves
/// it: one item per agent phase.
pub fn without_playbooks() -> ReadinessView {
    ReadinessView {
        ready: false,
        missing: [
            "planning",
            "building",
            "verification",
            "publishing",
            "revise",
        ]
        .map(|phase| {
            format!(
                "no playbook declared for {phase}; set `playbook` under [{phase}] in the config"
            )
        })
        .to_vec(),
    }
}

/// An outcome reporter over the task repository's home, as `factory report`
/// builds it.
pub fn outcome_reporter(
    tasks: &Arc<FileTaskRepository>,
    clock: Arc<dyn crate::infrastructure::shared::clock::Clock>,
) -> OutcomeReporter {
    OutcomeReporter::new(
        tasks.clone(),
        Arc::new(FileQuestionRepository::new(tasks.paths())),
        Arc::new(FileFindingRepository::new(tasks.paths())),
        Arc::new(TaskLocks::new(tasks.paths())),
        clock,
    )
}

/// The task with `details` on its latest history entry.
pub fn detailed(task: Task, details: crate::domain::task::history_details::HistoryDetails) -> Task {
    let mut history = task.history;
    if let Some(last) = history.last_mut() {
        last.details = Some(details);
    }
    Task { history, ..task }
}

/// Asks `condition` every few milliseconds until it holds or `timeout`
/// passed; whether it held. A test that gives up lets its assertion say
/// what it found.
#[allow(
    clippy::disallowed_methods,
    reason = "the one place a test polls: everything else waits through it"
)]
pub fn eventually(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let waited = Instant::now();
    loop {
        if condition() {
            return true;
        }
        if waited.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
