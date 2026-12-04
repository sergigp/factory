use chrono::{DateTime, Utc};

use super::history_entry::HistoryEntry;
use super::outcome::Outcome;
use super::phase::Phase;
use super::task::{AGENT_STALLED, ANSWERED, GATE_FAILED, WORKTREE_MISSING};

/// A clock that has not run.
const STOPPED: PhaseClock = PhaseClock {
    seconds: 0,
    since: None,
};

/// How long a task has spent in its current phase while not blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseClock {
    /// Whole seconds counted before `since`.
    pub seconds: u64,
    /// When the clock last started; None while it is stopped.
    pub since: Option<DateTime<Utc>>,
}

impl PhaseClock {
    /// Replays `history` from the task's latest entry into `phase` (from != to;
    /// the first entry when there is none): starts on entering, unless the entry
    /// is a plan gap; stops on needs-human, worktree missing, and a gate failed or
    /// agent stalled that passes `phase.round_cap()` (counted since the phase
    /// entry or the last answer); starts again on answered.
    pub fn replay(phase: Phase, history: &[HistoryEntry]) -> Self {
        let entered = history
            .iter()
            .rposition(|entry| entry.to == phase && entry.from != entry.to)
            .unwrap_or(0);
        let mut entries = history.iter().skip(entered);
        let clock = entries
            .next()
            .filter(|entry| entry.event != Outcome::PlanGap.as_str())
            .map(|entry| Self::started_at(0, entry.at))
            .unwrap_or(STOPPED);
        let cap = phase.round_cap();
        entries
            .fold((clock, 0), |(clock, rounds), entry| {
                clock.after(entry, rounds, cap)
            })
            .0
    }

    fn started_at(seconds: u64, at: DateTime<Utc>) -> Self {
        Self {
            seconds,
            since: Some(at),
        }
    }

    /// The clock once `entry` happened, with the rounds failed since the
    /// phase entry or the last answer.
    fn after(self, entry: &HistoryEntry, rounds: u32, cap: Option<u32>) -> (Self, u32) {
        match entry.event.as_str() {
            GATE_FAILED | AGENT_STALLED => {
                let rounds = rounds + 1;
                let passed = cap.is_some_and(|cap| rounds > cap);
                let clock = if passed {
                    self.stopped_at(entry.at)
                } else {
                    self
                };
                (clock, rounds)
            }
            ANSWERED => (self.started_again_at(entry.at), 0),
            WORKTREE_MISSING => (self.stopped_at(entry.at), rounds),
            event if event == Outcome::NeedsHuman.as_str() => (self.stopped_at(entry.at), rounds),
            _ => (self, rounds),
        }
    }

    /// Starts the clock again at `at`; a running clock keeps running.
    fn started_again_at(self, at: DateTime<Utc>) -> Self {
        match self.since {
            Some(_) => self,
            None => Self::started_at(self.seconds, at),
        }
    }

    /// Stops the clock at `at`, counting the time it ran; a stopped clock
    /// stays as it is.
    fn stopped_at(self, at: DateTime<Utc>) -> Self {
        match self.since {
            Some(since) => Self {
                seconds: self.seconds + u64::try_from((at - since).num_seconds()).unwrap_or(0),
                since: None,
            },
            None => self,
        }
    }
}
