use crate::domain::shared::errors::ValidationError;

/// The largest image a task can be given: 10 MiB.
pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

/// The bytes of an image, neither empty nor over 10 MiB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageBytes(Vec<u8>);

impl ImageBytes {
    pub fn new(bytes: Vec<u8>) -> Result<Self, ValidationError> {
        if bytes.is_empty() {
            return Err(ValidationError("an image must not be empty".to_string()));
        }
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(ValidationError(format!(
                "an image must be at most 10 MiB, not {} bytes",
                bytes.len()
            )));
        }
        Ok(Self(bytes))
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    pub fn size(&self) -> u64 {
        self.0.len() as u64
    }
}
