use super::error::CliError;
use factory_core::domain::services::finding_finder::{FindingFinder, FindingFinderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::finding_view::FindingListView;

pub fn run(
    finder: &FindingFinder,
    task: String,
    markdown: bool,
) -> Result<FindingListView, CliError> {
    let slug = TaskSlug::new(task)?;
    let view = FindingListView::new(&slug, finder.list(&slug)?);
    Ok(if markdown { view.as_markdown() } else { view })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, finding, finding_repository, task_in, task_repository};
    use factory_core::domain::finding::finding::Finding;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::finding::severity::Severity;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::finding_view::FindingView;

    #[test]
    fn it_should_list_the_findings_with_the_worst_first() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
        let finder = FindingFinder::new(tasks, finding_repository(&dir, &some_findings()));
        let [low, critical, high, to_fix] = some_findings();

        let response = run(&finder, SLUG.to_string(), false);

        assert_eq!(
            response,
            Ok(FindingListView {
                slug: "add-due-dates".to_string(),
                open: 2,
                findings: vec![
                    FindingView::from(critical),
                    FindingView::from(high),
                    FindingView::from(to_fix),
                    FindingView::from(low),
                ],
                markdown: false,
            })
        );
    }

    #[test]
    fn it_should_print_the_findings_and_how_to_decide_them() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let finder = FindingFinder::new(tasks, finding_repository(&dir, &some_findings()));

        let printed = run(&finder, SLUG.to_string(), false).unwrap().to_string();

        assert_eq!(
            printed,
            "add-due-dates  4 findings, 2 open\n  \
             F2   critical  correctness  fixed           src/todo.rs:42\n       \
             done flag not persisted on error\n  \
             F3   high      correctness  needs-decision  src/todo.rs:42\n       \
             done flag not persisted on error\n       \
             risk: changes the error path; recommended: fix\n  \
             F4   high      correctness  to-fix          src/todo.rs:42\n       \
             done flag not persisted on error\n  \
             F1   low       correctness  left            src/todo.rs:42\n       \
             done flag not persisted on error\n  \
             decide:  factory answer add-due-dates F3=<fix|leave>\n"
        );
    }

    #[test]
    fn it_should_print_the_report_for_the_pull_request() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
        let findings = [
            Finding {
                severity: Severity::Low,
                summary: "a | b".to_string(),
                ..finding("F1", FindingStatus::Left)
            },
            finding("F2", FindingStatus::Fixed),
        ];
        let finder = FindingFinder::new(tasks, finding_repository(&dir, &findings));

        let printed = run(&finder, SLUG.to_string(), true).unwrap().to_string();

        assert_eq!(
            printed,
            "## Verification\n\n\
             2 findings, none open.\n\n\
             | | Severity | Category | Where | Finding | Status |\n\
             |---|---|---|---|---|---|\n\
             | F2 | high | correctness | `src/todo.rs:42` | done flag not persisted on error | fixed |\n\
             | F1 | low | correctness | `src/todo.rs:42` | a \\| b | left |\n"
        );
    }

    #[test]
    fn it_should_say_so_if_there_are_no_findings() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
        let finder = FindingFinder::new(tasks, finding_repository(&dir, &[]));

        let printed = [false, true].map(|markdown| {
            run(&finder, SLUG.to_string(), markdown)
                .unwrap()
                .to_string()
        });

        assert_eq!(
            printed,
            [
                "add-due-dates  no findings\n".to_string(),
                "## Verification\n\nNo findings.\n".to_string(),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_list_for_a_missing_task() {
        let dir = TestFactoryDir::new();
        let finder = FindingFinder::new(task_repository(&dir, &[]), finding_repository(&dir, &[]));

        assert_eq!(
            run(&finder, SLUG.to_string(), false),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }

    fn some_findings() -> [Finding; 4] {
        [
            Finding {
                severity: Severity::Low,
                ..finding("F1", FindingStatus::Left)
            },
            Finding {
                severity: Severity::Critical,
                ..finding("F2", FindingStatus::Fixed)
            },
            finding("F3", FindingStatus::NeedsDecision),
            finding("F4", FindingStatus::ToFix),
        ]
    }
}
