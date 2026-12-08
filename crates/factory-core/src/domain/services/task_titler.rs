use std::sync::Arc;

use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_title::TaskTitle;
use crate::infrastructure::repositories::claude_app_agent::AppAgent;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

/// Asks for a title of at most 10 words, grammar optional, the title only on
/// one line, followed by the description.
const TITLE_PROMPT: &str = "Write a title for the task described below, so that someone \
scanning a board of tasks sees at once what it is about. At most 10 words; drop articles \
and grammar if that makes it shorter. Answer with the title only, on one line: no quotes, \
no markdown, no explanation.\n\nThe task:\n\n";

/// A title the agent made, with the description it was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct MadeTitle {
    title: TaskTitle,
    from: TaskDescription,
}

pub struct TaskTitler {
    tasks: Arc<dyn TaskRepository>,
    agent: Arc<dyn AppAgent>,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskTitler {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        agent: Arc<dyn AppAgent>,
        locks: Arc<dyn TaskLockRepository>,
    ) -> Self {
        Self {
            tasks,
            agent,
            locks,
        }
    }
}

pub trait TaskTitlerApi: Send + Sync {
    /// Gives the task a title from the title agent unless it has one; the
    /// task as stored. The agent is asked with no lock held, since it takes
    /// seconds; the title is stored under the task's lock.
    fn title(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskTitlerApi for TaskTitler {
    fn title(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        match self.make(slug)? {
            Some(made) => {
                let _lock = self.locks.acquire(slug)?;
                self.give(slug, made)
            }
            None => self.find(slug),
        }
    }
}

impl TaskTitler {
    /// A title for the task from the title agent, or `None` if it has one
    /// already (the agent is not asked).
    fn make(&self, slug: &TaskSlug) -> Result<Option<MadeTitle>, TaskError> {
        let task = self.find(slug)?;
        match task.title {
            Some(_) => Ok(None),
            None => self.ask(&task.description).map(|title| {
                Some(MadeTitle {
                    title,
                    from: task.description,
                })
            }),
        }
    }

    /// Gives the task the title, unless it got one meanwhile or its
    /// description is no longer the one the title was made from.
    fn give(&self, slug: &TaskSlug, made: MadeTitle) -> Result<Task, TaskError> {
        let task = self.find(slug)?;
        if task.title.is_some() || task.description != made.from {
            return Ok(task);
        }
        let titled = task.with_title(made.title);
        self.tasks.save(&titled)?;
        Ok(titled)
    }

    fn find(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        self.tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))
    }

    /// What the title agent makes of the description: an agent that fails
    /// and an answer with no title in it both leave the task untitled.
    fn ask(&self, description: &TaskDescription) -> Result<TaskTitle, TaskError> {
        let answer = self
            .agent
            .ask(&Self::prompt(description))
            .map_err(TaskError::Untitled)?;
        TaskTitle::new(answer).map_err(|invalid| TaskError::Untitled(invalid.into()))
    }

    fn prompt(description: &TaskDescription) -> String {
        format!("{TITLE_PROMPT}{description}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::repositories::claude_app_agent::InMemoryAppAgent;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::infrastructure::shared::task_lock::TaskLocks;
    use crate::test_support::{now, slug, some_task, task_repository};

    /// The race cannot be reached through `Title`: the description changes
    /// between the agent's answer and the title being stored.
    #[test]
    fn it_should_skip_giving_a_title_made_from_an_older_description() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[some_task()]);
        let titler = TaskTitler::new(
            tasks.clone(),
            Arc::new(InMemoryAppAgent::answering("Due dates")),
            Arc::new(TaskLocks::new(dir.paths())),
        );
        let made = titler.make(&slug()).unwrap().unwrap();
        let edited = some_task()
            .edit(
                TaskDescription::new("Add due dates and an overdue filter").unwrap(),
                now(),
            )
            .unwrap();
        tasks.save(&edited).unwrap();

        let response = titler.give(&slug(), made);

        assert_eq!(
            response.map_err(|error| error.to_string()),
            Ok(edited.clone())
        );
        assert_eq!(tasks.list().unwrap(), vec![edited]);
    }
}
