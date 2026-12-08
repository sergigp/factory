use std::sync::Arc;

use crate::domain::attachment::attachment::Attachment;
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::attachment::image_bytes::ImageBytes;
use crate::domain::attachment::media_type::MediaType;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskAttacher {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskAttacher {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        attachments: Arc<dyn AttachmentRepository>,
        locks: Arc<dyn TaskLockRepository>,
    ) -> Self {
        Self {
            tasks,
            attachments,
            locks,
        }
    }
}

pub trait TaskAttacherApi: Send + Sync {
    /// Attaches the image under the next number, if the task waits on a
    /// human. Holds the task's lock.
    fn attach(
        &self,
        slug: &TaskSlug,
        given_name: &str,
        media_type: MediaType,
        content: ImageBytes,
    ) -> Result<Attachment, TaskError>;
}

impl TaskAttacherApi for TaskAttacher {
    fn attach(
        &self,
        slug: &TaskSlug,
        given_name: &str,
        media_type: MediaType,
        content: ImageBytes,
    ) -> Result<Attachment, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        self.tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))?
            .ensure_attachable()?;
        let attachment = Attachment {
            name: self.next_name(slug, given_name, media_type)?,
            bytes: content.size(),
        };
        self.attachments.insert(slug, &attachment, &content)?;
        Ok(attachment)
    }
}

impl TaskAttacher {
    /// Highest number among the task's attachments, plus one.
    fn next_name(
        &self,
        slug: &TaskSlug,
        given_name: &str,
        media_type: MediaType,
    ) -> Result<AttachmentName, TaskError> {
        let highest = self
            .attachments
            .list(slug)?
            .iter()
            .map(|attachment| attachment.name.number())
            .max()
            .unwrap_or(0);
        Ok(AttachmentName::numbered(
            highest + 1,
            given_name,
            media_type,
        ))
    }
}
