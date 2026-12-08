use factory_core::api::error::ApiError;
use factory_core::domain::shared::error_code::ErrorCode;

use super::error::HttpError;

/// Runs a call into the core off the async threads: the core reads files
/// and runs `git`, `gh` and the gates' commands, all blocking.
pub async fn run_blocking<T, F>(call: F) -> Result<T, HttpError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ApiError> + Send + 'static,
{
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|error| {
            ApiError::new(
                ErrorCode::Internal,
                format!("the request was not finished: {error}"),
            )
        })?
        .map_err(HttpError::from)
}
