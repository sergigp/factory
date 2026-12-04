//! What each command does: validate what was typed, take the lock, call the
//! service and show the result.

use super::command::{Command, FindingDecision, FindingInput, QuestionAnswer, QuestionInput};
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
use crate::domain::services::factory_initialiser::FactoryInitialiserApi;
use crate::domain::services::finding_fixer::FindingFixerApi;
use crate::domain::services::finding_recorder::FindingRecorderApi;
use crate::domain::services::outcome_reporter::OutcomeReporterApi;
use crate::domain::services::plan_reviewer::PlanReviewerApi;
use crate::domain::services::question_recorder::QuestionRecorderApi;
use crate::domain::services::readiness_checker::ReadinessCheckerApi;
use crate::domain::services::task_advancer::TaskAdvancerApi;
use crate::domain::services::task_answerer::TaskAnswererApi;
use crate::domain::services::task_attacher::TaskAttacherApi;
use crate::domain::services::task_canceller::TaskCancellerApi;
use crate::domain::services::task_closer::TaskCloserApi;
use crate::domain::services::task_creator::TaskCreatorApi;
use crate::domain::services::task_editor::TaskEditorApi;
use crate::domain::services::task_finder::TaskFinderApi;
use crate::domain::services::task_lister::TaskListerApi;
use crate::domain::services::task_planner::TaskPlannerApi;
use crate::domain::services::task_remover::TaskRemoverApi;
use crate::domain::services::task_titler::TaskTitlerApi;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::views::advance_view::AdvanceView;
use crate::views::attachment_view::AttachmentView;
use crate::views::finding_view::{FindingListView, FindingView};
use crate::views::init_view::InitView;
use crate::views::question_view::QuestionView;
use crate::views::remove_view::RemoveView;
use crate::views::task_view::TaskView;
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
        Command::Cancel { task, force } => on_task(services, task, |slug| {
            shown(services, services.canceller.cancel(slug, force)?)
        }),
        Command::Remove { task } => on_task(services, task, |slug| remove(services, slug)),
        Command::Report {
            task,
            outcome,
            reason,
        } => on_task(services, task, |slug| {
            report(services, slug, outcome, reason)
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
        Command::Title { task } => title(services, task),
        Command::Edit { task, description } => {
            on_task(services, task, |slug| edit(services, slug, description))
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
    let description = TaskDescription::new(description)?;
    let slug = match slug {
        Some(slug) => TaskSlug::new(slug)?,
        None => TaskSlug::from_description(&description)?,
    };
    let task = services.creator.create(slug, description)?;
    Ok(shown(services, task)?.into())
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
) -> Result<TaskView, ApiError> {
    let outcome = Outcome::parse(&outcome)?;
    shown(services, services.reporter.report(slug, outcome, reason)?)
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

/// The task a command just changed, with what a board shows next to it.
fn shown(services: &Services, task: Task) -> Result<TaskView, ApiError> {
    Ok(services.lister.summarise(task)?.into())
}
