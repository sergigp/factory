use serde::{Deserialize, Serialize};

use super::complexity::Complexity;
use super::route_evidence::RouteEvidence;
use super::route_kind::RouteKind;
use super::route_reason::RouteReason;
use crate::domain::config::auto_merge::AutoMerge;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::severity::Severity;

/// What a route was decided on; a watch decides again when any field
/// differs: the pull request's head commit, how many risks had been
/// reported, the findings that needed a decision and the findings revise
/// recorded as comment outcomes above low.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RouteBasis {
    pub head: String,
    pub reports: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decided_findings: Vec<FindingId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revised_findings: Vec<(FindingId, Severity)>,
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
        let applying = rules_applying(evidence, limit);
        let basis = evidence.basis.clone();
        match previous.filter(|route| route.kind == RouteKind::Human) {
            Some(human) => {
                let added = applying
                    .into_iter()
                    .filter(|reason| !human.reasons.contains(reason));
                Route {
                    kind: RouteKind::Human,
                    reasons: human.reasons.iter().cloned().chain(added).collect(),
                    set_by_person: human.set_by_person,
                    basis,
                }
            }
            None => Route {
                kind: match applying.is_empty() {
                    true => RouteKind::Auto,
                    false => RouteKind::Human,
                },
                reasons: applying,
                set_by_person: false,
                basis,
            },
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
        .map(|finding| RouteReason::FindingDecided { finding: *finding });
    let revised =
        evidence
            .revised_findings
            .iter()
            .map(|(finding, severity)| RouteReason::RevisedFinding {
                finding: *finding,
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

    #[test]
    fn it_should_decide_auto_if_no_rule_applies() {
        let route = Route::decide(None, &clean(), AutoMerge::High);

        assert_eq!(route, routed(RouteKind::Auto, vec![]));
    }

    #[test]
    fn it_should_decide_human_for_each_hard_rule() {
        let rules = [
            RouteEvidence {
                human_paths: vec![("migrations/1.sql".to_string(), "migrations/**".to_string())],
                ..clean()
            },
            RouteEvidence {
                last_risk: Some(RiskReport {
                    deploy_steps: true,
                    ..low_risk()
                }),
                ..clean()
            },
            RouteEvidence {
                last_risk: Some(RiskReport {
                    manual_rollback: true,
                    ..low_risk()
                }),
                ..clean()
            },
            RouteEvidence {
                decided_findings: vec![FindingId::new("F2").unwrap()],
                ..clean()
            },
            RouteEvidence {
                revised_findings: vec![(FindingId::new("F4").unwrap(), Severity::Medium)],
                ..clean()
            },
            RouteEvidence {
                failed_human_checks: vec!["coverage".to_string()],
                ..clean()
            },
        ];

        let reasons = rules.map(|evidence| Route::decide(None, &evidence, AutoMerge::High).reasons);

        assert_eq!(
            reasons,
            [
                vec![RouteReason::HumanPath {
                    file: "migrations/1.sql".to_string(),
                    glob: "migrations/**".to_string(),
                }],
                vec![RouteReason::DeploySteps],
                vec![RouteReason::ManualRollback],
                vec![RouteReason::FindingDecided {
                    finding: FindingId::new("F2").unwrap(),
                }],
                vec![RouteReason::RevisedFinding {
                    finding: FindingId::new("F4").unwrap(),
                    severity: Severity::Medium,
                }],
                vec![RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                }],
            ]
        );
    }

    #[test]
    fn it_should_decide_human_above_the_limit_or_with_never() {
        let medium = RouteEvidence {
            highest_complexity: Some(Complexity::Medium),
            ..clean()
        };
        let unreported = RouteEvidence {
            highest_complexity: None,
            ..clean()
        };

        let routes = [
            Route::decide(None, &medium, AutoMerge::Low),
            Route::decide(None, &medium, AutoMerge::Never),
            Route::decide(None, &unreported, AutoMerge::High),
            Route::decide(None, &medium, AutoMerge::Medium),
        ];

        assert_eq!(
            routes,
            [
                routed(
                    RouteKind::Human,
                    vec![RouteReason::AboveLimit {
                        complexity: Complexity::Medium,
                        limit: AutoMerge::Low,
                    }]
                ),
                routed(RouteKind::Human, vec![RouteReason::AutoMergeNever]),
                routed(RouteKind::Human, vec![RouteReason::NoComplexity]),
                routed(RouteKind::Auto, vec![]),
            ]
        );
    }

    #[test]
    fn it_should_keep_a_human_route_and_add_its_new_reasons() {
        let checked = routed(
            RouteKind::Human,
            vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
        );
        let deploy = RouteEvidence {
            last_risk: Some(RiskReport {
                deploy_steps: true,
                ..low_risk()
            }),
            ..clean()
        };

        let route = Route::decide(Some(&checked), &deploy, AutoMerge::High);

        assert_eq!(
            route,
            routed(
                RouteKind::Human,
                vec![
                    RouteReason::HumanCheckFailed {
                        check: "coverage".to_string(),
                    },
                    RouteReason::DeploySteps,
                ]
            )
        );
    }

    #[test]
    fn it_should_start_afresh_after_a_person_set_auto() {
        let set_auto = Route {
            set_by_person: true,
            ..routed(RouteKind::Auto, vec![])
        };
        let checked = RouteEvidence {
            failed_human_checks: vec!["coverage".to_string()],
            ..clean()
        };

        let routes = [
            Route::decide(Some(&set_auto), &clean(), AutoMerge::High),
            Route::decide(Some(&set_auto), &checked, AutoMerge::High),
        ];

        assert_eq!(
            routes,
            [
                routed(RouteKind::Auto, vec![]),
                routed(
                    RouteKind::Human,
                    vec![RouteReason::HumanCheckFailed {
                        check: "coverage".to_string(),
                    }]
                ),
            ]
        );
    }

    /// Evidence of a low pull request no rule applies to.
    fn clean() -> RouteEvidence {
        RouteEvidence {
            highest_complexity: Some(Complexity::Low),
            last_risk: Some(low_risk()),
            ..RouteEvidence::default()
        }
    }

    fn routed(kind: RouteKind, reasons: Vec<RouteReason>) -> Route {
        Route {
            kind,
            reasons,
            set_by_person: false,
            basis: RouteBasis::default(),
        }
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
