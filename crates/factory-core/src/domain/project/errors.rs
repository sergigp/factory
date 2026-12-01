#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error(
        "project '{0}' not found; `factory projects` lists the projects the factory is set up for"
    )]
    NotFound(String),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}
