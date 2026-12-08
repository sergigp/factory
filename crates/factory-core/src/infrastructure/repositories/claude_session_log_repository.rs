use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::domain::agent::claude_usage::ClaudeUsage;
use crate::domain::agent::usage_window::UsageWindow;
use crate::domain::agent::window_status::WindowStatus;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_log::SessionLog;
use crate::domain::task_log::session_log_location::SessionLogLocation;
use crate::domain::task_log::session_start::SessionStart;
use crate::domain::task_log::session_usage::SessionUsage;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::text_files;

/// How much of the end of a session log is read for what the session used.
const USAGE_TAIL_BYTES: u64 = 256 * 1024;

/// Micro-dollars in a dollar.
const MICROS_PER_DOLLAR: f64 = 1_000_000.0;

/// What a task's agent sessions printed, one log per session.
pub trait SessionLogRepository: Send + Sync {
    /// Where a new session's log goes, `stem` naming it.
    fn locate(&self, slug: &TaskSlug, stem: &str) -> anyhow::Result<SessionLogLocation>;
    /// The sessions whose logs are in the task's agent logs, by the names
    /// of their logs only, with no usage; a file named like no session's
    /// log is not one.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<SessionStart>>;
    /// Every file in the task's agent logs, with its size, by name,
    /// whether or not it is named like a session's log. None if the folder
    /// does not exist.
    fn list_logs(&self, slug: &TaskSlug) -> anyhow::Result<Vec<SessionLog>>;
    /// The whole of `log`, as text. Fails if it cannot be read.
    fn content(&self, slug: &TaskSlug, log: &SessionLog) -> anyhow::Result<String>;
    /// What the session whose log is named `log` used, as the log says;
    /// None if it says nothing. Fails if the log cannot be read.
    fn find_usage(&self, slug: &TaskSlug, log: &str) -> anyhow::Result<Option<SessionUsage>>;
    /// Claude's usage windows as the session whose log is named `log`
    /// last said them; None if it says nothing. Fails if the log cannot be
    /// read.
    fn find_claude_usage(&self, slug: &TaskSlug, log: &str) -> anyhow::Result<Option<ClaudeUsage>>;
}

/// Reads the logs Claude Code writes as `logs/agents/<name>.jsonl`, one
/// JSON object per line.
pub struct ClaudeSessionLogRepository {
    paths: FactoryPaths,
}

impl ClaudeSessionLogRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl SessionLogRepository for ClaudeSessionLogRepository {
    /// `<stem>.jsonl` in the task's agent logs, or `<stem>-<n>.jsonl` for
    /// the lowest free `n` from 2, so no two sessions share a log.
    fn locate(&self, slug: &TaskSlug, stem: &str) -> anyhow::Result<SessionLogLocation> {
        let path = self.paths.session_log(slug, stem);
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(SessionLogLocation { name, path })
    }

    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<SessionStart>> {
        Ok(text_files::list(&self.paths.agent_logs_dir(slug))?
            .into_iter()
            .filter_map(|(name, _)| SessionStart::from_log_name(&name))
            .collect())
    }

    fn list_logs(&self, slug: &TaskSlug) -> anyhow::Result<Vec<SessionLog>> {
        Ok(text_files::list(&self.paths.agent_logs_dir(slug))?
            .into_iter()
            .map(|(name, bytes)| SessionLog { name, bytes })
            .collect())
    }

    fn content(&self, slug: &TaskSlug, log: &SessionLog) -> anyhow::Result<String> {
        text_files::read(&self.paths.agent_logs_dir(slug).join(&log.name))
    }

    /// From the log's final result line.
    fn find_usage(&self, slug: &TaskSlug, log: &str) -> anyhow::Result<Option<SessionUsage>> {
        let path = self.paths.agent_logs_dir(slug).join(log);
        let tail = text_files::tail(&path, USAGE_TAIL_BYTES)?;
        Ok(session_usage(&tail))
    }

    /// From the log's last rate limit event.
    fn find_claude_usage(&self, slug: &TaskSlug, log: &str) -> anyhow::Result<Option<ClaudeUsage>> {
        let path = self.paths.agent_logs_dir(slug).join(log);
        let tail = text_files::tail(&path, USAGE_TAIL_BYTES)?;
        Ok(claude_usage(&tail))
    }
}

/// From the last line of `tail` that is a JSON object with `type`
/// `result` and every field; None otherwise.
fn session_usage(tail: &str) -> Option<SessionUsage> {
    let line: Value = serde_json::from_str(tail.lines().last()?).ok()?;
    Some(SessionUsage {
        cost_micros: (line["total_cost_usd"].as_f64()? * MICROS_PER_DOLLAR).round() as u64,
        output_tokens: line["usage"]["output_tokens"].as_u64()?,
        cache_write_tokens: line["usage"]["cache_creation_input_tokens"].as_u64()?,
    })
}

/// From the last line of `tail` with `type` `rate_limit_event` and a
/// `rate_limit_info.unifiedWindows` holding a `five_hour` or a
/// `seven_day` window with `utilization` and `resetsAt`; lines that are
/// not JSON (one cut short) are skipped.
fn claude_usage(tail: &str) -> Option<ClaudeUsage> {
    tail.lines().rev().find_map(claude_usage_line)
}

fn claude_usage_line(line: &str) -> Option<ClaudeUsage> {
    let line: Value = serde_json::from_str(line).ok()?;
    if line["type"] != "rate_limit_event" {
        return None;
    }
    let windows = &line["rate_limit_info"]["unifiedWindows"];
    let five_hour = usage_window(&windows["five_hour"]);
    let seven_day = usage_window(&windows["seven_day"]);
    if five_hour.is_none() && seven_day.is_none() {
        return None;
    }
    let as_of = line["written_at"]
        .as_str()
        .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
        .map(|at| at.with_timezone(&Utc));
    Some(ClaudeUsage {
        as_of,
        five_hour,
        seven_day,
    })
}

/// From a `unifiedWindows` entry holding `utilization` and `resetsAt`.
fn usage_window(window: &Value) -> Option<UsageWindow> {
    let utilization = window["utilization"].as_f64()?;
    let resets_at = DateTime::from_timestamp(window["resetsAt"].as_i64()?, 0)?;
    Some(UsageWindow {
        percent: (utilization * 100.0).round() as u32,
        resets_at,
        status: WindowStatus::parse(window["status"].as_str()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_read_both_windows_of_the_last_rate_limit_event() {
        let tail = [
            event(0.42, 0.1, "allowed"),
            event(0.645, 0.45, "allowed_warning"),
        ]
        .join("\n");

        let usage = claude_usage(&tail);

        assert_eq!(
            usage,
            Some(ClaudeUsage {
                as_of: Some(at("2026-12-06T13:56:44.015Z")),
                five_hour: Some(UsageWindow {
                    percent: 65,
                    resets_at: at("2026-12-04T19:30:00Z"),
                    status: WindowStatus::AllowedWarning,
                }),
                seven_day: Some(UsageWindow {
                    percent: 45,
                    resets_at: at("2026-12-09T21:00:00Z"),
                    status: WindowStatus::AllowedWarning,
                }),
            })
        );
    }

    #[test]
    fn it_should_read_the_written_at_as_the_reading_time() {
        let usage = claude_usage(&event(0.5, 0.5, "allowed")).unwrap();
        let without =
            event(0.5, 0.5, "allowed").replace(r#","written_at":"2026-12-06T13:56:44.015Z""#, "");

        assert_eq!(
            (usage.as_of, claude_usage(&without).unwrap().as_of),
            (Some(at("2026-12-06T13:56:44.015Z")), None)
        );
    }

    #[test]
    fn it_should_read_an_unknown_status_as_allowed() {
        let usage = claude_usage(&event(0.5, 0.5, "something_new")).unwrap();

        assert_eq!(
            usage.five_hour.map(|window| window.status),
            Some(WindowStatus::Allowed)
        );
    }

    #[test]
    fn it_should_read_no_usage_without_any_window() {
        let tail = [
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1796412600,"rateLimitType":"five_hour"}}"#,
            r#"{"type":"assistant","message":{"content":[]}}"#,
            r#"{"type":"result","unifiedWindows":{"five_hour":{"utilization":0.5,"resetsAt":1796412600}}}"#,
        ]
        .join("\n");

        assert_eq!(claude_usage(&tail), None);
    }

    #[test]
    fn it_should_skip_a_line_cut_short() {
        let tail = format!(
            "{}\n{}\n",
            &event(0.3, 0.3, "allowed")[40..],
            event(0.64, 0.2, "allowed")
        );

        let percent = claude_usage(&tail)
            .and_then(|usage| usage.five_hour)
            .map(|window| window.percent);

        assert_eq!(percent, Some(64));
    }

    fn event(five_hour: f64, seven_day: f64, status: &str) -> String {
        format!(
            r#"{{"type":"rate_limit_event","rate_limit_info":{{"status":"allowed","resetsAt":1796412600,"unifiedWindows":{{"five_hour":{{"utilization":{five_hour},"resetsAt":1796412600,"status":"{status}"}},"seven_day":{{"utilization":{seven_day},"resetsAt":1796850000,"status":"{status}"}}}}}},"written_at":"2026-12-06T13:56:44.015Z"}}"#
        )
    }

    fn at(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&Utc)
    }
}
