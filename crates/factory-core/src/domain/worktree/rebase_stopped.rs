/// A rebase or a push of a task's branch that could not be done: a
/// conflict, uncommitted files or a refused push. Bringing the branch up to
/// date is then a revise round's work; any other failure is not.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct RebaseStopped(pub String);
