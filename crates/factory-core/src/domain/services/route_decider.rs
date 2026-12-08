use std::sync::Arc;

use crate::domain::config::review_config::ReviewConfig;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::severity::Severity;
use crate::domain::gate::gate_check::GateCheck;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::task::errors::TaskError;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_evidence::RouteEvidence;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::shell_check_runner::CheckRunner;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

pub struct RouteDecider {
    configs: Arc<dyn ConfigRepository>,
    findings: Arc<dyn FindingRepository>,
    comments: Arc<dyn CommentRepository>,
    checks: Arc<dyn CheckRunner>,
}

impl RouteDecider {
    pub fn new(
        configs: Arc<dyn ConfigRepository>,
        findings: Arc<dyn FindingRepository>,
        comments: Arc<dyn CommentRepository>,
        checks: Arc<dyn CheckRunner>,
    ) -> Self {
        Self {
            configs,
            findings,
            comments,
            checks,
        }
    }
}

pub trait RouteDeciderApi: Send + Sync {
    /// Gathers the evidence (findings, comment outcomes, human paths, human
    /// checks) and decides the task's route.
    fn decide(&self, task: &Task, review: &PullRequestReview) -> Result<Route, TaskError>;
    /// The cheap part of the evidence (head, report count, findings that
    /// needed a decision, finding outcomes), without running human checks.
    fn basis(&self, task: &Task, review: &PullRequestReview) -> Result<RouteBasis, TaskError>;
    /// The route a person's `auto` gives, evaluated afresh; fails with
    /// `HumanRouteRequired` while a rule applies.
    fn set_auto(&self, task: &Task, review: Option<&PullRequestReview>)
    -> Result<Route, TaskError>;
}

impl RouteDeciderApi for RouteDecider {
    fn decide(&self, task: &Task, review: &PullRequestReview) -> Result<Route, TaskError> {
        let review_config = self.review_config()?;
        let evidence = self.evidence(task, Some(review), &review_config)?;
        Ok(Route::decide(
            task.route.as_ref(),
            &evidence,
            review_config.auto_merge,
        ))
    }

    fn basis(&self, task: &Task, review: &PullRequestReview) -> Result<RouteBasis, TaskError> {
        self.basis_of(task, Some(review))
    }

    fn set_auto(
        &self,
        task: &Task,
        review: Option<&PullRequestReview>,
    ) -> Result<Route, TaskError> {
        let review_config = self.review_config()?;
        let evidence = self.evidence(task, review, &review_config)?;
        Route::set_auto(&evidence, review_config.auto_merge).map_err(|reasons| {
            TaskError::HumanRouteRequired(
                reasons
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })
    }
}

impl RouteDecider {
    fn review_config(&self) -> Result<ReviewConfig, TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        Ok(config.review)
    }

    /// What the route of `task` is decided on.
    fn evidence(
        &self,
        task: &Task,
        review: Option<&PullRequestReview>,
        config: &ReviewConfig,
    ) -> Result<RouteEvidence, TaskError> {
        let files = review.map(|review| review.files.as_slice()).unwrap_or(&[]);
        let basis = self.basis_of(task, review)?;
        Ok(RouteEvidence {
            highest_complexity: task.highest_complexity(),
            last_risk: task
                .reported_risks
                .last()
                .map(|reported| reported.risk.clone()),
            human_paths: config.touched_human_paths(files),
            decided_findings: basis.decided_findings.clone(),
            revised_findings: basis.revised_findings.clone(),
            failed_human_checks: self.failed_human_checks(&task.slug, config)?,
            basis,
        })
    }

    /// The head, the report count, the findings that needed a decision and
    /// the findings revise recorded as outcomes above low.
    fn basis_of(
        &self,
        task: &Task,
        review: Option<&PullRequestReview>,
    ) -> Result<RouteBasis, TaskError> {
        let findings = self.findings.list(&task.slug)?;
        Ok(RouteBasis {
            head: review
                .map(|review| review.pull_request.head.clone())
                .unwrap_or_default(),
            reports: task.reported_risks.len(),
            decided_findings: findings
                .iter()
                .filter(|finding| finding.asked_human)
                .map(|finding| finding.id)
                .collect(),
            revised_findings: self.revised_findings(&task.slug, &findings)?,
        })
    }

    /// The findings revise recorded as comment outcomes, above low.
    fn revised_findings(
        &self,
        slug: &TaskSlug,
        findings: &[Finding],
    ) -> Result<Vec<(FindingId, Severity)>, TaskError> {
        Ok(self
            .comments
            .list(slug)?
            .iter()
            .filter_map(|comment| comment.outcome.as_ref())
            .filter(|outcome| outcome.kind == CommentOutcomeKind::Finding)
            .filter_map(|outcome| outcome.finding.as_ref())
            .filter_map(|id| findings.iter().find(|finding| &finding.id == id))
            // Severity is ordered from the worst: above low is before it.
            .filter(|finding| finding.severity < Severity::Low)
            .map(|finding| (finding.id, finding.severity))
            .collect())
    }

    /// The names of the project's human checks that fail on the task.
    fn failed_human_checks(
        &self,
        slug: &TaskSlug,
        config: &ReviewConfig,
    ) -> Result<Vec<String>, TaskError> {
        config
            .human_checks_for(slug)
            .iter()
            .map(|check| {
                self.checks
                    .run(slug, check)
                    .map(|run| run.unwrap_or_else(|| GateCheck::worktree_missing(&check.name)))
            })
            .filter_map(|result| match result {
                Ok(check) if check.passed => None,
                Ok(check) => Some(Ok(check.name)),
                Err(error) => Some(Err(TaskError::from(error))),
            })
            .collect()
    }
}
