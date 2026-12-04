use super::attachment_name::AttachmentName;
use super::media_type::MediaType;

/// An image a human attached to a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub name: AttachmentName,
    pub bytes: u64,
}

impl Attachment {
    pub fn media_type(&self) -> MediaType {
        self.name.media_type()
    }
}
