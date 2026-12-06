/// A submitted review's state that decides: `COMMENTED`, `DISMISSED` and
/// `PENDING` reviews are no decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewDecisionKind {
    Approved,
    ChangesRequested,
}
