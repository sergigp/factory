//! What each command does: validate what was typed, take the lock, call the
//! service and show the result.

use super::command::{
    Command, CommentOutcomeInput, FindingDecision, FindingInput, QuestionAnswer, QuestionInput,
    RiskInput,
};
use super::error::ApiError;
use super::reply::Reply;
use crate::domain::attachment::image_bytes::ImageBytes;
use crate::domain::attachment::media_type::MediaType;
use crate::domain::finding::category::Category;
use crate::domain::finding::decision::Decision;
use crate::domain::finding::finding_draft::FindingDraft;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::finding::severity::Severity;
use crate::domain::question::question_draft::QuestionDraft;
use crate::domain::question::question_id::QuestionId;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome_draft::CommentOutcomeDraft;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::services::comment_recorder::CommentRecorderApi;
use crate::domain::services::factory_initialiser::FactoryInitialiserApi;
use crate::domain::services::finding_fixer::FindingFixerApi;
use crate::domain::services::finding_recorder::FindingRecorderApi;
use crate::domain::services::outcome_reporter::OutcomeReporterApi;
use crate::domain::services::plan_reviewer::PlanReviewerApi;
use crate::domain::services::pull_request_watcher::PullRequestWatcherApi;
use crate::domain::services::question_recorder::QuestionRecorderApi;
use crate::domain::services::readiness_checker::ReadinessCheckerApi;
use crate::domain::services::route_setter::RouteSetterApi;
use crate::domain::services::task_advancer::TaskAdvancerApi;
use crate::domain::services::task_answerer::TaskAnswererApi;
use crate::domain::services::task_approver::TaskApproverApi;
use crate::domain::services::task_attacher::TaskAttacherApi;
use crate::domain::services::task_canceller::TaskCancellerApi;
use crate::domain::services::task_closer::TaskCloserApi;
use crate::domain::services::task_creator::TaskCreatorApi;
use crate::domain::services::task_detacher::TaskDetacherApi;
use crate::domain::services::task_editor::TaskEditorApi;
use crate::domain::services::task_finder::TaskFinderApi;
use crate::domain::services::task_lister::TaskListerApi;
use crate::domain::services::task_numberer::TaskNumbererApi;
use crate::domain::services::task_planner::TaskPlannerApi;
use crate::domain::services::task_remover::TaskRemoverApi;
use crate::domain::services::task_titler::TaskTitlerApi;
use crate::domain::services::task_usage_recorder::TaskUsageRecorderApi;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::views::advance_view::AdvanceView;
use crate::views::attachment_view::AttachmentView;
use crate::views::comment_view::CommentView;
use crate::views::finding_view::{FindingListView, FindingView};
use crate::views::init_view::InitView;
use crate::views::question_view::QuestionView;
use crate::views::remove_view::RemoveView;
use crate::views::task_view::{TaskListView, TaskView};
use crate::wiring::Services;

const MISSING_FEEDBACK: &str = "feedback must not be empty";

/// Runs a command on the project whose services are given. Every command
/// that changes a task holds the task's lock while it reads, changes and
/// saves it.
pub(super) fn execute(services: &Services, command: Command) -> Result<Reply, ApiError> {
    match command {
        Command::Init => init(services),
        Command::Add { description, slug } => add(services, description, slug),
        Command::Plan { task } => on_task(services, task, |slug| {
            shown(services, services.planner.plan(slug)?)
        }),
        Command::Build { task } => on_task(services, task, |slug| {
            shown(services, services.reviewer.build(slug)?)
        }),
        Command::Feedback { task, text } => {
            on_task(services, task, |slug| feedback(services, slug, text))
        }
        Command::Answer {
            task,
            answers,
            decisions,
            comment,
        } => on_task(services, task, |slug| {
            answer(services, slug, answers, decisions, comment)
        }),
        Command::Close { task } => on_task(services, task, |slug| {
            shown(services, services.closer.close(slug)?)
        }),
        Command::Cancel { task, force } => cancel(services, task, force),
        Command::Remove { task } => on_task(services, task, |slug| remove(services, slug)),
        Command::Report {
            task,
            outcome,
            reason,
            risk,
        } => on_task(services, task, |slug| {
            report(services, slug, outcome, reason, risk)
        }),
        Command::Watch { task } => watch(services, task),
        Command::Comment {
            task,
            comment,
            outcome,
        } => comment_on(services, task, comment, outcome),
        Command::Route {
            task,
            route,
            reason,
        } => on_task(services, task, |slug| {
            set_route(services, slug, route, reason)
        }),
        Command::Approve { task } => on_task(services, task, |slug| {
            shown(services, services.approver.approve(slug)?)
        }),
        Command::Advance { task } => on_task(services, task, |slug| {
            Ok(AdvanceView::from(services.advancer.advance(slug)?))
        }),
        Command::QuestionAdd { task, question } => {
            on_task(services, task, |slug| ask(services, slug, question))
        }
        Command::FindingAdd { task, finding } => {
            on_task(services, task, |slug| record(services, slug, finding))
        }
        Command::FindingFixed { task, ids } => {
            on_task(services, task, |slug| mark_fixed(services, slug, ids))
        }
        Command::NumberTasks => number_tasks(services),
        Command::BackfillUsage => backfill_usage(services),
        Command::Title { task } => title(services, task),
        Command::Edit { task, description } => {
            on_task(services, task, |slug| edit(services, slug, description))
        }
        Command::Detach { task, name } => {
            on_task(services, task, |slug| detach(services, slug, name))
        }
        Command::Attach {
            task,
            name,
            media_type,
            content,
        } => on_task(services, task, |slug| {
            attach(services, slug, name, media_type, content)
        }),
    }
}

fn init(services: &Services) -> Result<Reply, ApiError> {
    let initialisation = services.initialiser.initialise()?;
    let readiness = services.readiness.check()?;
    Ok(InitView::new(initialisation, readiness.into(), &services.paths).into())
}

/// Creation is serialised on its own lock, since the slug may not exist
/// yet.
fn add(services: &Services, description: String, slug: Option<String>) -> Result<Reply, ApiError> {
    let _lock = services.lock_creation()?;
    number_unnumbered(services)?;
    let description = TaskDescription::new(description)?;
    let slug = match slug {
        Some(slug) => TaskSlug::new(slug)?,
        None => TaskSlug::from_description(&description)?,
    };
    let task = services.creator.create(slug, description)?;
    Ok(shown(services, task)?.into())
}

/// Numbers the tasks stored without one, each under its own lock. The
/// creation lock is held.
fn number_unnumbered(services: &Services) -> Result<(), ApiError> {
    for (slug, number) in services.numberer.unnumbered()? {
        let _lock = services.lock(&slug)?;
        services.numberer.number(&slug, number)?;
    }
    Ok(())
}

fn number_tasks(services: &Services) -> Result<Reply, ApiError> {
    let _lock = services.lock_creation()?;
    number_unnumbered(services)?;
    Ok(TaskListView::all(services.lister.list()?).into())
}

/// Backfills each unrecorded task under its own lock; answers the task list.
/// One that fails does not stop the others; the first failure is the error.
fn backfill_usage(services: &Services) -> Result<Reply, ApiError> {
    let mut failure = None;
    for slug in services.usage_recorder.unrecorded()? {
        let _lock = services.lock(&slug)?;
        if let Err(error) = services.usage_recorder.backfill(&slug) {
            failure.get_or_insert(error);
        }
    }
    if let Some(error) = failure {
        return Err(error.into());
    }
    Ok(TaskListView::all(services.lister.list()?).into())
}

fn edit(services: &Services, slug: &TaskSlug, description: String) -> Result<TaskView, ApiError> {
    let description = TaskDescription::new(description)?;
    shown(services, services.editor.edit(slug, description)?)
}

fn feedback(services: &Services, slug: &TaskSlug, text: String) -> Result<TaskView, ApiError> {
    let feedback = text.trim().to_string();
    if feedback.is_empty() {
        return Err(ValidationError(MISSING_FEEDBACK.to_string()).into());
    }
    shown(services, services.reviewer.give_feedback(slug, feedback)?)
}

fn answer(
    services: &Services,
    slug: &TaskSlug,
    answers: Vec<QuestionAnswer>,
    decisions: Vec<FindingDecision>,
    comment: Option<String>,
) -> Result<TaskView, ApiError> {
    let answers = answers
        .into_iter()
        .map(|said| Ok((QuestionId::new(&said.question)?, said.answer)))
        .collect::<Result<Vec<(QuestionId, String)>, ValidationError>>()?;
    let decisions = decisions
        .into_iter()
        .map(|said| {
            Ok((
                FindingId::new(&said.finding)?,
                Decision::parse(&said.decision)?,
            ))
        })
        .collect::<Result<Vec<(FindingId, Decision)>, ValidationError>>()?;
    let comment = comment.filter(|comment| !comment.is_empty());
    let task = services
        .answerer
        .answer(slug, &answers, &decisions, comment)?;
    shown(services, task)
}

/// The lock of a removed task is forgotten with its record.
fn remove(services: &Services, slug: &TaskSlug) -> Result<RemoveView, ApiError> {
    let removed = services.remover.remove(slug)?;
    services.forget_lock(slug)?;
    Ok(removed.into())
}

fn report(
    services: &Services,
    slug: &TaskSlug,
    outcome: String,
    reason: Option<String>,
    risk: RiskInput,
) -> Result<TaskView, ApiError> {
    let outcome = Outcome::parse(&outcome)?;
    let risk = RiskReport::from_flags(
        risk.complexity,
        risk.complexity_reason,
        risk.deploy_steps,
        risk.manual_rollback,
    )?;
    shown(
        services,
        services.reporter.report(slug, outcome, reason, risk)?,
    )
}

/// The watch takes the task's lock itself, around what it reads and saves.
fn watch(services: &Services, task: String) -> Result<Reply, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(shown(services, services.watcher.watch(&slug)?)?.into())
}

/// A follow-up outcome creates a task, so the creation lock is taken
/// before the task's own, in the order `add` takes them.
fn comment_on(
    services: &Services,
    task: String,
    comment: String,
    outcome: CommentOutcomeInput,
) -> Result<Reply, ApiError> {
    let _lock = services.lock_creation()?;
    on_task(services, task, |slug| {
        record_comment(services, slug, comment, outcome)
    })
}

fn record_comment(
    services: &Services,
    slug: &TaskSlug,
    comment: String,
    outcome: CommentOutcomeInput,
) -> Result<CommentView, ApiError> {
    let draft = CommentOutcomeDraft {
        comment: CommentId::new(comment)?,
        kind: CommentOutcomeKind::parse(&outcome.outcome)?,
        note: outcome.note,
        reply: outcome.reply,
        finding: outcome.finding.as_deref().map(FindingId::new).transpose()?,
        question: outcome
            .question
            .as_deref()
            .map(QuestionId::new)
            .transpose()?,
    };
    Ok(services.comment_recorder.record(slug, draft)?.into())
}

fn set_route(
    services: &Services,
    slug: &TaskSlug,
    route: String,
    reason: Option<String>,
) -> Result<TaskView, ApiError> {
    let kind = RouteKind::parse(&route)?;
    shown(services, services.route_setter.set(slug, kind, reason)?)
}

fn ask(
    services: &Services,
    slug: &TaskSlug,
    question: QuestionInput,
) -> Result<QuestionView, ApiError> {
    let draft = QuestionDraft {
        question: question.question,
        context: question.context,
        options: question.options,
        recommendation: question.recommendation,
    };
    Ok(services.question_recorder.ask(slug, draft)?.into())
}

fn record(
    services: &Services,
    slug: &TaskSlug,
    finding: FindingInput,
) -> Result<FindingView, ApiError> {
    let draft = FindingDraft {
        severity: Severity::parse(&finding.severity)?,
        category: Category::parse(&finding.category)?,
        location: finding.location,
        summary: finding.summary,
        status: FindingStatus::parse(&finding.status)?,
        risk: finding.risk,
        recommendation: finding
            .recommendation
            .as_deref()
            .map(Decision::parse)
            .transpose()?,
    };
    Ok(services.finding_recorder.record(slug, draft)?.into())
}

fn mark_fixed(
    services: &Services,
    slug: &TaskSlug,
    ids: Vec<String>,
) -> Result<FindingListView, ApiError> {
    let ids = ids
        .iter()
        .map(|id| FindingId::new(id))
        .collect::<Result<Vec<FindingId>, ValidationError>>()?;
    Ok(FindingListView::new(
        slug,
        services.finding_fixer.mark_fixed(slug, &ids)?,
    ))
}

/// Asks for the title with no lock held, then stores it under the task's lock.
fn title(services: &Services, task: String) -> Result<Reply, ApiError> {
    let slug = TaskSlug::new(task)?;
    let task = match services.titler.make(&slug)? {
        Some(made) => {
            let _lock = services.lock(&slug)?;
            services.titler.give(&slug, made)?
        }
        None => services.finder.find(&slug)?,
    };
    Ok(shown(services, task)?.into())
}

/// The image is checked as typed, then stored next to the task's record.
fn attach(
    services: &Services,
    slug: &TaskSlug,
    name: String,
    media_type: String,
    content: Vec<u8>,
) -> Result<AttachmentView, ApiError> {
    let media_type = MediaType::parse(&media_type)?;
    let content = ImageBytes::new(content)?;
    let attachment = services.attacher.attach(slug, &name, media_type, content)?;
    Ok(AttachmentView::new(
        attachment,
        &services.paths.attachments_dir(slug),
    ))
}

/// Answers `Reply::Attachment` with the removed image's view.
fn detach(services: &Services, slug: &TaskSlug, name: String) -> Result<AttachmentView, ApiError> {
    let attachment = services.detacher.detach(slug, &name)?;
    Ok(AttachmentView::new(
        attachment,
        &services.paths.attachments_dir(slug),
    ))
}

/// Changes a task while holding its lock.
fn on_task<T: Into<Reply>>(
    services: &Services,
    task: String,
    change: impl FnOnce(&TaskSlug) -> Result<T, ApiError>,
) -> Result<Reply, ApiError> {
    let slug = TaskSlug::new(task)?;
    let _lock = services.lock(&slug)?;
    Ok(change(&slug)?.into())
}

/// Cancels the task. The canceller takes the task's lock itself, once the
/// agent at work on it stopped.
fn cancel(services: &Services, task: String, force: bool) -> Result<Reply, ApiError> {
    let slug = TaskSlug::new(task)?;
    Ok(shown(services, services.canceller.cancel(&slug, force)?)?.into())
}

/// The task a command just changed, with what a board shows next to it.
fn shown(services: &Services, task: Task) -> Result<TaskView, ApiError> {
    Ok(services.lister.summarise(task)?.into())
}
