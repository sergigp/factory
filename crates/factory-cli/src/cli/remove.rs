use std::fmt;

use serde::Serialize;

use super::error::CliError;
use factory_core::domain::services::task_remover::{TaskRemover, TaskRemoverApi};
use factory_core::domain::task::task_slug::TaskSlug;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoveView {
    pub slug: String,
    pub phase: String,
}

pub fn run(remover: &TaskRemover, task: String) -> Result<RemoveView, CliError> {
    let slug = TaskSlug::new(task)?;
    let removed = remover.remove(&slug)?;
    Ok(RemoveView {
        slug: removed.slug.to_string(),
        phase: removed.phase.to_string(),
    })
}

impl fmt::Display for RemoveView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "removed {}  [{}]", self.slug, self.phase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, some_task, task_in, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_remove_a_cancelled_task() {
        let dir = TestFactoryDir::new();
        let other = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            ..some_task()
        };
        let tasks = task_repository(&dir, &[task_in(Phase::Cancelled), other.clone()]);
        let remover = TaskRemover::new(tasks.clone());

        let response = run(&remover, SLUG.to_string());

        assert_eq!(
            response,
            Ok(RemoveView {
                slug: "add-due-dates".to_string(),
                phase: "cancelled".to_string()
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![other]);
    }

    #[test]
    fn it_should_remove_backlog_and_closed_tasks() {
        let dir = TestFactoryDir::new();

        let phases: Vec<String> = [Phase::Backlog, Phase::Closed]
            .into_iter()
            .map(|phase| {
                let remover = TaskRemover::new(task_repository(&dir, &[task_in(phase)]));
                run(&remover, SLUG.to_string()).unwrap().phase
            })
            .collect();

        assert_eq!(phases, vec!["backlog".to_string(), "closed".to_string()]);
    }

    #[test]
    fn it_should_fail_to_remove_a_task_in_flight() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let remover = TaskRemover::new(tasks.clone());

        let response = run(&remover, SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
                "cannot remove a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_remove_a_missing_task() {
        let dir = TestFactoryDir::new();
        let remover = TaskRemover::new(task_repository(&dir, &[]));

        assert_eq!(
            run(&remover, SLUG.to_string()),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }
}
