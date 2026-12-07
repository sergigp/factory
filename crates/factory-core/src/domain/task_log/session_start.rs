use chrono::{DateTime, NaiveDateTime, Utc};

use super::session_usage::SessionUsage;
use crate::domain::task::phase::Phase;

/// How a session log's name says when the session started.
pub const LOG_TIMESTAMP: &str = "%Y%m%dT%H%M%SZ";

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
    pub(super) fn number(&self) -> u32 {
        let stem = self.log.strip_suffix(".jsonl").unwrap_or(&self.log);
        stem.rsplit_once('-')
            .and_then(|(_, n)| n.parse().ok())
            .unwrap_or(1)
    }
}
