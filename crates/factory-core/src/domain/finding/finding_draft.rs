use super::category::Category;
use super::decision::Decision;
use super::finding_status::FindingStatus;
use super::severity::Severity;

/// A finding as an agent describes it, before the factory names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingDraft {
    pub severity: Severity,
    pub category: Category,
    pub location: String,
    pub summary: String,
    pub status: FindingStatus,
    pub risk: Option<String>,
    pub recommendation: Option<Decision>,
}
