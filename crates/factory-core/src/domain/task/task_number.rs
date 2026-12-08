use std::fmt;

use serde::{Deserialize, Serialize};

use super::task::Task;
use super::task_slug::TaskSlug;
use crate::domain::shared::errors::ValidationError;

/// A task's short number in its project: 1, 2, 3…
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskNumber(u32);

impl TaskNumber {
    /// Fails with "task number must be positive" on 0.
    pub fn new(value: u32) -> Result<Self, ValidationError> {
        if value == 0 {
            Err(ValidationError("task number must be positive".to_string()))
        } else {
            Ok(Self(value))
        }
    }

    /// 1 when there is none, else one more than `last`.
    pub fn after(last: Option<TaskNumber>) -> Self {
        Self(last.map_or(1, |last| last.0.saturating_add(1)))
    }

    /// The numbers to give the tasks without one: oldest first (ties by slug),
    /// after the highest number among `tasks`.
    pub fn for_unnumbered(tasks: &[Task]) -> Vec<(TaskSlug, TaskNumber)> {
        let mut unnumbered: Vec<&Task> =
            tasks.iter().filter(|task| task.number.is_none()).collect();
        unnumbered.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then_with(|| a.slug.as_str().cmp(b.slug.as_str()))
        });
        let highest = tasks.iter().filter_map(|task| task.number).max();
        unnumbered
            .into_iter()
            .scan(highest, |last, task| {
                let number = Self::after(*last);
                *last = Some(number);
                Some((task.slug.clone(), number))
            })
            .collect()
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for TaskNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_support::{now, some_task};

    fn task(slug: &str, age: i64, number: Option<u32>) -> Task {
        Task {
            slug: TaskSlug::new(slug).unwrap(),
            created_at: now() - Duration::minutes(age),
            number: number.map(|number| TaskNumber::new(number).unwrap()),
            ..some_task()
        }
    }

    #[test]
    fn it_should_accept_a_positive_number() {
        assert_eq!(TaskNumber::new(7).map(|number| number.value()), Ok(7));
    }

    #[test]
    fn it_should_reject_zero() {
        assert_eq!(
            TaskNumber::new(0),
            Err(ValidationError("task number must be positive".to_string()))
        );
    }

    #[test]
    fn it_should_number_the_first_task_one() {
        assert_eq!(TaskNumber::after(None).value(), 1);
    }

    #[test]
    fn it_should_number_after_the_last() {
        assert_eq!(
            TaskNumber::after(Some(TaskNumber::new(4).unwrap())).value(),
            5
        );
    }

    #[test]
    fn it_should_number_unnumbered_tasks_oldest_first_after_the_highest() {
        let tasks = [
            task("newest", 1, None),
            task("numbered", 50, Some(5)),
            task("oldest", 30, None),
        ];

        let numbers: Vec<(String, u32)> = TaskNumber::for_unnumbered(&tasks)
            .into_iter()
            .map(|(slug, number)| (slug.to_string(), number.value()))
            .collect();

        assert_eq!(
            numbers,
            vec![("oldest".to_string(), 6), ("newest".to_string(), 7)]
        );
    }

    #[test]
    fn it_should_order_unnumbered_tasks_created_together_by_slug() {
        let tasks = [task("b-task", 3, None), task("a-task", 3, None)];

        let numbers: Vec<(String, u32)> = TaskNumber::for_unnumbered(&tasks)
            .into_iter()
            .map(|(slug, number)| (slug.to_string(), number.value()))
            .collect();

        assert_eq!(
            numbers,
            vec![("a-task".to_string(), 1), ("b-task".to_string(), 2)]
        );
    }
}
