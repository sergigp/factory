use std::path::PathBuf;

/// A repository the factory is set up for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The repository's directory name, which also names the project's home.
    pub name: String,
    /// The repository's main checkout.
    pub repository: PathBuf,
}
