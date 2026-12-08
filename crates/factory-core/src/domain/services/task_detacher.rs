use std::sync::Arc;

use crate::domain::attachment::attachment::Attachment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskDetacher {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskDetacher {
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

pub trait TaskDetacherApi: Send + Sync {
    /// Removes an image the backlog task lists and answers it as it was:
    /// `NotFound`, `IllegalMove`, or `AttachmentNotFound` for a name it does
    /// not list. Holds the task's lock.
    fn detach(&self, slug: &TaskSlug, name: &str) -> Result<Attachment, TaskError>;
}

impl TaskDetacherApi for TaskDetacher {
    fn detach(&self, slug: &TaskSlug, name: &str) -> Result<Attachment, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        self.tasks
            .find(slug)?
            .ok_or_else(|| TaskError::NotFound(slug.clone()))?
            .ensure_detachable()?;
        let attachment = self.listed(slug, name)?;
        self.attachments.delete(slug, &attachment.name)?;
        Ok(attachment)
    }
}

impl TaskDetacher {
    /// Only a name the task lists is ever turned into a path.
    fn listed(&self, slug: &TaskSlug, name: &str) -> Result<Attachment, TaskError> {
        self.attachments
            .list(slug)?
            .into_iter()
            .find(|attachment| attachment.name.as_str() == name)
            .ok_or_else(|| TaskError::AttachmentNotFound {
                slug: slug.clone(),
                name: name.to_string(),
            })
    }
}
