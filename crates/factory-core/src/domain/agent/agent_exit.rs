use std::fmt;

use chrono::{DateTime, SecondsFormat, Utc};

/// How an agent's session ended. It says nothing about the work: what the
/// agent reported to the factory is the only record of that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentExit {
    Completed,
    /// The process ended with this status, or was killed by a signal.
    Failed(Option<i32>),
    TimedOut,
    /// Claude's usage limit was reached: when it resets, if the log says.
    UsageLimited(Option<DateTime<Utc>>),
}

impl fmt::Display for AgentExit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentExit::Completed => f.write_str("the agent ended"),
            AgentExit::Failed(Some(status)) => write!(f, "the agent exited with status {status}"),
            AgentExit::Failed(None) => f.write_str("the agent was killed"),
            AgentExit::TimedOut => f.write_str("the agent ran out of time and was stopped"),
            AgentExit::UsageLimited(Some(resets_at)) => write!(
                f,
                "the agent hit the Claude usage limit, which resets at {}",
                resets_at.to_rfc3339_opts(SecondsFormat::Secs, true)
            ),
            AgentExit::UsageLimited(None) => f.write_str("the agent hit the Claude usage limit"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_say_how_every_session_ended() {
        let said = [
            AgentExit::Completed,
            AgentExit::Failed(Some(3)),
            AgentExit::Failed(None),
            AgentExit::TimedOut,
        ]
        .map(|exit| exit.to_string());

        assert_eq!(
            said,
            [
                "the agent ended",
                "the agent exited with status 3",
                "the agent was killed",
                "the agent ran out of time and was stopped",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_say_the_agent_hit_the_usage_limit() {
        let resets_at = DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
            .unwrap()
            .with_timezone(&Utc);

        let said = [
            AgentExit::UsageLimited(Some(resets_at)),
            AgentExit::UsageLimited(None),
        ]
        .map(|exit| exit.to_string());

        assert_eq!(
            said,
            [
                "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z",
                "the agent hit the Claude usage limit",
            ]
            .map(String::from)
        );
    }
}
