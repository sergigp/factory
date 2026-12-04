use std::sync::Arc;

use crate::domain::attachment::attachment::Attachment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct AttachmentFinder {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
}

impl AttachmentFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, attachments: Arc<dyn AttachmentRepository>) -> Self {
        Self { tasks, attachments }
    }
}

pub trait AttachmentFinderApi: Send + Sync {
    /// The task's attachments, in the order attached. Fails with
    /// `NotFound` if the task does not exist.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Attachment>, TaskError>;
    /// An attachment the task lists, with its bytes; `AttachmentNotFound`
    /// for any other name.
    fn read(&self, slug: &TaskSlug, name: &str) -> Result<(Attachment, Vec<u8>), TaskError>;
}

impl AttachmentFinderApi for AttachmentFinder {
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Attachment>, TaskError> {
        self.tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))?;
        Ok(self.attachments.list(slug)?)
    }

    /// Only a name the task lists is read, so no other file of the task's
    /// folder, nor any outside it, can be asked for.
    fn read(&self, slug: &TaskSlug, name: &str) -> Result<(Attachment, Vec<u8>), TaskError> {
        let attachment = self
            .list(slug)?
            .into_iter()
            .find(|attachment| attachment.name.as_str() == name)
            .ok_or_else(|| TaskError::AttachmentNotFound {
                slug: slug.clone(),
                name: name.to_string(),
            })?;
        let content = self.attachments.content(slug, &attachment.name)?;
        Ok((attachment, content))
    }
}
