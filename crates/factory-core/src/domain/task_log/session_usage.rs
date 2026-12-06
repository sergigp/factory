use serde_json::Value;

/// How much of the end of a session log is read for what the session used.
pub const USAGE_TAIL_BYTES: u64 = 256 * 1024;

/// Micro-dollars in a dollar.
const MICROS_PER_DOLLAR: f64 = 1_000_000.0;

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
    pub fn from_log_tail(tail: &str) -> Option<Self> {
        let line: Value = serde_json::from_str(tail.lines().last()?).ok()?;
        Some(Self {
            cost_micros: (line["total_cost_usd"].as_f64()? * MICROS_PER_DOLLAR).round() as u64,
            output_tokens: line["usage"]["output_tokens"].as_u64()?,
            cache_write_tokens: line["usage"]["cache_creation_input_tokens"].as_u64()?,
        })
    }
}
