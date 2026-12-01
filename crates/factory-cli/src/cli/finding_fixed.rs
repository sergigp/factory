use super::error::CliError;
use factory_core::domain::finding::finding_id::FindingId;
use factory_core::domain::services::finding_fixer::{FindingFixer, FindingFixerApi};
use factory_core::domain::shared::errors::ValidationError;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::finding_view::FindingListView;

pub fn run(
    fixer: &FindingFixer,
    task: String,
    ids: Vec<String>,
) -> Result<FindingListView, CliError> {
    let slug = TaskSlug::new(task)?;
    let ids = ids
        .iter()
        .map(|id| FindingId::new(id))
        .collect::<Result<Vec<FindingId>, ValidationError>>()?;
    Ok(FindingListView::new(&slug, fixer.mark_fixed(&slug, &ids)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, finding, finding_repository, slug, task_in, task_repository,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::file_finding_repository::FindingRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_mark_a_decided_fix_and_a_closed_plan_gap_as_fixed() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::ToFix),
                finding("F2", FindingStatus::ToFix),
                finding("F3", FindingStatus::PlanGap),
            ],
        );
        let fixer = FindingFixer::new(tasks, findings.clone());
        let expected = vec![
            finding("F1", FindingStatus::Fixed),
            finding("F2", FindingStatus::ToFix),
            finding("F3", FindingStatus::Fixed),
        ];

        let response = run(
            &fixer,
            SLUG.to_string(),
            vec!["F1".to_string(), "F3".to_string()],
        );

        assert_eq!(
            response,
            Ok(FindingListView::new(&slug(), expected.clone()))
        );
        assert_eq!(findings.list(&slug()).unwrap(), expected);
    }

    #[test]
    fn it_should_fail_to_mark_fixed_what_no_human_decided_to_fix() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let recorded = vec![
            finding("F1", FindingStatus::ToFix),
            finding("F2", FindingStatus::NeedsDecision),
        ];
        let findings = finding_repository(&dir, &recorded);
        let fixer = FindingFixer::new(tasks, findings.clone());

        let responses = [vec!["F1", "F2"], vec!["F1", "F9"], vec!["F1", "two"]].map(|ids| {
            run(
                &fixer,
                SLUG.to_string(),
                ids.into_iter().map(String::from).collect(),
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    "not-to-fix",
                    "F2 is needs-decision; only a finding a human decided to fix, or a plan gap \
                     the plan now closes, can be marked fixed"
                )),
                Err(CliError::new("finding-not-found", "finding 'F9' not found")),
                Err(CliError::new(
                    "invalid-input",
                    "a finding id is F followed by its number, like F2: 'two'"
                )),
            ]
        );
        assert_eq!(findings.list(&slug()).unwrap(), recorded);
    }

    #[test]
    fn it_should_fail_to_mark_fixed_if_the_task_is_not_in_verification() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::ToFix)]);
        let fixer = FindingFixer::new(tasks, findings);

        assert_eq!(
            run(&fixer, SLUG.to_string(), vec!["F1".to_string()]),
            Err(CliError::new(
                "not-in-verification",
                "findings belong to verification; the task is in publishing"
            ))
        );
    }
}
