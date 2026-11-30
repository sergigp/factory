use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::phase::Phase;

/// One thing that happened to a task. `from` and `to` are equal when the
/// task stayed in its phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at: DateTime<Utc>,
    pub event: String,
    pub from: Phase,
    pub to: Phase,
    pub note: Option<String>,
}
