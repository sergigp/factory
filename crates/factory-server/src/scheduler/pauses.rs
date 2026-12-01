use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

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
}

impl Pauses {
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
    /// project then runs again, also the ones paused by name.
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
            None => Self::default(),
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
}
