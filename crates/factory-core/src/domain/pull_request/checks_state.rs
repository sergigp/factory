/// The checks of a pull request's head commit, together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecksState {
    Passed,
    Pending,
    /// The names of the checks that failed.
    Failed(Vec<String>),
}
