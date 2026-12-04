use std::fs;

use anyhow::Context;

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
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Attachment>> {
        let dir = self.paths.attachments_dir(slug);
        if !dir.exists() {
            return Ok(vec![]);
        }
        let mut attachments: Vec<Attachment> = fs::read_dir(&dir)
            .with_context(|| format!("could not read {}", dir.display()))?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = AttachmentName::parse(entry.file_name().to_str()?)?;
                let bytes = entry.metadata().ok()?.len();
                Some(Attachment { name, bytes })
            })
            .collect();
        attachments.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(attachments)
    }

    /// The temporary file starts with a dot, which no attachment name does,
    /// so a listing never shows an image half written.
    fn insert(
        &self,
        slug: &TaskSlug,
        attachment: &Attachment,
        content: &ImageBytes,
    ) -> anyhow::Result<()> {
        let dir = self.paths.attachments_dir(slug);
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let path = dir.join(attachment.name.as_str());
        let temporary = dir.join(format!(".{}.tmp", attachment.name));
        fs::write(&temporary, content.as_slice())
            .with_context(|| format!("could not write {}", temporary.display()))?;
        fs::rename(&temporary, &path)
            .with_context(|| format!("could not replace {}", path.display()))
    }

    fn content(&self, slug: &TaskSlug, name: &AttachmentName) -> anyhow::Result<Vec<u8>> {
        let path = self.paths.attachments_dir(slug).join(name.as_str());
        fs::read(&path).with_context(|| format!("could not read {}", path.display()))
    }
}
