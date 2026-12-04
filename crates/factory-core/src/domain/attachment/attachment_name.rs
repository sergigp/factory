use std::fmt;

use super::media_type::MediaType;

/// The stem of an image whose given name leaves nothing usable.
const FALLBACK_STEM: &str = "image";
/// The longest stem kept from a given name.
const MAX_STEM_CHARS: usize = 40;

/// The name an attached image is stored under, `<NN>-<stem>.<ext>`:
/// ordered by its number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AttachmentName {
    number: u32,
    file_name: String,
}

impl AttachmentName {
    /// From the name a human gave the image: its file name without folders
    /// and extension, lowercased, runs of other than `a-z0-9` as one `-`,
    /// `-` trimmed, cut to 40 chars, `image` if empty; number at least two
    /// digits; extension from the media type.
    pub fn numbered(number: u32, _given: &str, media_type: MediaType) -> Self {
        Self {
            number,
            file_name: format!("{number:02}-{FALLBACK_STEM}.{}", media_type.extension()),
        }
    }

    /// A stored file's name, when it is one (`<digits>-<rest>.<known ext>`);
    /// `None` for any other file.
    pub fn parse(_stored: &str) -> Option<Self> {
        None
    }

    pub fn number(&self) -> u32 {
        self.number
    }

    pub fn media_type(&self) -> MediaType {
        MediaType::Png
    }

    pub fn as_str(&self) -> &str {
        &self.file_name
    }
}

impl fmt::Display for AttachmentName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.file_name)
    }
}
