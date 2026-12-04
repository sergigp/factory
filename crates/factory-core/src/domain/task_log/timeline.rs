use chrono::{DateTime, NaiveDateTime, Utc};

use super::session_usage::SessionUsage;
use super::task_log_entry::{LoggedCheck, TaskLogEntry, TaskLogEvent};
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;

/// How a session log's name says when the session started.
pub const LOG_TIMESTAMP: &str = "%Y%m%dT%H%M%SZ";

/// What happened to a task and what the factory did with it, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline(pub Vec<TimelineEntry>);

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

/// A session log's start and phase, read from its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStart {
    pub at: DateTime<Utc>,
    pub phase: Phase,
    pub log: String,
    pub usage: Option<SessionUsage>,
}

impl SessionStart {
    /// `<YYYYMMDDTHHMMSSZ>-<phase>.jsonl`, or `…-<phase>-<n>.jsonl` for a
    /// session that started in the same second as another.
    pub fn from_log_name(name: &str) -> Option<Self> {
        let stem = name.strip_suffix(".jsonl")?;
        let (stamp, rest) = stem.split_once('-')?;
        let at = NaiveDateTime::parse_from_str(stamp, LOG_TIMESTAMP).ok()?;
        let phase = Phase::parse(rest).or_else(|| {
            let (phase, n) = rest.rsplit_once('-')?;
            n.parse::<u32>().ok().and_then(|_| Phase::parse(phase))
        })?;
        Some(Self {
            at: at.and_utc(),
            phase,
            log: name.to_string(),
            usage: None,
        })
    }

    pub fn with_usage(self, usage: Option<SessionUsage>) -> Self {
        Self { usage, ..self }
    }

    /// Which of the sessions that started in its second it is: 1 for
    /// `<stem>.jsonl`, `n` for `<stem>-<n>.jsonl`.
    fn number(&self) -> u32 {
        let stem = self.log.strip_suffix(".jsonl").unwrap_or(&self.log);
        stem.rsplit_once('-')
            .and_then(|(_, n)| n.parse().ok())
            .unwrap_or(1)
    }
}

impl Timeline {
    /// Oldest first, factory log before history on a tie; `agent started`
    /// dropped.
    pub fn merge(
        history: Vec<HistoryEntry>,
        log: Vec<TaskLogEntry>,
        sessions: Vec<SessionStart>,
    ) -> Self {
        let sessions = TimelineEntry::sessions(sessions, &history, &log);
        let history = history
            .into_iter()
            .filter(|entry| !entry.is_agent_start())
            .map(TimelineEntry::History);
        let mut entries: Vec<TimelineEntry> = sessions
            .into_iter()
            .chain(log.into_iter().filter_map(TimelineEntry::logged))
            .chain(history)
            .collect();
        entries.sort_by_key(TimelineEntry::at);
        Self(entries)
    }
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
    fn sessions(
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
    fn logged(entry: TaskLogEntry) -> Option<Self> {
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
