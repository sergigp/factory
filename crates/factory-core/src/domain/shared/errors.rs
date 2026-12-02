/// The single error every value object constructor fails with.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ValidationError(pub String);

/// The code of every failure nobody refused on purpose: a file that could
/// not be read, a failed `git` or `gh` call, any infrastructure error.
pub const INTERNAL: &str = "internal";

/// The code of a request a stopping server refuses: it may be asked again
/// once the server is back.
pub const SERVER_STOPPING: &str = "server-stopping";

/// A stable, kebab-case name for a kind of refusal, so a program can tell
/// one refusal from another without reading its message.
///
/// Codes are a contract: once written, a code is never renamed or reused
/// for something else. Messages are written for people and may change.
/// An error that wraps another reports the code of what it wraps.
pub trait ErrorCode {
    fn code(&self) -> &'static str;
}

impl ErrorCode for ValidationError {
    fn code(&self) -> &'static str {
        "invalid-input"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_give_a_validation_error_its_code() {
        assert_eq!(ValidationError("bad".to_string()).code(), "invalid-input");
    }
}
