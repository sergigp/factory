use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::api::Api;
use crate::api::command::{Command, RiskInput};
use crate::api::error::ApiError;
use crate::api::project_selector::ProjectSelector;
use crate::api::reply::Reply;
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::agent_session::AgentSession;
use crate::domain::agent::silent_observer::SilentObserver;
use crate::domain::agent::task_run::TaskRun;
use crate::domain::config::auto_merge::AutoMerge;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::merging_config::MergingConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::config::review_config::ReviewConfig;
use crate::domain::pull_request::account::Account;
use crate::domain::pull_request::check_run::CheckRun;
use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::mergeability::Mergeability;
use crate::domain::pull_request::posted_comment::PostedComment;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_activity::PullRequestActivity;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::pull_request::submitted_review::SubmittedReview;
use crate::domain::pull_request::submitted_review_state::SubmittedReviewState;
use crate::domain::review_comment::comment_author::CommentAuthor;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::services::outcome_reporter::OutcomeReporterApi;
use crate::domain::services::task_runner::TaskRunnerApi;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::phase_usage::PhaseUsage;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::route_reason::RouteReason;
use crate::domain::task::task::Task;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_title::TaskTitle;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::claude_agent_runner::{AgentScript, InMemoryAgentRunner};
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::git_worktree_repository::{
    FAKE_HEAD, InMemoryWorktreeRepository,
};
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::shared::clock::FixedClock;
use crate::infrastructure::shared::factory_paths::{FactoryPaths, TestFactoryDir};
use crate::test_support::{
    REVIEW_HEAD, SLUG, after, clock, now, outcome_reporter, reported_risk, slug, some_activity,
    some_config, some_task, task_in, with_playbooks,
};
use crate::views::gate_view::GateCheckView;
use crate::views::task_view::{TaskListView, TaskView};
use crate::views::timeline_view::{SessionUsageView, TimelineEntryView, TimelineView};
use crate::wiring::{Ports, TestWiring};

pub(super) fn risk_input(
    complexity: Option<&str>,
    reason: Option<&str>,
    deploy_steps: bool,
) -> RiskInput {
    RiskInput {
        complexity: complexity.map(String::from),
        complexity_reason: reason.map(String::from),
        deploy_steps,
        manual_rollback: false,
    }
}

pub(super) fn report_done(risk: RiskInput) -> Command {
    Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk,
    }
}

/// A comment of `revise_round` that a revise agent answered.
pub(super) fn answered_comment(id: &str, round: u32) -> ReviewComment {
    ReviewComment {
        id: CommentId::new(id).unwrap(),
        author: CommentAuthor {
            login: "octocat".to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "Rename this".to_string(),
        created_at: now(),
        from_factory: false,
        round: Some(round),
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::Done,
            note: "renamed".to_string(),
            finding: None,
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        }),
    }
}

/// A factory whose task's worktree is clean at the pull request's head.
pub(super) fn pushed(dir: &TestFactoryDir, pull_request_head: &str) -> Ports {
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: pull_request_head.to_string(),
    };
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), open)),
        ..ports(dir)
    }
}

pub(super) fn failing(name: &str, detail: &str) -> GateCheckView {
    GateCheckView {
        passed: false,
        ..check(name, detail)
    }
}

pub(super) fn waiting_comment(id: &str) -> ReviewComment {
    ReviewComment {
        outcome: None,
        ..answered_comment(id, 1)
    }
}

pub(super) fn titled(task: Task, title: &str) -> Task {
    Task {
        title: Some(TaskTitle::new(title).unwrap()),
        ..task
    }
}

/// The name of the project of the repository in a test's directory.
pub(super) const PROJECT: &str = "repository";

/// When every test's clock says it is.
pub(super) const AT: &str = "2026-01-01T00:00:00+00:00";

/// When a clock an hour ahead of the tasks' says it is.
pub(super) const LATER: &str = "2026-01-01T01:00:00+00:00";

/// The line a session log ends with when its agent finished.
pub(super) const RESULT_LINE: &str = r#"{"type":"result","total_cost_usd":1.04,"usage":{"output_tokens":9982,"cache_creation_input_tokens":59690}}"#;

/// The factory of the repository in `dir`, with nothing outside its files:
/// no worktree, no pull request, and every check passes.
pub(super) fn api(dir: &TestFactoryDir) -> Api {
    api_over(dir, ports(dir))
}

pub(super) fn api_over(dir: &TestFactoryDir, ports: Ports) -> Api {
    Api::over(Arc::new(TestWiring::new(
        dir.home(),
        dir.paths().root(),
        ports,
    )))
}

/// A factory whose home is `home`, called from where no repository is.
pub(super) fn outside(home: &Path) -> Api {
    Api::over(Arc::new(TestWiring::new(
        home,
        home.join("no-repository"),
        Ports::fake(clock(), home.join("playbooks")),
    )))
}

pub(super) fn ports(dir: &TestFactoryDir) -> Ports {
    Ports::fake(clock(), dir.playbooks_dir())
}

pub(super) fn here(dir: &TestFactoryDir) -> ProjectSelector {
    ProjectSelector::directory(dir.paths().root())
}

pub(super) fn nowhere(home: &Path) -> ProjectSelector {
    ProjectSelector::directory(home)
}

pub(super) fn task() -> String {
    SLUG.to_string()
}

pub(super) fn check(name: &str, detail: &str) -> GateCheckView {
    GateCheckView {
        name: name.to_string(),
        passed: true,
        detail: detail.to_string(),
    }
}

/// Runs the task, as the server's scheduler does.
pub(super) fn run(api: &Api, dir: &TestFactoryDir) -> Result<TaskRun, ApiError> {
    let services = api.open(&here(dir))?;
    Ok(services.runner.run(&slug(), &SilentObserver)?)
}

pub(super) fn result_line(cost_usd: f64) -> String {
    format!(
        "{{\"type\":\"result\",\"total_cost_usd\":{cost_usd},\"usage\":{{\"output_tokens\":1,\"cache_creation_input_tokens\":1}}}}\n"
    )
}

pub(super) fn spent(cost_micros: u64, seconds: u64) -> PhaseUsage {
    PhaseUsage {
        cost_micros,
        seconds,
    }
}

/// A task stored before usage was.
pub(super) fn unrecorded() -> Task {
    Task {
        usage: None,
        ..some_task()
    }
}

pub(super) fn an_hour_later() -> Arc<FixedClock> {
    Arc::new(FixedClock::new(now() + chrono::Duration::hours(1)))
}

pub(super) fn in_worktree(phase: Phase) -> Task {
    Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(phase)
    }
}

/// A task in `phase`, in its worktree, whose next failed round blocks it.
pub(super) fn at_its_last_round(phase: Phase) -> Task {
    Task {
        failed_gates: phase.round_cap().unwrap(),
        ..in_worktree(phase)
    }
}

/// An agent that writes its log and ends as `exit` says, having reported
/// nothing.
pub(super) fn ends(exit: AgentExit) -> AgentScript {
    Box::new(move |session| {
        writes_its_log(session);
        exit
    })
}

/// What every agent leaves, as the real one does.
pub(super) fn writes_its_log(session: &AgentSession) {
    std::fs::create_dir_all(session.log.path.parent().unwrap()).unwrap();
    std::fs::write(&session.log.path, "{}\n").unwrap();
}

/// Every entry of a timeline.
pub(super) fn entries(reply: Result<Reply, ApiError>) -> Vec<TimelineEntryView> {
    TimelineView::try_from(reply.unwrap()).unwrap().entries
}

/// The building session that started when the task was made, as the
/// timeline shows it with no end recorded.
pub(super) fn building_session(usage: Option<SessionUsageView>) -> TimelineEntryView {
    TimelineEntryView::Session {
        at: AT.to_string(),
        phase: "building".to_string(),
        log: "20260101T000000Z-building.jsonl".to_string(),
        ended: None,
        seconds: None,
        outcome: None,
        usage,
    }
}

/// The sessions of a timeline.
pub(super) fn sessions(reply: Result<Reply, ApiError>) -> Vec<TimelineEntryView> {
    entries(reply)
        .into_iter()
        .filter(|entry| matches!(entry, TimelineEntryView::Session { .. }))
        .collect()
}

pub(super) fn history(event: &str, from: &str, to: &str, note: Option<&str>) -> TimelineEntryView {
    TimelineEntryView::History {
        at: AT.to_string(),
        phase: from.to_string(),
        event: event.to_string(),
        from: from.to_string(),
        to: to.to_string(),
        note: note.map(String::from),
        details: None,
    }
}

pub(super) fn log_file(dir: &TestFactoryDir, name: &str, content: &str) {
    let logs = dir.paths().agent_logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
}

pub(super) fn save(home: &Path, project: &str, tasks: &[Task]) {
    let repository = FileTaskRepository::new(FactoryPaths::at("/code", home.join(project)));
    tasks.iter().for_each(|task| repository.save(task).unwrap());
}

/// The reply of a list of one idle task, shown as `view`.
pub(super) fn listed(view: TaskView) -> Result<Reply, ApiError> {
    Ok(Reply::Tasks(TaskListView {
        tasks: vec![view],
        waiting_only: false,
    }))
}

pub(super) fn numbered(task: Task, number: u32) -> Task {
    task.with_number(TaskNumber::new(number).unwrap())
}

/// A project with a playbook declared for every phase an agent works in.
pub(super) fn declared() -> FactoryConfig {
    with_playbooks(some_config())
}

/// The pull request of the task every run test uses.
pub(super) const PULL_REQUEST: &str = "https://example.test/pr/1";

/// `declared`, whose publishing gate also asks CI.
pub(super) fn ci_checked() -> FactoryConfig {
    FactoryConfig {
        publishing: PhaseConfig::with_playbook("pr-with-evidence")
            .with_check("ci green", "gh pr checks {task}"),
        ..declared()
    }
}

/// A factory whose task's work is committed, a commit ahead of main, and
/// whose pull request is open on it, so that only the declared checks
/// decide a gate.
pub(super) fn at_work(dir: &TestFactoryDir) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        pull_requests: Arc::new(FakePullRequestRepository::with(
            &slug(),
            PullRequest {
                url: PULL_REQUEST.to_string(),
                state: PullRequestState::Open,
                head: FAKE_HEAD.to_string(),
            },
        )),
        ..ports(dir)
    }
}

/// A factory whose watches read the task's pull request from `reviews`,
/// its worktree at the pull request's head.
pub(super) fn watching(dir: &TestFactoryDir, reviews: Arc<FakePullRequestRepository>) -> Ports {
    Ports {
        worktrees: Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                .at_head(REVIEW_HEAD),
        ),
        pull_requests: reviews,
        ..ports(dir)
    }
}

/// An agent that reports an outcome and leaves acting on it to the
/// factory, as the phase prompts tell it to.
pub(super) fn reports_as_told(
    tasks: Arc<FileTaskRepository>,
    outcome: Outcome,
    reason: Option<&'static str>,
) -> AgentScript {
    Box::new(move |session| {
        outcome_reporter(&tasks, clock())
            .report(&session.slug, outcome, reason.map(String::from), None)
            .unwrap();
        AgentExit::Completed
    })
}

pub(super) fn agent_started(task: Task, phase: Phase) -> Task {
    after(task, "agent started", phase, phase, None)
}

/// The task after an agent reported done in a phase and its gate passed.
pub(super) fn passed(task: Task, from: Phase, to: Phase) -> Task {
    let reported = after(agent_started(task, from), "reported done", from, from, None);
    Task {
        phase: to,
        ..after(reported, "done", from, to, None)
    }
}

/// The log of the session a run starts in `phase` when the task was made.
pub(super) fn session_log(dir: &TestFactoryDir, phase: Phase) -> PathBuf {
    dir.paths()
        .agent_logs_dir(&slug())
        .join(format!("20260101T000000Z-{phase}.jsonl"))
}

/// What identifies a session the factory started, without the text of
/// its prompt.
pub(super) type Started = (Phase, PathBuf, PathBuf, Vec<String>, Duration, PathBuf);

pub(super) fn started(agents: &InMemoryAgentRunner) -> Vec<Started> {
    agents
        .sessions()
        .into_iter()
        .map(|session| {
            (
                session.phase,
                session.worktree,
                session.task_dir,
                session.allowed_tools,
                session.timeout,
                session.log.path,
            )
        })
        .collect()
}

pub(super) fn session(dir: &TestFactoryDir, phase: Phase) -> Started {
    let allowed = [
        "Read",
        "Edit",
        "Write",
        "Glob",
        "Grep",
        "Bash(git *)",
        "Bash(gh *)",
        "Bash(factory *)",
        "Bash(openspec *)",
        "Bash(cargo *)",
    ];
    (
        phase,
        PathBuf::from("/worktrees/add-due-dates"),
        dir.paths().task_dir(&slug()),
        allowed.map(String::from).to_vec(),
        Duration::from_secs(3600),
        session_log(dir, phase),
    )
}

/// The reply of a watch, a run or another command that shows the task as
/// saved.
pub(super) fn replied(task: Task) -> Result<Reply, ApiError> {
    Ok(Reply::Task(TaskView::from(task)))
}

/// What a watch test changes of the pull request every watch test reads.
#[derive(Clone)]
pub(super) struct ReviewPr {
    pub(super) state: PullRequestState,
    pub(super) mergeability: Mergeability,
    pub(super) behind_base: u32,
    pub(super) checks: Vec<CheckRun>,
    pub(super) files: Vec<String>,
    pub(super) labels: Vec<String>,
    pub(super) reviews: Vec<SubmittedReview>,
    pub(super) comments: Vec<PostedComment>,
}

impl From<ReviewPr> for PullRequestActivity {
    fn from(pr: ReviewPr) -> Self {
        let activity = some_activity();
        PullRequestActivity {
            pull_request: PullRequest {
                state: pr.state,
                ..activity.pull_request
            },
            mergeability: pr.mergeability,
            behind_base: pr.behind_base,
            checks: pr.checks,
            files: pr.files,
            labels: pr.labels,
            reviews: pr.reviews,
            comments: pr.comments,
            ..activity
        }
    }
}

/// What a watch reads of `pr`, in a project without configured bots.
pub(super) fn read(pr: ReviewPr) -> PullRequestReview {
    PullRequestReview::of(pr.into(), &[])
}

/// An open, green, mergeable pull request, labelled `route:auto`.
pub(super) fn auto_review() -> ReviewPr {
    ReviewPr {
        state: PullRequestState::Open,
        mergeability: Mergeability::Mergeable,
        behind_base: 0,
        checks: vec![],
        files: vec!["src/todo.rs".to_string()],
        labels: vec!["route:auto".to_string()],
        reviews: vec![],
        comments: vec![],
    }
}

pub(super) fn human_review() -> ReviewPr {
    ReviewPr {
        labels: vec!["route:human".to_string()],
        ..auto_review()
    }
}

/// What a route decided on the pull request every watch test reads is
/// based on, the task reported once.
pub(super) fn basis() -> RouteBasis {
    RouteBasis {
        head: REVIEW_HEAD.to_string(),
        reports: 1,
        ..RouteBasis::default()
    }
}

/// The auto route the factory decides for the task every watch test uses.
pub(super) fn decided_auto() -> Route {
    Route {
        kind: RouteKind::Auto,
        reasons: vec![],
        set_by_person: false,
        basis: basis(),
    }
}

/// What a watch reads of `auto_review`: open, no decision, up to date, no
/// check runs.
pub(super) fn open_status() -> PullRequestStatus {
    PullRequestStatus::of(&read(auto_review()))
}

/// The task as a watch that read `pr` leaves its status.
pub(super) fn read_as(task: Task, pr: ReviewPr) -> Task {
    Task {
        pull_request_status: Some(PullRequestStatus::of(&read(pr))),
        ..task
    }
}

/// A task in review, in its worktree, reported low, on route auto
/// decided on the pull request every watch test reads.
pub(super) fn reviewing() -> Task {
    Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        route: Some(decided_auto()),
        pull_request_status: Some(open_status()),
        ..task_in(Phase::Review)
    }
}

pub(super) fn human_reviewing() -> Task {
    Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson { reason: None }],
            set_by_person: true,
            basis: basis(),
        }),
        ..reviewing()
    }
}

/// A project whose pull requests merge alone, squashed.
pub(super) fn solo() -> FactoryConfig {
    FactoryConfig {
        review: ReviewConfig {
            auto_merge: AutoMerge::High,
            ..ReviewConfig::default()
        },
        merging: MergingConfig {
            method: Some(MergeMethod::Squash),
        },
        ..some_config()
    }
}

/// The task's clean worktree, its branch at the pull request's head.
pub(super) fn clean_worktree() -> Arc<InMemoryWorktreeRepository> {
    Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
            .at_head(REVIEW_HEAD),
    )
}

/// A comment as GitHub reports it, by a person.
pub(super) fn posted(id: &str, login: &str) -> PostedComment {
    PostedComment {
        id: CommentId::new(id).unwrap(),
        author: Account {
            login: login.to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "rename this".to_string(),
        created_at: now(),
    }
}

/// A comment as a watch reads it: no outcome, round or reply.
pub(super) fn observed(id: &str, login: &str) -> ReviewComment {
    ReviewComment {
        id: CommentId::new(id).unwrap(),
        author: CommentAuthor {
            login: login.to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "rename this".to_string(),
        created_at: now(),
        from_factory: false,
        round: None,
        outcome: None,
    }
}

pub(super) fn answered(id: &str) -> ReviewComment {
    observed(id, "alice").handed_to(1).answered(CommentOutcome {
        kind: CommentOutcomeKind::Done,
        note: "renamed".to_string(),
        finding: None,
        question: None,
        follow_up: None,
        reply: None,
        at: now(),
    })
}

pub(super) fn approval(login: &str, bot: bool, commit: &str) -> SubmittedReview {
    review(login, bot, SubmittedReviewState::Approved, commit, 0)
}

/// A review submitted `minutes` after the tasks were made, without a
/// body, its id `v9<minutes>`; `bot` as GitHub's type says.
pub(super) fn review(
    login: &str,
    bot: bool,
    state: SubmittedReviewState,
    commit: &str,
    minutes: i64,
) -> SubmittedReview {
    SubmittedReview {
        id: CommentId::new(format!("v9{minutes}")).unwrap(),
        author: Account {
            login: login.to_string(),
            bot,
        },
        state,
        body: String::new(),
        commit: Some(commit.to_string()),
        submitted_at: Some(now() + chrono::Duration::minutes(minutes)),
    }
}

/// The task moved to merging as ready.
pub(super) fn ready(task: Task, note: &str) -> Task {
    Task {
        phase: Phase::Merging,
        ..after(
            task,
            "ready to merge",
            Phase::Review,
            Phase::Merging,
            Some(note),
        )
    }
}

/// The task merged by the factory with `method`, its worktree gone.
/// Merged by the factory: the task shows its pull request merged,
/// whatever the watch read before merging.
pub(super) fn merged(task: Task, note: &str, method: &str) -> Task {
    Task {
        phase: Phase::Closed,
        worktree_path: None,
        ..after(
            ready(task, note).with_pull_request_state(PullRequestState::Merged),
            "merged",
            Phase::Merging,
            Phase::Closed,
            Some(method),
        )
    }
}
