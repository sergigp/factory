/// One file in a task's agent logs, by its name, without its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLog {
    /// The log's file name: when the session started and its phase.
    pub name: String,
    pub bytes: u64,
}
