use std::fmt;
use std::path::Path;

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
    pub fn numbered(number: u32, given: &str, media_type: MediaType) -> Self {
        Self {
            number,
            file_name: format!("{number:02}-{}.{}", stem(given), media_type.extension()),
        }
    }

    /// A stored file's name, when it is one (`<digits>-<rest>.<known ext>`);
    /// `None` for any other file.
    pub fn parse(stored: &str) -> Option<Self> {
        let (digits, _) = stored.split_once('-')?;
        Some(Self {
            number: digits.parse().ok()?,
            file_name: stored.to_string(),
        })
    }

    pub fn number(&self) -> u32 {
        self.number
    }

    pub fn media_type(&self) -> MediaType {
        stored_media_type(&self.file_name).unwrap_or(MediaType::Png)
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

/// The given name's file name without folders and extension, lowercased,
/// with runs of other than `a-z0-9` as one `-`, and `-` trimmed.
fn stem(given: &str) -> String {
    let file_stem = Path::new(given)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(FALLBACK_STEM)
        .to_lowercase();
    let safe = file_stem
        .split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let cut: String = safe.chars().take(MAX_STEM_CHARS).collect();
    cut.trim_end_matches('-').to_string()
}

/// The media type a stored name's extension stands for.
fn stored_media_type(file_name: &str) -> Option<MediaType> {
    let (_, extension) = file_name.rsplit_once('.')?;
    [
        MediaType::Png,
        MediaType::Jpeg,
        MediaType::Gif,
        MediaType::Webp,
    ]
    .into_iter()
    .find(|media_type| media_type.extension() == extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_number_the_name_given() {
        let names: Vec<(u32, String)> = [
            (1, "screenshot.png", MediaType::Png),
            (12, "screenshot.png", MediaType::Png),
            (100, "screenshot.png", MediaType::Png),
            (3, "photo.jpeg", MediaType::Jpeg),
            (4, "anim.gif", MediaType::Gif),
            (5, "shot.png", MediaType::Webp),
        ]
        .into_iter()
        .map(|(number, given, media_type)| {
            let name = AttachmentName::numbered(number, given, media_type);
            (name.number(), name.to_string())
        })
        .collect();

        assert_eq!(
            names,
            vec![
                (1, "01-screenshot.png".to_string()),
                (12, "12-screenshot.png".to_string()),
                (100, "100-screenshot.png".to_string()),
                (3, "03-photo.jpg".to_string()),
                (4, "04-anim.gif".to_string()),
                (5, "05-shot.webp".to_string()),
            ]
        );
    }

    #[test]
    fn it_should_keep_only_safe_characters_of_the_name_given() {
        let names: Vec<String> = [
            "/tmp/My Mockup (v2).JPEG".to_string(),
            "C:__Shots__--Ünder  the hood--.png".to_string(),
            format!("{}.png", "a".repeat(60)),
        ]
        .iter()
        .map(|given| AttachmentName::numbered(2, given, MediaType::Jpeg).to_string())
        .collect();

        assert_eq!(
            names,
            vec![
                "02-my-mockup-v2.jpg".to_string(),
                "02-c-shots-nder-the-hood.jpg".to_string(),
                format!("02-{}.jpg", "a".repeat(40)),
            ]
        );
    }
}
