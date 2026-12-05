use std::collections::BTreeSet;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::queue_order::QueueOrder;

/// How long the scheduler waits when the limit gives no reset time, or a past one.
pub const USAGE_LIMIT_RETRY_MINUTES: i64 = 15;

/// What the scheduler is paused for: every project, or the ones named.
/// A paused project's agents at work finish; no other is started for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pauses {
    /// Paused for every project.
    #[serde(rename = "paused", default)]
    pub all: bool,
    /// The projects paused by name, whatever `all` says.
    #[serde(rename = "paused_projects", default)]
    pub projects: BTreeSet<String>,
    /// Until when no agent starts from the queue. Absent in files of earlier versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_limit_resets_at: Option<DateTime<Utc>>,
    /// The tasks placed by a move. Absent in files of earlier versions, and when none is.
    #[serde(default, skip_serializing_if = "QueueOrder::is_empty")]
    pub queue_order: QueueOrder,
}

impl Pauses {
    pub fn with_queue_order(self, queue_order: QueueOrder) -> Self {
        Self {
            queue_order,
            ..self
        }
    }

    /// Waits until `resets_at`, or `USAGE_LIMIT_RETRY_MINUTES` from `now` when it is
    /// unknown or not after `now`; keeps a wait that ends later.
    pub fn waiting_for_usage_limit(
        self,
        resets_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> Self {
        let wait = resets_at
            .filter(|resets_at| *resets_at > now)
            .unwrap_or(now + Duration::minutes(USAGE_LIMIT_RETRY_MINUTES));
        Self {
            usage_limit_resets_at: Some(wait).max(self.usage_limit_resets_at),
            ..self
        }
    }

    /// Whether the usage limit wait still holds at `now`.
    pub fn waits_for_usage_limit(&self, now: DateTime<Utc>) -> bool {
        self.usage_limit_wait(now).is_some()
    }

    /// The end of the wait, while it holds at `now`.
    pub fn usage_limit_wait(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        self.usage_limit_resets_at
            .filter(|resets_at| *resets_at > now)
    }

    /// Pauses one project, or every project when none is named.
    pub fn paused(self, project: Option<String>) -> Self {
        match project {
            Some(project) => Self {
                projects: self.projects.into_iter().chain([project]).collect(),
                ..self
            },
            None => Self { all: true, ..self },
        }
    }

    /// Resumes one project, or everything when none is named: every
    /// project then runs again, also the ones paused by name. The queue
    /// order stays.
    pub fn resumed(self, project: Option<&str>) -> Self {
        match project {
            Some(project) => Self {
                projects: self
                    .projects
                    .into_iter()
                    .filter(|paused| paused != project)
                    .collect(),
                ..self
            },
            None => Self::default().with_queue_order(self.queue_order),
        }
    }

    /// Whether nothing new starts for the project.
    pub fn covers(&self, project: &str) -> bool {
        self.all || self.projects.contains(project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scheduler::TaskKey;

    #[test]
    fn it_should_pause_one_project_and_leave_the_others_running() {
        let pauses = Pauses::default().paused(Some("api".to_string()));

        assert_eq!(
            (pauses.covers("api"), pauses.covers("todo-cli")),
            (true, false)
        );
    }

    #[test]
    fn it_should_pause_every_project_if_none_is_named() {
        let pauses = Pauses::default().paused(None);

        assert_eq!(
            (pauses.covers("api"), pauses.covers("todo-cli")),
            (true, true)
        );
    }

    #[test]
    fn it_should_keep_a_project_paused_until_everything_is_resumed() {
        let pauses = Pauses::default().paused(None);

        let one_resumed = pauses.clone().resumed(Some("api"));
        let all_resumed = pauses.paused(Some("api".to_string())).resumed(None);

        assert_eq!(
            (one_resumed.covers("api"), all_resumed),
            (true, Pauses::default())
        );
    }

    #[test]
    fn it_should_resume_one_project_and_leave_the_others_paused() {
        let pauses = Pauses::default()
            .paused(Some("api".to_string()))
            .paused(Some("todo-cli".to_string()))
            .resumed(Some("api"));

        assert_eq!(
            (pauses.covers("api"), pauses.covers("todo-cli")),
            (false, true)
        );
    }

    #[test]
    fn it_should_keep_the_queue_order_when_everything_is_resumed() {
        let task = |task: &str| TaskKey {
            project: "api".to_string(),
            task: task.to_string(),
        };
        let order = QueueOrder::moved(&[task("a-first"), task("b-second")], &task("b-second"), 0);
        let pauses = Pauses::default()
            .paused(None)
            .with_queue_order(order.clone());

        assert_eq!(
            pauses.resumed(None),
            Pauses::default().with_queue_order(order)
        );
    }

    #[test]
    fn it_should_keep_the_later_usage_limit_wait() {
        let now = at("2026-12-04T17:00:00Z");
        let until_half_past =
            Pauses::default().waiting_for_usage_limit(Some(at("2026-12-04T19:30:00Z")), now);

        let shorter = until_half_past
            .clone()
            .waiting_for_usage_limit(Some(at("2026-12-04T18:00:00Z")), now);
        let longer = until_half_past.waiting_for_usage_limit(Some(at("2026-12-04T20:00:00Z")), now);

        assert_eq!(
            (shorter.usage_limit_wait(now), longer.usage_limit_wait(now)),
            (
                Some(at("2026-12-04T19:30:00Z")),
                Some(at("2026-12-04T20:00:00Z"))
            )
        );
    }

    fn at(time: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(time)
            .unwrap()
            .with_timezone(&Utc)
    }
}
