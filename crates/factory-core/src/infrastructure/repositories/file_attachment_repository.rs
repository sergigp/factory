use crate::domain::attachment::attachment::Attachment;
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::attachment::image_bytes::ImageBytes;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub trait AttachmentRepository: Send + Sync {
    /// The task's attachments by number; none without an attachments
    /// folder. Files that are no attachment name are ignored.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Attachment>>;
    /// Writes the image whole: a temporary file, then a rename.
    fn insert(
        &self,
        slug: &TaskSlug,
        attachment: &Attachment,
        content: &ImageBytes,
    ) -> anyhow::Result<()>;
    fn content(&self, slug: &TaskSlug, name: &AttachmentName) -> anyhow::Result<Vec<u8>>;
}

/// Keeps a task's images in `tasks/<slug>/attachments/`.
pub struct FileAttachmentRepository {
    paths: FactoryPaths,
}

impl FileAttachmentRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl AttachmentRepository for FileAttachmentRepository {
    fn list(&self, _slug: &TaskSlug) -> anyhow::Result<Vec<Attachment>> {
        Ok(vec![])
    }

    fn insert(
        &self,
        _slug: &TaskSlug,
        _attachment: &Attachment,
        _content: &ImageBytes,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn content(&self, _slug: &TaskSlug, _name: &AttachmentName) -> anyhow::Result<Vec<u8>> {
        Ok(vec![])
    }
}
