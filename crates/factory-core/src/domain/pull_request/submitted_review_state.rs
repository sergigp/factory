/// The state of a review of a pull request, as GitHub reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmittedReviewState {
    Approved,
    ChangesRequested,
    Commented,
    /// Dismissed, pending (not submitted yet), or a state the factory
    /// does not know.
    Other,
}
