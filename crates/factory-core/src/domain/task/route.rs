use serde::{Deserialize, Serialize};

use super::complexity::Complexity;
use super::route_evidence::RouteEvidence;
use super::route_kind::RouteKind;
use super::route_reason::RouteReason;
use crate::domain::config::auto_merge::AutoMerge;

/// What a route was decided on: the pull request's head commit and how
/// many risks had been reported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RouteBasis {
    pub head: String,
    pub reports: usize,
}

/// Whether a task's pull request merges alone, and why not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Route {
    pub kind: RouteKind,
    pub reasons: Vec<RouteReason>,
    pub set_by_person: bool,
    pub basis: RouteBasis,
}

impl Route {
    /// The route from the evidence; a human previous route stays human with
    /// its reasons, unless a person set it auto.
    pub fn decide(previous: Option<&Route>, evidence: &RouteEvidence, limit: AutoMerge) -> Route {
        Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: false,
            basis: evidence.basis.clone(),
        }
    }

    pub fn forced_human(
        previous: Option<&Route>,
        reason: Option<String>,
        basis: RouteBasis,
    ) -> Route {
        let kept = previous
            .filter(|route| route.kind == RouteKind::Human)
            .map(|route| route.reasons.clone())
            .unwrap_or_default();
        let forced = RouteReason::ForcedByPerson { reason };
        Route {
            kind: RouteKind::Human,
            reasons: [kept, vec![forced]].concat(),
            set_by_person: true,
            basis,
        }
    }

    /// Err with the reasons that keep it human.
    pub fn set_auto(evidence: &RouteEvidence, limit: AutoMerge) -> Result<Route, Vec<RouteReason>> {
        let reasons = rules_applying(evidence, limit);
        match reasons.is_empty() {
            true => Ok(Route {
                kind: RouteKind::Auto,
                reasons: vec![],
                set_by_person: true,
                basis: evidence.basis.clone(),
            }),
            false => Err(reasons),
        }
    }

    pub fn is_decided_on(&self, basis: &RouteBasis) -> bool {
        &self.basis == basis
    }
}

/// Every rule that keeps a route human on this evidence: the project's
/// limit first, then the hard rules.
fn rules_applying(evidence: &RouteEvidence, limit: AutoMerge) -> Vec<RouteReason> {
    let last_risk = evidence.last_risk.as_ref();
    let human_paths = evidence
        .human_paths
        .iter()
        .map(|(file, glob)| RouteReason::HumanPath {
            file: file.clone(),
            glob: glob.clone(),
        });
    let deploy_steps = last_risk
        .filter(|risk| risk.deploy_steps)
        .map(|_| RouteReason::DeploySteps);
    let manual_rollback = last_risk
        .filter(|risk| risk.manual_rollback)
        .map(|_| RouteReason::ManualRollback);
    let decided = evidence
        .decided_findings
        .iter()
        .map(|finding| RouteReason::FindingDecided {
            finding: finding.clone(),
        });
    let revised =
        evidence
            .revised_findings
            .iter()
            .map(|(finding, severity)| RouteReason::RevisedFinding {
                finding: finding.clone(),
                severity: *severity,
            });
    let checks = evidence
        .failed_human_checks
        .iter()
        .map(|check| RouteReason::HumanCheckFailed {
            check: check.clone(),
        });
    limit_rule(evidence.highest_complexity, limit)
        .into_iter()
        .chain(human_paths)
        .chain(deploy_steps)
        .chain(manual_rollback)
        .chain(decided)
        .chain(revised)
        .chain(checks)
        .collect()
}

/// Why the project's `auto_merge` keeps the route human, if it does.
fn limit_rule(complexity: Option<Complexity>, limit: AutoMerge) -> Option<RouteReason> {
    match (limit, complexity) {
        (AutoMerge::Never, _) => Some(RouteReason::AutoMergeNever),
        (_, None) => Some(RouteReason::NoComplexity),
        (_, Some(complexity)) if !limit.allows(complexity) => {
            Some(RouteReason::AboveLimit { complexity, limit })
        }
        (_, Some(_)) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::finding::severity::Severity;
    use crate::domain::task::risk_report::RiskReport;

    #[test]
    fn it_should_refuse_auto_while_a_rule_applies() {
        let evidence = RouteEvidence {
            highest_complexity: Some(Complexity::Low),
            last_risk: Some(RiskReport {
                deploy_steps: true,
                manual_rollback: true,
                ..low_risk()
            }),
            human_paths: vec![("migrations/1.sql".to_string(), "migrations/**".to_string())],
            decided_findings: vec![FindingId::new("F2").unwrap()],
            revised_findings: vec![(FindingId::new("F3").unwrap(), Severity::Medium)],
            failed_human_checks: vec!["coverage".to_string()],
            basis: RouteBasis::default(),
        };

        let route = Route::set_auto(&evidence, AutoMerge::Never);

        assert_eq!(
            route,
            Err(vec![
                RouteReason::AutoMergeNever,
                RouteReason::HumanPath {
                    file: "migrations/1.sql".to_string(),
                    glob: "migrations/**".to_string(),
                },
                RouteReason::DeploySteps,
                RouteReason::ManualRollback,
                RouteReason::FindingDecided {
                    finding: FindingId::new("F2").unwrap(),
                },
                RouteReason::RevisedFinding {
                    finding: FindingId::new("F3").unwrap(),
                    severity: Severity::Medium,
                },
                RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                },
            ])
        );
    }

    fn low_risk() -> RiskReport {
        RiskReport {
            complexity: Complexity::Low,
            reason: "a one-line fix".to_string(),
            deploy_steps: false,
            manual_rollback: false,
        }
    }
}
