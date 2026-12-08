use std::fs;
use std::path::{Path, PathBuf};

use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::domain::attachment::image_bytes::ImageBytes;
use factory_core::domain::attachment::media_type::MediaType;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::attachment_view::AttachmentView;

/// An image read from disk and checked, ready to attach.
pub struct ImageFile {
    name: String,
    media_type: MediaType,
    content: ImageBytes,
}

impl ImageFile {
    /// Reads and checks every image, before anything is sent: an unknown
    /// extension is "'<path>' is not a PNG, JPEG, GIF or WebP image", an
    /// unreadable file "could not read the image '<path>': <error>", both
    /// `invalid-input`; a size refused by `ImageBytes`.
    pub fn read_all(paths: &[PathBuf]) -> Result<Vec<ImageFile>, CliError> {
        paths.iter().map(|path| Self::read(path)).collect()
    }

    /// Attaches each, in order, stopping at the first refusal.
    pub fn attach_all(client: &Client, task: &str, images: Vec<ImageFile>) -> Result<(), CliError> {
        images.into_iter().try_for_each(|image| {
            let _: AttachmentView = client.execute(Command::Attach {
                task: task.to_string(),
                name: image.name,
                media_type: image.media_type.as_str().to_string(),
                content: image.content.as_slice().to_vec(),
            })?;
            Ok(())
        })
    }

    fn read(path: &Path) -> Result<ImageFile, CliError> {
        let media_type = path
            .extension()
            .and_then(|extension| extension.to_str())
            .and_then(MediaType::from_extension)
            .ok_or_else(|| {
                CliError::new(
                    ErrorCode::InvalidInput,
                    format!("'{}' is not a PNG, JPEG, GIF or WebP image", path.display()),
                )
            })?;
        let bytes = fs::read(path).map_err(|error| {
            CliError::new(
                ErrorCode::InvalidInput,
                format!("could not read the image '{}': {error}", path.display()),
            )
        })?;
        Ok(ImageFile {
            name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            media_type,
            content: ImageBytes::new(bytes)?,
        })
    }
}
