use std::fmt;

use crate::domain::shared::errors::ValidationError;

/// The kinds of image a task can be given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Png,
    Jpeg,
    Gif,
    Webp,
}

impl MediaType {
    pub(crate) const ALL: [MediaType; 4] = [
        MediaType::Png,
        MediaType::Jpeg,
        MediaType::Gif,
        MediaType::Webp,
    ];

    /// `image/png`, `image/jpeg`, `image/gif` or `image/webp`.
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|media_type| media_type.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "an image must be PNG, JPEG, GIF or WebP, not '{value}'"
                ))
            })
    }

    /// `png`, `jpg`, `jpeg`, `gif`, `webp`, any case; `None` for any other.
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.to_ascii_lowercase().as_str() {
            "png" => Some(MediaType::Png),
            "jpg" | "jpeg" => Some(MediaType::Jpeg),
            "gif" => Some(MediaType::Gif),
            "webp" => Some(MediaType::Webp),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            MediaType::Png => "image/png",
            MediaType::Jpeg => "image/jpeg",
            MediaType::Gif => "image/gif",
            MediaType::Webp => "image/webp",
        }
    }

    /// The extension a stored image of this type gets.
    pub fn extension(self) -> &'static str {
        match self {
            MediaType::Png => "png",
            MediaType::Jpeg => "jpg",
            MediaType::Gif => "gif",
            MediaType::Webp => "webp",
        }
    }
}

impl fmt::Display for MediaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_the_image_media_types() {
        let media_types: Vec<Result<&str, ValidationError>> =
            ["image/png", "image/jpeg", "image/gif", "image/webp"]
                .into_iter()
                .map(|value| MediaType::parse(value).map(MediaType::as_str))
                .collect();
        let variants: Vec<Result<MediaType, ValidationError>> =
            ["image/png", "image/jpeg", "image/gif", "image/webp"]
                .into_iter()
                .map(MediaType::parse)
                .collect();

        assert_eq!(
            media_types,
            vec![
                Ok("image/png"),
                Ok("image/jpeg"),
                Ok("image/gif"),
                Ok("image/webp")
            ]
        );
        assert_eq!(
            variants,
            vec![
                Ok(MediaType::Png),
                Ok(MediaType::Jpeg),
                Ok(MediaType::Gif),
                Ok(MediaType::Webp)
            ]
        );
    }

    #[test]
    fn it_should_know_the_media_type_of_a_file_extension() {
        let media_types: Vec<Option<MediaType>> = [
            "PNG", "jpg", "jpeg", "JPEG", "gif", "webp", "txt", "bmp", "",
        ]
        .into_iter()
        .map(MediaType::from_extension)
        .collect();

        assert_eq!(
            media_types,
            vec![
                Some(MediaType::Png),
                Some(MediaType::Jpeg),
                Some(MediaType::Jpeg),
                Some(MediaType::Jpeg),
                Some(MediaType::Gif),
                Some(MediaType::Webp),
                None,
                None,
                None,
            ]
        );
    }

    #[test]
    fn it_should_fail_to_parse_another_media_type() {
        let refusals: Vec<Result<MediaType, ValidationError>> =
            ["application/pdf", "image/bmp", "IMAGE/PNG", ""]
                .into_iter()
                .map(MediaType::parse)
                .collect();

        assert_eq!(
            refusals,
            vec![
                Err(ValidationError(
                    "an image must be PNG, JPEG, GIF or WebP, not 'application/pdf'".to_string()
                )),
                Err(ValidationError(
                    "an image must be PNG, JPEG, GIF or WebP, not 'image/bmp'".to_string()
                )),
                Err(ValidationError(
                    "an image must be PNG, JPEG, GIF or WebP, not 'IMAGE/PNG'".to_string()
                )),
                Err(ValidationError(
                    "an image must be PNG, JPEG, GIF or WebP, not ''".to_string()
                )),
            ]
        );
    }
}
