use chrono::{DateTime, Utc};

use super::logged_check::LoggedCheck;
use super::session_start::SessionStart;
use super::session_usage::SessionUsage;
use super::task_log_entry::TaskLogEntry;
use super::task_log_event::TaskLogEvent;
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimelineEntry {
    History(HistoryEntry),
    Session {
        at: DateTime<Utc>,
        phase: Phase,
        log: String,
        ended: Option<String>,
        seconds: Option<u64>,
        outcome: Option<Outcome>,
        usage: Option<SessionUsage>,
    },
    Gate {
        at: DateTime<Utc>,
        phase: Phase,
        passed: bool,
        checks: Vec<LoggedCheck>,
    },
    RunFailed {
        at: DateTime<Utc>,
        phase: Phase,
        message: String,
    },
}

impl TimelineEntry {
    pub fn at(&self) -> DateTime<Utc> {
        match self {
            Self::History(entry) => entry.at,
            Self::Session { at, .. } | Self::Gate { at, .. } | Self::RunFailed { at, .. } => *at,
        }
    }

    /// Each session, with how it ended when its end is in the log, and
    /// what its agent reported: up to its end, or without one, before the
    /// next session started.
    pub(super) fn sessions(
        mut starts: Vec<SessionStart>,
        history: &[HistoryEntry],
        log: &[TaskLogEntry],
    ) -> Vec<Self> {
        starts.sort_by_key(|start| (start.at, start.number()));
        let nexts: Vec<Option<DateTime<Utc>>> = starts
            .iter()
            .skip(1)
            .map(|next| Some(next.at))
            .chain(std::iter::once(None))
            .collect();
        starts
            .into_iter()
            .zip(nexts)
            .map(|(start, next)| Self::session(start, next, history, log))
            .collect()
    }

    fn session(
        start: SessionStart,
        next: Option<DateTime<Utc>>,
        history: &[HistoryEntry],
        log: &[TaskLogEntry],
    ) -> Self {
        let end = log.iter().find_map(|entry| match &entry.event {
            TaskLogEvent::SessionEnded {
                log,
                ended,
                seconds,
                ..
            } if *log == start.log => Some((entry.at, ended.clone(), *seconds)),
            _ => None,
        });
        let within = |at: DateTime<Utc>| match (&end, next) {
            (Some((ended_at, _, _)), _) => at <= *ended_at,
            (None, Some(next)) => at < next,
            (None, None) => true,
        };
        let outcome = history
            .iter()
            .filter(|entry| entry.at >= start.at && within(entry.at))
            .find_map(HistoryEntry::reported_outcome);
        Self::Session {
            at: start.at,
            phase: start.phase,
            log: start.log,
            ended: end.as_ref().map(|(_, ended, _)| ended.clone()),
            seconds: end.map(|(_, _, seconds)| seconds),
            outcome,
            usage: start.usage,
        }
    }

    /// The entry a factory log entry stands for, if it stands for one.
    pub(super) fn logged(entry: TaskLogEntry) -> Option<Self> {
        let TaskLogEntry { at, phase, event } = entry;
        match event {
            TaskLogEvent::RunFailed { message } => Some(Self::RunFailed { at, phase, message }),
            TaskLogEvent::Gate { passed, checks } => Some(Self::Gate {
                at,
                phase,
                passed,
                checks,
            }),
            TaskLogEvent::SessionEnded { .. } => None,
        }
    }
}
