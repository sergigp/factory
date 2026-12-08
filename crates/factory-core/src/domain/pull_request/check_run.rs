use super::check_conclusion::CheckConclusion;
use super::check_status::CheckStatus;

/// A check of a pull request's head as GitHub reports it: a check run or
/// a commit status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRun {
    pub name: String,
    /// None when GitHub says neither.
    pub status: Option<CheckStatus>,
    /// None while the check has not concluded, or when GitHub says none.
    pub conclusion: Option<CheckConclusion>,
}
