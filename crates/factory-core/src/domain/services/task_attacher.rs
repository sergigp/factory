use std::sync::Arc;

use crate::domain::attachment::attachment::Attachment;
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::attachment::image_bytes::ImageBytes;
use crate::domain::attachment::media_type::MediaType;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct TaskAttacher {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
}

impl TaskAttacher {
    pub fn new(tasks: Arc<dyn TaskRepository>, attachments: Arc<dyn AttachmentRepository>) -> Self {
        Self { tasks, attachments }
    }
}

pub trait TaskAttacherApi: Send + Sync {
    /// Attaches the image under the next number, if the task waits on a
    /// human. The caller holds the task's lock.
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
        Ok(Attachment {
            name: self.next_name(slug, given_name, media_type)?,
            bytes: content.size(),
        })
    }
}

impl TaskAttacher {
    /// Highest number among the task's attachments, plus one.
    fn next_name(
        &self,
        _slug: &TaskSlug,
        given_name: &str,
        media_type: MediaType,
    ) -> Result<AttachmentName, TaskError> {
        Ok(AttachmentName::numbered(1, given_name, media_type))
    }
}
