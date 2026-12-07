use serde::{Deserialize, Serialize};

use super::stall_exit::StallExit;
use super::waiting_on::WaitingOn;

/// What a history entry means beyond its event, for the events whose
/// meaning is more than their name: how a stalled agent ended, and what a
/// task stopped for a human waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum HistoryDetails {
    AgentStalled { exit: StallExit },
    Waiting { on: WaitingOn },
}
