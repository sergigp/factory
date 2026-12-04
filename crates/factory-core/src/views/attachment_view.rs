use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::domain::attachment::attachment::Attachment;

/// An image attached to a task, and where it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentView {
    pub name: String,
    pub media_type: String,
    pub bytes: u64,
    /// Absolute, on the factory's machine.
    pub path: String,
}

/// One image of a task, with its bytes. As JSON it has no bytes: they go
/// as they are, with the media type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AttachmentContentView {
    pub name: String,
    pub media_type: String,
    #[serde(skip)]
    pub content: Vec<u8>,
}

impl AttachmentView {
    /// `path` is `dir` joined with the name.
    pub fn new(attachment: Attachment, dir: &Path) -> Self {
        Self {
            path: dir.join(attachment.name.as_str()).display().to_string(),
            media_type: attachment.media_type().to_string(),
            name: attachment.name.to_string(),
            bytes: attachment.bytes,
        }
    }
}

impl fmt::Display for AttachmentView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "attached {}: {}", self.name, self.path)
    }
}

impl fmt::Display for AttachmentContentView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{} ({}, {} bytes)",
            self.name,
            self.media_type,
            self.content.len()
        )
    }
}
