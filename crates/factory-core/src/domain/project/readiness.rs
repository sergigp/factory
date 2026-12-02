/// Whether a project can run tasks: what it misses, each item one sentence
/// that names the missing thing and how to fix it. Nothing missing is
/// ready.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Readiness {
    missing: Vec<String>,
}

impl Readiness {
    pub fn new(missing: Vec<String>) -> Self {
        Self { missing }
    }

    pub fn is_ready(&self) -> bool {
        self.missing.is_empty()
    }

    pub fn missing(&self) -> &[String] {
        &self.missing
    }
}
