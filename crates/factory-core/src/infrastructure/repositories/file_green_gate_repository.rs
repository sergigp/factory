use crate::domain::gate::green_gate::GreenGate;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::json_file;

pub trait GreenGateRepository: Send + Sync {
    /// None when the task never passed a gate with commands.
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<GreenGate>>;
    fn save(&self, slug: &TaskSlug, gate: &GreenGate) -> anyhow::Result<()>;
}

/// `<task_dir>/green_gate.json`, through `json_file`.
pub struct FileGreenGateRepository {
    paths: FactoryPaths,
}

impl FileGreenGateRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl GreenGateRepository for FileGreenGateRepository {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<GreenGate>> {
        json_file::read(&self.paths.green_gate_file(slug))
    }

    fn save(&self, slug: &TaskSlug, gate: &GreenGate) -> anyhow::Result<()> {
        json_file::write_atomically(&self.paths.green_gate_file(slug), gate, "the green gate")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::task::phase::Phase;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{now, slug};

    #[test]
    fn it_should_save_and_find_a_green_gate() {
        let dir = TestFactoryDir::new();
        let repository = FileGreenGateRepository::new(dir.paths());
        let green = GreenGate {
            commit: "3f2a1c0d9e8f".to_string(),
            phase: Phase::Building,
            at: now(),
        };

        repository.save(&slug(), &green).unwrap();

        assert_eq!(repository.find(&slug()).unwrap(), Some(green));
    }

    #[test]
    fn it_should_find_none_without_a_file() {
        let dir = TestFactoryDir::new();

        let found = FileGreenGateRepository::new(dir.paths()).find(&slug());

        assert_eq!(found.unwrap(), None);
    }
}
