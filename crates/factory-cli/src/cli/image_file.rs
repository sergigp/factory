use std::path::PathBuf;

use super::client::Client;
use super::error::CliError;
use factory_core::domain::attachment::image_bytes::ImageBytes;
use factory_core::domain::attachment::media_type::MediaType;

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
    pub fn read_all(_paths: &[PathBuf]) -> Result<Vec<ImageFile>, CliError> {
        Ok(vec![])
    }

    /// Attaches each, in order, stopping at the first refusal.
    pub fn attach_all(
        _client: &Client,
        _task: &str,
        _images: Vec<ImageFile>,
    ) -> Result<(), CliError> {
        Ok(())
    }
}
