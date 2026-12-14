use crate::domain::finding::finding_id::FindingId;
use crate::domain::task::next_step::NextStep;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::task_slug::TaskSlug;

/// The whole command a person or an agent types to take `step`.
pub fn next_step_command(step: &NextStep) -> String {
    match step {
        NextStep::Answer(slug) => format!("factory answer {slug}"),
        NextStep::DecideFindings { slug, findings } => decide_command(slug, findings),
        NextStep::Plan(slug) => format!("factory plan {slug}"),
        NextStep::Build(slug) => format!("factory build {slug}"),
        NextStep::Feedback(slug) => format!("factory feedback {slug} \"<text>\""),
        NextStep::Approve(slug) => format!("factory approve {slug}"),
        NextStep::Route { slug, kind } => format!("factory route {slug} {}", kind.as_str()),
        NextStep::Advance(slug) => format!("factory advance {slug}"),
        NextStep::Comment(slug) => format!(
            "factory comment {slug} <comment-id> \
             <done|question|follow-up|finding> --note \"<one line>\""
        ),
        NextStep::Report {
            slug,
            phase,
            outcome,
        } => report_command(slug, *phase, *outcome),
    }
}

/// The commands of `steps`, in order.
pub fn next_step_commands(steps: &[NextStep]) -> Vec<String> {
    steps.iter().map(next_step_command).collect()
}

/// `factory answer <slug> F1=<fix|leave|plan|amend> F2=<fix|leave|plan|amend>`.
fn decide_command(slug: &TaskSlug, findings: &[FindingId]) -> String {
    let decisions: Vec<String> = findings
        .iter()
        .map(|id| format!("{id}=<fix|leave|plan|amend>"))
        .collect();
    format!("factory answer {slug} {}", decisions.join(" "))
}

/// The command an agent types to report an outcome: a phase that reports
/// risk asks for the complexity with its `done`.
fn report_command(slug: &TaskSlug, phase: Phase, outcome: Outcome) -> String {
    let flags = match outcome {
        _ if outcome.requires_reason() => " --reason \"<why>\"",
        Outcome::Done if phase.reports_risk() => {
            " --complexity <low|medium|high> --complexity-reason \"<why>\""
        }
        _ => "",
    };
    format!("factory report {slug} {outcome}{flags}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::task::route_kind::RouteKind;
    use crate::test_support::slug;

    #[test]
    fn it_should_render_every_step_as_the_command_that_takes_it() {
        let steps = [
            NextStep::Answer(slug()),
            NextStep::Plan(slug()),
            NextStep::Build(slug()),
            NextStep::Feedback(slug()),
            NextStep::Approve(slug()),
            NextStep::Route {
                slug: slug(),
                kind: RouteKind::Auto,
            },
            NextStep::Advance(slug()),
            NextStep::Comment(slug()),
        ];

        assert_eq!(
            next_step_commands(&steps),
            vec![
                "factory answer add-due-dates",
                "factory plan add-due-dates",
                "factory build add-due-dates",
                "factory feedback add-due-dates \"<text>\"",
                "factory approve add-due-dates",
                "factory route add-due-dates auto",
                "factory advance add-due-dates",
                "factory comment add-due-dates <comment-id> \
                 <done|question|follow-up|finding> --note \"<one line>\"",
            ]
        );
    }

    #[test]
    fn it_should_render_a_decision_naming_every_finding() {
        let step = NextStep::DecideFindings {
            slug: slug(),
            findings: vec![FindingId::new("F1").unwrap(), FindingId::new("F3").unwrap()],
        };

        assert_eq!(
            next_step_command(&step),
            "factory answer add-due-dates F1=<fix|leave|plan|amend> F3=<fix|leave|plan|amend>"
        );
    }

    #[test]
    fn it_should_render_a_report_with_the_flags_its_outcome_and_phase_ask_for() {
        let steps = [
            report(Phase::Building, Outcome::Done),
            report(Phase::Building, Outcome::NeedsHuman),
            report(Phase::Publishing, Outcome::Done),
        ];

        assert_eq!(
            next_step_commands(&steps),
            vec![
                "factory report add-due-dates done",
                "factory report add-due-dates needs-human --reason \"<why>\"",
                "factory report add-due-dates done --complexity <low|medium|high> \
                 --complexity-reason \"<why>\"",
            ]
        );
    }

    fn report(phase: Phase, outcome: Outcome) -> NextStep {
        NextStep::Report {
            slug: slug(),
            phase,
            outcome,
        }
    }
}
