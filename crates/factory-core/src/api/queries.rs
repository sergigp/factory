//! What each query does: validate what was typed, call the service and
//! show the result.

use std::path::Path;

use super::error::ApiError;
use super::query::Query;
use super::reply::Reply;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::playbook::playbook::Playbook;
use crate::domain::project::project::Project;
use crate::domain::services::activity_finder::ActivityFinderApi;
use crate::domain::services::archive_finder::ArchiveFinderApi;
use crate::domain::services::attachment_finder::AttachmentFinderApi;
use crate::domain::services::branch_changes_finder::BranchChangesFinderApi;
use crate::domain::services::comment_finder::CommentFinderApi;
use crate::domain::services::config_finder::ConfigFinderApi;
use crate::domain::services::finding_finder::FindingFinderApi;
use crate::domain::services::gate_checker::GateCheckerApi;
use crate::domain::services::phase_instructions::PhaseInstructionsApi;
use crate::domain::services::playbook_finder::PlaybookFinderApi;
use crate::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use crate::domain::services::question_finder::QuestionFinderApi;
use crate::domain::services::task_finder::TaskFinderApi;
use crate::domain::services::task_lister::{TaskLister, TaskListerApi};
use crate::domain::services::timeline_finder::TimelineFinderApi;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::archive_page::ArchivePage;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_summary::TaskSummary;
use crate::domain::task_log::activity_page::ActivityPage;
use crate::infrastructure::shared::text_files;
use crate::views::activity_view::ActivityView;
use crate::views::archive_stats_view::ArchiveStatsView;
use crate::views::archive_view::ArchiveView;
use crate::views::attachment_view::{AttachmentContentView, AttachmentView};
use crate::views::branch_changes_view::BranchChangesView;
use crate::views::comment_view::CommentListView;
use crate::views::config_view::ConfigView;
use crate::views::finding_view::FindingListView;
use crate::views::gate_view::GateView;
use crate::views::history_view::HistoryView;
use crate::views::instructions_view::InstructionsView;
use crate::views::log_view::{LogListView, LogView};
use crate::views::plan_view::PlanView;
use crate::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use crate::views::project_view::{ProjectListView, ProjectView};
use crate::views::question_view::QuestionListView;
use crate::views::readiness_view::ReadinessView;
use crate::views::task_view::{TaskListView, TaskView};
use crate::views::timeline_view::TimelineView;
use crate::wiring::Services;

const ALL_WITH_PROJECT: &str = "--all lists every project; it cannot be combined with --project";

/// Answers a query about the project whose services are given.
pub(super) fn answer(services: &Services, query: Query) -> Result<Reply, ApiError> {
    match query {
        Query::Projects | Query::ListAll { .. } => {
            unreachable!("answered before a project is opened")
        }
        Query::Config => Ok(ConfigView::from(services.config_finder.find()?).into()),
        Query::List { waiting } => Ok(list(&services.lister, waiting)?.into()),
        Query::Status { task } => Ok(status(services, task)?.into()),
        Query::History { task } => Ok(history(services, task)?.into()),
        Query::Gate { task } => Ok(gate(services, task)?.into()),
        Query::Instructions { task } => Ok(instructions(services, task)?.into()),
        Query::QuestionList { task, open } => Ok(questions(services, task, open)?.into()),
        Query::FindingList { task, markdown } => Ok(findings(services, task, markdown)?.into()),
        Query::Plan { task } => Ok(plan(services, task)?.into()),
        Query::Timeline { task } => Ok(timeline(services, task)?.into()),
        Query::Logs { task } => Ok(logs(services, task)?.into()),
        Query::Log { task, name } => Ok(log(services, task, name)?.into()),
        Query::Attachment { task, name } => Ok(attachment(services, task, name)?.into()),
        Query::Comments { task } => Ok(comments(services, task)?.into()),
        Query::Activity { before, limit } => Ok(activity(services, before, limit)?.into()),
        Query::Archive {
            search,
            outcome,
            sort,
            offset,
            limit,
        } => Ok(archive(services, search, outcome, sort, offset, limit)?.into()),
        Query::ArchiveStats => Ok(archive_stats(services)?.into()),
    }
}

/// Every project, with its readiness.
pub(super) fn projects(
    projects: &ProjectFinder,
    readiness_of: impl Fn(&Project) -> ReadinessView,
) -> Result<ProjectListView, ApiError> {
    Ok(ProjectListView(
        projects
            .list()?
            .into_iter()
            .map(|project| {
                let readiness = readiness_of(&project);
                ProjectView::new(project, readiness)
            })
            .collect(),
    ))
}

/// The tasks of every project. A project whose tasks cannot be read is
/// listed with why, and the others still are.
pub(super) fn list_all(
    projects: &ProjectFinder,
    lister_for: impl Fn(&Project) -> TaskLister,
    readiness_of: impl Fn(&Project) -> ReadinessView,
    project: Option<&str>,
    waiting: bool,
) -> Result<ProjectBoardListView, ApiError> {
    if project.is_some() {
        return Err(ValidationError(ALL_WITH_PROJECT.to_string()).into());
    }
    Ok(ProjectBoardListView {
        projects: projects
            .list()?
            .into_iter()
            .map(|project| {
                let tasks = read(&lister_for(&project), waiting);
                let readiness = readiness_of(&project);
                ProjectBoardView::new(project, readiness, tasks)
            })
            .collect(),
        waiting_only: waiting,
    })
}

fn activity(
    services: &Services,
    before: Option<String>,
    limit: Option<u32>,
) -> Result<ActivityView, ApiError> {
    let page = ActivityPage::new(before.as_deref(), limit)?;
    Ok(services.activity.find(&page)?.into())
}

fn archive(
    services: &Services,
    search: Option<String>,
    outcome: Option<String>,
    sort: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<ArchiveView, ApiError> {
    let page = ArchivePage::new(
        search.as_deref(),
        outcome.as_deref(),
        sort.as_deref(),
        offset,
        limit,
    )?;
    Ok(ArchiveView::new(
        services.archive.find(&page)?,
        page.offset(),
        page.sort(),
    ))
}

fn archive_stats(services: &Services) -> Result<ArchiveStatsView, ApiError> {
    Ok(services.archive.stats()?.into())
}

fn comments(services: &Services, task: String) -> Result<CommentListView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(CommentListView::new(
        &slug,
        services.comment_finder.list(&slug)?,
    ))
}

fn list(lister: &TaskLister, waiting: bool) -> Result<TaskListView, ApiError> {
    Ok(TaskListView {
        waiting_only: waiting,
        ..TaskListView::all(read(lister, waiting)?)
    })
}

fn status(services: &Services, task: String) -> Result<TaskView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let summary = services.lister.find(&slug)?;
    let (playbook, playbook_problem) =
        shown_playbook(services.playbook_finder.find(summary.task.phase));
    let decide = decide_step(services, &summary.task)?;
    let attachments_dir = services.paths.attachments_dir(&slug);
    let attachments = services
        .attachment_finder
        .list(&slug)?
        .into_iter()
        .map(|attachment| AttachmentView::new(attachment, &attachments_dir))
        .collect();
    let review_round_cap = match summary.task.phase {
        Phase::Review | Phase::Revise => Some(services.config_finder.find()?.review.max_rounds),
        _ => None,
    };
    let comments_waiting = services
        .comment_finder
        .list(&slug)?
        .iter()
        .filter(|comment| comment.waits())
        .count();
    let changes = services
        .changes_finder
        .find(&summary.task)?
        .map(BranchChangesView::from);
    let view = TaskView {
        changes,
        task_dir: Some(services.paths.task_dir(&slug).display().to_string()),
        attachments: Some(attachments),
        plan: plan_in_worktree(services, &summary.task),
        playbook,
        playbook_problem,
        review_round_cap,
        comments_waiting,
        ..summary.into()
    };
    Ok(match decide {
        Some(step) => TaskView {
            next_steps: vec![step],
            ..view
        },
        None => view,
    })
}

fn history(services: &Services, task: String) -> Result<HistoryView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(services.finder.find(&slug)?.history.into())
}

fn gate(services: &Services, task: String) -> Result<GateView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let task = services.finder.find(&slug)?;
    let gate = services.gate_checker.check(&task)?;
    Ok(GateView::new(&task, gate))
}

fn instructions(services: &Services, task: String) -> Result<InstructionsView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(InstructionsView {
        instructions: services.instructions.find(&slug)?,
    })
}

fn questions(services: &Services, task: String, open: bool) -> Result<QuestionListView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let view = QuestionListView::new(&slug, services.question_finder.list(&slug)?);
    Ok(if open { view.only_open() } else { view })
}

fn findings(
    services: &Services,
    task: String,
    markdown: bool,
) -> Result<FindingListView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let view = FindingListView::new(&slug, services.finding_finder.list(&slug)?);
    Ok(if markdown { view.as_markdown() } else { view })
}

/// A task without a worktree, or a project that does not say where its
/// plans go, has a plan with no files. So has a plan path that leads out
/// of the worktree, through `..` or a link: nothing outside the task's
/// worktree is read.
fn plan(services: &Services, task: String) -> Result<PlanView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let task = services.finder.find(&slug)?;
    let files = match (&task.worktree_path, plan_in_worktree(services, &task)) {
        (Some(worktree), Some(plan)) => {
            text_files::read_within(Path::new(worktree), Path::new(&plan))?
        }
        _ => vec![],
    };
    Ok(PlanView::new(&slug, files))
}

fn timeline(services: &Services, task: String) -> Result<TimelineView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(TimelineView::new(&slug, services.timeline.find(&slug)?))
}

fn logs(services: &Services, task: String) -> Result<LogListView, ApiError> {
    let slug = TaskSlug::new(task)?;
    services.finder.find(&slug)?;
    let logs = text_files::list(&services.paths.agent_logs_dir(&slug))?;
    Ok(LogListView::new(&slug, logs))
}

/// Only a log the task lists can be read, so a name never leads outside
/// the task's logs.
fn log(services: &Services, task: String, name: String) -> Result<LogView, ApiError> {
    let slug = TaskSlug::new(task)?;
    services.finder.find(&slug)?;
    let dir = services.paths.agent_logs_dir(&slug);
    if !text_files::list(&dir)?.iter().any(|(log, _)| *log == name) {
        return Err(ApiError::new(
            ErrorCode::LogNotFound,
            format!("log '{name}' not found for task '{slug}'"),
        ));
    }
    Ok(LogView {
        content: text_files::read(&dir.join(&name))?,
        name,
    })
}

/// Only an image the task lists can be read, so a name never leads outside
/// the task's attachments.
fn attachment(
    services: &Services,
    task: String,
    name: String,
) -> Result<AttachmentContentView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let (attachment, content) = services.attachment_finder.read(&slug, &name)?;
    Ok(AttachmentContentView {
        name: attachment.name.to_string(),
        media_type: attachment.media_type().to_string(),
        content,
    })
}

fn read(lister: &TaskLister, waiting: bool) -> Result<Vec<TaskSummary>, TaskError> {
    if waiting {
        lister.list_waiting_on_human()
    } else {
        lister.list()
    }
}

/// A task that is blocked because findings wait for a decision resumes
/// once each of them is decided: the next step names them.
fn decide_step(services: &Services, task: &Task) -> Result<Option<String>, ApiError> {
    if task.blocked.is_none() || task.phase != Phase::Verification {
        return Ok(None);
    }
    let waiting: Vec<String> = services
        .finding_finder
        .list(&task.slug)?
        .iter()
        .filter(|finding| finding.awaits_decision())
        .map(|finding| format!("{}=<fix|leave|plan>", finding.id))
        .collect();
    Ok(
        (!waiting.is_empty())
            .then(|| format!("factory answer {} {}", task.slug, waiting.join(" "))),
    )
}

/// Where the task's plan is, while the task has a worktree and if the
/// project said where its plans go.
fn plan_in_worktree(services: &Services, task: &Task) -> Option<String> {
    let worktree = task.worktree_path.as_ref()?;
    let plan = services.config_finder.find().ok()?.plan_path(&task.slug)?;
    Some(Path::new(worktree).join(plan).display().to_string())
}

/// A phase without a usable playbook is still shown: the problem is part of
/// the task's status, not a reason to hide the task.
fn shown_playbook(
    found: Result<Option<Playbook>, PlaybookError>,
) -> (Option<String>, Option<String>) {
    match found {
        Ok(playbook) => (
            playbook.map(|playbook| playbook.path.display().to_string()),
            None,
        ),
        Err(error) => (None, Some(format!("{:#}", anyhow::Error::from(error)))),
    }
}
