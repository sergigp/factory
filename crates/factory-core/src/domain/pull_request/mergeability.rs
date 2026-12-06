/// Whether GitHub says a pull request merges into its base branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mergeability {
    Mergeable,
    Conflicting,
    /// GitHub has not computed it yet.
    Unknown,
}
