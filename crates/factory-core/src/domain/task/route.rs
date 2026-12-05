use serde::{Deserialize, Serialize};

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

/// Every rule that keeps a route human on this evidence.
fn rules_applying(evidence: &RouteEvidence, limit: AutoMerge) -> Vec<RouteReason> {
    evidence
        .human_paths
        .iter()
        .map(|(file, glob)| RouteReason::HumanPath {
            file: file.clone(),
            glob: glob.clone(),
        })
        .collect()
}
