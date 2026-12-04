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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_an_image_up_to_10_mib() {
        let sizes: Vec<Result<u64, ValidationError>> = [1, MAX_IMAGE_BYTES]
            .into_iter()
            .map(|size| ImageBytes::new(vec![7; size]).map(|image| image.size()))
            .collect();

        assert_eq!(sizes, vec![Ok(1), Ok(10_485_760)]);
    }

    #[test]
    fn it_should_fail_if_image_is_empty() {
        assert_eq!(
            ImageBytes::new(vec![]),
            Err(ValidationError("an image must not be empty".to_string()))
        );
    }

    #[test]
    fn it_should_fail_if_image_is_over_10_mib() {
        assert_eq!(
            ImageBytes::new(vec![7; MAX_IMAGE_BYTES + 1]),
            Err(ValidationError(
                "an image must be at most 10 MiB, not 10485761 bytes".to_string()
            ))
        );
    }
}
