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
