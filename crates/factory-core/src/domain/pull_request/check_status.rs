/// Where a check of the head is, as GitHub reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    /// Queued, running, waiting, or a commit status still expected.
    Pending,
    Completed,
}
