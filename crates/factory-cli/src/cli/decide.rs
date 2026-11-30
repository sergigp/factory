use super::error::CliError;
use factory_core::domain::finding::decision::Decision;
use factory_core::domain::finding::finding_id::FindingId;
use factory_core::domain::services::finding_decider::{FindingDecider, FindingDeciderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::finding_view::FindingListView;

/// What a human typed after the task: decisions by finding (`F2=fix`,
/// `F3=leave`, `F4=plan`) and, in any other argument, a comment.
pub fn run(
    decider: &FindingDecider,
    task: String,
    decisions: Vec<String>,
) -> Result<FindingListView, CliError> {
    let slug = TaskSlug::new(task)?;
    let (decided, comments): (Vec<_>, Vec<_>) = decisions
        .iter()
        .map(|text| parse(text))
        .collect::<Result<Vec<_>, CliError>>()?
        .into_iter()
        .unzip();
    let decided: Vec<(FindingId, Decision)> = decided.into_iter().flatten().collect();
    if decided.is_empty() {
        return Err(CliError::new(
            "decide at least one finding, like F2=fix, F2=leave or F2=plan",
        ));
    }
    let comment = comments.into_iter().flatten().collect::<Vec<_>>().join(" ");
    let comment = (!comment.is_empty()).then_some(comment);
    Ok(FindingListView::new(
        &slug,
        decider.decide(&slug, &decided, comment)?,
    ))
}

/// An argument that starts with a finding's id and `=` decides that finding,
/// and must then name a decision. Anything else is a comment.
#[allow(clippy::type_complexity)]
fn parse(text: &str) -> Result<(Option<(FindingId, Decision)>, Option<String>), CliError> {
    let decision = text
        .split_once('=')
        .and_then(|(id, verdict)| Some((FindingId::new(id).ok()?, verdict)));
    Ok(match decision {
        Some((id, verdict)) => (Some((id, Decision::parse(verdict)?)), None),
        None => (None, Some(text.to_string())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, finding, finding_repository, slug, task_in, task_repository,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_finding_repository::FindingRepository;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_decide_the_findings_and_resume_the_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );
        let decider = FindingDecider::new(tasks.clone(), findings.clone(), clock());
        let decided = vec![
            finding("F1", FindingStatus::Fixed),
            finding("F2", FindingStatus::ToFix),
            finding("F3", FindingStatus::Left),
        ];
        let resumed = Task {
            comment: Some("keep the fix small".to_string()),
            ..after(
                task_in(Phase::Verification),
                "decided",
                Phase::Verification,
                Phase::Verification,
                Some("F2=fix, F3=leave"),
            )
        };

        let response = run(
            &decider,
            SLUG.to_string(),
            vec![
                "F2=fix".to_string(),
                "keep the fix".to_string(),
                "F3=leave".to_string(),
                "small".to_string(),
            ],
        );

        assert_eq!(response, Ok(FindingListView::new(&slug(), decided.clone())));
        assert_eq!(findings.list(&slug()).unwrap(), decided);
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
    }

    #[test]
    fn it_should_keep_the_task_waiting_if_a_finding_is_still_undecided() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::NeedsDecision),
                finding("F2", FindingStatus::NeedsDecision),
            ],
        );
        let decider = FindingDecider::new(tasks.clone(), findings.clone(), clock());
        let decided = vec![
            finding("F1", FindingStatus::Left),
            finding("F2", FindingStatus::NeedsDecision),
        ];

        let response = run(&decider, SLUG.to_string(), vec!["F1=leave".to_string()]);

        assert_eq!(response, Ok(FindingListView::new(&slug(), decided.clone())));
        assert_eq!(findings.list(&slug()).unwrap(), decided);
        assert_eq!(
            tasks.list().unwrap(),
            vec![after(
                waiting_on_decisions(),
                "decided",
                Phase::Verification,
                Phase::Verification,
                Some("F1=leave"),
            )]
        );
    }

    #[test]
    fn it_should_decide_without_touching_a_task_that_is_not_waiting() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
        let decider = FindingDecider::new(tasks.clone(), findings.clone(), clock());

        run(&decider, SLUG.to_string(), vec!["F1=fix".to_string()]).unwrap();

        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![finding("F1", FindingStatus::ToFix)]
        );
        assert_eq!(
            tasks.list().unwrap(),
            vec![after(
                task_in(Phase::Verification),
                "decided",
                Phase::Verification,
                Phase::Verification,
                Some("F1=fix"),
            )]
        );
    }

    #[test]
    fn it_should_let_a_human_overrule_what_the_agent_left_or_send_it_to_the_plan() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Left),
                finding("F2", FindingStatus::Left),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );
        let decider = FindingDecider::new(tasks, findings.clone(), clock());

        run(
            &decider,
            SLUG.to_string(),
            vec![
                "F1=fix".to_string(),
                "F2=plan".to_string(),
                "F3=plan".to_string(),
            ],
        )
        .unwrap();

        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![
                finding("F1", FindingStatus::ToFix),
                finding("F2", FindingStatus::PlanGap),
                finding("F3", FindingStatus::PlanGap),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_decide_what_cannot_be_decided() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let recorded = vec![
            finding("F1", FindingStatus::NeedsDecision),
            finding("F2", FindingStatus::Fixed),
            finding("F3", FindingStatus::Left),
        ];
        let findings = finding_repository(&dir, &recorded);
        let decider = FindingDecider::new(tasks.clone(), findings.clone(), clock());

        let responses = [
            vec!["F1=fix", "F2=leave"],
            vec!["F1=fix", "F9=fix"],
            vec!["F1=fix", "F3=leave"],
            vec!["just a comment"],
            vec!["F1=fix", "F1=maybe"],
        ]
        .map(|decisions| {
            run(
                &decider,
                SLUG.to_string(),
                decisions.into_iter().map(String::from).collect(),
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    "F2 is fixed, so that decision changes nothing"
                )),
                Err(CliError::new("finding 'F9' not found")),
                Err(CliError::new(
                    "F3 is left, so that decision changes nothing"
                )),
                Err(CliError::new(
                    "decide at least one finding, like F2=fix, F2=leave or F2=plan"
                )),
                Err(CliError::new(
                    "unknown decision 'maybe'; expected one of: fix, leave, plan"
                )),
            ]
        );
        assert_eq!(findings.list(&slug()).unwrap(), recorded);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_decisions()]);
    }

    #[test]
    fn it_should_fail_to_decide_if_the_task_is_not_in_verification() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
        let decider = FindingDecider::new(tasks, findings, clock());

        assert_eq!(
            run(&decider, SLUG.to_string(), vec!["F1=fix".to_string()]),
            Err(CliError::new(
                "findings belong to verification; the task is in publishing"
            ))
        );
    }

    fn waiting_on_decisions() -> Task {
        Task {
            needs_human: Some("2 findings need a decision".to_string()),
            failed_gates: 1,
            ..task_in(Phase::Verification)
        }
    }
}
