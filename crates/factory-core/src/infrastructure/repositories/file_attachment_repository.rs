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
    /// Deletes the image's file.
    fn delete(&self, slug: &TaskSlug, name: &AttachmentName) -> anyhow::Result<()>;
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

    fn delete(&self, slug: &TaskSlug, name: &AttachmentName) -> anyhow::Result<()> {
        let path = self.paths.attachments_dir(slug).join(name.as_str());
        fs::remove_file(&path).with_context(|| format!("could not delete {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::attachment::media_type::MediaType;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::slug;

    #[test]
    fn it_should_list_attachments_by_their_number() {
        let dir = TestFactoryDir::new();
        let repository = FileAttachmentRepository::new(dir.paths());
        let inserted = [
            (attachment(10, "c", MediaType::Png, 3), vec![1, 2, 3]),
            (attachment(2, "b", MediaType::Gif, 1), vec![4]),
            (attachment(1, "a", MediaType::Webp, 2), vec![5, 6]),
        ];
        inserted.iter().for_each(|(attachment, content)| {
            repository
                .insert(
                    &slug(),
                    attachment,
                    &ImageBytes::new(content.clone()).unwrap(),
                )
                .unwrap()
        });
        let folder = dir.paths().attachments_dir(&slug());
        fs::write(folder.join("notes.txt"), "not an image").unwrap();
        fs::write(folder.join("x.png"), "no number").unwrap();

        assert_eq!(
            repository.list(&slug()).unwrap(),
            vec![
                attachment(1, "a", MediaType::Webp, 2),
                attachment(2, "b", MediaType::Gif, 1),
                attachment(10, "c", MediaType::Png, 3),
            ]
        );
    }

    #[test]
    fn it_should_list_no_attachments_without_a_folder() {
        let dir = TestFactoryDir::new();
        let repository = FileAttachmentRepository::new(dir.paths());

        assert_eq!(repository.list(&slug()).unwrap(), vec![]);
    }

    #[test]
    fn it_should_delete_an_attachment() {
        let dir = TestFactoryDir::new();
        let repository = FileAttachmentRepository::new(dir.paths());
        let gone = attachment(1, "a", MediaType::Png, 1);
        let kept = attachment(2, "b", MediaType::Png, 1);
        [&gone, &kept].iter().for_each(|attachment| {
            repository
                .insert(&slug(), attachment, &ImageBytes::new(vec![1]).unwrap())
                .unwrap()
        });

        repository.delete(&slug(), &gone.name).unwrap();

        assert_eq!(repository.list(&slug()).unwrap(), vec![kept]);
    }

    #[test]
    fn it_should_read_back_what_it_inserted() {
        let dir = TestFactoryDir::new();
        let repository = FileAttachmentRepository::new(dir.paths());
        let attachment = attachment(1, "bug", MediaType::Png, 4);

        repository
            .insert(
                &slug(),
                &attachment,
                &ImageBytes::new(vec![0x89, b'P', b'N', b'G']).unwrap(),
            )
            .unwrap();

        assert_eq!(
            repository.content(&slug(), &attachment.name).unwrap(),
            vec![0x89, b'P', b'N', b'G']
        );
        assert_eq!(
            fs::read_dir(dir.paths().attachments_dir(&slug()))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect::<Vec<_>>(),
            vec!["01-bug.png".to_string()]
        );
    }

    fn attachment(number: u32, given: &str, media_type: MediaType, bytes: u64) -> Attachment {
        Attachment {
            name: AttachmentName::numbered(number, given, media_type),
            bytes,
        }
    }
}
