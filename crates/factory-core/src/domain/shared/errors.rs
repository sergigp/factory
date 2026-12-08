use super::error_code::ErrorCode;

/// The single error every value object constructor fails with.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ValidationError(pub String);

/// An error that names its kind of refusal with an `ErrorCode`. An error
/// that wraps another reports the code of what it wraps.
pub trait Coded {
    fn code(&self) -> ErrorCode;
}

impl Coded for ValidationError {
    fn code(&self) -> ErrorCode {
        ErrorCode::InvalidInput
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_give_a_validation_error_its_code() {
        assert_eq!(
            ValidationError("bad".to_string()).code(),
            ErrorCode::InvalidInput
        );
    }
}
