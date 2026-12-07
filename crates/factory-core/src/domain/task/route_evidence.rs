use super::complexity::Complexity;
use super::risk_report::RiskReport;
use super::route_basis::RouteBasis;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::severity::Severity;

/// What the route of a task is decided on, gathered from its reports,
/// findings, comments, pull request and human checks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RouteEvidence {
    pub highest_complexity: Option<Complexity>,
    pub last_risk: Option<RiskReport>,
    /// (file, glob)
    pub human_paths: Vec<(String, String)>,
    pub decided_findings: Vec<FindingId>,
    pub revised_findings: Vec<(FindingId, Severity)>,
    pub failed_human_checks: Vec<String>,
    pub basis: RouteBasis,
}
