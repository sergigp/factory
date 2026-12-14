//! What each query does: validate what was typed, call the service and
//! show the result.

use super::error::ApiError;
use super::error_message::playbook_error_message;
use super::query::Query;
use super::reply::Reply;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::playbook::playbook::Playbook;
use crate::domain::project::project::Project;
use crate::domain::services::activity_finder::ActivityFinderApi;
use crate::domain::services::archive_finder::ArchiveFinderApi;
use crate::domain::services::attachment_finder::AttachmentFinderApi;
use crate::domain::services::comment_finder::CommentFinderApi;
use crate::domain::services::config_finder::ConfigFinderApi;
use crate::domain::services::finding_finder::FindingFinderApi;
use crate::domain::services::gate_checker::GateCheckerApi;
use crate::domain::services::phase_instructions::PhaseInstructionsApi;
use crate::domain::services::plan_finder::PlanFinderApi;
use crate::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use crate::domain::services::question_finder::QuestionFinderApi;
use crate::domain::services::session_log_finder::SessionLogFinderApi;
use crate::domain::services::session_log_follower::SessionLogFollowerApi;
use crate::domain::services::task_finder::TaskFinderApi;
use crate::domain::services::task_lister::{TaskLister, TaskListerApi};
use crate::domain::services::task_status_finder::TaskStatusFinderApi;
use crate::domain::services::timeline_finder::TimelineFinderApi;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::archive_page::ArchivePage;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_summary::TaskSummary;
use crate::domain::task_log::activity_page::ActivityPage;
use crate::views::activity_view::ActivityView;
use crate::views::archive_stats_view::ArchiveStatsView;
use crate::views::archive_view::ArchiveView;
use crate::views::attachment_view::{AttachmentContentView, AttachmentView};
use crate::views::branch_changes_view::BranchChangesView;
use crate::views::comment_view::CommentListView;
use crate::views::config_view::ConfigView;
use crate::views::finding_view::FindingListView;
use crate::views::followed_log_view::FollowedLogView;
use crate::views::gate_view::GateView;
use crate::views::green_gate_view::GreenGateView;
use crate::views::history_view::HistoryView;
use crate::views::instructions_view::InstructionsView;
use crate::views::log_view::{LogListView, LogView};
use crate::views::next_step_view::next_step_command;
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
        Query::FollowedLog { task, name } => Ok(followed_log(services, task, name)?.into()),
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
    let status = services.status_finder.find(&slug)?;
    let (playbook, playbook_problem) = shown_playbook(status.playbook);
    let attachments_dir = services.paths.attachments_dir(&slug);
    let attachments = status
        .attachments
        .into_iter()
        .map(|attachment| AttachmentView::new(attachment, &attachments_dir))
        .collect();
    let view = TaskView {
        changes: status.changes.map(BranchChangesView::from),
        task_dir: Some(services.paths.task_dir(&slug).display().to_string()),
        attachments: Some(attachments),
        plan: status.plan,
        playbook,
        playbook_problem,
        review_round_cap: status.review_round_cap,
        comments_waiting: status.comments_waiting,
        green_gate: status.green_gate.map(GreenGateView::from),
        queued_for_slot: status.queued_for_slot,
        ..status.summary.into()
    };
    Ok(match status.decision_step {
        Some(step) => TaskView {
            next_steps: vec![next_step_command(&step)],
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

fn plan(services: &Services, task: String) -> Result<PlanView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(PlanView::new(&slug, services.plan_finder.find(&slug)?))
}

fn timeline(services: &Services, task: String) -> Result<TimelineView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(TimelineView::new(&slug, services.timeline.find(&slug)?))
}

fn logs(services: &Services, task: String) -> Result<LogListView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(LogListView::new(&slug, services.log_finder.list(&slug)?))
}

fn log(services: &Services, task: String, name: String) -> Result<LogView, ApiError> {
    let slug = TaskSlug::new(task)?;
    let (log, content) = services.log_finder.read(&slug, &name)?;
    Ok(LogView {
        name: log.name,
        content,
    })
}

fn followed_log(
    services: &Services,
    task: String,
    name: Option<String>,
) -> Result<FollowedLogView, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(services.log_follower.follow(&slug, name)?.into())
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
        Err(PlaybookError::Infrastructure(cause)) => (None, Some(format!("{cause:#}"))),
        Err(error) => (None, Some(playbook_error_message(&error))),
    }
}
