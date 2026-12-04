/// What one agent session used, as its log's final result line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionUsage {
    pub cost_micros: u64,
    pub output_tokens: u64,
    pub cache_write_tokens: u64,
}

impl SessionUsage {
    /// From the last line of `tail` that is a JSON object with `type`
    /// `result` and every field; None otherwise.
    pub fn from_log_tail(_tail: &str) -> Option<Self> {
        None
    }
}
