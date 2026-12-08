use std::fmt;

use factory_core::api::error::ApiError;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::domain::shared::errors::ValidationError;
use serde::{Deserialize, Serialize};

/// Every failure a command can end with: the API's error, with a message
/// for the terminal and a stable code. With `--json` it is printed as
/// `{ "error": <message>, "code": <code> }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliError {
    #[serde(rename = "error")]
    pub message: String,
    pub code: CliErrorCode,
}

/// The code of a failure: one this build knows, or one a server of the
/// same API version answered that this build does not know yet. The
/// unknown one is kept as the server said it, so `--json` prints it as is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CliErrorCode {
    Known(ErrorCode),
    Unknown(String),
}

impl CliError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: CliErrorCode::Known(code),
        }
    }

    /// The error as JSON: `{"error":<message>,"code":<code>}`.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("an error always serialises")
    }
}

impl From<ApiError> for CliError {
    fn from(error: ApiError) -> Self {
        Self::new(error.code, error.message)
    }
}

impl From<ValidationError> for CliError {
    fn from(error: ValidationError) -> Self {
        ApiError::from(error).into()
    }
}

impl From<anyhow::Error> for CliError {
    fn from(error: anyhow::Error) -> Self {
        ApiError::from(error).into()
    }
}

impl fmt::Display for CliErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliErrorCode::Known(code) => f.write_str(code.as_str()),
            CliErrorCode::Unknown(code) => f.write_str(code),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_read_a_known_code_as_the_code() {
        let error: CliError = serde_json::from_str(
            r#"{"error":"task 'add-due-dates' not found","code":"not-found"}"#,
        )
        .unwrap();

        assert_eq!(
            error,
            CliError::new(ErrorCode::NotFound, "task 'add-due-dates' not found")
        );
    }

    #[test]
    fn it_should_keep_a_code_it_does_not_know_as_the_server_said_it() {
        let json = r#"{"error":"the moon is full","code":"moon-is-full"}"#;

        let error: CliError = serde_json::from_str(json).unwrap();

        assert_eq!(
            (error.clone(), error.to_json()),
            (
                CliError {
                    message: "the moon is full".to_string(),
                    code: CliErrorCode::Unknown("moon-is-full".to_string()),
                },
                json.to_string()
            )
        );
    }

    #[test]
    fn it_should_print_as_json_with_its_message_and_code() {
        assert_eq!(
            CliError::new(ErrorCode::ServerUnreachable, "no server").to_json(),
            r#"{"error":"no server","code":"server-unreachable"}"#
        );
    }
}
