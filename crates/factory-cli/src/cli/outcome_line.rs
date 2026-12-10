use super::console::Console;
use super::style::Tone;
use super::waiting_label::painted_label;
use factory_core::views::task_view::TaskView;

/// `#29`, or the slug of a task that has no number.
pub fn name_of(task: &TaskView) -> String {
    task.number
        .map_or_else(|| task.slug.clone(), |number| format!("#{number}"))
}

/// `#29 Phone CLI`: the name and the title, or else the slug.
pub fn heading(task: &TaskView) -> String {
    match (task.number, &task.title) {
        (Some(_), Some(title)) => format!("{} {title}", name_of(task)),
        (Some(_), None) => format!("{} {}", name_of(task), task.slug),
        (None, Some(title)) => title.clone(),
        (None, None) => task.slug.clone(),
    }
}

/// `#29 plan approved · building · queued` (+ `\n  blocked: …`).
pub fn outcome_line(event: &str, task: &TaskView, console: &Console) -> String {
    let mut text = format!(
        "{} {event} · {} · {}\n",
        name_of(task),
        task.phase,
        painted_label(task, console)
    );
    if let Some(reason) = &task.blocked {
        for line in console.style.wrap_after("  blocked: ", 11, reason) {
            text.push_str(&format!("{}\n", console.style.paint(Tone::Failure, &line)));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::console;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::test_support::{some_task, task_in};

    #[test]
    fn it_should_say_what_a_move_did_in_one_line() {
        let task = numbered(task_in(Phase::Building));

        assert_eq!(
            outcome_line("plan approved", &task, &console()),
            "#29 plan approved · building · queued\n"
        );
    }

    #[test]
    fn it_should_add_the_blocked_reason_on_a_second_line() {
        let task = numbered(Task {
            blocked: Some("1 question(s)".to_string()),
            ..task_in(Phase::Planning)
        });

        assert_eq!(
            outcome_line("sent back", &task, &console()),
            "#29 sent back · planning · needs you · <1m\n  blocked: 1 question(s)\n"
        );
    }

    #[test]
    fn it_should_wrap_a_long_blocked_reason_within_the_width() {
        let task = numbered(Task {
            blocked: Some(
                "the plan names a route the server does not have and nobody said which one"
                    .to_string(),
            ),
            ..task_in(Phase::Planning)
        });

        assert_eq!(
            outcome_line("sent back", &task, &console()),
            "#29 sent back · planning · needs you · <1m\n\
             \x20 blocked: the plan names a route the server does not have\n\
             \x20          and nobody said which one\n"
        );
    }

    #[test]
    fn it_should_name_a_task_without_number_by_slug() {
        let task = TaskView::from(some_task());

        assert_eq!(
            outcome_line("added", &task, &console()),
            "add-due-dates added · backlog · needs you · <1m\n"
        );
    }

    #[test]
    fn it_should_say_a_run_started_in_one_line() {
        let task = TaskView {
            phase: "closed".to_string(),
            waits_on: "nobody".to_string(),
            ..numbered(task_in(Phase::Review))
        };

        assert_eq!(
            outcome_line("agent started", &task, &console()),
            "#29 agent started · closed · -\n"
        );
    }

    fn numbered(task: Task) -> TaskView {
        TaskView {
            number: Some(29),
            ..TaskView::from(task)
        }
    }
}
