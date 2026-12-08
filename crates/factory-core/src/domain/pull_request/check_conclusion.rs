/// What a check concluded, as GitHub reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckConclusion {
    Success,
    /// Failed, errored, cancelled, timed out, needs an action, or could
    /// not start.
    Failure,
    Skipped,
    Neutral,
    /// A conclusion the factory does not know, such as `STALE`.
    Unknown,
}
