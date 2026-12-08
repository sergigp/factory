use crate::domain::finding::finding::Finding;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::json_file;

pub trait FindingRepository: Send + Sync {
    /// The task's findings, in the order they were recorded.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Finding>>;
    /// Adds the finding, or replaces the one with its id.
    fn save(&self, slug: &TaskSlug, finding: &Finding) -> anyhow::Result<()>;
}

/// Stores a task's findings as `findings.json` next to its record.
pub struct FileFindingRepository {
    paths: FactoryPaths,
}

impl FileFindingRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl FindingRepository for FileFindingRepository {
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Finding>> {
        Ok(json_file::read(&self.paths.findings_file(slug))?.unwrap_or_default())
    }

    fn save(&self, slug: &TaskSlug, finding: &Finding) -> anyhow::Result<()> {
        let mut findings: Vec<Finding> = self
            .list(slug)?
            .into_iter()
            .filter(|existing| existing.id != finding.id)
            .chain([finding.clone()])
            .collect();
        findings.sort_by_key(|finding| finding.id);
        json_file::write_atomically(&self.paths.findings_file(slug), &findings, "findings")
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::domain::finding::category::Category;
    use crate::domain::finding::decision::Decision;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::finding::finding_status::FindingStatus;
    use crate::domain::finding::severity::Severity;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_list_the_saved_findings_in_the_order_recorded() {
        let dir = TestFactoryDir::new();
        let repository = FileFindingRepository::new(dir.paths());

        repository.save(&slug(), &finding("F2")).unwrap();
        repository.save(&slug(), &finding("F1")).unwrap();

        assert_eq!(
            repository.list(&slug()).unwrap(),
            vec![finding("F1"), finding("F2")]
        );
    }

    #[test]
    fn it_should_replace_a_finding_saved_again() {
        let dir = TestFactoryDir::new();
        let repository = FileFindingRepository::new(dir.paths());
        let decided = Finding {
            status: FindingStatus::ToFix,
            ..finding("F1")
        };
        repository.save(&slug(), &finding("F1")).unwrap();
        repository.save(&slug(), &finding("F2")).unwrap();

        repository.save(&slug(), &decided).unwrap();

        assert_eq!(
            repository.list(&slug()).unwrap(),
            vec![decided, finding("F2")]
        );
    }

    #[test]
    fn it_should_store_a_finding_in_the_documented_shape() {
        let dir = TestFactoryDir::new();
        let repository = FileFindingRepository::new(dir.paths());

        repository.save(&slug(), &finding("F2")).unwrap();

        assert_eq!(
            fs::read_to_string(dir.paths().findings_file(&slug())).unwrap(),
            r#"[
  {
    "id": "F2",
    "severity": "high",
    "category": "correctness",
    "location": "src/todo.rs:42",
    "summary": "done flag not persisted on error",
    "status": "needs-decision",
    "risk": "changes the error path",
    "recommendation": "fix",
    "asked_human": false
  }
]"#
        );
    }

    #[test]
    fn it_should_read_a_finding_stored_before_asked_human_as_not_asked() {
        let dir = TestFactoryDir::new();
        let repository = FileFindingRepository::new(dir.paths());
        let asked = Finding {
            asked_human: true,
            ..finding("F2")
        };
        repository.save(&slug(), &asked).unwrap();
        let file = dir.paths().findings_file(&slug());
        let before = fs::read_to_string(&file)
            .unwrap()
            .replace(",\n    \"asked_human\": true", "");
        fs::write(&file, before).unwrap();

        assert_eq!(repository.list(&slug()).unwrap(), vec![finding("F2")]);
    }

    #[test]
    fn it_should_list_nothing_for_a_task_without_findings() {
        let dir = TestFactoryDir::new();
        let repository = FileFindingRepository::new(dir.paths());

        assert_eq!(repository.list(&slug()).unwrap(), vec![]);
    }

    fn slug() -> TaskSlug {
        TaskSlug::new("add-due-dates").unwrap()
    }

    fn finding(id: &str) -> Finding {
        Finding {
            id: FindingId::new(id).unwrap(),
            severity: Severity::High,
            category: Category::Correctness,
            location: "src/todo.rs:42".to_string(),
            summary: "done flag not persisted on error".to_string(),
            status: FindingStatus::NeedsDecision,
            risk: Some("changes the error path".to_string()),
            recommendation: Some(Decision::Fix),
            asked_human: false,
        }
    }
}
