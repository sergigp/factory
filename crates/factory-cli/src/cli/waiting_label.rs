use super::console::Console;
use super::relative_time::{parse, span};
use super::style::Tone;
use factory_core::infrastructure::shared::clock::Clock;
use factory_core::views::task_view::TaskView;

/// `needs you · 18m`, `agent · 4m`, `queued`, `on PR`, `-`, with its tone.
pub fn waiting_label(task: &TaskView, clock: &dyn Clock) -> (String, Option<Tone>) {
    let since = |at: Option<&str>| {
        at.and_then(parse)
            .map(|at| span((clock.now() - at).num_seconds()))
            .unwrap_or_else(|| "<1m".to_string())
    };
    match task.waits_on.as_str() {
        "human" => {
            let phase_since = task
                .phase_clock
                .as_ref()
                .and_then(|phase| phase.since.as_deref());
            let at = phase_since.unwrap_or(&task.updated_at);
            (
                format!("needs you · {}", since(Some(at))),
                Some(Tone::NeedsYou),
            )
        }
        "agent" if task.agent_running => (
            format!("agent · {}", since(task.agent_started_at.as_deref())),
            Some(Tone::Running),
        ),
        "agent" => ("queued".to_string(), None),
        "pull-request" => ("on PR".to_string(), None),
        _ => ("-".to_string(), None),
    }
}

/// The waiting label, painted with its tone if it has one.
pub fn painted_label(task: &TaskView, console: &Console) -> String {
    match waiting_label(task, console.clock.as_ref()) {
        (label, Some(tone)) => console.style.paint(tone, &label),
        (label, None) => label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_core::domain::task::phase::Phase;
    use factory_core::test_support::{clock, task_in};

    fn view(waits_on: &str) -> TaskView {
        TaskView {
            waits_on: waits_on.to_string(),
            ..TaskView::from(task_in(Phase::Planning))
        }
    }

    #[test]
    fn it_should_label_who_a_task_waits_on() {
        let clock = clock();
        let running = TaskView {
            agent_running: true,
            agent_started_at: Some("2025-12-31T23:56:00+00:00".to_string()),
            ..view("agent")
        };

        let labels = [
            waiting_label(&view("human"), clock.as_ref()),
            waiting_label(&running, clock.as_ref()),
            waiting_label(&view("agent"), clock.as_ref()),
            waiting_label(&view("pull-request"), clock.as_ref()),
            waiting_label(&view("nobody"), clock.as_ref()),
        ];

        assert_eq!(
            labels,
            [
                ("needs you · <1m".to_string(), Some(Tone::NeedsYou)),
                ("agent · 4m".to_string(), Some(Tone::Running)),
                ("queued".to_string(), None),
                ("on PR".to_string(), None),
                ("-".to_string(), None),
            ]
        );
    }
}
