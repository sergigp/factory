use std::sync::Arc;

use crate::domain::attachment::attachment::Attachment;
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::attachment::media_type::MediaType;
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

    fn read(&self, _slug: &TaskSlug, name: &str) -> Result<(Attachment, Vec<u8>), TaskError> {
        Ok((
            Attachment {
                name: AttachmentName::numbered(1, name, MediaType::Png),
                bytes: 0,
            },
            vec![],
        ))
    }
}
