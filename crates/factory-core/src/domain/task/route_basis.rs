use serde::{Deserialize, Serialize};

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
