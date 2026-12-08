/// One file in a task's agent logs, by its name, without its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLog {
    /// The log's file name: when the session started and its phase.
    pub name: String,
    pub bytes: u64,
}

impl SessionLog {
    /// The logs in the order their sessions started: by name, a session
    /// numbered for starting in the same second as another after it.
    pub fn in_session_order(mut logs: Vec<SessionLog>) -> Vec<SessionLog> {
        logs.sort_by(|a, b| session_order(&a.name).cmp(&session_order(&b.name)));
        logs
    }
}

/// Where a log's session comes among the task's: `<stem>.jsonl` is the
/// first of its second, `<stem>-<n>.jsonl` the n-th.
fn session_order(name: &str) -> (&str, u32) {
    let stem = name.strip_suffix(".jsonl").unwrap_or(name);
    stem.rsplit_once('-')
        .and_then(|(first, n)| n.parse().ok().map(|n| (first, n)))
        .unwrap_or((stem, 1))
}
